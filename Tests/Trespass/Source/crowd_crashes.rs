//! A test program: it starts twenty threads that use all the processor time
//! they are given, and then one of its threads crashes. The kernel is to
//! stop every thread of it, on every core.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    for _ in 0..20 {
        xos::start_thread(busy);
    }
    xos::wait(1_000_000);
    // Safety: there is none. Nothing is at this address, which is the point.
    unsafe { (8 as *mut u8).write_volatile(0) };
}

fn busy() {
    loop {
        core::hint::spin_loop();
    }
}
