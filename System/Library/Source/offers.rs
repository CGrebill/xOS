//! What the library offers a program.
//!
//! The library is one file that every program is joined to when it starts.
//! It hands the program this list: where in the library each thing it
//! offers is to be found. The part of the library that is built into a
//! program, `lib.rs`, keeps the list and calls through it.
//!
//! A program finds each thing by its place in the list, so the order of
//! the list matters to every program already built. As it stands, an entry
//! is never moved or taken away and new ones are added at the end. xOS
//! makes its best attempt to keep the list between updates, and promises
//! nothing; see the outline.

/// The list. Each entry is where to go for one thing the library offers.
#[repr(C)]
pub struct Offers {
    /// Starts another thread of the program, which begins by calling
    /// `begin` with `with`, and ends when `begin` comes back. Says whether
    /// the thread was started: it is not when the program already has as
    /// many threads as it may.
    pub start_thread: extern "sysv64" fn(begin: extern "sysv64" fn(u64), with: u64) -> bool,
    /// Ends the thread that asks.
    pub end_thread: extern "sysv64" fn() -> !,
    /// Ends the whole program that asks.
    pub end_program: extern "sysv64" fn() -> !,
    /// Rests the thread that asks, for a number of millionths of a second,
    /// without using the processor.
    pub wait: extern "sysv64" fn(microseconds: u64),
    /// Gives the program more memory: a number of pages, each of 4096
    /// bytes, all zeros. Says where it is, or gives nothing if the program
    /// may have no more.
    pub take_memory: extern "sysv64" fn(pages: u64) -> *mut u8,
    /// Gives back memory that `take_memory` gave: the pages from an
    /// address, as many as are named. Says whether it was taken back.
    pub return_memory: extern "sysv64" fn(address: *mut u8, pages: u64) -> bool,
    /// Gives a piece of memory of any size, whose address is a multiple of
    /// `align`, or nothing if there is no more to be had. This and `free`
    /// are the heap, which a program written in Rust reaches through
    /// Rust's own growable lists and text.
    pub allocate: extern "sysv64" fn(size: usize, align: usize) -> *mut u8,
    /// Takes back a piece that `allocate` gave, with the size and `align`
    /// it was asked for.
    pub free: extern "sysv64" fn(piece: *mut u8, size: usize, align: usize),
    /// For Supervisor only; the kernel stops any other program that asks.
    /// Starts the program whose name is the text at `name`, `length` bytes
    /// long. Gives the program's number, or 0 if it was not started.
    pub start_program: extern "sysv64" fn(name: *const u8, length: usize) -> u64,
    /// For Supervisor only. Ends the program of the given number. Says
    /// whether it was ended.
    pub end_another_program: extern "sysv64" fn(number: u64) -> bool,
    /// For Access and Supervisor only. Connects two programs, by their
    /// numbers: the first as the program's side, the second as the
    /// service's. A number of 0 stands for the program that asks. Gives the
    /// connection's number, or 0 if it was not made.
    pub make_connection: extern "sysv64" fn(program: u64, service: u64) -> u64,
    /// For Access and Supervisor only. Cuts the connection of the given
    /// number. Says whether it was cut.
    pub remove_connection: extern "sysv64" fn(connection: u64) -> bool,
    /// Rests the thread that asks until there is news of one of the
    /// program's connections, or for a number of millionths of a second at
    /// most. Gives the news as the kernel does, or 0 for none.
    pub await_news: extern "sysv64" fn(microseconds: u64) -> u64,
    /// Tells whoever is on the other side of the connection in one of the
    /// program's places to look. Says whether the connection is whole.
    pub signal_side: extern "sysv64" fn(place: u64) -> bool,
    /// Finishes with a connection that was cut. Says whether it could.
    pub leave_connection: extern "sysv64" fn(place: u64) -> bool,
}
