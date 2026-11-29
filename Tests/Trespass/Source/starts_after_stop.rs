//! A test program: every one of its threads starts more threads without
//! stopping, and then one of them crashes. A thread that is still on
//! another core at that moment goes on asking for new threads. The kernel
//! is to refuse them, so that nothing of a stopped program ever runs again.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    for _ in 0..8 {
        xos::start_thread(breed);
    }
    xos::wait(1_000_000);
    // Safety: there is none. Nothing is at this address, which is the point.
    unsafe { (8 as *mut u8).write_volatile(0) };
}

fn breed() {
    loop {
        xos::start_thread(breed);
    }
}
