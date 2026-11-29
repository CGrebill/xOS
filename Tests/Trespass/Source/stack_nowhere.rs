//! A test program: it points its stack at nothing and then uses it. The
//! kernel is to stop it, and not be harmed by arriving from a program whose
//! stack is nowhere.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    // Safety: there is none. Nothing is at the address the stack is given.
    unsafe { core::arch::asm!("mov rsp, 8", "push rax", options(noreturn)) };
}
