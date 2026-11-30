//! A test program: the service's side of a connection.
//!
//! It waits to be told a connection has been made, and then that it has
//! been removed. The program on the other side writes a climbing number
//! into a spare word of the connection's memory for as long as it can. Once
//! this side has been told of the removal, that number is to stand still:
//! the cut takes the memory from the other program at once, on every core.
//! This side still has the real memory, and can read it, until it leaves.
//!
//! If the number had been written at all, and stands still after the cut,
//! the program leaves the connection and ends. If not, it stops itself
//! another way, where the difference can be seen.

#![no_std]
#![no_main]

use core::sync::atomic::{AtomicU64, Ordering};

xos::program!(main);

fn main() {
    let made = xos::await_news(u64::MAX);
    if made.kind != xos::News::MADE || !made.is_services_side {
        fail();
    }
    let removed = xos::await_news(u64::MAX);
    if removed.kind != xos::News::REMOVED || removed.place != made.place {
        fail();
    }

    // Safety: the service's side keeps the connection's real memory until
    // it leaves.
    let word = unsafe { &*((xos::memory_of_connection(made.place) + xos::SPARE_WORD) as *const AtomicU64) };
    let first = word.load(Ordering::Acquire);
    // Long enough for a thread on another core to write thousands of times,
    // if it still could.
    xos::wait(2000);
    let second = word.load(Ordering::Acquire);
    if first == 0 || second != first {
        fail();
    }

    // A connection that is still whole cannot be left, and one that has
    // been cut can be left once.
    if !xos::leave_connection(made.place) {
        fail();
    }
}

/// Stops the program where it can be seen that something was wrong.
fn fail() -> ! {
    // Safety: there is none. This is an instruction the processor does not
    // know.
    unsafe { core::arch::asm!("ud2", options(noreturn)) };
}
