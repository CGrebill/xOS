//! Connections: memory that two programs share, and the news of them.
//!
//! Two programs can talk only where the kernel has connected them, and the
//! kernel connects them only at the word of Access or of Supervisor. A
//! connection is 64 kilobytes of memory that both sides see. One side is
//! the program's and the other the service's. Messages go through that
//! memory and nowhere else: the kernel never looks at one and never copies
//! one. Its part is to make the connection, to cut it, and to wake whoever
//! something is for.
//!
//! The memory is the kernel's own, and not either program's, so that
//! neither program ending takes it from the other. It is given back when
//! both sides have gone.
//!
//! When a connection is cut, by a revoke or by either side ending, the
//! program's side is taken from it at once: in place of the shared memory
//! the program is given memory of its own that leads nowhere, the dead
//! copy, and every core running the program is made to forget where the
//! real memory was. A program caught part-way through writing finishes its
//! write into nothing. The service keeps the real memory, and can go on
//! reading what was in it, until it leaves the connection of its own
//! accord.
//!
//! The kernel keeps news for each program, a bit for each of its
//! connections: that it was made, that the other side has signalled, that
//! it was removed. A thread with nothing to do rests until there is news.
//!
//! Everything here is done with the schedule held.

use crate::handover::PAGE;
use crate::programs::{Program, State};
use crate::{cores, memory};

/// How many connections one program can hold.
pub const PLACES: usize = 64;

/// How large a connection is, in pages, and where in a program's half of
/// all addresses its connections go: each in a place of its own, with as
/// much again of nothing after it.
const PAGES: usize = 16;
const CONNECTIONS_AT: u64 = 0x0000_2000_0000_0000;
const SPACING: u64 = 2 * PAGES as u64 * PAGE;

/// The first part of a connection's memory is bookkeeping, which the
/// library keeps and the kernel only starts off. These are how far from the
/// start each thing the kernel writes is. All of them are eight bytes.
const FORM: u64 = 0;
const SIZE_OF_A_QUEUE: u64 = 8;
const GONE: u64 = 64;

/// How much of a connection is bookkeeping. The rest is two queues, one
/// each way.
const BOOKKEEPING: u64 = 256;

/// The two sides of a connection.
pub const PROGRAMS: usize = 0;
pub const SERVICES: usize = 1;

/// The kinds of news.
const MADE: u64 = 1;
const SIGNALLED: u64 = 2;
const REMOVED: u64 = 3;

/// A connection, which sits in a page of its own.
pub struct Connection {
    /// The real addresses of its pages.
    pages: [u64; PAGES],
    sides: [Side; 2],
    /// Whether it has been cut.
    cut: bool,
}

/// One side of a connection.
#[derive(Clone, Copy)]
struct Side {
    program: *mut Program,
    /// Which of the program's places the connection is in.
    place: usize,
    /// Whether the program still has the connection in that place: the
    /// real memory, or after a cut, for the program's side, the dead copy.
    attached: bool,
}

/// What a program holds in the way of connections.
pub struct Held {
    places: [*mut Connection; PLACES],
    /// The news, a bit for each place.
    made: u64,
    signalled: u64,
    removed: u64,
    /// Which place is looked at first for news next time, so that one busy
    /// connection cannot keep news of another from being heard.
    turn: usize,
    /// The two pages of the dead copy, once the program has needed them:
    /// one for a connection's first page, and one for all the rest.
    dead: [u64; 2],
}

impl Held {
    pub const fn nothing() -> Self {
        Self { places: [core::ptr::null_mut(); PLACES], made: 0, signalled: 0, removed: 0, turn: 0, dead: [0; 2] }
    }
}

/// Where a program finds the connection in one of its places.
fn address(place: usize) -> u64 {
    CONNECTIONS_AT + place as u64 * SPACING
}

/// Makes a connection between a program and a service. Gives the
/// connection's number, by which it is later removed, or nothing: one of
/// the two is not running, they are the same program, or one of them holds
/// as many connections as it may. `wake` is told of each program that has
/// news.
pub fn make(program: *mut Program, service: *mut Program, wake: &mut dyn FnMut(*mut Program)) -> Option<u64> {
    // Safety, for all of this file: the schedule is held, so nothing else
    // has the programs or the connections.
    unsafe {
        if program == service || (*program).state != State::Running || (*service).state != State::Running {
            return None;
        }
        let free = |held: &Held| held.places.iter().position(|place| place.is_null());
        let (programs_place, services_place) = (free(&(*program).held)?, free(&(*service).held)?);

        let connection: *mut Connection = memory::at(memory::take_page());
        let mut pages = [0; PAGES];
        for page in &mut pages {
            *page = memory::take_page();
        }
        connection.write(Connection {
            pages,
            sides: [
                Side { program, place: programs_place, attached: true },
                Side { program: service, place: services_place, attached: true },
            ],
            cut: false,
        });

        // The bookkeeping starts as zeros, but for the form and the size of
        // a queue.
        let start: *mut u8 = memory::at(pages[0]);
        (start.add(FORM as usize) as *mut u64).write(1);
        (start.add(SIZE_OF_A_QUEUE as usize) as *mut u64).write((PAGES as u64 * PAGE - BOOKKEEPING) / 2);

        for side in (*connection).sides {
            let held = &mut (*side.program).held;
            held.places[side.place] = connection;
            for (index, page) in pages.iter().enumerate() {
                memory::show_page_to_program(
                    (*side.program).map,
                    address(side.place) + index as u64 * PAGE,
                    *page,
                    true,
                    false,
                    false,
                );
            }
            let bit = 1 << side.place;
            held.signalled &= !bit;
            held.removed &= !bit;
            held.made |= bit;
            (*side.program).connections += 1;
            wake(side.program);
        }
        // A program's number is its line, and no program's is zero.
        Some((*program).line as u64 * PLACES as u64 + programs_place as u64)
    }
}

/// The program and the place that a connection's number names.
pub fn named(number: u64) -> (u64, usize) {
    (number / PLACES as u64, (number % PLACES as u64) as usize)
}

/// Removes a connection, by the place it has on the program's side. Says
/// whether it did: there has to be a connection there that has not been
/// cut already, and the program has to be its program's side.
pub fn remove(program: *mut Program, place: usize, wake: &mut dyn FnMut(*mut Program)) -> bool {
    unsafe {
        let connection = (*program).held.places[place];
        if connection.is_null() || (*connection).cut || (*connection).sides[PROGRAMS].program != program {
            return false;
        }
        cut(connection, wake);
        true
    }
}

/// Cuts a connection: takes the real memory from the program's side at
/// once, on every core, and tells both sides.
fn cut(connection: *mut Connection, wake: &mut dyn FnMut(*mut Program)) {
    unsafe {
        if (*connection).cut {
            return;
        }
        (*connection).cut = true;

        // The service is told by news. The mark in the memory is for the
        // program's side to see at once, in its dead copy, and a hint to
        // the service.
        let start: *mut u8 = memory::at((*connection).pages[0]);
        (start.add(GONE as usize) as *mut u64).write(1);

        let side = (*connection).sides[PROGRAMS];
        if side.attached {
            let program = side.program;
            let dead = dead_copy(program);
            for index in 0..PAGES {
                memory::show_page_to_program(
                    (*program).map,
                    address(side.place) + index as u64 * PAGE,
                    dead[index.min(1)],
                    true,
                    false,
                    false,
                );
            }
            forget((*program).map);
            (*program).connections -= 1;
        }

        for side in (*connection).sides {
            if side.attached {
                (*side.program).held.removed |= 1 << side.place;
                wake(side.program);
            }
        }
    }
}

/// The two pages of a program's dead copy, made the first time they are
/// needed. The first has the bookkeeping of a connection that is gone.
fn dead_copy(program: *mut Program) -> [u64; 2] {
    unsafe {
        let held = &mut (*program).held;
        if held.dead[0] == 0 {
            held.dead = [memory::take_page(), memory::take_page()];
            let start: *mut u8 = memory::at(held.dead[0]);
            (start.add(FORM as usize) as *mut u64).write(1);
            (start.add(SIZE_OF_A_QUEUE as usize) as *mut u64).write((PAGES as u64 * PAGE - BOOKKEEPING) / 2);
            (start.add(GONE as usize) as *mut u64).write(1);
        }
        held.dead
    }
}

/// Has every core that is on a map, this one too, forget what it has noted
/// of it.
fn forget(map: u64) {
    cores::have_others_forget(map);
    memory::read_map_afresh();
}

/// What came of asking about a connection.
pub enum Asked {
    Done,
    /// Answered no: the connection is not in the state the asking needs.
    No,
    /// There is no connection in that place. The program is stopped.
    NotHeld,
}

/// Tells whoever is on the other side of a connection to look. Answered no
/// once the connection has been cut.
pub fn signal(program: *mut Program, place: u64, wake: &mut dyn FnMut(*mut Program)) -> Asked {
    unsafe {
        let Some(connection) = held_at(program, place) else {
            return Asked::NotHeld;
        };
        if (*connection).cut {
            return Asked::No;
        }
        let own = which_side(connection, program);
        let other = (*connection).sides[1 - own];
        (*other.program).held.signalled |= 1 << other.place;
        wake(other.program);
        Asked::Done
    }
}

/// Finishes with a connection that has been cut: takes it out of the
/// program's place, which is then free for another. Answered no while the
/// connection has not been cut. The memory is given back once both sides
/// have left.
pub fn leave(program: *mut Program, place: u64) -> Asked {
    unsafe {
        let Some(connection) = held_at(program, place) else {
            return Asked::NotHeld;
        };
        if !(*connection).cut {
            return Asked::No;
        }
        detach(connection, which_side(connection, program), true);
        Asked::Done
    }
}

/// Takes a connection out of one side's place. Where the program goes on
/// running, its map is changed and every core is made to forget before
/// anything is given back, so that no core can reach the memory after.
fn detach(connection: *mut Connection, which: usize, program_goes_on: bool) {
    unsafe {
        let side = (*connection).sides[which];
        if !side.attached {
            return;
        }
        let program = side.program;
        if program_goes_on {
            for index in 0..PAGES {
                memory::remove_from_program((*program).map, address(side.place) + index as u64 * PAGE);
            }
            forget((*program).map);
        }
        let held = &mut (*program).held;
        held.places[side.place] = core::ptr::null_mut();
        let bit = 1 << side.place;
        held.made &= !bit;
        held.signalled &= !bit;
        held.removed &= !bit;
        // The program's side stopped counting when the connection was cut.
        if which == SERVICES || !(*connection).cut {
            (*program).connections -= 1;
        }
        (*connection).sides[which].attached = false;

        if !(*connection).sides[PROGRAMS].attached && !(*connection).sides[SERVICES].attached {
            for page in (*connection).pages {
                memory::give_back(page);
            }
            memory::give_back(connection as u64 - crate::handover::ALL_MEMORY);
        }
    }
}

/// Deals with the connections of a program that has ended and whose last
/// thread has gone: each is cut, for the sake of the other side, and the
/// program's own side is let go. Its map is about to be taken back whole,
/// so nothing in it needs changing.
pub fn program_has_gone(program: *mut Program, wake: &mut dyn FnMut(*mut Program)) {
    unsafe {
        for place in 0..PLACES {
            let connection = (*program).held.places[place];
            if connection.is_null() {
                continue;
            }
            let own = which_side(connection, program);
            // Its own side first, so that the cut does not make a dead copy
            // for a program that has gone.
            (*connection).sides[own].attached = false;
            (*program).held.places[place] = core::ptr::null_mut();
            cut(connection, wake);
            if !(*connection).sides[1 - own].attached {
                for page in (*connection).pages {
                    memory::give_back(page);
                }
                memory::give_back(connection as u64 - crate::handover::ALL_MEMORY);
            }
        }
        let held = &mut (*program).held;
        for page in held.dead {
            if page != 0 {
                memory::give_back(page);
            }
        }
        *held = Held::nothing();
        (*program).connections = 0;
    }
}

/// The next piece of news for a program, or zero if there is none. Within
/// one connection, that it was made comes before a signal, and a signal
/// before its removal. Between connections they take turns.
///
/// The news is one number: its kind in the lowest eight bits, then the
/// place, then, sixteen bits up, the number of the program on the other
/// side, and thirty-two bits up, which side the asker is.
pub fn take_news(program: *mut Program) -> u64 {
    unsafe {
        let held = &mut (*program).held;
        if held.made | held.signalled | held.removed == 0 {
            return 0;
        }
        for step in 0..PLACES {
            let place = (held.turn + step) % PLACES;
            let bit = 1 << place;
            let kind = if held.made & bit != 0 {
                held.made &= !bit;
                MADE
            } else if held.signalled & bit != 0 {
                held.signalled &= !bit;
                SIGNALLED
            } else if held.removed & bit != 0 {
                held.removed &= !bit;
                REMOVED
            } else {
                continue;
            };
            held.turn = (place + 1) % PLACES;
            let connection = held.places[place];
            let own = which_side(connection, program);
            let other = (*(*connection).sides[1 - own].program).line as u64;
            return kind | (place as u64) << 8 | other << 16 | (own as u64) << 32;
        }
        0
    }
}

/// The connection in one of a program's places, if there is one.
fn held_at(program: *mut Program, place: u64) -> Option<*mut Connection> {
    if place >= PLACES as u64 {
        return None;
    }
    let connection = unsafe { (*program).held.places[place as usize] };
    (!connection.is_null()).then_some(connection)
}

/// Which side of a connection a program is.
fn which_side(connection: *mut Connection, program: *mut Program) -> usize {
    if unsafe { (*connection).sides[PROGRAMS].program } == program { PROGRAMS } else { SERVICES }
}
