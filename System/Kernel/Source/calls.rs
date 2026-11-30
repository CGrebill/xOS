//! The calls a program can make to the kernel.
//!
//! A program asks the kernel for something with the instruction `syscall`,
//! having put the number of what it wants in the register `rax` and up to
//! three values in `rdi`, `rsi` and `rdx`. The kernel's answer comes back
//! in `rax`. The library is what does the asking, from one place in it;
//! see `System/Library/Source/main.rs`. A call from anywhere else stops the
//! program that made it.
//!
//! The set is kept as small as the kernel's jobs. So far there are eight
//! calls. The first six are for any program:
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
//! ```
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
//! ```
//!
//! Nothing a program hands over is trusted. A number that is not one of
//! these stops the program.

use crate::first_programs::SUPERVISOR;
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
            stop(stopped, "It asked the kernel for something only a part of xOS may ask.")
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
