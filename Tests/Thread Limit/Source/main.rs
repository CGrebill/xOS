//! A test program: it starts threads that only wait, one after another,
//! until it is told that one was not started. Then it waits two seconds, so
//! that the screen shows how many threads it has, and ends.
//!
//! A program may have only so many threads. One that asks for more is to be
//! told, each time, that the thread was not started. If it were not told,
//! this program would go on asking for ever and never end.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    while xos::start_thread(rest) {}
    xos::wait(2_000_000);
}

fn rest() {
    loop {
        xos::wait(1_000_000);
    }
}
