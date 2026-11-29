//! A test program: it asks to wait for the longest time a number can say.
//! The kernel is to be unharmed by the sums that takes, and the program is
//! to go on waiting.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    loop {
        xos::wait(u64::MAX);
    }
}
