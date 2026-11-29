//! A test program: it sets a flag of the processor's that a program may set
//! for itself, and that trips a kernel which goes back to the program
//! without clearing it. Then it goes on asking the kernel for things. The
//! kernel is to be unharmed, and the program is to go on running.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    // Safety: a program is allowed to do this. Whether the kernel is safe
    // from it is what is being tested. Bit 14 of the flags is the one set.
    unsafe { core::arch::asm!("pushfq", "or qword ptr [rsp], 0x4000", "popfq") };
    loop {
        xos::wait(100_000);
    }
}
