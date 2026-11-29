//! A test program: one thread that uses all the processor time it is given.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    loop {
        core::hint::spin_loop();
    }
}
