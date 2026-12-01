//! A test program: it is sending on a connection, on several cores at once,
//! at the moment the connection is cut. It is to go on running.
//!
//! Once it is told a connection has been made, it does two things.
//!
//! Its first thread sends numbered messages through the library, one after
//! another, each asking the service to pause a moment after reading it, so
//! that the queue is full of unread messages when the cut comes. Once the
//! connection has been cut, a send is refused, as an ordinary error. The
//! program counts the refusals and carries on.
//!
//! Eight more threads each write a climbing number, without stopping,
//! straight into a spare word of the connection's memory. They do not go
//! through the library, so nothing stands between them and the memory but
//! the kernel. When the connection is cut, the kernel puts memory that
//! leads nowhere in its place, and the threads go on writing into that,
//! unharmed. The service on the other side checks that nothing more
//! reaches it.
//!
//! This program never takes the news that the connection was removed, so
//! the library never leaves the connection, and the memory that leads
//! nowhere stays where the eight threads are writing.

#![no_std]
#![no_main]

use core::sync::atomic::{AtomicU64, Ordering};

use xos::News;

xos::program!(main);

const NUMBERED: u32 = 2;
const WRITERS: usize = 8;

/// How long the service is asked to pause after each message, and how long
/// this program waits between sends, in millionths of a second. It sends
/// faster than the service reads.
const SERVICE_PAUSES: u64 = 1000;
const BETWEEN_SENDS: u64 = 200;

/// Where a connection's memory is, by its place, and how far into it a word
/// is that its bookkeeping leaves spare.
const CONNECTIONS_AT: u64 = 0x0000_2000_0000_0000;
const SPACING: u64 = 0x2_0000;
const SPARE_WORD: u64 = 128;

/// Where the spare word is, once the connection has been made.
static WORD: AtomicU64 = AtomicU64::new(0);

fn main() {
    xos::run(send());
}

async fn send() {
    let News::Made(connection) = xos::next_news().await else { fail() };
    WORD.store(CONNECTIONS_AT + connection.place * SPACING + SPARE_WORD, Ordering::Release);
    for _ in 0..WRITERS {
        xos::start_thread(write_without_stopping);
    }

    let mut number = 0u64;
    let mut refused = 0u64;
    // It goes on trying for a while after the first refusal, to show that
    // being refused does it no harm.
    while refused < 1000 {
        let mut content = [0; 16];
        content[..8].copy_from_slice(&number.to_le_bytes());
        content[8..].copy_from_slice(&SERVICE_PAUSES.to_le_bytes());
        match xos::send_message(connection, NUMBERED, &content) {
            Ok(()) => number += 1,
            Err(_) => refused += 1,
        }
        xos::wait(BETWEEN_SENDS);
    }
    loop {
        xos::wait(1_000_000);
    }
}

fn write_without_stopping() {
    // Safety: the connection's memory is this program's to write to, and
    // after the cut the memory put in its place is too.
    let word = unsafe { &*(WORD.load(Ordering::Acquire) as *const AtomicU64) };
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
