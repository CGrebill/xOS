//! The part of the library that is built into a program.
//!
//! The library itself is one file that every program is joined to when it
//! starts; see `main.rs`. This is the small part each program carries: it
//! takes the list of what the library offers, and gives the program
//! ordinary functions that call through it.
//!
//! A program is written like this:
//!
//! ```text
//! #![no_std]
//! #![no_main]
//!
//! xos::program!(main);
//!
//! fn main() {
//!     // what the program does
//! }
//! ```
//!
//! When `main` comes back, the program ends.
//!
//! A program that wants Rust's growable lists and text says `extern crate
//! alloc;` and uses them. They are given their memory by the library's
//! heap, which this part passes them on to.
//!
//! A program that exchanges messages writes that part as `async` code, and
//! has `run` run it; see `waiting.rs`.

#![no_std]

extern crate alloc;

pub mod offers;
mod waiting;

pub use waiting::{
    Ask, Connection, Gone, Lent, News, NextNews, answer, ask, leave, lend, lent, news_now, next_news, release, run,
    send_message,
};

use core::alloc::{GlobalAlloc, Layout};
use core::panic::PanicInfo;
use core::sync::atomic::{AtomicPtr, Ordering};

use offers::Offers;

/// The list of what the library offers, as the library handed it over.
static OFFERS: AtomicPtr<Offers> = AtomicPtr::new(core::ptr::null_mut());

/// Says which function a program begins with.
#[macro_export]
macro_rules! program {
    ($main:path) => {
        /// Where the library comes to start the program.
        #[unsafe(no_mangle)]
        pub extern "sysv64" fn _start(offers: &'static $crate::offers::Offers) {
            $crate::keep(offers);
            $main();
        }
    };
}

/// Keeps the list the library handed over. `program!` calls this before
/// anything else in the program runs.
#[doc(hidden)]
pub fn keep(offers: &'static Offers) {
    OFFERS.store(offers as *const Offers as *mut Offers, Ordering::Release);
}

pub(crate) fn offers() -> &'static Offers {
    // Safety: `keep` stored a list that lasts as long as the program, before
    // any of the program's own code ran.
    unsafe { &*OFFERS.load(Ordering::Acquire) }
}

/// Starts another thread of this program, which runs `thread` and ends when
/// it comes back. Says whether the thread was started: it is not when the
/// program already has as many threads as it may.
pub fn start_thread(thread: fn()) -> bool {
    extern "sysv64" fn begin(thread: u64) {
        // Safety: `start_thread` passed a `fn()` as this number.
        let thread: fn() = unsafe { core::mem::transmute(thread as usize) };
        thread();
    }
    (offers().start_thread)(begin, thread as usize as u64)
}

/// Ends the thread that calls this.
pub fn end_thread() -> ! {
    (offers().end_thread)()
}

/// Ends the whole program.
pub fn end_program() -> ! {
    (offers().end_program)()
}

/// Rests the thread that calls this, for a number of millionths of a
/// second, without using the processor.
pub fn wait(microseconds: u64) {
    (offers().wait)(microseconds);
}

/// Gives the program more memory: a number of pages, each of 4096 bytes,
/// all zeros. Says where it is, or gives nothing if the program may have no
/// more.
pub fn take_memory(pages: u64) -> Option<*mut u8> {
    let memory = (offers().take_memory)(pages);
    (!memory.is_null()).then_some(memory)
}

/// Gives back memory that `take_memory` gave: the pages from an address, as
/// many as are named. Says whether it was taken back.
pub fn return_memory(address: *mut u8, pages: u64) -> bool {
    (offers().return_memory)(address, pages)
}

/// For Supervisor only; the kernel stops any other program that asks.
/// Starts the program of the given name. Gives the program's number, or
/// nothing if it was not started: no program has that name, or it is
/// running, or it has just ended and is not yet gone.
pub fn start_program(name: &str) -> Option<u64> {
    match (offers().start_program)(name.as_ptr(), name.len()) {
        0 => None,
        number => Some(number),
    }
}

/// For Supervisor only. Ends the program of the given number. Says whether
/// it was ended.
pub fn end_another_program(number: u64) -> bool {
    (offers().end_another_program)(number)
}

/// For Access and Supervisor only. Connects two programs, by their numbers:
/// the first as the program's side, the second as the service's. A number
/// of 0 stands for the program that asks. Gives the connection's number, or
/// nothing if it was not made.
pub fn make_connection(program: u64, service: u64) -> Option<u64> {
    match (offers().make_connection)(program, service) {
        0 => None,
        connection => Some(connection),
    }
}

/// For Access and Supervisor only. Cuts the connection of the given number.
/// Says whether it was cut.
pub fn remove_connection(connection: u64) -> bool {
    (offers().remove_connection)(connection)
}

/// Passes Rust's own asking for memory on to the library's heap.
struct LibrarysHeap;

// Safety: the library's heap gives each piece to one asker at a time, of at
// least the size asked for and at an address that is a multiple of what was
// asked.
unsafe impl GlobalAlloc for LibrarysHeap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        (offers().allocate)(layout.size(), layout.align())
    }

    unsafe fn dealloc(&self, piece: *mut u8, layout: Layout) {
        (offers().free)(piece, layout.size(), layout.align());
    }
}

#[global_allocator]
static HEAP: LibrarysHeap = LibrarysHeap;

/// Rust requires every program to say what happens when it fails. A program
/// that notices it cannot go on ends.
#[panic_handler]
fn failed(_: &PanicInfo) -> ! {
    end_program()
}
