//! Which memory is free, and the kernel's map of memory.
//!
//! Memory is handed out a page at a time, a page being 4096 bytes. The
//! starting piece hands over a list of the stretches of memory nothing is
//! using. Pages are taken from those stretches in order, and a page that is
//! given back is handed out again before any fresh one.
//!
//! The processor finds memory through a map, a set of tables that say which
//! real memory stands behind each address and what may be done with it. The
//! starting piece made the first map; see `Starter/Source/first_map.rs` for
//! its parts. From here on the map is the kernel's to change.

use core::arch::asm;
use core::sync::atomic::{AtomicU64, Ordering};

use crate::cores::Lock;
use crate::handover::{ALL_MEMORY, Handover, PAGE, Stretch};

/// What an entry in the map's tables can say besides an address.
const PRESENT: u64 = 1 << 0;
const MAY_BE_CHANGED: u64 = 1 << 1;
/// The entry stands for memory itself, and not for a table one level down.
const IS_MEMORY: u64 = 1 << 7;
const MAY_NOT_BE_RUN: u64 = 1 << 63;

/// The part of an entry that is an address.
const ADDRESS: u64 = 0x000F_FFFF_FFFF_F000;

const ENTRIES: usize = 512;

/// Where the kernel puts stacks, each with a page below it that is left out
/// of the map. A stack that grows too far runs into that page, and the
/// processor reports a fault at once, where otherwise the stack would
/// quietly spoil whatever lay below it.
const STACKS: u64 = 0xFFFF_C000_0000_0000;

struct Free {
    /// The stretches of unused memory. Pages are taken from the front of
    /// the first stretch that has any left.
    stretches: &'static mut [Stretch],
    /// The most recent page to be given back, or zero. Each such page holds
    /// the address of the one given back before it.
    given_back: u64,
}

static FREE: Lock<Free> = Lock::new(Free { stretches: &mut [], given_back: 0 });

/// Held while the map is being changed.
static MAP: Lock<()> = Lock::new(());

/// Where the next stack goes.
static NEXT_STACK: AtomicU64 = AtomicU64::new(STACKS);

/// Takes charge of memory.
///
/// # Safety
///
/// `handover` has to be what the starting piece handed over, and this has
/// to be called once.
pub unsafe fn begin(handover: &Handover) {
    // Safety: the starting piece wrote a list of this length, which is the
    // kernel's from now on.
    FREE.hold().stretches = unsafe {
        core::slice::from_raw_parts_mut(
            at::<Stretch>(handover.free_memory),
            handover.free_memory_count as usize,
        )
    };
}

/// The address at which the kernel finds something whose real address in
/// the computer's memory is known.
pub fn at<T>(real_address: u64) -> *mut T {
    (ALL_MEMORY + real_address) as *mut T
}

/// Hands out one page of memory, filled with zeros, and says where it
/// really is.
pub fn take_page() -> u64 {
    let page = {
        let mut free = FREE.hold();
        if free.given_back != 0 {
            let page = free.given_back;
            // Safety: a page that was given back holds the address of the
            // one given back before it, and nothing else uses it.
            free.given_back = unsafe { at::<u64>(page).read() };
            page
        } else {
            let Some(stretch) = free.stretches.iter_mut().find(|stretch| stretch.pages > 0) else {
                panic!("There is no memory left to hand out.");
            };
            let page = stretch.start;
            stretch.start += PAGE;
            stretch.pages -= 1;
            page
        }
    };
    // Safety: the page is unused memory, and now this caller's alone.
    unsafe { at::<u8>(page).write_bytes(0, PAGE as usize) };
    page
}

/// Takes back a page that `take_page` handed out.
///
/// Nothing calls this yet. It is here because handing memory out and taking
/// it back are one job, and stage 3 needs both.
#[allow(dead_code)]
pub fn give_back(page: u64) {
    let mut free = FREE.hold();
    // Safety: the caller has finished with the page.
    unsafe { at::<u64>(page).write(free.given_back) };
    free.given_back = page;
}

/// The real address of the top table of the map.
fn top_table() -> *mut u64 {
    let address: u64;
    // Safety: reads a register and touches no memory.
    unsafe { asm!("mov {}, cr3", out(reg) address, options(nomem, nostack)) };
    at(address & ADDRESS)
}

/// Makes the processor read the map afresh. It keeps notes of what it has
/// already looked up, and this throws those notes away.
pub fn read_map_afresh() {
    // Safety: gives the processor the address of the map it already has.
    unsafe { asm!("mov {scratch}, cr3", "mov cr3, {scratch}", scratch = out(reg) _, options(nostack)) };
}

/// Puts one page of memory in the map at an address in the kernel's half.
fn show_page(address: u64, page: u64, may_be_changed: bool, may_be_run: bool) {
    let _map = MAP.hold();
    let mut table = top_table();
    // Safety: the map's tables are the kernel's own, reached through all of
    // memory, and changed only while the map is held.
    unsafe {
        for level in [39, 30, 21] {
            let entry = table.add((address >> level & 511) as usize);
            if entry.read() & PRESENT == 0 {
                entry.write(take_page() | PRESENT | MAY_BE_CHANGED);
            }
            table = at(entry.read() & ADDRESS);
        }
        let mut entry = page | PRESENT;
        if may_be_changed {
            entry |= MAY_BE_CHANGED;
        }
        if !may_be_run {
            entry |= MAY_NOT_BE_RUN;
        }
        table.add((address >> 12 & 511) as usize).write(entry);
    }
}

/// Makes a stack of the given number of pages, and says where its top is.
/// Stacks grow downward, so the top is where a stack starts.
pub fn make_stack(pages: u64) -> u64 {
    // One page more than asked for is set aside, and that one is left out
    // of the map.
    let start = NEXT_STACK.fetch_add((pages + 1) * PAGE, Ordering::Relaxed) + PAGE;
    for page in 0..pages {
        show_page(start + page * PAGE, take_page(), true, false);
    }
    start + pages * PAGE
}

/// Takes the bottom half of all addresses out of the map, leaving it empty
/// for programs, and marks all of memory as not to be run. The starting
/// piece could do neither: it was standing in the bottom half, and a core
/// being started begins there.
///
/// Every core has to read the map afresh after this.
pub fn close_bottom_half() {
    let _map = MAP.hold();
    let top = top_table();
    // Safety: as in `show_page`.
    unsafe {
        for index in 0..ENTRIES / 2 {
            top.add(index).write(0);
        }
        // All of memory is in the top half, as tables whose entries stand
        // for memory itself. The kernel's own pages and its stacks are in
        // tables one level further down, and are left as they are.
        for index in ENTRIES / 2..ENTRIES {
            let second = top.add(index).read();
            if second & PRESENT == 0 {
                continue;
            }
            let second: *mut u64 = at(second & ADDRESS);
            for index in 0..ENTRIES {
                let third = second.add(index).read();
                if third & PRESENT == 0 || third & IS_MEMORY != 0 {
                    continue;
                }
                let third: *mut u64 = at(third & ADDRESS);
                for index in 0..ENTRIES {
                    let entry = third.add(index);
                    if entry.read() & (PRESENT | IS_MEMORY) == PRESENT | IS_MEMORY {
                        entry.write(entry.read() | MAY_NOT_BE_RUN);
                    }
                }
            }
        }
    }
}
