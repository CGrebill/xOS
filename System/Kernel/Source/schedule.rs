//! Shares out processor time among the programs.
//!
//! Each core's timer interrupts it a hundred times a second. Each time, and
//! whenever a thread stops of its own accord, the core is given the thread
//! that most deserves to run next.
//!
//! Time is shared by program, not by thread: a program with a hundred
//! threads gets what a program with one gets. It is shared only where
//! there is not enough to go round. A core that would otherwise have
//! nothing to do goes to whoever can use it.
//!
//! There are three levels:
//!
//! 1. the parts of xOS itself, which always get the time they ask for;
//! 2. the program the person is using;
//! 3. everything else.
//!
//! When levels 2 and 3 both want more than there is, level 3 has one tenth
//! and level 2 the rest. Within a level, programs share equally.
//!
//! How much time a thread has had is always read from the clock, never
//! counted in beats of the timer.

use core::sync::atomic::{AtomicBool, Ordering};

use crate::cores::{self, Core, Lock};
use crate::first_programs::{FirstPrograms, THE_LIBRARY};
use crate::interrupts::Stopped;
use crate::programs::{self, Library, Line, Program, State, Thread};
use crate::{connections, last_resort, memory, time};

/// The most programs the kernel can run. One page holds the list.
const MOST_PROGRAMS: usize = 64;

/// How many parts of the time left after level 1 go to level 2 for each
/// part that goes to level 3. Nine to one is one tenth for level 3.
const LEVEL_2_PARTS: u64 = 9;

struct Schedule {
    programs: [*mut Program; MOST_PROGRAMS],
    count: usize,
    library: Library,
    /// The threads that are waiting for a time to come, in no order.
    waiting: *mut Thread,
    /// Stacks of the kernel's whose threads have ended, to be used again.
    spare_stacks: *mut Thread,
    /// How much processor time levels 2 and 3 have each had, in counts of
    /// the clock.
    used_by_level: [u64; 4],
    /// The clock, kept running in 64 bits whatever the computer's own
    /// clock counts in: what the computer's clock last stood at, and the
    /// total counted.
    clock_before: u64,
    clock: u64,
    /// The last second for which the programs' lines were written.
    second_shown: u64,
}

// Safety: everything the schedule points to is reached only while the
// schedule is held.
//
// A program is reached through its address each time, and never through a
// reference that is kept. Rust takes a reference that may change something
// to be the only way to it for as long as the reference lasts, and here a
// program is come to by many ways: from the list of programs, and from each
// of its threads.
unsafe impl Send for Schedule {}

static SCHEDULE: Lock<Schedule> = Lock::new(Schedule {
    programs: [core::ptr::null_mut(); MOST_PROGRAMS],
    count: 0,
    library: Library::none(),
    waiting: core::ptr::null_mut(),
    spare_stacks: core::ptr::null_mut(),
    used_by_level: [0; 4],
    clock_before: 0,
    clock: 0,
    second_shown: 0,
});

/// Whether the kernel has programs to run.
static HAS_PROGRAMS: AtomicBool = AtomicBool::new(false);

pub fn has_programs() -> bool {
    HAS_PROGRAMS.load(Ordering::Acquire)
}

/// Why a thread is leaving the core it was running on.
pub enum Leaving {
    /// Its turn is over, or it was never running: the core was resting.
    TurnOver,
    /// It asked to wait for a number of millionths of a second.
    Wait(u64),
    /// It asked to wait for news of its program's connections, for at most
    /// a number of millionths of a second.
    AwaitNews(u64),
    /// It has ended.
    EndThread,
    /// Its whole program has ended or been stopped.
    EndProgram(State),
}

/// Makes the programs in the First Programs file, ready to run. Done once,
/// by the first core, before any core runs a program.
pub fn begin(first_programs: &'static [u8]) {
    if first_programs.is_empty() {
        return;
    }
    let Some(file) = FirstPrograms::read(first_programs) else {
        panic!("The First Programs file is damaged.");
    };
    let Some(library) = file.entries().find(|entry| entry.level == THE_LIBRARY) else {
        panic!("The First Programs file has no library in it.");
    };

    let mut schedule = SCHEDULE.hold();
    schedule.library = Library::read(library.file);
    schedule.clock_before = time::count();
    drop(schedule);

    for entry in file.entries().filter(|entry| entry.level != THE_LIBRARY) {
        let mut schedule = SCHEDULE.hold();
        if schedule.count == MOST_PROGRAMS {
            panic!("The First Programs file holds more programs than the kernel can run.");
        }
        // The top line of the screen is the kernel's, and each program has
        // the line below that matches its place in the file.
        let line = schedule.count + 1;
        let library = core::mem::replace(&mut schedule.library, Library::none());
        drop(schedule);
        // The schedule is not held while the program is noted and started,
        // which takes a while. The file says whether the kernel starts the
        // program now, or whether it waits to be started.
        let program = programs::note(&entry, line);
        if entry.starts_at_once {
            programs::start(program, &library);
        }
        let mut schedule = SCHEDULE.hold();
        schedule.library = library;
        let count = schedule.count;
        schedule.programs[count] = program;
        schedule.count += 1;
    }
    // A file that holds the library and no programs gives the kernel no
    // programs to run, just as no file does.
    let count = SCHEDULE.hold().count;
    HAS_PROGRAMS.store(count > 0, Ordering::Release);
}

/// Puts a thread at the end of its program's line of threads ready to run.
pub fn make_ready(thread: *mut Thread) {
    // Safety: a thread and its program stay where they are while either is
    // in use, and whoever calls this has the thread to itself.
    unsafe {
        let program = (*thread).program;
        (*thread).next = core::ptr::null_mut();
        if (*program).last_ready.is_null() {
            (*program).first_ready = thread;
        } else {
            (*(*program).last_ready).next = thread;
        }
        (*program).last_ready = thread;
    }
}

/// Called on a core each time its timer interrupts it.
pub fn beat(stopped: &mut Stopped) -> *mut Stopped {
    leave(stopped, Leaving::TurnOver)
}

/// Starts another thread of the program whose thread is asking. Says
/// whether it could.
pub fn start_thread(beginning: u64, first: u64, second: u64) -> bool {
    let mut schedule = SCHEDULE.hold();
    let program = cores::this().thread();
    if program.is_null() {
        return false;
    }
    // Safety: the schedule is held, and the thread asking is running.
    let program = unsafe { (*program).program };
    // A program that has ended or been stopped gets nothing more. One of
    // its threads can still be on another core at that moment and ask, and
    // if it were given a thread, the program would never stop.
    if unsafe { (*program).state } != State::Running {
        return false;
    }
    let stack = schedule.take_spare_stack();
    let started = programs::start_thread(program, stack, beginning, first, second).is_some();
    if !started && !stack.is_null() {
        schedule.keep_spare_stack(stack);
    }
    // The new thread is ready to run. A core that is resting is told now.
    if started {
        cores::nudge_a_resting_core();
    }
    started
}

/// The program whose thread is asking, on the core this code is running on,
/// if it is still running. A program that has ended or been stopped gets
/// nothing more.
fn asking() -> Option<*mut Program> {
    let thread = cores::this().thread();
    if thread.is_null() {
        return None;
    }
    // Safety: the schedule is held, and the thread asking is running.
    let program = unsafe { (*thread).program };
    (unsafe { (*program).state } == State::Running).then_some(program)
}

/// Which of xOS's named services the program whose thread is asking is, as
/// the First Programs file marks it, or none.
pub fn part_of_asker() -> u64 {
    let thread = cores::this().thread();
    if thread.is_null() {
        return crate::first_programs::NO_PART;
    }
    // Safety: the thread asking is running, and a program's part never
    // changes.
    unsafe { (*(*thread).program).part }
}

/// Copies what the program whose thread is asking has at an address into
/// the kernel's own room. Says whether all of it was the program's memory.
/// Nothing a program hands over is trusted, and its address least of all.
pub fn copy_from_asker(address: u64, room: &mut [u8]) -> bool {
    let thread = cores::this().thread();
    if thread.is_null() {
        return false;
    }
    // Safety: the thread asking is running, so its program's map lasts
    // while this is done.
    let map = unsafe { (*(*thread).program).map };
    for (index, byte) in room.iter_mut().enumerate() {
        let Some(place) = address.checked_add(index as u64).and_then(|place| memory::in_program::<u8>(map, place))
        else {
            return false;
        };
        // Safety: the map has memory there, which the kernel reaches by its
        // own way to all memory.
        *byte = unsafe { place.read_volatile() };
    }
    true
}

/// Starts the program of the given name, for Supervisor. Gives back the
/// program's number, or nothing: no program has that name, or it is
/// running, or it has ended and its last thread has not yet gone.
pub fn start_program(name: &[u8]) -> Option<u64> {
    let mut schedule = SCHEDULE.hold();
    let index = schedule
        .programs()
        // Safety: the schedule is held, so nothing else has the programs.
        .position(|program| unsafe { (*program).name().as_bytes() == name })?;
    let program = schedule.programs[index];
    // Safety: the schedule is held.
    if !unsafe { (*program).is_gone() } {
        return None;
    }
    let library = core::mem::replace(&mut schedule.library, Library::none());
    programs::start(program, &library);
    schedule.library = library;
    cores::nudge_a_resting_core();
    // A program's number is its place in the First Programs file, counted
    // from 1, which is also its line on the screen.
    Some(index as u64 + 1)
}

/// Ends the program of the given number, for Supervisor. Says whether it
/// did: the program has to be running, and not be the one that asks.
pub fn end_another_program(number: u64) -> bool {
    let mut schedule = SCHEDULE.hold();
    let Some(index) = number.checked_sub(1).filter(|index| *index < schedule.count as u64) else {
        return false;
    };
    let program = schedule.programs[index as usize];
    let asker = cores::this().thread();
    // Safety: the schedule is held.
    unsafe {
        if (*program).state != State::Running || (!asker.is_null() && (*asker).program == program) {
            return false;
        }
        (*program).state = State::EndedBySupervisor;
    }
    // Its threads that are on no core end now. Those on a core end when
    // they next come to the kernel, which is at their core's next beat at
    // the latest.
    schedule.end_threads_of(program);
    true
}

/// Calls `wake` for each program a change to a connection gave news to, and
/// then gives each its news if a thread of its is resting for it.
fn with_news(schedule: &mut Schedule, change: impl FnOnce(&mut dyn FnMut(*mut Program)) -> u64) -> u64 {
    let mut programs = [core::ptr::null_mut(); 2];
    let mut count = 0;
    let answer = change(&mut |program| {
        if count < programs.len() {
            programs[count] = program;
            count += 1;
        }
    });
    for program in &programs[..count] {
        schedule.wake_for_news(*program);
    }
    answer
}

/// The program of a number, or of the thread that asks where the number is
/// zero.
fn numbered(schedule: &Schedule, number: u64) -> Option<*mut Program> {
    match number {
        0 => asking(),
        number if number <= schedule.count as u64 => Some(schedule.programs[number as usize - 1]),
        _ => None,
    }
}

/// Makes a connection between two programs, by their numbers, for Access
/// or Supervisor. Gives the connection's number, or zero.
pub fn make_connection(program: u64, service: u64) -> u64 {
    let mut schedule = SCHEDULE.hold();
    let (Some(program), Some(service)) = (numbered(&schedule, program), numbered(&schedule, service)) else {
        return 0;
    };
    with_news(&mut schedule, |wake| connections::make(program, service, wake).unwrap_or(0))
}

/// Removes a connection, by its number, for Access or Supervisor. Says
/// whether it did.
pub fn remove_connection(number: u64) -> bool {
    let mut schedule = SCHEDULE.hold();
    let (program, place) = connections::named(number);
    if program == 0 {
        return false;
    }
    let Some(program) = numbered(&schedule, program) else {
        return false;
    };
    with_news(&mut schedule, |wake| connections::remove(program, place, wake) as u64) != 0
}

/// Tells the other side of one of the asking program's connections to look.
pub fn signal_side(place: u64) -> connections::Asked {
    let mut schedule = SCHEDULE.hold();
    let Some(program) = asking() else {
        return connections::Asked::No;
    };
    let mut asked = connections::Asked::No;
    with_news(&mut schedule, |wake| {
        asked = connections::signal(program, place, wake);
        0
    });
    asked
}

/// Lends the service on one of the asking program's connections some of
/// the program's memory. Gives what came of asking, and the piece's number.
pub fn lend_memory(place: u64, address: u64, pages: u64) -> (connections::Asked, u64) {
    let mut schedule = SCHEDULE.hold();
    let Some(program) = asking() else {
        return (connections::Asked::No, 0);
    };
    let mut asked = connections::Asked::No;
    let piece = with_news(&mut schedule, |wake| {
        let (came_of_it, piece) = connections::lend(program, place, address, pages, wake);
        asked = came_of_it;
        piece
    });
    (asked, piece)
}

/// Says the asking program, a service, has finished with a piece it was
/// lent.
pub fn release_memory(place: u64, piece: u64) -> connections::Asked {
    let mut schedule = SCHEDULE.hold();
    let Some(program) = asking() else {
        return connections::Asked::No;
    };
    let mut asked = connections::Asked::No;
    with_news(&mut schedule, |wake| {
        asked = connections::release(program, place, piece, wake);
        0
    });
    asked
}

/// Finishes with one of the asking program's connections that was cut.
pub fn leave_connection(place: u64) -> connections::Asked {
    let mut schedule = SCHEDULE.hold();
    let Some(program) = asking() else {
        return connections::Asked::No;
    };
    let mut asked = connections::Asked::No;
    // A service that leaves releases what it was lent, which is news for
    // the program that lent it.
    with_news(&mut schedule, |wake| {
        asked = connections::leave(program, place, wake);
        0
    });
    asked
}

/// Gives the program whose thread is asking more memory, by the page. Gives
/// back where it is, or nothing if the program may have no more.
pub fn take_memory(pages: u64) -> Option<u64> {
    let (map, address) = {
        let _schedule = SCHEDULE.hold();
        let program = asking()?;
        // Safety: the schedule is held.
        (unsafe { (*program).map }, programs::set_aside_memory(program, pages)?)
    };
    // The memory is put there without the schedule held, since clearing it
    // takes a while. The addresses are this thread's alone until it has
    // been told of them, and the program's map lasts for as long as this
    // thread does.
    programs::fill_memory(map, address, pages);
    Some(address)
}

/// Takes back memory the program whose thread is asking was given as it
/// ran. Says whether it could.
pub fn return_memory(address: u64, pages: u64) -> bool {
    let _schedule = SCHEDULE.hold();
    asking().is_some_and(|program| programs::return_memory(program, address, pages))
}

/// Where a nudge ends up, on the core that was nudged. A core that is
/// resting looks for a thread to run. A core that has one goes on with it.
pub fn nudged(stopped: &mut Stopped) -> *mut Stopped {
    if has_programs() && cores::this().thread().is_null() {
        leave(stopped, Leaving::TurnOver)
    } else {
        stopped
    }
}

/// Takes the thread that was running off the core this code is running on,
/// for the reason given, and gives back what the core is to go on with.
/// `stopped` is what that thread, or the resting core, was doing.
pub fn leave(stopped: &mut Stopped, leaving: Leaving) -> *mut Stopped {
    let core = cores::this();
    let mut schedule = SCHEDULE.hold();
    schedule.read_clock();
    // The moment the core changes hands. What was running has had the core
    // up to now, and what runs next has it from now, so that the time the
    // kernel takes over the change is counted too, and no time is counted
    // to nothing.
    let now = time::count();

    // A thread that ended on this core last time was still standing on its
    // stack then. By now the core has moved off it.
    let ended_before = core.take_ended();
    if !ended_before.is_null() {
        schedule.finish(ended_before);
    }

    let thread = core.thread();
    if thread.is_null() {
        core.keep_resting_place(stopped);
    } else {
        // Safety: the schedule is held, and this thread was running here.
        unsafe {
            (*thread).stopped = stopped;
            let program = (*thread).program;

            // The time since the core was given the thread is the thread's
            // program's.
            let used = now.wrapping_sub(core.given_at()) as u32 as u64;
            (*program).used += used;
            (*program).used_this_second += used;
            schedule.used_by_level[(*program).level] += used;

            let leaving = match leaving {
                // A thread whose program was ended by another of its
                // threads, on another core, ends when it next comes here.
                _ if (*program).state != State::Running => Leaving::EndThread,
                Leaving::EndProgram(state) => {
                    (*program).state = state;
                    schedule.end_threads_of(program);
                    Leaving::EndThread
                }
                other => other,
            };
            match leaving {
                Leaving::TurnOver => make_ready(thread),
                Leaving::Wait(microseconds) | Leaving::AwaitNews(microseconds) => {
                    // A thread that asks for news is given it at once if
                    // there is some, and goes on. With none, it is told so
                    // if the wait runs out before any arrives.
                    let news = match leaving {
                        Leaving::AwaitNews(_) => connections::take_news(program),
                        _ => 0,
                    };
                    if matches!(leaving, Leaving::AwaitNews(_)) {
                        (*stopped).rax = news;
                    }
                    if news != 0 {
                        make_ready(thread);
                    } else {
                        // The whole seconds and the rest are worked out
                        // apart, so that no wait a program can ask for makes
                        // a sum too large for a number to hold.
                        let counts = microseconds / 1_000_000 * time::counts_a_second()
                            + microseconds % 1_000_000 * time::counts_a_second() / 1_000_000;
                        (*thread).wake_at = schedule.clock.saturating_add(counts);
                        (*thread).awaits_news = matches!(leaving, Leaving::AwaitNews(_));
                        (*thread).next = schedule.waiting;
                        schedule.waiting = thread;
                    }
                }
                // The thread is done, but the core is still on its stack.
                Leaving::EndThread | Leaving::EndProgram(_) => core.keep_ended(thread),
            }
        }
    }

    schedule.wake_those_due();
    schedule.show();

    let next = schedule.choose();
    core.note_given(now);
    // If more is ready than this core can take, a core that is resting is
    // told now, and does not wait for its next beat.
    if schedule.work_waits() {
        cores::nudge_a_resting_core();
    }
    if next.is_null() {
        // Nothing wants the core. It goes back to resting, on the kernel's
        // own map, so that no program's map is in use by a core that is
        // running none of it.
        core.set_thread(core::ptr::null_mut(), 0);
        memory::use_map(memory::kernels_map());
        core.resting_place()
    } else {
        // Safety: the schedule is held, and the thread was ready.
        unsafe {
            core.set_thread(next, (*next).stack());
            memory::use_map((*(*next).program).map);
            (*next).stopped
        }
    }
}

impl Schedule {
    /// Brings the schedule's clock up to date.
    fn read_clock(&mut self) {
        let now = time::count();
        self.clock += now.wrapping_sub(self.clock_before) as u32 as u64;
        self.clock_before = now;
    }

    /// The address of each program.
    fn programs(&self) -> impl Iterator<Item = *mut Program> + use<> {
        let programs = self.programs;
        (0..self.count).map(move |index| programs[index])
    }

    /// Chooses the thread that most deserves a core, and takes it out of
    /// its program's line. Gives nothing if no thread is ready.
    fn choose(&mut self) -> *mut Thread {
        let program = if let Some(program) = self.least_used(1) {
            program
        } else {
            match (self.least_used(2), self.least_used(3)) {
                // Both want time. Level 3's is counted as so many times
                // what it is, which gives level 2 that many parts to level
                // 3's one.
                (Some(two), Some(three)) => {
                    if self.used_by_level[2] <= self.used_by_level[3] * LEVEL_2_PARTS { two } else { three }
                }
                // Only one has a thread waiting for a core, and has this
                // one. The other is not owed for ever for time it did not
                // want: it is counted as no more than a second of level 2's
                // time behind.
                //
                // It is not counted as level with the first, though it may
                // have been asleep all along. It may equally have every
                // thread it has on a core at this moment, using less than
                // its share. Counted as level, the turn it is having would
                // put it ahead when that turn ends, and it would lose its
                // core each time to a level that has had more.
                (Some(two), None) => {
                    let least_allowed = self.used_by_level[2].saturating_sub(time::counts_a_second()) / LEVEL_2_PARTS;
                    self.used_by_level[3] = self.used_by_level[3].max(least_allowed);
                    two
                }
                (None, Some(three)) => {
                    let least_allowed =
                        (self.used_by_level[3] * LEVEL_2_PARTS).saturating_sub(time::counts_a_second());
                    self.used_by_level[2] = self.used_by_level[2].max(least_allowed);
                    three
                }
                (None, None) => return core::ptr::null_mut(),
            }
        };
        // Safety: the schedule is held, and the program has a thread ready.
        unsafe {
            let thread = (*program).first_ready;
            (*program).first_ready = (*thread).next;
            if (*program).first_ready.is_null() {
                (*program).last_ready = core::ptr::null_mut();
            }
            (*thread).next = core::ptr::null_mut();
            thread
        }
    }

    /// Of the programs at a level that have a thread ready, the one that
    /// has had the least time.
    fn least_used(&mut self, level: usize) -> Option<*mut Program> {
        // Safety, for all of this: the schedule is held, so nothing else
        // has the programs.
        let running_at_level =
            |program: &*mut Program| unsafe { (**program).level == level && (**program).state == State::Running };
        // A program that could not use its share is not owed it for ever.
        // None is counted as more than a second behind the one that has
        // had the most.
        let most = self.programs().filter(running_at_level).map(|program| unsafe { (*program).used }).max()?;
        let least_allowed = most.saturating_sub(time::counts_a_second());
        self.programs()
            .filter(running_at_level)
            .filter(|program| unsafe { !(**program).first_ready.is_null() })
            .map(|program| unsafe {
                (*program).used = (*program).used.max(least_allowed);
                program
            })
            .min_by_key(|program| unsafe { (**program).used })
    }

    /// Gives news to a thread of a program that is resting until there is
    /// some, if the program has such a thread and has news. The thread goes
    /// on with the news as the answer to what it asked.
    fn wake_for_news(&mut self, program: *mut Program) {
        let mut before: *mut *mut Thread = &mut self.waiting;
        // Safety: the schedule is held, and a waiting thread is in no other
        // line.
        unsafe {
            while !(*before).is_null() {
                let thread = *before;
                if (*thread).program == program && (*thread).awaits_news {
                    let news = connections::take_news(program);
                    if news == 0 {
                        return;
                    }
                    *before = (*thread).next;
                    (*thread).awaits_news = false;
                    (*(*thread).stopped).rax = news;
                    make_ready(thread);
                    cores::nudge_a_resting_core();
                    return;
                }
                before = &mut (*thread).next;
            }
        }
    }

    /// Whether any thread is ready to run and has no core.
    fn work_waits(&self) -> bool {
        self.programs()
            // Safety: the schedule is held, so nothing else has the programs.
            .any(|program| unsafe { (*program).state == State::Running && !(*program).first_ready.is_null() })
    }

    /// Makes ready the waiting threads whose time has come.
    fn wake_those_due(&mut self) {
        let mut still_waiting = core::ptr::null_mut();
        let mut thread = self.waiting;
        while !thread.is_null() {
            // Safety: the schedule is held, and a waiting thread is in no
            // other line.
            unsafe {
                let next = (*thread).next;
                if (*thread).wake_at <= self.clock {
                    (*thread).awaits_news = false;
                    make_ready(thread);
                } else {
                    (*thread).next = still_waiting;
                    still_waiting = thread;
                }
                thread = next;
            }
        }
        self.waiting = still_waiting;
    }

    /// Ends every thread of a program that is not running on a core: those
    /// ready to run and those waiting. The ones running on a core end when
    /// they next come to the kernel.
    fn end_threads_of(&mut self, program: *mut Program) {
        // Safety: the schedule is held.
        let mut thread = unsafe {
            let first = (*program).first_ready;
            (*program).first_ready = core::ptr::null_mut();
            (*program).last_ready = core::ptr::null_mut();
            first
        };
        while !thread.is_null() {
            // Safety: the schedule is held.
            let next = unsafe { (*thread).next };
            self.finish(thread);
            thread = next;
        }

        let mut still_waiting = core::ptr::null_mut();
        let mut thread = self.waiting;
        while !thread.is_null() {
            // Safety: the schedule is held.
            unsafe {
                let next = (*thread).next;
                if (*thread).program == program {
                    self.finish(thread);
                } else {
                    (*thread).next = still_waiting;
                    still_waiting = thread;
                }
                thread = next;
            }
        }
        self.waiting = still_waiting;
    }

    /// Finishes with a thread that no core is on: its stack in the kernel
    /// is kept to be used again, and if it was its program's last, the
    /// program's memory is taken back.
    fn finish(&mut self, thread: *mut Thread) {
        // Safety: the schedule is held, and no core is on the thread.
        unsafe {
            let program = (*thread).program;
            (*program).thread_has_ended(&*thread);
            if (*program).threads == 0 {
                // A program whose last thread ended has ended, if nothing
                // else was said of it first.
                if (*program).state == State::Running {
                    (*program).state = State::Ended;
                }
                // Its connections are cut, for the sake of whoever is on
                // the other side of each, before its memory is taken back.
                let mut with_news = [core::ptr::null_mut(); 2 * connections::PLACES];
                let mut count = 0;
                connections::program_has_gone(program, &mut |other| {
                    with_news[count] = other;
                    count += 1;
                });
                for other in &with_news[..count] {
                    self.wake_for_news(*other);
                }
                memory::take_back_map((*program).map);
                (*program).map = 0;
            }
        }
        self.keep_spare_stack(thread);
    }

    fn keep_spare_stack(&mut self, stack: *mut Thread) {
        // Safety: the stack is no longer any thread's.
        unsafe { (*stack).next = self.spare_stacks };
        self.spare_stacks = stack;
    }

    fn take_spare_stack(&mut self) -> *mut Thread {
        let stack = self.spare_stacks;
        if !stack.is_null() {
            // Safety: a spare stack holds the next one.
            self.spare_stacks = unsafe { (*stack).next };
        }
        stack
    }

    /// Writes each program's line on the screen, once a second.
    fn show(&mut self) {
        let second = self.clock / time::counts_a_second();
        if second == self.second_shown {
            return;
        }
        // The whole processor for a second is every core for a second.
        let all = time::counts_a_second() * (second - self.second_shown) * cores::count() as u64;
        self.second_shown = second;
        for program in self.programs() {
            // Safety: the schedule is held, so nothing else has the program.
            unsafe {
                let hundredths = ((*program).used_this_second * 100 + all / 2) / all;
                (*program).used_this_second = 0;
                let line = Line { program: &*program, hundredths };
                last_resort::write_line((*program).line, format_args!("{line}"));
            }
        }
        crate::interrupts::show_not_asked_for();
    }
}

/// What every core does once the kernel has programs: it starts its timer
/// and rests. The timer's first beat gives it a thread to run, if one is
/// ready.
pub fn run(core: &Core) -> ! {
    core.note_given(time::count());
    time::start_timer_on_this_core();
    crate::interrupts::let_in();
    loop {
        crate::interrupts::rest();
    }
}
