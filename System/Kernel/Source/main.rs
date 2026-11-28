//! The xOS kernel.
//!
//! So far the kernel does one thing: it takes over from the starting piece
//! and writes a line on the screen to say so.

#![no_std]
#![no_main]

mod handover;
mod last_resort;
mod letters;

use core::arch::asm;
use core::panic::PanicInfo;

use handover::Handover;
use last_resort::LastResort;

/// Where the kernel begins. The starting piece comes here once it has left
/// UEFI behind, on a stack it has set aside for the kernel.
///
/// # Safety
///
/// `handover` has to point at a true description of this computer.
#[unsafe(no_mangle)]
pub unsafe extern "sysv64" fn _start(handover: *const Handover) -> ! {
    // Safety: the starting piece keeps the promises this function asks for.
    let mut screen = unsafe { LastResort::new(&(*handover).screen) };
    screen.write("The xOS kernel has started.");
    stop()
}

/// Rust requires every program to say what happens when it fails.
#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    stop()
}

/// Stops the processor for good.
fn stop() -> ! {
    loop {
        // Safety: these two instructions touch no memory. The first turns
        // interrupts away, and the second rests the processor until one
        // arrives all the same, which only the rarest kind can.
        unsafe { asm!("cli", "hlt", options(nomem, nostack)) };
    }
}
