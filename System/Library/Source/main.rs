//! The library every program is joined to.
//!
//! The library is where a program asks the kernel for things: each thing
//! the library offers is an ordinary function a program can call, and
//! behind it the library asks the kernel in the one way the processor
//! provides.
//!
//! The kernel is to refuse a call that does not come through the library.
//! As built it still answers one made from anywhere in a program's own
//! memory; see the known issues.
//!
//! There is one copy of the library. The kernel puts it in every program's
//! memory at the same address, and starts every program's first thread
//! here, in `_start`.

#![no_std]
#![no_main]

mod offers;

use core::arch::asm;
use core::panic::PanicInfo;

use offers::Offers;

static OFFERS: Offers = Offers { start_thread, end_thread, end_program, wait };

/// The calls a program can make to the kernel, by the numbers the kernel
/// knows them by.
const START_THREAD: u64 = 1;
const END_THREAD: u64 = 2;
const END_PROGRAM: u64 = 3;
const WAIT: u64 = 4;

/// Where every program's first thread begins. The kernel comes here with
/// the place the program itself begins. The program is handed the list of
/// what the library offers, and when it comes back, the program ends.
#[unsafe(no_mangle)]
pub extern "sysv64" fn _start(program: extern "sysv64" fn(&'static Offers)) -> ! {
    program(&OFFERS);
    end_program()
}

extern "sysv64" fn start_thread(begin: extern "sysv64" fn(u64), with: u64) -> bool {
    // The new thread begins in the library, in `thread_begins`, so that the
    // library can end it properly when the program's own code comes back.
    // The kernel answers 0 when it has started the thread.
    call(START_THREAD, thread_begins as *const () as u64, begin as *const () as u64, with) == 0
}

/// Where every thread but a program's first begins.
extern "sysv64" fn thread_begins(begin: extern "sysv64" fn(u64), with: u64) -> ! {
    begin(with);
    end_thread()
}

extern "sysv64" fn end_thread() -> ! {
    call(END_THREAD, 0, 0, 0);
    unreachable!("the kernel does not come back from ending a thread")
}

extern "sysv64" fn end_program() -> ! {
    call(END_PROGRAM, 0, 0, 0);
    unreachable!("the kernel does not come back from ending a program")
}

extern "sysv64" fn wait(microseconds: u64) {
    call(WAIT, microseconds, 0, 0);
}

/// Asks the kernel for something, by number, with up to three values, and
/// gives back the kernel's answer.
fn call(number: u64, first: u64, second: u64, third: u64) -> u64 {
    let answer;
    // Safety: `syscall` is the instruction the processor provides for
    // asking the kernel. The processor itself uses the registers `rcx` and
    // `r11` on the way, so what was in them is lost.
    unsafe {
        asm!(
            "syscall",
            inlateout("rax") number => answer,
            in("rdi") first,
            in("rsi") second,
            in("rdx") third,
            out("rcx") _,
            out("r11") _,
            options(nostack),
        );
    }
    answer
}

/// Rust requires every program to say what happens when it fails. If the
/// library itself fails, the program it is part of ends.
#[panic_handler]
fn failed(_: &PanicInfo) -> ! {
    loop {
        call(END_PROGRAM, 0, 0, 0);
    }
}
