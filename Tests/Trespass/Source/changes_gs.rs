//! A test program: it changes the register the kernel uses to find each
//! core's own things, and then goes on asking the kernel for things. The
//! kernel is to be unharmed, and the program is to go on running.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    // Safety: a program is allowed to do this. Whether the kernel is safe
    // from it is what is being tested.
    unsafe { core::arch::asm!("mov gs, {0:x}", "mov gs, {1:x}", in(reg) 0u64, in(reg) 0x1Bu64) };
    loop {
        xos::wait(100_000);
    }
}
