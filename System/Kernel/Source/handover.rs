//! What the starting piece hands the kernel when it gives it control.
//!
//! The Starter reads this same file, so both sides always mean the same
//! thing by it.
//!
//! The Starter also makes the kernel's first map of memory, which decides
//! the address at which the kernel finds each thing. That map has two
//! parts, and both sides have to agree on where they are.

/// Where the kernel finds the computer's memory. What the processor's
/// hardware calls address `a` is at `ALL_MEMORY + a` for the kernel.
pub const ALL_MEMORY: u64 = 0xFFFF_8000_0000_0000;

/// Where the kernel itself sits, at the very top of all addresses. Everything
/// below the halfway point is left for programs. Only the Starter needs to
/// be told this; the kernel is built to run wherever it is put.
#[allow(dead_code)]
pub const KERNEL: u64 = 0xFFFF_FFFF_8000_0000;

/// How memory is counted when it is handed out.
pub const PAGE: u64 = 4096;

/// Everything the kernel is told as it begins.
///
/// Where this holds the address of something, it is the hardware's address,
/// to which the kernel adds `ALL_MEMORY`.
#[repr(C)]
pub struct Handover {
    pub screen: Screen,
    /// A list of the stretches of memory that nothing is using.
    pub free_memory: u64,
    pub free_memory_count: u64,
    /// One page of unused memory below the first megabyte, or zero if there
    /// is none. A core that is being started begins there, because that is
    /// the only part of memory it can reach at first.
    pub low_page: u64,
    /// Where the firmware's tables begin, or zero if it has none. They list
    /// the processor's cores and the computer's clocks.
    pub firmware_tables: u64,
    /// What the test file on the drive says, if there is one. It names a
    /// test for the kernel to make of itself.
    pub test: [u8; 32],
    pub test_length: u64,
    /// The First Programs file from the drive, if there is one: where it is
    /// in memory and how long it is. It holds the programs the kernel
    /// starts with. A length of zero means there is none.
    pub first_programs: u64,
    pub first_programs_length: u64,
}

/// A stretch of memory: where it starts and how many pages long it is.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stretch {
    pub start: u64,
    pub pages: u64,
}

/// The basic picture that UEFI provides: a stretch of memory in which every
/// four bytes are one dot on the screen, row after row from the top left.
///
/// Three of the four bytes are the dot's red, green and blue. Computers
/// differ in the order of those three. Black and white are the same in
/// either order, and they are all the kernel draws so far, so the order is
/// not handed over yet.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Screen {
    /// Where in memory the first dot is.
    pub address: u64,
    /// How many dots across the screen shows.
    pub width: u32,
    /// How many dots down the screen shows.
    pub height: u32,
    /// How many dots a row takes up in memory. This can be more than
    /// `width`, with the extra dots not shown.
    pub row_length: u32,
}
