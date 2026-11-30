//! Reads the firmware's tables.
//!
//! The firmware leaves tables in memory that describe the computer: among
//! much else, which cores the processor has and where its clocks are. They
//! are called ACPI tables, and the ACPI Specification, version 6.5, lays
//! down what is in them. What is here is written from that specification,
//! and the section each part comes from is named beside it. The table that
//! describes the clock is laid down separately, in the IA-PC HPET
//! Specification, version 1.0a.
//!
//! The kernel reads three things: the list of tables, the table of cores,
//! and the table of the clock.

use crate::memory;

/// The most cores the kernel can start. The way it speaks to the interrupt
/// controller gives each core a name of eight bits, and one name is kept
/// for "every core".
pub const MOST_CORES: usize = 255;

/// What the kernel wants from the firmware's tables.
pub struct Tables {
    /// The real address of the interrupt controller each core has.
    pub controller: u64,
    /// The processor's name for each core that can be used.
    pub cores: [u32; MOST_CORES],
    pub core_count: usize,
    /// The real address of the clock, if the computer has the kind the
    /// kernel knows how to read.
    pub clock: Option<u64>,
}

/// Reads the tables, which begin at the given real address.
pub fn read(start: u64) -> Tables {
    if start == 0 {
        panic!("This computer's firmware has no tables describing it.");
    }

    // The tables begin with a pointer to the list of them. (Section
    // 5.2.5.3.)
    let pointer = Bytes { start, length: 36 };
    if pointer.text(0, 8) != b"RSD PTR " || !pointer.part(0, 20).adds_to_zero() {
        damaged();
    }
    // Revision 2 and later give the list with addresses of 64 bits. Earlier
    // ones are from before x86-64-v3 processors existed.
    if pointer.number::<1>(15) < 2 {
        panic!("This computer's firmware tables are older than xOS can read.");
    }
    // The newer kind of pointer is longer, and all of it has to add up.
    if !pointer.adds_to_zero() {
        damaged();
    }

    // The list: a header, then the address of each table. (Section 5.2.8.)
    let list = table_at(pointer.number::<8>(24));
    if list.text(0, 4) != b"XSDT" {
        damaged();
    }

    let mut cores = None;
    let mut clock = None;
    for entry in 0..(list.length - HEADER) / 8 {
        let table = table_at(list.number::<8>(HEADER + entry * 8));
        match table.text(0, 4) {
            b"APIC" => cores = Some(table),
            b"HPET" => clock = Some(table),
            _ => {}
        }
    }
    let Some(cores) = cores else {
        panic!("This computer's firmware tables do not list the processor's cores.");
    };

    let mut tables = Tables {
        // The table of cores begins with the address of the interrupt
        // controller. (Section 5.2.12.)
        controller: cores.number::<4>(36),
        cores: [0; MOST_CORES],
        core_count: 0,
        // The table of the clock holds the clock's address 44 bytes in.
        // (IA-PC HPET Specification, section 3.2.4.)
        clock: clock.map(|clock| clock.number::<8>(44)),
    };

    // After that the table of cores is a run of entries of different kinds
    // and lengths. Each starts with its kind and its length.
    let mut at = 44;
    while at + 2 <= cores.length {
        let kind = cores.number::<1>(at);
        let length = cores.number::<1>(at + 1);
        if length < 2 || at + length > cores.length {
            damaged();
        }
        let (name, flags) = match kind {
            // A core. (Section 5.2.12.2.)
            0 => (cores.number::<1>(at + 3), cores.number::<4>(at + 4)),
            // The interrupt controller, where its address needs more than
            // 32 bits. (Section 5.2.12.8.)
            5 => {
                tables.controller = cores.number::<8>(at + 4);
                (0, 0)
            }
            // A core whose name needs more than eight bits. (Section
            // 5.2.12.12.)
            9 => (cores.number::<4>(at + 4), cores.number::<4>(at + 8)),
            _ => (0, 0),
        };
        // Bit 0 of the flags says the core is ready for use.
        let usable = flags & 1 != 0;
        let already_listed = tables.cores[..tables.core_count].contains(&(name as u32));
        if usable && name < MOST_CORES as u64 && !already_listed {
            tables.cores[tables.core_count] = name as u32;
            tables.core_count += 1;
        }
        at += length;
    }
    tables
}

/// How long the header of every table is. (Section 5.2.6.)
const HEADER: u64 = 36;

/// The table at a real address, checked to be whole.
fn table_at(start: u64) -> Bytes {
    // The header gives the length of the whole table, four bytes in.
    let length = Bytes { start, length: HEADER }.number::<4>(4);
    let table = Bytes { start, length };
    if length < HEADER || !table.adds_to_zero() {
        damaged();
    }
    table
}

fn damaged() -> ! {
    panic!("This computer's firmware tables are damaged.");
}

/// A run of bytes in memory, by its real address.
struct Bytes {
    start: u64,
    length: u64,
}

impl Bytes {
    fn part(&self, start: u64, length: u64) -> Bytes {
        if start + length > self.length {
            damaged();
        }
        Bytes { start: self.start + start, length }
    }

    fn text(&self, start: u64, length: u64) -> &'static [u8] {
        let part = self.part(start, length);
        // Safety: the firmware's tables stay where they are for good.
        unsafe { core::slice::from_raw_parts(memory::at(part.start), part.length as usize) }
    }

    /// A number of `SIZE` bytes, lowest byte first.
    fn number<const SIZE: usize>(&self, start: u64) -> u64 {
        let mut bytes = [0; 8];
        bytes[..SIZE].copy_from_slice(self.text(start, SIZE as u64));
        u64::from_le_bytes(bytes)
    }

    /// Whether all the bytes add up to zero, which is how the firmware
    /// shows a table is whole. (Section 5.2.6.)
    fn adds_to_zero(&self) -> bool {
        self.text(0, self.length).iter().fold(0u8, |sum, byte| sum.wrapping_add(*byte)) == 0
    }
}
