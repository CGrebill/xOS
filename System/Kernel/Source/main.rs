//! The xOS kernel.
//!
//! There is no kernel here yet. This is the least that builds for an
//! x86-64-v3 processor with no operating system underneath, which is what
//! stage 0 of the build plan has to prove. The kernel proper begins at
//! stage 1.

#![no_std]
#![no_main]

use core::panic::PanicInfo;

/// Where the kernel begins.
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    stop()
}

/// Rust requires every program to say what happens when it fails.
#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    stop()
}

/// Does nothing, forever.
fn stop() -> ! {
    loop {
        core::hint::spin_loop();
    }
}
