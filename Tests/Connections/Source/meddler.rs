//! A test program: it lends a page to a service and then tries to change
//! it. It is to be stopped.
//!
//! A second thread writes a climbing number to the page without stopping,
//! from before the page is lent. Once the page is lent, nothing more is to
//! reach it from any core. The first thread looks at the page twice, a
//! moment apart. If the number has moved, the page was not frozen on the
//! other thread's core, and the program ends, which the test sees as wrong.
//! If it has stood still, the first thread writes to the page itself. The
//! kernel is to stop the program for whichever write comes first.
//!
//! Before it lends, it asks the service to rest a moment. The kernel then
//! has no thread of the service's to wake when the page is lent, and comes
//! back to this program at once, so that the first look at the page is as
//! soon after the freezing as can be. A core that was not made to forget
//! goes on writing only for a moment, and the look has to come inside it.

#![no_std]
#![no_main]

use core::sync::atomic::{AtomicU64, Ordering};

use xos::News;

xos::program!(main);

/// The kind of message that asks the service to rest, and for how long it
/// is asked to, in millionths of a second.
const REST: u32 = 3;
const SERVICE_RESTS: u64 = 50_000;

/// Where the page is, once the program has taken it.
static WORD: AtomicU64 = AtomicU64::new(0);

fn main() {
    xos::run(meddle());
}

async fn meddle() {
    let News::Made(connection) = xos::next_news().await else { fail() };
    let Some(memory) = xos::take_memory(1) else { fail() };
    WORD.store(memory as u64, Ordering::Release);
    if !xos::start_thread(write_without_stopping) {
        fail();
    }
    // Safety: the page is this program's own.
    let word = unsafe { &*(memory as *const AtomicU64) };
    // Until the other thread is seen to be writing, on a core of its own.
    while word.load(Ordering::Relaxed) < 1000 {
        core::hint::spin_loop();
    }

    if xos::send_message(connection, REST, &SERVICE_RESTS.to_le_bytes()).is_err() {
        fail();
    }
    // Long enough for the service to have read that, and be resting.
    xos::wait(SERVICE_RESTS / 5);

    if xos::lend(connection, memory, 1).is_none() {
        fail();
    }
    // Long enough for a thread on another core to write hundreds of times,
    // if it still could, and no longer: a core that was not made to forget
    // does forget before long, and its write then stops the program just
    // as if nothing had been wrong.
    let first = word.load(Ordering::Acquire);
    for _ in 0..2000 {
        core::hint::spin_loop();
    }
    if word.load(Ordering::Acquire) != first {
        xos::end_program();
    }
    word.store(0, Ordering::Release);
}

fn write_without_stopping() {
    // Safety: the page is this program's own, until it is lent. After that
    // this is the write that is to be seen stopped.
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
