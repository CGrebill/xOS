//! A test program: it sends far more than a connection holds, while the
//! service is not reading, and then asks how much arrived.
//!
//! It first asks the service to rest for two seconds. Then it sends three
//! thousand numbered messages at once, about three times what the queue has
//! room for. The library holds what does not fit and sends it as the
//! service makes room. Last it asks how many numbered messages came. The
//! answer is to be all three thousand. The service itself checks that they
//! came in order, with none missing. If so, the program ends.

#![no_std]
#![no_main]

use xos::News;

xos::program!(main);

const NUMBERED: u32 = 2;
const REST: u32 = 3;
const HOW_MANY: u32 = 4;

const MESSAGES: u64 = 3000;

fn main() {
    xos::run(flood());
}

async fn flood() {
    let News::Made(connection) = xos::next_news().await else { fail() };
    if xos::send_message(connection, REST, &2_000_000u64.to_le_bytes()).is_err() {
        fail();
    }
    for number in 0..MESSAGES {
        // The number, and no pause after it.
        let mut content = [0; 16];
        content[..8].copy_from_slice(&number.to_le_bytes());
        if xos::send_message(connection, NUMBERED, &content).is_err() {
            fail();
        }
    }
    let Ok(answer) = xos::ask(connection, HOW_MANY, &[]).await else { fail() };
    if answer[..] != MESSAGES.to_le_bytes() {
        fail();
    }
}

/// Stops the program where it can be seen that something was wrong.
fn fail() -> ! {
    // Safety: there is none. This is an instruction the processor does not
    // know.
    unsafe { core::arch::asm!("ud2", options(noreturn)) };
}
