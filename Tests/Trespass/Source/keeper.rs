//! A test program: it keeps a number of its own in its memory and checks
//! for ever that the number is still there. Two of these run at once, at
//! the same addresses, each with a different number. If one program could
//! reach the other's memory, a number would change, and that program would
//! stop itself.

#![no_std]
#![no_main]

xos::program!(main);

use core::sync::atomic::{AtomicU64, Ordering};

static KEPT: AtomicU64 = AtomicU64::new(0);

fn main() {
    // The processor's count of its own beats differs from one moment to the
    // next, so the two programs get different numbers.
    // Safety: reads a counter and touches no memory.
    let number = unsafe { core::arch::x86_64::_rdtsc() };
    KEPT.store(number, Ordering::Relaxed);
    loop {
        if KEPT.load(Ordering::Relaxed) != number {
            // Safety: there is none. This is an instruction the processor
            // does not know, which stops the program where it can be seen.
            unsafe { core::arch::asm!("ud2") };
        }
        core::hint::spin_loop();
    }
}
