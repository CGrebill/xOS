//! A test program: it asks a service two thousand questions and never reads
//! an answer.
//!
//! Each question and each answer is a kilobyte, so a few dozen answers fill
//! the queue that comes back. The service is then to stop taking this
//! program's questions, since its answers have nowhere to go, and to go on
//! serving everyone else. This program's own questions pile up on its own
//! side and in its own library. It slows only itself.
//!
//! It goes on running, using none of the processor.

#![no_std]
#![no_main]

use core::future::Future;
use core::pin::pin;
use core::task::{Context, Waker};

use xos::News;

xos::program!(main);

const ECHO: u32 = 1;
const QUESTIONS: usize = 2000;

fn main() {
    xos::run(ask_and_never_read());
}

async fn ask_and_never_read() {
    let News::Made(connection) = xos::next_news().await else { fail() };
    let content = [7; 1024];
    for _ in 0..QUESTIONS {
        // A question is sent the first time it is looked at. This looks at
        // each once, and never comes back for its answer.
        let question = pin!(xos::ask(connection, ECHO, &content));
        let _ = question.poll(&mut Context::from_waker(Waker::noop()));
    }
    loop {
        xos::wait(1_000_000);
    }
}

/// Stops the program where it can be seen that something was wrong.
fn fail() -> ! {
    // Safety: there is none. This is an instruction the processor does not
    // know.
    unsafe { core::arch::asm!("ud2", options(noreturn)) };
}
