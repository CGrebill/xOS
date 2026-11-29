//! A test program: it waits for three seconds, a second at a time, and then
//! ends. A program that is waiting is to use none of the processor.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    for _ in 0..3 {
        xos::wait(1_000_000);
    }
}
