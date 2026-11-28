//! What the starting piece hands the kernel when it gives it control.
//!
//! The Starter reads this same file, so both sides always mean the same
//! thing by it.

/// Everything the kernel is told as it begins.
#[repr(C)]
pub struct Handover {
    pub screen: Screen,
}

/// The basic picture that UEFI provides: a stretch of memory in which every
/// four bytes are one dot on the screen, row after row from the top left.
///
/// Three of the four bytes are the dot's red, green and blue. Computers
/// differ in the order of those three. Black and white are the same in
/// either order, and they are all the kernel draws so far, so the order is
/// not handed over yet.
#[repr(C)]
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
