//! Memory in pieces of any size.
//!
//! The kernel hands out memory by the page, 4096 bytes at a time. A program
//! mostly wants far less at once, and wants it often. This keeps pages it
//! has taken from the kernel and carves them into pieces: the heap.
//!
//! A piece comes in one of eight sizes, each twice the last, from 16 bytes
//! to 2048. Whatever is asked for is given the smallest of those that
//! holds it. For each size there is a list of pieces that are free, strung
//! together through the pieces themselves. When a list is empty, sixteen
//! more pages are taken and carved into pieces of that size. Anything
//! larger than the largest size is given whole pages of its own, straight
//! from the kernel, which go straight back when it is finished with.
//!
//! What is taken for the eight sizes is kept for the life of the program.
//! Giving such pages back when they fall empty is left for when it is seen
//! to matter.

use core::cell::UnsafeCell;
use core::ptr;
use core::sync::atomic::{AtomicBool, Ordering};

const PAGE: usize = 4096;

/// The smallest piece and the largest, and how many sizes that makes.
const SMALLEST: usize = 16;
const LARGEST: usize = 2048;
const SIZES: usize = 8;

/// How many pages are taken at a time to be carved into pieces.
const PAGES_AT_A_TIME: u64 = 16;

pub struct Heap {
    /// Held by whichever thread is taking or giving a piece.
    held: AtomicBool,
    /// The first free piece of each size. Each free piece holds the address
    /// of the next.
    free: UnsafeCell<[*mut u8; SIZES]>,
}

// Safety: the lists are touched only while the heap is held.
unsafe impl Sync for Heap {}

impl Heap {
    pub const fn new() -> Self {
        Self { held: AtomicBool::new(false), free: UnsafeCell::new([ptr::null_mut(); SIZES]) }
    }

    /// Gives a piece of at least `size` bytes, whose address is a multiple
    /// of `align`, or nothing if the kernel will give no more memory.
    /// `take_pages` is how more is asked of the kernel.
    pub fn allocate(&self, size: usize, align: usize, take_pages: impl Fn(u64) -> *mut u8) -> *mut u8 {
        let Some(which) = which_size(size, align) else {
            // Too large for a piece: whole pages. A page's address is a
            // multiple of 4096, and no more than that can be asked for.
            if align > PAGE {
                return ptr::null_mut();
            }
            return take_pages(size.div_ceil(PAGE) as u64);
        };

        self.hold();
        // Safety: the heap is held.
        let free = unsafe { &mut *self.free.get() };
        if free[which].is_null() {
            let pages = take_pages(PAGES_AT_A_TIME);
            if pages.is_null() {
                self.let_go();
                return ptr::null_mut();
            }
            // The pages are carved into pieces of this size, each strung to
            // the one before. A piece's address is a multiple of its size,
            // since the pages' own address is a multiple of 4096.
            let piece_size = SMALLEST << which;
            for index in 0..PAGES_AT_A_TIME as usize * PAGE / piece_size {
                // Safety: the piece lies inside the pages just taken.
                unsafe {
                    let piece = pages.add(index * piece_size);
                    (piece as *mut *mut u8).write(free[which]);
                    free[which] = piece;
                }
            }
        }
        let piece = free[which];
        // Safety: a free piece holds the address of the next.
        free[which] = unsafe { (piece as *mut *mut u8).read() };
        self.let_go();
        piece
    }

    /// Takes back a piece that `allocate` gave, with the size and `align`
    /// it was asked for. `return_pages` is how pages go back to the kernel.
    pub fn free(&self, piece: *mut u8, size: usize, align: usize, return_pages: impl Fn(*mut u8, u64)) {
        let Some(which) = which_size(size, align) else {
            return_pages(piece, size.div_ceil(PAGE) as u64);
            return;
        };
        self.hold();
        // Safety: the heap is held, and the piece is no longer in use.
        unsafe {
            let free = &mut *self.free.get();
            (piece as *mut *mut u8).write(free[which]);
            free[which] = piece;
        }
        self.let_go();
    }

    fn hold(&self) {
        while self.held.swap(true, Ordering::Acquire) {
            core::hint::spin_loop();
        }
    }

    fn let_go(&self) {
        self.held.store(false, Ordering::Release);
    }
}

/// Which of the eight sizes holds a piece of `size` bytes whose address is
/// a multiple of `align`, or nothing if none is large enough.
fn which_size(size: usize, align: usize) -> Option<usize> {
    let needed = size.max(align).max(SMALLEST).checked_next_power_of_two()?;
    (needed <= LARGEST).then(|| (needed / SMALLEST).trailing_zeros() as usize)
}
