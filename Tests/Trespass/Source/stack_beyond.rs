//! A test program: it points its stack at an address the processor does not
//! allow at all, and then uses all the processor time it is given without
//! touching the stack. The kernel has to move it off its core and back with
//! the stack pointing there. The kernel is to be unharmed, and the program
//! is to go on running.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    // Safety: a program is allowed to do this. Whether the kernel is safe
    // from it is what is being tested.
    unsafe { core::arch::asm!("mov rsp, {}", "2:", "jmp 2b", in(reg) 0x8000_0000_0000_0000u64, options(noreturn)) };
}
