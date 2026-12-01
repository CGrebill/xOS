//! A test program: it lends memory to a service, and tries everything a
//! program is not to be able to do with memory it has lent.
//!
//! It is given two connections to the same service.
//!
//! On the first it lends a piece of two pages and asks the service to check
//! it. While the piece is lent, the kernel is to refuse to lend any of it
//! again, to take it back, or to release it at this program's own word.
//! When the service has answered, this program writes to the memory again,
//! and is to be told the piece was released.
//!
//! Then it lends the piece again and asks the service to check it slowly.
//! The stand-in for Access cuts the connection in the meantime. The piece
//! is to stay lent, and not this program's to change or give back, until
//! the service has finished with it. Only then is this program told so,
//! and it writes to the memory once more.
//!
//! On the second connection it lends as many pieces as a connection has
//! room for, is refused one more, asks the service to check the last of
//! them in a little while, and ends with all of them still lent.
//!
//! Anything that is not as it should be stops the program another way,
//! where the difference can be seen.

#![no_std]
#![no_main]

use xos::offers::Offers;
use xos::News;

/// The kind of question that asks the service to check a piece twice, a
/// pause apart, and release it; and the kind of message that asks it to
/// pause first, then check the piece and release it, with no answer.
const CHECK: u32 = 5;
const HOLD: u32 = 6;

const PAGE: usize = 4096;
/// How many pages this program takes to lend from, and how many pages are
/// one more than a piece may be.
const TAKEN: u64 = 40;
const TOO_MANY: u64 = 4097;
/// How many pieces a connection has room for.
const PIECES: usize = 16;

/// Call 15 is Release Memory, which is for a service's side.
const RELEASE_MEMORY: u64 = 15;

/// Something in the program's own file, which is not memory it was given
/// as it ran.
static IN_THE_PROGRAM: u64 = 7;

/// Where the library comes to start the program. This program keeps the
/// list of what the library offers for itself, to find the library by.
#[unsafe(no_mangle)]
pub extern "sysv64" fn _start(offers: &'static Offers) {
    xos::keep(offers);
    xos::run(lend(offers));
}

async fn lend(offers: &'static Offers) {
    let News::Made(first) = xos::next_news().await else { fail() };
    let News::Made(second) = xos::next_news().await else { fail() };
    let Some(memory) = xos::take_memory(TAKEN) else { fail() };
    // Safety: every page asked for is inside what was taken.
    let page = |number: usize| unsafe { memory.add(number * PAGE) };

    // What cannot be lent: memory the program was not given as it ran,
    // anything but whole pages, no pages at all, and more pages than a
    // piece may be.
    let in_the_program = (&raw const IN_THE_PROGRAM as usize & !(PAGE - 1)) as *mut u8;
    let Some(large) = xos::take_memory(TOO_MANY) else { fail() };
    let lent_wrongly = xos::lend(first, in_the_program, 1).is_some()
        // Safety: the address is inside what was taken.
        || xos::lend(first, unsafe { memory.add(8) }, 1).is_some()
        || xos::lend(first, memory, 0).is_some()
        || xos::lend(first, large, TOO_MANY).is_some();
    if lent_wrongly || !xos::return_memory(large, TOO_MANY) {
        fail();
    }

    // Lent, and checked by the service.
    fill(memory, 1);
    let Some(piece) = xos::lend(first, memory, 2) else { fail() };
    let misused = xos::lend(first, memory, 1).is_some()
        || xos::lend(second, page(1), 2).is_some()
        || xos::return_memory(memory, 2)
        || ask(offers, RELEASE_MEMORY, first.place, piece) == 0;
    if misused {
        fail();
    }
    let answer = xos::ask(first, CHECK, &three(piece, 1, 2000)).await;
    if !matches!(answer, Ok(answer) if answer[..] == [1]) {
        fail();
    }
    // The service has finished, so the memory can be changed again, and the
    // next news says so.
    fill(memory, 2);
    let News::Released { connection, piece: released } = xos::next_news().await else { fail() };
    if connection != first || released != piece {
        fail();
    }

    // Lent again, and the connection cut while the service still has it.
    let Some(piece) = xos::lend(first, memory, 2) else { fail() };
    if xos::ask(first, CHECK, &three(piece, 2, 2_000_000)).await.is_ok() {
        // The cut was to come before the answer.
        fail();
    }
    let News::Removed(removed) = xos::next_news().await else { fail() };
    // Cut, and still lent.
    if removed != first || xos::return_memory(memory, 2) || xos::lend(second, memory, 2).is_some() {
        fail();
    }
    let News::Released { connection, piece: released } = xos::next_news().await else { fail() };
    if connection != first || released != piece {
        fail();
    }
    fill(memory, 3);

    // As many pieces as a connection has room for, and no more.
    for number in 0..PIECES - 1 {
        if xos::lend(second, page(8 + number), 1).is_none() {
            fail();
        }
    }
    let Some(piece) = xos::lend(second, memory, 2) else { fail() };
    if xos::lend(second, page(30), 1).is_some() {
        fail();
    }
    // The service is asked to look in a little while, by when this program
    // has ended.
    if xos::send_message(second, HOLD, &three(piece, 3, 300_000)).is_err() {
        fail();
    }
}

/// What every byte of a piece is to be: no two pages alike, and different
/// each time the piece is filled.
fn pattern(seed: u64, index: usize) -> u8 {
    (seed as usize * 31 + index * 7 + (index >> 8)) as u8
}

/// Fills the first two pages of the memory.
fn fill(memory: *mut u8, seed: u64) {
    for index in 0..2 * PAGE {
        // Safety: the two pages are this program's, and not lent just now.
        // If they are lent, this is the write that is to be seen stopped.
        unsafe { memory.add(index).write_volatile(pattern(seed, index)) };
    }
}

/// Three numbers as a message carries them.
fn three(first: u64, second: u64, third: u64) -> [u8; 24] {
    let mut content = [0; 24];
    content[..8].copy_from_slice(&first.to_le_bytes());
    content[8..16].copy_from_slice(&second.to_le_bytes());
    content[16..].copy_from_slice(&third.to_le_bytes());
    content
}

/// Asks the kernel for something through the library's own asking place,
/// with values of this program's choosing, as Outsider does. The library
/// itself would not ask this for a program's side.
fn ask(offers: &Offers, number: u64, first: u64, second: u64) -> u64 {
    /// Where every program finds the library.
    const LIBRARY: usize = 0x0000_7000_0000_0000;
    /// The instruction `syscall`, and the return that follows it.
    const ASKING: [u8; 3] = [0x0F, 0x05, 0xC3];

    // The library's code runs from where the library starts to somewhere
    // past the last thing it offers.
    let offered =
        [offers.start_thread as usize, offers.end_thread as usize, offers.end_program as usize, offers.wait as usize];
    let end = (offered.into_iter().max().unwrap_or(LIBRARY) | 0xFFF) + 1;
    // Safety: the library's memory can be read by every program.
    let code = unsafe { core::slice::from_raw_parts(LIBRARY as *const u8, end - LIBRARY) };
    let Some(place) = code.windows(ASKING.len()).position(|bytes| bytes == ASKING) else { fail() };

    let answer;
    // Safety: there is none. This goes to the library's one asking place as
    // a function is gone to, so that its return comes back here.
    unsafe {
        core::arch::asm!(
            "call {place}",
            place = in(reg) LIBRARY + place,
            inlateout("rax") number => answer,
            in("rdi") first,
            in("rsi") second,
            in("rdx") 0u64,
            out("rcx") _,
            out("r11") _,
        );
    }
    answer
}

/// Stops the program where it can be seen that something was wrong.
fn fail() -> ! {
    // Safety: there is none. This is an instruction the processor does not
    // know.
    unsafe { core::arch::asm!("ud2", options(noreturn)) };
}
