//! A test program: it is writing to a connection, on several cores at once,
//! at the moment the connection is cut. It is to go on running.
//!
//! Once it is told a connection has been made, eight of its threads each
//! write a climbing number, without stopping, straight into a spare word of
//! the connection's memory. They do not go through the library, so nothing
//! stands between them and the memory but the kernel. When the connection
//! is cut, the kernel puts memory that leads nowhere in its place, and the
//! threads go on writing into that, unharmed. The service on the other
//! side checks that nothing more reaches it.

#![no_std]
#![no_main]

use core::sync::atomic::{AtomicU64, Ordering};

xos::program!(main);

const WRITERS: usize = 8;

/// Where the connection's memory is, once it has been made.
static MEMORY: AtomicU64 = AtomicU64::new(0);

fn main() {
    // The first news is of the connection being made.
    let made = xos::await_news(u64::MAX);
    if made.kind != xos::News::MADE {
        fail();
    }
    MEMORY.store(xos::memory_of_connection(made.place), Ordering::Release);
    for _ in 0..WRITERS {
        xos::start_thread(write_without_stopping);
    }
    // The next is of its being removed. The program goes on all the same.
    let removed = xos::await_news(u64::MAX);
    if removed.kind != xos::News::REMOVED || removed.place != made.place {
        fail();
    }
    loop {
        xos::wait(1_000_000);
    }
}

fn write_without_stopping() {
    // Safety: the connection's memory is this program's to write to, and
    // after the cut the memory put in its place is too. The word is one
    // the connection's bookkeeping leaves spare.
    let word = unsafe { &*((MEMORY.load(Ordering::Acquire) + xos::SPARE_WORD) as *const AtomicU64) };
    loop {
        word.fetch_add(1, Ordering::Relaxed);
    }
}

/// Stops the program where it can be seen that something was wrong.
fn fail() -> ! {
    // Safety: there is none. This is an instruction the processor does not
    // know.
    unsafe { core::arch::asm!("ud2", options(noreturn)) };
}
