//! A stand-in for Access: it has three programs started, connects Lender to
//! Listener twice and Meddler to Listener once, and a second and a half
//! later, while Listener has memory that Lender lent on the first of its
//! connections, cuts that connection.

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
    let lender = start(supervisor, "Lender").await;
    let meddler = start(supervisor, "Meddler").await;
    let Some(first) = xos::make_connection(lender, listener) else { fail() };
    if xos::make_connection(lender, listener).is_none() || xos::make_connection(meddler, listener).is_none() {
        fail();
    }
    xos::wait(1_500_000);
    if !xos::remove_connection(first) {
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
