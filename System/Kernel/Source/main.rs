//! The xOS kernel.
//!
//! So far the kernel takes over from the starting piece, takes charge of
//! memory, time and every core of the processor, and runs the first
//! programs outside itself, sharing the cores among them. With no programs
//! to run, every core counts the seconds on the screen. When the kernel
//! fails, it says what happened and where.

#![no_std]
#![no_main]

mod acpi;
mod calls;
mod connections;
mod cores;
mod failure;
mod first_programs;
mod handover;
mod interrupts;
mod last_resort;
mod letters;
mod memory;
mod program_file;
mod programs;
mod protections;
mod schedule;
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
    // From here a failure can be said on the screen, so this is where the
    // first core switches on the processor's protections.
    protections::switch_on();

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

    // Safety: the starting piece put the First Programs file in memory that
    // stays as it is for good, and said truly how long it is.
    let first_programs = unsafe {
        core::slice::from_raw_parts(
            memory::at::<u8>(handover.first_programs),
            handover.first_programs_length as usize,
        )
    };
    schedule::begin(first_programs);

    cores::start_the_others(&tables, handover.low_page);
    cores::run()
}
