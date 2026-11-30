//! A test program: it asks the kernel for something from its own code, and
//! not through the library. What it asks for is an ordinary thing, a short
//! wait. The kernel is to stop it all the same.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    // Safety: `syscall` is the instruction that asks the kernel. Call 4 is
    // Wait. The kernel answers only a call that comes through the library,
    // which this one does not.
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") 4u64 => _,
            in("rdi") 1000u64,
            in("rsi") 0u64,
            in("rdx") 0u64,
            out("rcx") _,
            out("r11") _,
        );
    }
}
