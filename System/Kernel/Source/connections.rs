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
//! Something large does not go through a connection's queues. The program
//! lends the service memory of its own, a piece at a time. What is lent is
//! frozen: the program can read it and cannot change it, on any core, from
//! before the service is told of it until the service has finished with
//! it. What a service checked is then what it uses. The service keeps its
//! view of a piece until it releases it, whatever becomes of the
//! connection or of the program in the meantime.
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

/// How many pieces of memory can be lent through one connection at a time,
/// and how large a piece can be, in pages.
const PIECES: usize = 16;
const MOST_PAGES_IN_A_PIECE: u64 = 4096;

/// Where the service sees what it has been lent: each of its places has a
/// stretch of addresses, and each piece a stretch within that.
const LENT_AT: u64 = 0x0000_3000_0000_0000;
const LENT_FOR_A_PLACE: u64 = PIECES as u64 * LENT_FOR_A_PIECE;
const LENT_FOR_A_PIECE: u64 = MOST_PAGES_IN_A_PIECE * PAGE;

/// The two sides of a connection.
pub const PROGRAMS: usize = 0;
pub const SERVICES: usize = 1;

/// The kinds of news.
const MADE: u64 = 1;
const SIGNALLED: u64 = 2;
const REMOVED: u64 = 3;
const LENT: u64 = 4;
const RELEASED: u64 = 5;

/// A connection, which sits in a page of its own.
pub struct Connection {
    /// The real addresses of its pages.
    pages: [u64; PAGES],
    sides: [Side; 2],
    /// Whether it has been cut.
    cut: bool,
    /// The pieces of memory lent through it.
    pieces: [Piece; PIECES],
    /// Which pieces the service has yet to be told were lent, and which the
    /// program has yet to be told were released, a bit for each.
    lent_to_tell: u16,
    released_to_tell: u16,
}

/// A piece of the program's memory, lent to the service.
#[derive(Clone, Copy)]
struct Piece {
    /// Where it is in the program's memory, and how many pages. No pages
    /// means the piece is not in use.
    address: u64,
    pages: u64,
    /// Which starting of the program lent it. If the program has ended
    /// since, the memory is nobody's but the service's to finish with.
    lent_by_start: u64,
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
    lent: u64,
    signalled: u64,
    released: u64,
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
        Self {
            places: [core::ptr::null_mut(); PLACES],
            made: 0,
            lent: 0,
            signalled: 0,
            released: 0,
            removed: 0,
            turn: 0,
            dead: [0; 2],
        }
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
            pieces: [Piece { address: 0, pages: 0, lent_by_start: 0 }; PIECES],
            lent_to_tell: 0,
            released_to_tell: 0,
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
            held.lent &= !bit;
            held.signalled &= !bit;
            held.released &= !bit;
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
pub fn leave(program: *mut Program, place: u64, wake: &mut dyn FnMut(*mut Program)) -> Asked {
    unsafe {
        let Some(connection) = held_at(program, place) else {
            return Asked::NotHeld;
        };
        if !(*connection).cut {
            return Asked::No;
        }
        detach(connection, which_side(connection, program), wake);
        Asked::Done
    }
}

/// Takes a connection out of one side's place, for a program that goes on
/// running. Its map is changed and every core is made to forget before
/// anything is given back, so that no core can reach the memory after.
fn detach(connection: *mut Connection, which: usize, wake: &mut dyn FnMut(*mut Program)) {
    unsafe {
        let side = (*connection).sides[which];
        if !side.attached {
            return;
        }
        let program = side.program;
        // A service that leaves has finished with everything it was lent.
        if which == SERVICES {
            release_every_piece(connection, wake);
        }
        for index in 0..PAGES {
            memory::remove_from_program((*program).map, address(side.place) + index as u64 * PAGE);
        }
        forget((*program).map);
        let held = &mut (*program).held;
        held.places[side.place] = core::ptr::null_mut();
        let bit = 1 << side.place;
        held.made &= !bit;
        held.lent &= !bit;
        held.signalled &= !bit;
        held.released &= !bit;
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
            // A service that has gone has finished with everything it was
            // lent. What a program that has gone lent stays lent, until the
            // service has finished with it.
            if own == SERVICES {
                release_every_piece(connection, wake);
            }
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

/// Where the service sees a piece it has been lent.
fn lent_address(services_place: usize, piece: usize) -> u64 {
    LENT_AT + services_place as u64 * LENT_FOR_A_PLACE + piece as u64 * LENT_FOR_A_PIECE
}

/// Lends the service on a connection some of the program's memory: whole
/// pages that the program was given as it ran, and that are its own. Gives
/// the piece's number, from 1, with `Asked::Done`; or says no: the
/// connection has been cut, the asker is not its program's side, the memory
/// is not the program's to lend, or as many pieces are lent as may be.
pub fn lend(
    program: *mut Program,
    place: u64,
    address: u64,
    pages: u64,
    wake: &mut dyn FnMut(*mut Program),
) -> (Asked, u64) {
    unsafe {
        let Some(connection) = held_at(program, place) else {
            return (Asked::NotHeld, 0);
        };
        let service = (*connection).sides[SERVICES];
        let may = !(*connection).cut
            && which_side(connection, program) == PROGRAMS
            && service.attached
            && pages <= MOST_PAGES_IN_A_PIECE
            && crate::programs::is_given_memory(program, address, pages);
        // A piece's number is not used again until the program has been
        // told that the piece before it of that number was released.
        let waits_to_be_told = (*connection).released_to_tell;
        let free = (0..PIECES)
            .find(|index| (*connection).pieces[*index].pages == 0 && waits_to_be_told & 1 << index == 0)
            .filter(|_| may);
        let Some(index) = free else {
            return (Asked::No, 0);
        };

        // Frozen for the program, on every core, before the service has it.
        for page in 0..pages {
            memory::freeze_in_program((*program).map, address + page * PAGE);
        }
        forget((*program).map);
        for page in 0..pages {
            let real = memory::page_of((*program).map, address + page * PAGE).unwrap_or(0);
            memory::show_page_to_program(
                (*service.program).map,
                lent_address(service.place, index) + page * PAGE,
                real,
                false,
                false,
                false,
            );
        }
        (*connection).pieces[index] = Piece { address, pages, lent_by_start: (*program).starts };
        (*connection).lent_to_tell |= 1 << index;
        (*service.program).held.lent |= 1 << service.place;
        wake(service.program);
        (Asked::Done, index as u64 + 1)
    }
}

/// Says the service has finished with a piece it was lent, by the piece's
/// number. Answered no if the asker is not the connection's service's side,
/// or no such piece is lent.
pub fn release(program: *mut Program, place: u64, piece: u64, wake: &mut dyn FnMut(*mut Program)) -> Asked {
    unsafe {
        let Some(connection) = held_at(program, place) else {
            return Asked::NotHeld;
        };
        let index = piece.wrapping_sub(1) as usize;
        if which_side(connection, program) != SERVICES || index >= PIECES || (*connection).pieces[index].pages == 0 {
            return Asked::No;
        }
        release_piece(connection, index, wake);
        Asked::Done
    }
}

/// Releases every piece lent through a connection, and wakes the program
/// that lent them once, if it is to be told.
fn release_every_piece(connection: *mut Connection, wake: &mut dyn FnMut(*mut Program)) {
    let mut to_tell = core::ptr::null_mut();
    for piece in 0..PIECES {
        release_piece(connection, piece, &mut |program| to_tell = program);
    }
    if !to_tell.is_null() {
        wake(to_tell);
    }
}

/// Takes a piece from the service and gives it back to whoever it now
/// belongs to: the program that lent it, to change again, if that program
/// still has the memory it had then; and otherwise the kernel. The
/// service's map is still whole when this is called.
fn release_piece(connection: *mut Connection, index: usize, wake: &mut dyn FnMut(*mut Program)) {
    unsafe {
        let piece = (*connection).pieces[index];
        if piece.pages == 0 {
            return;
        }
        let service = (*connection).sides[SERVICES];
        let lender = (*connection).sides[PROGRAMS];
        let program = lender.program;
        let at = lent_address(service.place, index);
        // A program that has ended keeps its memory until its last thread
        // has gone, and a thread of its may still be on a core. So the
        // pages are the program's again for as long as its map is.
        let lender_has_its_memory = (*program).map != 0 && (*program).starts == piece.lent_by_start;

        if lender_has_its_memory {
            for page in 0..piece.pages {
                memory::remove_from_program((*service.program).map, at + page * PAGE);
            }
            forget((*service.program).map);
            for page in 0..piece.pages {
                memory::unfreeze_in_program((*program).map, piece.address + page * PAGE);
            }
            forget((*program).map);
            if lender.attached && (*program).state == State::Running {
                (*connection).released_to_tell |= 1 << index;
                (*program).held.released |= 1 << lender.place;
                wake(program);
            }
        } else {
            // The program that lent it has gone, and its map with it. The
            // pages are found through the service's map, hidden from it,
            // forgotten by every core, and only then given back.
            for page in 0..piece.pages {
                memory::hide_from_program((*service.program).map, at + page * PAGE);
            }
            forget((*service.program).map);
            for page in 0..piece.pages {
                memory::take_hidden((*service.program).map, at + page * PAGE);
            }
        }
        (*connection).pieces[index].pages = 0;
        (*connection).lent_to_tell &= !(1 << index);
    }
}

/// The next piece of news for a program, or zero if there is none. Within
/// one connection the order is: that it was made, that memory was lent,
/// that the other side has signalled, that memory was released, that it
/// was removed. Between connections they take turns.
///
/// The news is one number: its kind in the lowest eight bits, then the
/// place. For a connection made, signalled or removed, sixteen bits up is
/// the number of the program on the other side, and thirty-two bits up,
/// which side the asker is. For memory lent or released, sixteen bits up is
/// the piece's number, and for memory lent, thirty-two bits up is how many
/// pages it is.
pub fn take_news(program: *mut Program) -> u64 {
    unsafe {
        let held = &mut (*program).held;
        if held.made | held.lent | held.signalled | held.released | held.removed == 0 {
            return 0;
        }
        for step in 0..PLACES {
            let place = (held.turn + step) % PLACES;
            let bit = 1 << place;
            let connection = held.places[place];
            if connection.is_null() {
                continue;
            }
            // A piece released before the service was told of it is no
            // longer news.
            if (*connection).lent_to_tell == 0 {
                held.lent &= !bit;
            }
            if (*connection).released_to_tell == 0 {
                held.released &= !bit;
            }
            let kind = if held.made & bit != 0 {
                held.made &= !bit;
                MADE
            } else if held.lent & bit != 0 {
                // One piece at a time, the lowest first.
                let index = (*connection).lent_to_tell.trailing_zeros() as usize;
                (*connection).lent_to_tell &= !(1 << index);
                if (*connection).lent_to_tell == 0 {
                    held.lent &= !bit;
                }
                held.turn = (place + 1) % PLACES;
                return LENT | (place as u64) << 8 | (index as u64 + 1) << 16 | (*connection).pieces[index].pages << 32;
            } else if held.released & bit != 0 && held.signalled & bit == 0 {
                let index = (*connection).released_to_tell.trailing_zeros() as usize;
                (*connection).released_to_tell &= !(1 << index);
                if (*connection).released_to_tell == 0 {
                    held.released &= !bit;
                }
                held.turn = (place + 1) % PLACES;
                return RELEASED | (place as u64) << 8 | (index as u64 + 1) << 16;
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
