//! A test program: it asks the processor where the kernel's tables are.
//! Where the processor can keep that from programs, the kernel has it do
//! so, and the kernel is to stop this program.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    let mut answer = [0u8; 10];
    // Safety: there is none, where the processor keeps this from programs.
    // Where it does not, the processor writes ten bytes to the room given.
    unsafe { core::arch::asm!("sidt [{}]", in(reg) answer.as_mut_ptr(), options(nostack)) };
    core::hint::black_box(answer);
}
