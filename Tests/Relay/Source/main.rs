//! A test program: it starts a thread and waits, without resting, until
//! that thread has run. It does this two thousand times, and ends.
//!
//! Each new thread has to be picked up by a core that is resting, since
//! this one keeps its own core busy. A resting core that is told at once
//! picks the thread up in a moment, and the whole run takes a fraction of a
//! second. A resting core that only looks for work at its next beat makes
//! every turn wait for that, and the run takes many times as long.

#![no_std]
#![no_main]

xos::program!(main);

use core::sync::atomic::{AtomicU64, Ordering};

const TURNS: u64 = 2000;

/// How many of the threads have run.
static RAN: AtomicU64 = AtomicU64::new(0);

fn main() {
    for turn in 0..TURNS {
        // A thread that has just ended still counts for a moment, so the
        // program can be told no. It asks again until the thread is started.
        while !xos::start_thread(run) {
            core::hint::spin_loop();
        }
        while RAN.load(Ordering::Acquire) == turn {
            core::hint::spin_loop();
        }
    }
}

fn run() {
    RAN.fetch_add(1, Ordering::Release);
}
