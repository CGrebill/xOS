//! A test program: it sets the flag of the processor's that lifts the
//! protection which holds the kernel back from a program's memory. A
//! program may set that flag for itself. The kernel is to clear it on every
//! arrival, and to be unharmed where the processor has no such protection.
//! Then the program goes on asking the kernel for things, and is to go on
//! running.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    // Safety: a program is allowed to do this. Whether the kernel is safe
    // from it is what is being tested. Bit 18 of the flags is the one set.
    unsafe { core::arch::asm!("pushfq", "or qword ptr [rsp], 0x40000", "popfq") };
    loop {
        xos::wait(100_000);
    }
}
