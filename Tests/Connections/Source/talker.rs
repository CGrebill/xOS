//! A test program: it asks a service a thousand questions, checks every
//! answer, and ends.
//!
//! It waits to be told a connection has been made. Each question is some
//! bytes, from none at all to the most a message may carry, and the answer
//! is to be the same bytes, each one higher. Then it waits to be told the
//! connection has been removed. After that a question is to be refused, as
//! an ordinary error. If all of that is so, the program ends. Anything else
//! stops it another way, where the difference can be seen.

#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec::Vec;

use xos::News;

xos::program!(main);

/// The kind of question that is answered with the same bytes, each one
/// higher.
const ECHO: u32 = 1;

const QUESTIONS: usize = 1000;
/// The most a message may carry.
const LONGEST: usize = 4096;

fn main() {
    xos::run(talk());
}

async fn talk() {
    let News::Made(connection) = xos::next_news().await else { fail() };
    if connection.is_services_side {
        fail();
    }

    for question in 0..QUESTIONS {
        // The lengths run through every size, and the last is the longest.
        let length = if question == QUESTIONS - 1 { LONGEST } else { question % 300 };
        let content: Vec<u8> = (0..length).map(|index| (question + index) as u8).collect();
        let Ok(answer) = xos::ask(connection, ECHO, &content).await else { fail() };
        let right = answer.len() == length
            && answer.iter().zip(&content).all(|(answered, asked)| *answered == asked.wrapping_add(1));
        if !right {
            fail();
        }
    }
    // More than a message may carry is refused before it is sent.
    let too_long = alloc::vec![0; LONGEST + 1];
    if xos::ask(connection, ECHO, &too_long).await.is_ok() {
        fail();
    }

    let News::Removed(removed) = xos::next_news().await else { fail() };
    if removed != connection || xos::ask(connection, ECHO, b"anyone?").await.is_ok() {
        fail();
    }
}

/// Stops the program where it can be seen that something was wrong.
fn fail() -> ! {
    // Safety: there is none. This is an instruction the processor does not
    // know.
    unsafe { core::arch::asm!("ud2", options(noreturn)) };
}
