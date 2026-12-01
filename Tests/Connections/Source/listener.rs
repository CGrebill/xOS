//! A test program: the service's side of connections. It serves every
//! program it is connected to, and ends when the last of its connections
//! has been cut and left.
//!
//! It understands six kinds of message:
//!
//! - kind 1, a question: it answers with the same content, each byte one
//!   higher;
//! - kind 2, a numbered message that wants no answer: its content is a
//!   number and a pause. The numbers on one connection are to climb by one
//!   from nothing, with none missing and none twice. After each, the
//!   service rests for the pause, in millionths of a second, which lets a
//!   test fill a queue behind it;
//! - kind 3, which wants no answer: the service rests for the time in its
//!   content, in millionths of a second, before it reads anything more;
//! - kind 4, a question: it answers with how many numbered messages have
//!   come on that connection;
//! - kind 5, a question about a piece of memory it has been lent: its
//!   content is the piece's number, what the piece was filled with, and a
//!   pause. The service checks every byte of the piece, rests for the
//!   pause, checks every byte again, and releases the piece. After that
//!   the piece is to be neither found nor released a second time. Then it
//!   answers;
//! - kind 6, which wants no answer, with the same content: the service
//!   rests for the pause first, by when the program that lent the piece
//!   may have ended, and then checks the piece and releases it.
//!
//! When it is told a connection has been cut, it first looks twice, a
//! moment apart, at a spare word of the connection's memory, which a test
//! program on the other side may be writing to without stopping. The word
//! is to stand still: a cut takes the memory from the other program at
//! once, on every core. Then it reads whatever was still in the queue, as a
//! service may, and only then leaves the connection.
//!
//! Anything that is not as it should be stops the program another way,
//! where the difference can be seen.

#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec::Vec;
use core::sync::atomic::{AtomicU64, Ordering};

use xos::{Connection, News};

xos::program!(main);

const ECHO: u32 = 1;
const NUMBERED: u32 = 2;
const REST: u32 = 3;
const HOW_MANY: u32 = 4;
const CHECK: u32 = 5;
const HOLD: u32 = 6;

/// How long every piece a test lends is.
const PIECE: usize = 2 * 4096;

/// Where a connection's memory is, by its place, and how far into it a word
/// is that its bookkeeping leaves spare.
const CONNECTIONS_AT: u64 = 0x0000_2000_0000_0000;
const SPACING: u64 = 0x2_0000;
const SPARE_WORD: u64 = 128;

fn main() {
    xos::run(serve());
}

async fn serve() {
    // How many numbered messages have come on the connection in each place.
    let mut numbered = [0u64; 64];
    // How many connections it holds, and which of them have been cut and
    // not yet left.
    let mut held = 0;
    let mut cut: Vec<Connection> = Vec::new();

    loop {
        // While a connection has been cut, what is left in the queues is
        // taken without resting. Once there is nothing left, the cut
        // connections are left, and with none at all the program ends.
        let news = if cut.is_empty() {
            xos::next_news().await
        } else {
            match xos::news_now() {
                Some(news) => news,
                None => {
                    for connection in cut.drain(..) {
                        if !xos::leave(connection) {
                            fail();
                        }
                        held -= 1;
                    }
                    if held == 0 {
                        return;
                    }
                    continue;
                }
            }
        };

        match news {
            News::Made(connection) => {
                // A connection that is still whole cannot be left.
                if !connection.is_services_side || xos::leave(connection) {
                    fail();
                }
                numbered[connection.place as usize] = 0;
                held += 1;
            }
            News::Removed(connection) => {
                // Safety: the service's side keeps the connection's real
                // memory until it leaves.
                let word = unsafe {
                    &*((CONNECTIONS_AT + connection.place * SPACING + SPARE_WORD) as *const AtomicU64)
                };
                let first = word.load(Ordering::Acquire);
                // Long enough for a thread on another core to write
                // thousands of times, if it still could.
                xos::wait(2000);
                if word.load(Ordering::Acquire) != first {
                    fail();
                }
                cut.push(connection);
            }
            // This program lends nothing.
            News::Released { .. } => fail(),
            News::Message { connection, kind, number, content } => {
                let count = &mut numbered[connection.place as usize];
                match kind {
                    ECHO => {
                        let reply: Vec<u8> = content.iter().map(|byte| byte.wrapping_add(1)).collect();
                        // The connection may have been cut since, which is
                        // no fault of anyone's.
                        let _ = xos::answer(connection, number, &reply);
                    }
                    NUMBERED => {
                        if content.len() != 16 || eight(&content[..8]) != *count {
                            fail();
                        }
                        *count += 1;
                        let pause = eight(&content[8..]);
                        if pause != 0 {
                            xos::wait(pause);
                        }
                    }
                    REST => xos::wait(eight(&content)),
                    HOW_MANY => {
                        let _ = xos::answer(connection, number, &count.to_le_bytes());
                    }
                    CHECK => {
                        let (piece, seed, pause) = three(&content);
                        check(connection, piece, seed);
                        xos::wait(pause);
                        if !check(connection, piece, seed).release() {
                            fail();
                        }
                        // It is gone, and so is not there to find or to
                        // release again. Nor is a piece that never was.
                        let still_there = xos::lent(connection, piece).is_some()
                            || xos::release(connection, piece)
                            || xos::release(connection, piece % 16 + 1)
                            || xos::release(connection, 0)
                            || xos::release(connection, 17);
                        if still_there {
                            fail();
                        }
                        let _ = xos::answer(connection, number, &[1]);
                    }
                    HOLD => {
                        let (piece, seed, pause) = three(&content);
                        xos::wait(pause);
                        if !check(connection, piece, seed).release() {
                            fail();
                        }
                    }
                    _ => fail(),
                }
            }
        }
    }
}

/// Finds a piece this program was lent, and checks every byte of it against
/// what the program that lent it says it filled it with.
fn check(connection: Connection, piece: u64, seed: u64) -> xos::Lent {
    let Some(lent) = xos::lent(connection, piece) else { fail() };
    let bytes = lent.bytes();
    let right = bytes.len() == PIECE && bytes.iter().enumerate().all(|(index, byte)| *byte == pattern(seed, index));
    if !right {
        fail();
    }
    lent
}

/// What every byte of a piece is to be, as Lender fills it.
fn pattern(seed: u64, index: usize) -> u8 {
    (seed as usize * 31 + index * 7 + (index >> 8)) as u8
}

/// Three numbers of eight bytes each.
fn three(content: &[u8]) -> (u64, u64, u64) {
    if content.len() != 24 {
        fail();
    }
    (eight(&content[..8]), eight(&content[8..16]), eight(&content[16..]))
}

/// A number of eight bytes, lowest byte first.
fn eight(bytes: &[u8]) -> u64 {
    let Ok(bytes) = bytes.try_into() else { fail() };
    u64::from_le_bytes(bytes)
}

/// Stops the program where it can be seen that something was wrong.
fn fail() -> ! {
    // Safety: there is none. This is an instruction the processor does not
    // know.
    unsafe { core::arch::asm!("ud2", options(noreturn)) };
}
