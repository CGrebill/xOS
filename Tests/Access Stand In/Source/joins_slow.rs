//! A stand-in for Access: it connects Slow Reader to Listener, and a second
//! later Talker to the same Listener. Four seconds after that it cuts
//! Talker's connection. Slow Reader's is left.

#![no_std]
#![no_main]

use xos::{Connection, News};

xos::program!(main);

fn main() {
    xos::run(give());
}

async fn give() {
    // The first news is of the connection to Supervisor's stand-in, which
    // this program asks to start the others.
    let News::Made(supervisor) = xos::next_news().await else { fail() };
    let listener = start(supervisor, "Listener").await;
    let slow_reader = start(supervisor, "Slow Reader").await;
    if xos::make_connection(slow_reader, listener).is_none() {
        fail();
    }
    xos::wait(1_000_000);
    let talker = start(supervisor, "Talker").await;
    let Some(connection) = xos::make_connection(talker, listener) else { fail() };
    xos::wait(4_000_000);
    if !xos::remove_connection(connection) {
        fail();
    }
    loop {
        xos::wait(1_000_000);
    }
}

/// Asks Supervisor's stand-in to start a program, and gives the program's
/// number.
async fn start(supervisor: Connection, name: &str) -> u64 {
    /// The kind of question that asks for a program to be started.
    const START: u32 = 1;

    let Ok(answer) = xos::ask(supervisor, START, name.as_bytes()).await else { fail() };
    let Ok(number) = answer[..].try_into() else { fail() };
    match u64::from_le_bytes(number) {
        0 => fail(),
        number => number,
    }
}

/// Stops the program where it can be seen that something was wrong.
fn fail() -> ! {
    // Safety: there is none. This is an instruction the processor does not
    // know.
    unsafe { core::arch::asm!("ud2", options(noreturn)) };
}
