//! A stand-in for Supervisor: it starts the stand-in for Access, has itself
//! connected to it, and then does what it is asked over that connection.
//!
//! This is how the real ones will work. Access is the one door for having a
//! program started, and Access asks Supervisor. Here Supervisor Stand In is
//! the service's side of the connection, and answers two kinds of question:
//!
//! - kind 1: start the program whose name is the content. The answer is the
//!   program's number, in eight bytes, or zero if it was not started;
//! - kind 2: end the program whose number is the content. The answer is one
//!   byte, 1 if it was ended.

#![no_std]
#![no_main]

use xos::News;

xos::program!(main);

const START: u32 = 1;
const END: u32 = 2;

fn main() {
    xos::run(serve());
}

async fn serve() {
    let Some(access) = xos::start_program("Access Stand In") else { fail() };
    // A number of 0 stands for the program that asks: this one, as the
    // service's side.
    if xos::make_connection(access, 0).is_none() {
        fail();
    }
    loop {
        let News::Message { connection, kind, number, content } = xos::next_news().await else {
            continue;
        };
        match kind {
            START => {
                let Ok(name) = core::str::from_utf8(&content) else { fail() };
                let started = xos::start_program(name).unwrap_or(0);
                let _ = xos::answer(connection, number, &started.to_le_bytes());
            }
            END => {
                let Ok(program) = content[..].try_into() else { fail() };
                let ended = xos::end_another_program(u64::from_le_bytes(program));
                let _ = xos::answer(connection, number, &[ended as u8]);
            }
            _ => fail(),
        }
    }
}

/// Stops the program where it can be seen that something was wrong.
fn fail() -> ! {
    // Safety: there is none. This is an instruction the processor does not
    // know.
    unsafe { core::arch::asm!("ud2", options(noreturn)) };
}
