//! A test program: it uses an instruction only the kernel may. The kernel
//! is to stop it.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    // Safety: there is none. `hlt` rests the processor, which only the
    // kernel may do.
    unsafe { core::arch::asm!("hlt") };
}
