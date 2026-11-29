//! A test program: thirty-two threads, each of which uses all the processor
//! time it is given. That is more threads than most computers have cores,
//! so the program wants more than there is.

#![no_std]
#![no_main]

xos::program!(main);

const THREADS: usize = 32;

fn main() {
    // This thread is one of them.
    for _ in 1..THREADS {
        xos::start_thread(busy);
    }
    busy();
}

fn busy() {
    loop {
        core::hint::spin_loop();
    }
}
