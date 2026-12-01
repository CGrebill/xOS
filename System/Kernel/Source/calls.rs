//! The calls a program can make to the kernel.
//!
//! A program asks the kernel for something with the instruction `syscall`,
//! having put the number of what it wants in the register `rax` and up to
//! three values in `rdi`, `rsi` and `rdx`. The kernel's answer comes back
//! in `rax`. The library is what does the asking, from one place in it;
//! see `System/Library/Source/main.rs`. A call from anywhere else stops the
//! program that made it.
//!
//! The set is kept as small as the kernel's jobs. So far there are fifteen
//! calls. Eleven are for any program:
//!
//! ```text
//! 1  Start Thread    starts another thread of the program. It begins at
//!                    the address in rdi, with rsi and rdx handed to it.
//!                    The answer is 0 if it was started and 1 if it was
//!                    not: the program has as many threads as it may, or
//!                    has already ended or been stopped.
//! 2  End Thread      ends the thread that asks.
//! 3  End Program     ends the whole program that asks.
//! 4  Wait            rests the thread that asks, for the number of
//!                    millionths of a second in rdi.
//! 5  Take Memory     gives the program more memory: the number of pages
//!                    in rdi, each of 4096 bytes. The answer is where the
//!                    memory is, or 0 if the program may have no more.
//! 6  Return Memory   gives memory back: the pages from the address in
//!                    rdi, as many as rsi says. The answer is 0 if it was
//!                    taken back and 1 if it was not: some of it is not
//!                    memory the program was given by Take Memory.
//! 11 Await News      rests the thread that asks until there is news of
//!                    one of its program's connections, or for the number
//!                    of millionths of a second in rdi at most. The answer
//!                    is the news, or 0 if there was none in that time. Its
//!                    lowest eight bits say what kind: 1, a connection was
//!                    made; 2, the other side has signalled; 3, it was
//!                    removed. The next eight are which of the program's
//!                    places the connection is in. Sixteen bits up is the
//!                    number of the program on the other side, and
//!                    thirty-two bits up is 1 if the asker is the service's
//!                    side and 0 if it is the program's.
//! 12 Signal Side     tells whoever is on the other side of the connection
//!                    in the place in rdi to look. The answer is 0, or 1
//!                    if the connection has been cut.
//! 13 Leave Connection
//!                    finishes with the connection in the place in rdi,
//!                    which is then free. The answer is 0, or 1 if the
//!                    connection has not been cut.
//! 14 Lend Memory     lends the service on the connection in the place in
//!                    rdi the pages from the address in rsi, as many as
//!                    rdx says. The program can read them and not change
//!                    them until the service has finished. The answer is
//!                    the piece's number, or 0 if it was not lent.
//! 15 Release Memory  for the service's side: says it has finished with
//!                    the piece whose number is in rsi, lent on the
//!                    connection in the place in rdi. The answer is 0, or 1
//!                    if there is no such piece or the asker is not the
//!                    service's side.
//! ```
//!
//! The news of Await News has two more kinds: 4, memory was lent, and 5,
//! memory was released. For these, sixteen bits up is the piece's number,
//! and for memory lent, thirty-two bits up is how many pages it is.
//!
//! A program that asks about a place that holds no connection is stopped.
//!
//! The rest are for xOS's own named services only, each for the services
//! named beside it. Any other program that makes one is stopped. The First
//! Programs file says which service, if any, a program is.
//!
//! ```text
//! 7  Start Program   Supervisor. Starts the program whose name is the
//!                    text at the address in rdi, rsi bytes long. The
//!                    answer is the program's number, or 0 if it was not
//!                    started: no program has that name, or it is running,
//!                    or its last thread has not yet gone.
//! 8  End Another Program
//!                    Supervisor. Ends the program whose number is in
//!                    rdi. The answer is 0 if it was ended and 1 if it
//!                    was not: it was not running, or is the one asking.
//! 9  Make Connection Access, Supervisor. Connects the program whose
//!                    number is in rdi, as the program's side, to the one
//!                    whose number is in rsi, as the service's side. A
//!                    number of 0 stands for the program that asks. The
//!                    answer is the connection's number, or 0 if it was
//!                    not made.
//! 10 Remove Connection
//!                    Access, Supervisor. Cuts the connection whose
//!                    number is in rdi. The answer is 0 if it was cut and
//!                    1 if it was not.
//! ```
//!
//! Nothing a program hands over is trusted. A number that is not one of
//! these stops the program.

use crate::connections::Asked;
use crate::first_programs::{ACCESS, SUPERVISOR};
use crate::interrupts::Stopped;
use crate::programs::{self, State};
use crate::schedule::{self, Leaving};

const START_THREAD: u64 = 1;
const END_THREAD: u64 = 2;
const END_PROGRAM: u64 = 3;
const WAIT: u64 = 4;
const TAKE_MEMORY: u64 = 5;
const RETURN_MEMORY: u64 = 6;
const START_PROGRAM: u64 = 7;
const END_ANOTHER_PROGRAM: u64 = 8;
const MAKE_CONNECTION: u64 = 9;
const REMOVE_CONNECTION: u64 = 10;
const AWAIT_NEWS: u64 = 11;
const SIGNAL_SIDE: u64 = 12;
const LEAVE_CONNECTION: u64 = 13;
const LEND_MEMORY: u64 = 14;
const RELEASE_MEMORY: u64 = 15;

const ONLY_A_PART_OF_XOS: &str = "It asked the kernel for something only a part of xOS may ask.";
const NOT_HELD: &str = "It asked about a connection it does not hold.";

/// The longest a program's name can be, which is as long as the First
/// Programs file has room for.
const LONGEST_NAME: u64 = crate::first_programs::NAME;

/// The longest a thread may ask to wait, in millionths of a second: about
/// a year. It keeps the sums that follow from going past what a number can
/// hold.
const LONGEST_WAIT: u64 = 1 << 45;

/// Answers a call. `stopped` is what the thread that asked was doing. What
/// this gives back is what the core is to go on with.
pub fn answer(stopped: &mut Stopped) -> *mut Stopped {
    // A call comes through the library, and the library asks from one
    // place only. The processor has kept where the program is to go on
    // from, which is straight after the instruction that asked. That place
    // is in the program's own half of all addresses, so going back to it
    // cannot fault in the kernel's hands.
    if stopped.instruction != programs::asking_place() {
        return stop(stopped, "It asked the kernel for something without going through the library.");
    }
    match stopped.rax {
        START_THREAD => {
            // A thread can only begin in the program's own half of all
            // addresses. Anywhere else, the processor would fault in the
            // kernel's hands on the way there.
            if stopped.rdi >> 47 != 0 {
                return stop(stopped, "It asked for a thread to begin outside its own memory.");
            }
            let started = schedule::start_thread(stopped.rdi, stopped.rsi, stopped.rdx);
            stopped.rax = if started { 0 } else { 1 };
            stopped
        }
        END_THREAD => schedule::leave(stopped, Leaving::EndThread),
        END_PROGRAM => schedule::leave(stopped, Leaving::EndProgram(State::Ended)),
        WAIT => {
            let microseconds = stopped.rdi.min(LONGEST_WAIT);
            stopped.rax = 0;
            schedule::leave(stopped, Leaving::Wait(microseconds))
        }
        TAKE_MEMORY => {
            stopped.rax = schedule::take_memory(stopped.rdi).unwrap_or(0);
            stopped
        }
        RETURN_MEMORY => {
            let returned = schedule::return_memory(stopped.rdi, stopped.rsi);
            stopped.rax = if returned { 0 } else { 1 };
            stopped
        }
        START_PROGRAM | END_ANOTHER_PROGRAM if schedule::part_of_asker() != SUPERVISOR => {
            stop(stopped, ONLY_A_PART_OF_XOS)
        }
        MAKE_CONNECTION | REMOVE_CONNECTION if !matches!(schedule::part_of_asker(), SUPERVISOR | ACCESS) => {
            stop(stopped, ONLY_A_PART_OF_XOS)
        }
        MAKE_CONNECTION => {
            stopped.rax = schedule::make_connection(stopped.rdi, stopped.rsi);
            stopped
        }
        REMOVE_CONNECTION => {
            let removed = schedule::remove_connection(stopped.rdi);
            stopped.rax = if removed { 0 } else { 1 };
            stopped
        }
        AWAIT_NEWS => {
            let microseconds = stopped.rdi.min(LONGEST_WAIT);
            schedule::leave(stopped, Leaving::AwaitNews(microseconds))
        }
        LEND_MEMORY => {
            let (asked, piece) = schedule::lend_memory(stopped.rdi, stopped.rsi, stopped.rdx);
            match asked {
                Asked::Done => stopped.rax = piece,
                Asked::No => stopped.rax = 0,
                Asked::NotHeld => return stop(stopped, NOT_HELD),
            }
            stopped
        }
        SIGNAL_SIDE | LEAVE_CONNECTION | RELEASE_MEMORY => {
            let asked = match stopped.rax {
                SIGNAL_SIDE => schedule::signal_side(stopped.rdi),
                RELEASE_MEMORY => schedule::release_memory(stopped.rdi, stopped.rsi),
                _ => schedule::leave_connection(stopped.rdi),
            };
            match asked {
                Asked::Done => stopped.rax = 0,
                Asked::No => stopped.rax = 1,
                Asked::NotHeld => return stop(stopped, NOT_HELD),
            }
            stopped
        }
        START_PROGRAM => {
            let length = stopped.rsi;
            let mut name = [0; LONGEST_NAME as usize];
            // No program has a name longer than there is room for.
            stopped.rax = if length == 0 || length > LONGEST_NAME {
                0
            } else if !schedule::copy_from_asker(stopped.rdi, &mut name[..length as usize]) {
                return stop(stopped, "It handed the kernel memory that is not its own.");
            } else {
                schedule::start_program(&name[..length as usize]).unwrap_or(0)
            };
            stopped
        }
        END_ANOTHER_PROGRAM => {
            let ended = schedule::end_another_program(stopped.rdi);
            stopped.rax = if ended { 0 } else { 1 };
            stopped
        }
        _ => stop(stopped, "It asked the kernel for something the kernel does not offer."),
    }
}

/// Stops the program that asked, for the reason given.
fn stop(stopped: &mut Stopped, reason: &'static str) -> *mut Stopped {
    schedule::leave(stopped, Leaving::EndProgram(State::Stopped(reason)))
}
