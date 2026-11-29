//! A test program: it asks the kernel for something the kernel does not
//! offer. The kernel is to stop it.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    ask(99, 0);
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
