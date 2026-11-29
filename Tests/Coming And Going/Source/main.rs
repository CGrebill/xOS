//! A test program: it starts threads without stopping, each of which ends
//! at once.
//!
//! Every thread that starts takes memory from the kernel, and every thread
//! that ends is to give all of it back. If the kernel kept even a little
//! each time, it would run out within a moment.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    loop {
        xos::start_thread(nothing);
    }
}

fn nothing() {}
