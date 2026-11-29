//! A test program: it waits a second, then reaches for memory that is not
//! there. The kernel is to stop it, and leave every other program running.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    xos::wait(1_000_000);
    // Safety: there is none. Nothing is at this address, which is the point.
    unsafe { (8 as *mut u8).write_volatile(0) };
}
