//! The xOS kernel.
//!
//! So far the kernel takes over from the starting piece, takes charge of
//! memory, time and every core of the processor, and has every core count
//! the seconds on the screen. When it fails, it says what happened and
//! where.

#![no_std]
#![no_main]

mod acpi;
mod cores;
mod failure;
mod handover;
mod interrupts;
mod last_resort;
mod letters;
mod memory;
mod time;

use handover::Handover;

/// Where the kernel begins. The starting piece comes here once it has left
/// UEFI behind, on a stack it has set aside for the kernel, on the
/// processor's first core.
///
/// # Safety
///
/// `handover` has to point at a true description of this computer.
#[unsafe(no_mangle)]
pub unsafe extern "sysv64" fn _start(handover: *const Handover) -> ! {
    // Safety: the starting piece keeps the promises this function asks for,
    // and what it hands over stays where it is for good.
    let handover = unsafe { &*handover };
    unsafe {
        cores::begin_first();
        last_resort::begin(&handover.screen);
    }
    last_resort::write(format_args!("The xOS kernel has started."));

    // Safety: this is the one time memory is taken charge of.
    unsafe { memory::begin(handover) };
    // So far the first core has been on a stack the starting piece lent it.
    // From here on it has one of the kernel's own making, as every other
    // core will.
    cores::carry_on_with_own_stack(carry_on, handover)
}

/// The rest of what the first core does to start the kernel.
extern "sysv64" fn carry_on(handover: &'static Handover) -> ! {
    cores::choose_test(&handover.test[..handover.test_length as usize]);

    let tables = acpi::read(handover.firmware_tables);
    interrupts::begin_controller(tables.controller);
    time::begin(&tables);
    cores::start_the_others(&tables, handover.low_page);
    cores::run()
}
