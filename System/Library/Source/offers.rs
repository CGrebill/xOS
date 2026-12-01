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
    /// Gives the next thing to arrive: a message, a connection made, or
    /// one removed. With nothing there, rests the thread that asks until
    /// there is, or for a number of millionths of a second at most. Says
    /// whether it gave anything.
    pub next_news: extern "sysv64" fn(microseconds: u64, news: *mut RawNews) -> bool,
    /// Sends a message on the connection in one of the program's places.
    /// If the connection is full the library holds the message and sends it
    /// when there is room. Gives 0 if it was sent or is held, 1 if the
    /// connection is gone, and 2 if the content is longer than a message
    /// may carry.
    pub send_message:
        extern "sysv64" fn(place: u64, kind: u32, number: u64, content: *const u8, length: usize) -> u64,
    /// Leaves a connection that was cut. This is for a service's side,
    /// which keeps such a connection until it says. Says whether it did.
    pub leave_connection: extern "sysv64" fn(place: u64) -> bool,
    /// Lends the service on a connection some of the program's memory: the
    /// pages from an address, as many as are named. They have to be whole
    /// pages that `take_memory` gave. Until the service has finished with
    /// them the program can read them and cannot change them. Gives the
    /// piece's number, from 1, or 0 if it was not lent.
    pub lend_memory: extern "sysv64" fn(place: u64, address: *mut u8, pages: u64) -> u64,
    /// For a service's side. Says where a piece that was lent on a
    /// connection is, and how many bytes long. Says whether there is such a
    /// piece. This is for the thread that takes the program's news.
    pub lent_memory: extern "sysv64" fn(place: u64, piece: u64, address: *mut *const u8, length: *mut usize) -> bool,
    /// For a service's side. Says the service has finished with a piece it
    /// was lent, which it can then no longer read. Says whether it did.
    pub release_memory: extern "sysv64" fn(place: u64, piece: u64) -> bool,
}

/// Something that has arrived, as the library hands it over.
#[repr(C)]
pub struct RawNews {
    /// What it is: one of the four below.
    pub what: u64,
    /// Which of the program's places the connection is in.
    pub place: u64,
    /// For a connection made: the number of the program on the other side,
    /// and whether this program is the service's side, as 1 or 0.
    pub other: u64,
    pub is_services_side: u64,
    /// For a message: its kind, its number, and its content, which is the
    /// program's to keep and to free. For memory released: the piece's
    /// number, in `number`.
    pub kind: u32,
    pub number: u64,
    pub content: *mut u8,
    pub length: usize,
}

impl RawNews {
    pub const MADE: u64 = 1;
    pub const REMOVED: u64 = 2;
    pub const MESSAGE: u64 = 3;
    pub const RELEASED: u64 = 4;

    pub const fn nothing() -> Self {
        Self {
            what: 0,
            place: 0,
            other: 0,
            is_services_side: 0,
            kind: 0,
            number: 0,
            content: core::ptr::null_mut(),
            length: 0,
        }
    }
}
