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
/// A program may reach it, and not the kernel alone.
const FOR_PROGRAMS: u64 = 1 << 2;
/// The memory is not the program's own: it is the library's, which every
/// program shares. The processor ignores this bit, and the kernel uses it
/// to know what not to take back when a program ends.
const NOT_ITS_OWN: u64 = 1 << 9;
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

/// The real address of the top table of the kernel's own map: the map the
/// starting piece made, which holds the kernel's half and no program.
static KERNELS_MAP: AtomicU64 = AtomicU64::new(0);

/// How many pages of memory the kernel had to hand out as it started.
static ALL_PAGES: AtomicU64 = AtomicU64::new(0);

/// The most memory one program may have, in pages: half of what the kernel
/// had to hand out as it started.
pub fn most_for_one_program() -> u64 {
    ALL_PAGES.load(Ordering::Relaxed) / 2
}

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
    let all = FREE.hold().stretches.iter().map(|stretch| stretch.pages).sum();
    ALL_PAGES.store(all, Ordering::Relaxed);

    // Every program has a map of its own, and the kernel's half is the same
    // in all of them: each map's top table leads, for that half, to the
    // very same tables one level down. That only holds if those tables all
    // exist before the first program's map is made, so the ones that are
    // missing are made now, empty.
    let top = top_table();
    KERNELS_MAP.store(top as u64 - ALL_MEMORY, Ordering::Relaxed);
    for index in ENTRIES / 2..ENTRIES {
        // Safety: the map's tables are the kernel's own, and no other core
        // is running yet.
        unsafe {
            let entry = top.add(index);
            if entry.read() & PRESENT == 0 {
                entry.write(take_page() | PRESENT | MAY_BE_CHANGED);
            }
        }
    }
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
    show(top_table(), address, page, may_be_changed, may_be_run, 0);
}

/// Puts one page of memory in a program's map, where the program can reach
/// it. `its_own` says whether the page is the program's own, to be taken
/// back when the program ends, or the library's, which every program
/// shares.
pub fn show_page_to_program(
    map: u64,
    address: u64,
    page: u64,
    may_be_changed: bool,
    may_be_run: bool,
    its_own: bool,
) {
    // A program's half is the bottom half of all addresses.
    assert!(address >> 47 == 0, "A program was to be given memory in the kernel's half.");
    let more = if its_own { FOR_PROGRAMS } else { FOR_PROGRAMS | NOT_ITS_OWN };
    show(at(map), address, page, may_be_changed, may_be_run, more);
}

/// Puts one page of memory in a map, given the map's top table.
fn show(top: *mut u64, address: u64, page: u64, may_be_changed: bool, may_be_run: bool, more: u64) {
    let _map = MAP.hold();
    let mut table = top;
    // Safety: the map's tables are the kernel's own, reached through all of
    // memory, and changed only while the map is held.
    unsafe {
        for level in [39, 30, 21] {
            let entry = table.add((address >> level & 511) as usize);
            if entry.read() & PRESENT == 0 {
                entry.write(take_page() | PRESENT | MAY_BE_CHANGED);
            }
            // A program can reach a page only if every table on the way to
            // it says so.
            entry.write(entry.read() | more & FOR_PROGRAMS);
            table = at(entry.read() & ADDRESS);
        }
        let mut entry = page | PRESENT | more;
        if may_be_changed {
            entry |= MAY_BE_CHANGED;
        }
        if !may_be_run {
            entry |= MAY_NOT_BE_RUN;
        }
        table.add((address >> 12 & 511) as usize).write(entry);
    }
}

/// The real address of the kernel's own map, which holds no program.
pub fn kernels_map() -> u64 {
    KERNELS_MAP.load(Ordering::Relaxed)
}

/// Makes a map for a program: the kernel's half as it is in every map, and
/// an empty half for the program. Gives the real address of its top table.
pub fn make_map() -> u64 {
    let map = take_page();
    let (new, kernels): (*mut u64, *mut u64) = (at(map), at(kernels_map()));
    // Safety: the new table is this caller's alone, and the kernel's top
    // table never changes in its top half after `begin`.
    unsafe {
        for index in ENTRIES / 2..ENTRIES {
            new.add(index).write(kernels.add(index).read());
        }
    }
    map
}

/// Switches the core this code is running on to another map, unless it is
/// on that map already.
pub fn use_map(map: u64) {
    let now: u64;
    // Safety: every map holds the kernel's half, which is all the kernel
    // itself stands on.
    unsafe {
        asm!("mov {}, cr3", out(reg) now, options(nomem, nostack));
        if now & ADDRESS != map {
            crate::cores::this().note_map(map);
            asm!("mov cr3, {}", in(reg) map, options(nostack));
            // What the processor learnt while the last program ran is not
            // to steer it while the next one does.
            if map != kernels_map() {
                crate::protections::forget_guesses();
            }
        }
    }
}

/// Where in the kernel's reach a place in a program's memory is, if the
/// program's map has memory there.
pub fn in_program<T>(map: u64, address: u64) -> Option<*mut T> {
    if address >> 47 != 0 {
        return None;
    }
    let mut table: *mut u64 = at(map);
    // Safety: as in `show`. Nothing is changed.
    unsafe {
        for level in [39, 30, 21, 12] {
            let entry = table.add((address >> level & 511) as usize).read();
            if entry & PRESENT == 0 {
                return None;
            }
            table = at(entry & ADDRESS);
        }
        Some(table.byte_add((address & (PAGE - 1)) as usize) as *mut T)
    }
}

/// The entry for one page of a program's memory in the program's map, if the
/// tables that lead to it are there.
fn entry_in_program(map: u64, address: u64) -> Option<*mut u64> {
    if address >> 47 != 0 {
        return None;
    }
    let mut table: *mut u64 = at(map);
    // Safety: as in `show`. Nothing is changed.
    unsafe {
        for level in [39, 30, 21] {
            let entry = table.add((address >> level & 511) as usize).read();
            if entry & PRESENT == 0 {
                return None;
            }
            table = at(entry & ADDRESS);
        }
        Some(table.add((address >> 12 & 511) as usize))
    }
}

/// Whether a page of a program's memory is in its map and is the program's
/// own, and not the library's or anything else it only shares.
pub fn is_programs_own(map: u64, address: u64) -> bool {
    // Safety: the entry is in a table of this map, which whoever calls this
    // has to itself.
    entry_in_program(map, address)
        .is_some_and(|entry| unsafe { entry.read() } & (PRESENT | NOT_ITS_OWN) == PRESENT)
}

/// Takes one page of a program's own memory out of its map, in two steps,
/// because a core that is running the program may have noted where the
/// page is and go on using it. First the page is hidden: the map no longer
/// leads to it, but still says which page it was. Then, once every core has
/// been made to forget, `take_hidden` gives the page back to be handed out
/// again. Between the two nothing can reach the page.
pub fn hide_from_program(map: u64, address: u64) {
    let _map = MAP.hold();
    if let Some(entry) = entry_in_program(map, address) {
        // Safety: as above.
        unsafe { entry.write(entry.read() & !PRESENT) };
    }
}

/// The real address of the page behind an address in a program's map, if
/// there is one.
pub fn page_of(map: u64, address: u64) -> Option<u64> {
    // Safety: the entry is in a table of this map, which whoever calls this
    // has to itself.
    entry_in_program(map, address)
        .map(|entry| unsafe { entry.read() })
        .filter(|entry| entry & PRESENT != 0)
        .map(|entry| entry & ADDRESS)
}

/// Freezes one page of a program's own memory: the program can read it and
/// cannot change it. It is also marked as not the program's own, so that
/// the program ending does not take it back while whoever it was lent to
/// still reads it. Whoever calls this makes every core forget afterwards.
pub fn freeze_in_program(map: u64, address: u64) {
    let _map = MAP.hold();
    if let Some(entry) = entry_in_program(map, address) {
        // Safety: as above.
        unsafe { entry.write(entry.read() & !MAY_BE_CHANGED | NOT_ITS_OWN) };
    }
}

/// Undoes `freeze_in_program`. Whoever calls this makes every core forget
/// afterwards: a core that remembers the page as read-only would fault.
pub fn unfreeze_in_program(map: u64, address: u64) {
    let _map = MAP.hold();
    if let Some(entry) = entry_in_program(map, address) {
        // Safety: as above.
        unsafe { entry.write(entry.read() & !NOT_ITS_OWN | MAY_BE_CHANGED) };
    }
}

/// Takes one page out of a program's map without giving the page back, for
/// memory that is not the program's own. Whoever calls this makes every
/// core forget afterwards.
pub fn remove_from_program(map: u64, address: u64) {
    let _map = MAP.hold();
    if let Some(entry) = entry_in_program(map, address) {
        // Safety: as above.
        unsafe { entry.write(0) };
    }
}

/// The second step: see `hide_from_program`.
pub fn take_hidden(map: u64, address: u64) {
    let page = {
        let _map = MAP.hold();
        let Some(entry) = entry_in_program(map, address) else {
            return;
        };
        // Safety: as above.
        unsafe {
            let page = entry.read() & ADDRESS;
            entry.write(0);
            page
        }
    };
    if page != 0 {
        give_back(page);
    }
}

/// Takes back everything in a program's map: the program's own pages, the
/// tables of its half, and the map's top table. No core may be using the
/// map.
pub fn take_back_map(map: u64) {
    let top: *mut u64 = at(map);
    // Safety: the map is no longer in use, so its tables are this caller's
    // alone.
    unsafe {
        for index in 0..ENTRIES / 2 {
            let second = top.add(index).read();
            if second & PRESENT == 0 {
                continue;
            }
            let second_table: *mut u64 = at(second & ADDRESS);
            for index in 0..ENTRIES {
                let third = second_table.add(index).read();
                if third & PRESENT == 0 {
                    continue;
                }
                let third_table: *mut u64 = at(third & ADDRESS);
                for index in 0..ENTRIES {
                    let fourth = third_table.add(index).read();
                    if fourth & PRESENT == 0 {
                        continue;
                    }
                    let fourth_table: *mut u64 = at(fourth & ADDRESS);
                    for index in 0..ENTRIES {
                        let page = fourth_table.add(index).read();
                        if page & PRESENT != 0 && page & NOT_ITS_OWN == 0 {
                            give_back(page & ADDRESS);
                        }
                    }
                    give_back(fourth & ADDRESS);
                }
                give_back(third & ADDRESS);
            }
            give_back(second & ADDRESS);
        }
    }
    give_back(map);
}

/// Makes a stack for the kernel of the given number of pages, and says
/// where its top is. Stacks grow downward, so the top is where a stack
/// starts.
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
