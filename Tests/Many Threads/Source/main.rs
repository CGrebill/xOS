//! A test program: a hundred threads, each of which uses all the processor
//! time it is given. A program with a hundred threads is to get no more
//! than a program with fewer.

#![no_std]
#![no_main]

xos::program!(main);

const THREADS: usize = 100;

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
