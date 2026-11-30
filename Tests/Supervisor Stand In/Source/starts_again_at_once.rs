//! A stand-in for Supervisor: it ends a program and asks for it again at
//! once, and then hands the kernel a name that is not its own memory.
//!
//! A program that has just been ended can still have a thread on another
//! core for a moment. Until that thread has gone, the kernel is to answer
//! no, and after that yes. Late Starter has more busy threads than there
//! are cores, so at the moment it is ended some of them are on the cores
//! this program is not on. A program with one thread would not do: this
//! program can be given that thread's core as it wakes, and then nothing of
//! Late Starter is on any core, and the kernel rightly says yes at once.
//!
//! At the last this program asks for a program by a name that lies in the
//! kernel's memory. The kernel is to stop it for that: "It handed the
//! kernel memory that is not its own." That is how this program is meant
//! to end.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    let Some(number) = xos::start_program("Late Starter") else { fail() };
    xos::wait(1_500_000);
    if !xos::end_another_program(number) {
        fail();
    }
    // Its threads on other cores have not yet gone.
    if xos::start_program("Late Starter").is_some() {
        fail();
    }
    // Within a moment it has, and the program is started again.
    let mut tries = 0;
    while xos::start_program("Late Starter") != Some(number) {
        tries += 1;
        if tries == 1000 {
            fail();
        }
        xos::wait(1000);
    }
    xos::wait(1_500_000);

    // Safety: there is none. The address is in the kernel's half, where no
    // program's memory is, and the kernel is to refuse to read a name from
    // it on a program's say-so.
    let not_its_own = unsafe {
        core::str::from_utf8_unchecked(core::slice::from_raw_parts(0xFFFF_8000_0010_0000 as *const u8, 12))
    };
    xos::start_program(not_its_own);
    fail();
}

/// Stops the program where it can be seen that something was wrong.
fn fail() -> ! {
    // Safety: there is none. This is an instruction the processor does not
    // know.
    unsafe { core::arch::asm!("ud2", options(noreturn)) };
}
