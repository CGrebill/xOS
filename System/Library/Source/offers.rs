//! What the library offers a program.
//!
//! The library is one file that every program is joined to when it starts.
//! It hands the program this list: where in the library each thing it
//! offers is to be found. The part of the library that is built into a
//! program, `lib.rs`, keeps the list and calls through it.
//!
//! A program finds each thing by its place in the list, so the order of
//! the list matters to every program already built. As it stands, an entry
//! is never moved or taken away and new ones are added at the end. Whether
//! xOS promises that for good is not decided; see the outline.

/// The list. Each entry is where to go for one thing the library offers.
#[repr(C)]
pub struct Offers {
    /// Starts another thread of the program, which begins by calling
    /// `begin` with `with`, and ends when `begin` comes back.
    pub start_thread: extern "sysv64" fn(begin: extern "sysv64" fn(u64), with: u64),
    /// Ends the thread that asks.
    pub end_thread: extern "sysv64" fn() -> !,
    /// Ends the whole program that asks.
    pub end_program: extern "sysv64" fn() -> !,
    /// Rests the thread that asks, for a number of millionths of a second,
    /// without using the processor.
    pub wait: extern "sysv64" fn(microseconds: u64),
}
