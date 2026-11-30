//! A stand-in for Supervisor: it starts a program, ends it, and starts it
//! again, with two seconds between, so that each can be seen on the screen.
//!
//! The First Programs file marks this program as Supervisor, which is why
//! the kernel does these things for it. The program it starts, Late
//! Starter, is in the same file, marked to wait until it is started.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    xos::wait(2_000_000);
    let Some(number) = xos::start_program("Late Starter") else { fail() };
    // A program that is running cannot be started.
    if xos::start_program("Late Starter").is_some() {
        fail();
    }
    xos::wait(2_000_000);
    // It can be ended once, and not again.
    if !xos::end_another_program(number) || xos::end_another_program(number) {
        fail();
    }
    xos::wait(2_000_000);
    // Started again, it is the same program, with the same number.
    if xos::start_program("Late Starter") != Some(number) {
        fail();
    }
    // No program has this name, and no program has this number.
    if xos::start_program("Nobody").is_some() || xos::end_another_program(1000) {
        fail();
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
