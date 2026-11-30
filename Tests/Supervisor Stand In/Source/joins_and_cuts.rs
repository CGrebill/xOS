//! A stand-in for Supervisor: it starts three programs, has two of them
//! connected, and three seconds later has the connection cut.
//!
//! Supervisor may have connections made, as Access may. Listener is the
//! service's side and Revoked the program's. Outsider is given nothing.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    let (Some(listener), Some(revoked), Some(_)) =
        (xos::start_program("Listener"), xos::start_program("Revoked"), xos::start_program("Outsider"))
    else {
        fail()
    };
    xos::wait(500_000);
    let Some(connection) = xos::make_connection(revoked, listener) else { fail() };
    // A program cannot be connected to itself, nor to a program there is
    // none of.
    if xos::make_connection(revoked, revoked).is_some() || xos::make_connection(revoked, 1000).is_some() {
        fail();
    }
    xos::wait(3_000_000);
    // It can be cut once, and not again.
    if !xos::remove_connection(connection) || xos::remove_connection(connection) {
        fail();
    }
    loop {
        xos::wait(1_000_000);
    }
}

/// Stops the program where it can be seen that something was wrong.
fn fail() -> ! {
    // Safety: there is none. This is an instruction the processor does not
    // know.
    unsafe { core::arch::asm!("ud2", options(noreturn)) };
}
