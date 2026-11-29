//! A test program: it reads the kernel's memory. The kernel is to stop it.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    // Safety: there is none. The address is in the kernel's half, where all
    // of the computer's memory is, and no program may reach it.
    let stolen = unsafe { (0xFFFF_8000_0010_0000 as *const u64).read_volatile() };
    core::hint::black_box(stolen);
}
