//! A test program: it takes memory, gives it back, and at the last is
//! stopped on purpose.
//!
//! In order, with a wait after each so that the screen shows it:
//!
//! 1. It uses the heap, through Rust's own growable list and text, and
//!    checks what it kept there. It asks for far more memory than any
//!    program may have, and is to be told no.
//! 2. It takes a megabyte, and writes to all of it. Its line is to show a
//!    megabyte more.
//! 3. It gives the megabyte back. Its line is to show a megabyte less.
//! 4. It takes a little memory and has a second thread write to it without
//!    stopping, and then gives that memory back. The second thread, on
//!    another core, is to fault at its next write, which stops the program:
//!    "It reached for memory that is not there." That is how this program
//!    is meant to end. The second thread counts its writes. If the count is
//!    still climbing in the moment after the memory was given back, a core
//!    went on using memory that had been taken back, and the program stops
//!    itself another way, at once, where the difference can be seen.

#![no_std]
#![no_main]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU64, Ordering};

xos::program!(main);

const PAGE: usize = 4096;
/// A megabyte, and a little, in pages.
const A_MEGABYTE: u64 = 256;
const A_LITTLE: u64 = 16;

/// The memory the second thread writes to, and whether it has begun.
static WRITTEN_TO: AtomicPtr<u8> = AtomicPtr::new(core::ptr::null_mut());
static WRITING: AtomicBool = AtomicBool::new(false);

/// How many writes the second thread has made.
static WRITES: AtomicU64 = AtomicU64::new(0);

fn main() {
    // 1. The heap.
    let mut numbers = Vec::new();
    for number in 0..100_000u64 {
        numbers.push(number);
    }
    let mut text = String::new();
    for _ in 0..1000 {
        text.push_str("xOS ");
    }
    if numbers.iter().sum::<u64>() != 4_999_950_000 || text.len() != 4000 {
        fail();
    }
    drop(numbers);
    if xos::take_memory(1 << 40).is_some() {
        fail();
    }
    xos::wait(2_500_000);

    // 2. A megabyte more.
    let Some(memory) = xos::take_memory(A_MEGABYTE) else { fail() };
    for page in 0..A_MEGABYTE as usize {
        // Safety: the memory is this program's, as far as it was asked for.
        unsafe { memory.add(page * PAGE).write_volatile(page as u8) };
    }
    xos::wait(2_000_000);

    // 3. A megabyte less. What was not given cannot be given back.
    if !xos::return_memory(memory, A_MEGABYTE) || xos::return_memory(memory, A_MEGABYTE) {
        fail();
    }
    xos::wait(2_000_000);

    // 4. Given back under a thread that is writing to it.
    let Some(memory) = xos::take_memory(A_LITTLE) else { fail() };
    WRITTEN_TO.store(memory, Ordering::Release);
    xos::start_thread(write_without_stopping);
    while !WRITING.load(Ordering::Acquire) {
        core::hint::spin_loop();
    }
    xos::wait(100_000);
    xos::return_memory(memory, A_LITTLE);
    // By the time the kernel answers, no core is to be able to reach that
    // memory. The second thread may have been part-way through one write.
    // It is not to have made a whole round of them since.
    let before = WRITES.load(Ordering::Acquire);
    for _ in 0..2000 {
        core::hint::spin_loop();
    }
    if WRITES.load(Ordering::Acquire) > before + A_LITTLE {
        fail();
    }
    xos::wait(1_000_000);
    fail();
}

fn write_without_stopping() {
    let memory = WRITTEN_TO.load(Ordering::Acquire);
    WRITING.store(true, Ordering::Release);
    loop {
        for page in 0..A_LITTLE as usize {
            // Safety: the memory is this program's until it is given back,
            // and after that there is none, which is what is being tested.
            unsafe { memory.add(page * PAGE).write_volatile(1) };
            WRITES.fetch_add(1, Ordering::Release);
        }
    }
}

/// Stops the program where it can be seen that something was wrong.
fn fail() -> ! {
    // Safety: there is none. This is an instruction the processor does not
    // know.
    unsafe { core::arch::asm!("ud2", options(noreturn)) };
}
