//! A test program: it asks for a thread that begins in the kernel. The
//! kernel is to stop it.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    // Call 1 is Start Thread. The address is where the kernel itself sits.
    ask(1, 0xFFFF_FFFF_8000_0000);
}

/// Asks the kernel for something directly, without the library.
fn ask(number: u64, first: u64) -> u64 {
    let answer;
    // Safety: `syscall` is how a program asks the kernel, and the kernel is
    // to trust nothing it is handed.
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") number => answer,
            in("rdi") first,
            in("rsi") 0u64,
            in("rdx") 0u64,
            out("rcx") _,
            out("r11") _,
        );
    }
    answer
}
