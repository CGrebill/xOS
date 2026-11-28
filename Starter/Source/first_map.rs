//! Makes the kernel's first map of memory.
//!
//! A processor does not let running code use the memory's real addresses.
//! It looks every address up in a map, a set of tables that say which real
//! memory stands behind each address and what may be done with it. UEFI has
//! a map of its own, in which every address is the real one. The kernel
//! needs a different one, so the starting piece makes it and switches to it
//! at the moment it hands over.
//!
//! The map has three parts:
//!
//! - all of the computer's memory, from `ALL_MEMORY` upward, for the kernel
//!   to reach whatever it needs;
//! - the kernel itself at `KERNEL`, each piece allowed only what it needs:
//!   code may be run and not changed, and the rest may not be run;
//! - all of memory once more at its real addresses. The starting piece is
//!   standing there while it switches maps, and a core being started begins
//!   there. The kernel removes this part once every core is running.
//!
//! The tables are four levels deep. An entry in the top table covers 512
//! gigabytes, in the next 1 gigabyte, in the next 2 megabytes, and in the
//! last one page of 4096 bytes.

use core::ptr;

use crate::handover::{ALL_MEMORY, PAGE};
use crate::uefi::{self, BootServices};
use crate::{NO_MEMORY, Reason};

/// What an entry in a table can say besides an address.
const PRESENT: u64 = 1 << 0;
const MAY_BE_CHANGED: u64 = 1 << 1;
/// The entry stands for memory itself, and not for a table one level down.
const IS_MEMORY: u64 = 1 << 7;
const MAY_NOT_BE_RUN: u64 = 1 << 63;

/// The part of an entry that is an address.
const ADDRESS: u64 = 0x000F_FFFF_FFFF_F000;

const ENTRIES: u64 = 512;
const TWO_MEGABYTES: u64 = 2 << 20;
const FOUR_GIGABYTES: u64 = 4 << 30;

pub struct FirstMap<'a> {
    services: &'a BootServices,
    /// The real address of the top table.
    top: u64,
}

impl<'a> FirstMap<'a> {
    /// Starts an empty map.
    pub unsafe fn new(services: &'a BootServices) -> Result<Self, Reason> {
        // A core being started can only be told where the top table is with
        // a short address, so the table has to sit in the first four
        // gigabytes.
        let mut top = FOUR_GIGABYTES - 1;
        let status = unsafe {
            (services.allocate_pages)(uefi::BELOW_AN_ADDRESS, uefi::LOADER_DATA, 1, &mut top)
        };
        if !status.worked() {
            return Err(NO_MEMORY);
        }
        unsafe { ptr::write_bytes(top as *mut u8, 0, PAGE as usize) };
        Ok(Self { services, top })
    }

    /// The real address of the top table, which is what the processor is
    /// given to switch to this map.
    pub fn address(&self) -> u64 {
        self.top
    }

    /// Puts a stretch of memory in the map, both at its real addresses and
    /// at `ALL_MEMORY`, two megabytes at a time.
    pub unsafe fn show_memory(&mut self, start: u64, end: u64) -> Result<(), Reason> {
        let mut address = start - start % TWO_MEGABYTES;
        while address < end {
            unsafe {
                // The top half of the top table is the kernel's and the
                // bottom half mirrors it for now, so one set of lower tables
                // serves both.
                let top = self.top as *mut u64;
                let index = address >> 39;
                let second = self.table_below(top.add((ENTRIES / 2 + index) as usize))?;
                top.add(index as usize).write(second | PRESENT | MAY_BE_CHANGED);

                let third = self.table_below((second as *mut u64).add((address >> 30 & 511) as usize))?;
                (third as *mut u64)
                    .add((address >> 21 & 511) as usize)
                    .write(address | PRESENT | MAY_BE_CHANGED | IS_MEMORY);
            }
            address += TWO_MEGABYTES;
        }
        Ok(())
    }

    /// Puts one page in the map at an address of the kernel's own.
    pub unsafe fn show_page(
        &mut self,
        address: u64,
        memory: u64,
        may_be_changed: bool,
        may_be_run: bool,
    ) -> Result<(), Reason> {
        unsafe {
            let mut table = self.top as *mut u64;
            for level in [39, 30, 21] {
                table = self.table_below(table.add((address >> level & 511) as usize))? as *mut u64;
            }
            let mut entry = memory | PRESENT;
            if may_be_changed {
                entry |= MAY_BE_CHANGED;
            }
            if !may_be_run {
                entry |= MAY_NOT_BE_RUN;
            }
            table.add((address >> 12 & 511) as usize).write(entry);
        }
        Ok(())
    }

    /// The table an entry leads to, made first if the entry is empty.
    unsafe fn table_below(&mut self, entry: *mut u64) -> Result<u64, Reason> {
        unsafe {
            if entry.read() & PRESENT == 0 {
                let mut table = 0;
                let status =
                    (self.services.allocate_pages)(uefi::ANY_PAGES, uefi::LOADER_DATA, 1, &mut table);
                if !status.worked() {
                    return Err(NO_MEMORY);
                }
                ptr::write_bytes(table as *mut u8, 0, PAGE as usize);
                entry.write(table | PRESENT | MAY_BE_CHANGED);
            }
            Ok(entry.read() & ADDRESS)
        }
    }
}

/// The address at which the kernel finds something in memory.
pub fn for_kernel(real_address: u64) -> u64 {
    ALL_MEMORY + real_address
}
