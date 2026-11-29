//! A test program: it tries to run the kernel's own code. The kernel is to
//! stop it.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    // Safety: there is none. The address is where the kernel itself sits.
    let kernel: extern "sysv64" fn() = unsafe { core::mem::transmute(0xFFFF_FFFF_8000_0000u64) };
    kernel();
}
