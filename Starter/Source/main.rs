//! The starting piece of xOS.
//!
//! UEFI, the firmware a computer starts with, starts this program. It finds
//! the screen, reads the kernel from the drive it was itself started from,
//! puts the kernel in memory, makes the kernel's first map of memory, tells
//! UEFI that xOS is taking over, and hands the computer to the kernel.
//!
//! It reads the drive and never writes to it.

#![no_std]
#![no_main]

mod first_map;
#[path = "../../System/Kernel/Source/handover.rs"]
mod handover;
mod uefi;

use core::arch::asm;
use core::arch::x86_64::{__cpuid, __cpuid_count};
use core::convert::Infallible;
use core::ffi::c_void;
use core::panic::PanicInfo;
use core::ptr;
use core::slice;
use core::sync::atomic::{AtomicBool, AtomicPtr, Ordering};

use first_map::{FirstMap, for_kernel};
use handover::{Handover, KERNEL, PAGE, Screen, Stretch};
use uefi::{BootServices, Handle, Status, SystemTable};

/// Where the kernel is on the drive, in the form UEFI takes a path: sixteen
/// bits to a character, folders parted by backslashes, and a zero to end.
static KERNEL_PATH: [u16; 12] = for_uefi("\\xOS\\Kernel");

/// Where the test file is on the drive, when there is one. It names a test
/// for the kernel to make of itself.
static TEST_PATH: [u16; 10] = for_uefi("\\xOS\\Test");

/// Where the First Programs file is on the drive, when there is one. It
/// holds the programs the kernel starts with.
static FIRST_PROGRAMS_PATH: [u16; 20] = for_uefi("\\xOS\\First Programs");

/// How much memory the kernel is given as its stack, the working space every
/// running piece of code needs.
const STACK_PAGES: u64 = 16;

/// How much memory is set aside for the list of unused memory.
const LIST_PAGES: u64 = 4;

/// How long a message stays on the screen before the computer is given back
/// to the firmware.
const TIME_TO_READ: usize = 10_000_000; // microseconds

const MEGABYTE: u64 = 1 << 20;
const FOUR_GIGABYTES: u64 = 4 << 30;

type Reason = &'static str;

/// What UEFI handed this program as it started, kept for the one case in
/// which nothing else is at hand: this program's own code failing. Once
/// UEFI has been left, its services are gone, and that is noted too.
static SYSTEM_TABLE: AtomicPtr<SystemTable> = AtomicPtr::new(ptr::null_mut());
static IMAGE: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static UEFI_HAS_BEEN_LEFT: AtomicBool = AtomicBool::new(false);

const DAMAGED: Reason = "The kernel's file is damaged.";
const TOO_MUCH_ASKED: Reason = "The kernel's file needs something the starting piece cannot do.";
const NO_MEMORY: Reason = "There is not enough memory.";

/// Where UEFI starts this program.
#[unsafe(no_mangle)]
pub extern "efiapi" fn efi_main(image: Handle, system_table: *const SystemTable) -> Status {
    // Safety: UEFI hands every program a true system table, and its
    // services stay in place until `leave_uefi` succeeds.
    IMAGE.store(image, Ordering::Release);
    SYSTEM_TABLE.store(system_table as *mut SystemTable, Ordering::Release);
    let system_table = unsafe { &*system_table };
    let services = unsafe { &*system_table.boot_services };

    let Err(reason) = unsafe { start(image, system_table, services) };

    say(system_table, "xOS cannot start. ");
    say(system_table, reason);
    say(system_table, "\r\n");
    // Safety: a service of UEFI, called as the specification lays down.
    unsafe { (services.stall)(TIME_TO_READ) };
    Status::LOAD_ERROR
}

/// Does everything, in order. When all goes well this never comes back,
/// because the kernel has the computer.
unsafe fn start(
    image: Handle,
    system_table: &SystemTable,
    services: &BootServices,
) -> Result<Infallible, Reason> {
    unsafe {
        // xOS is built for one kind of processor, and uses what that kind
        // has from its first instruction. On any other, it is better to say
        // so than to stop without a word a moment later.
        if !processor_is_new_enough() {
            return Err("This computer's processor is too old for xOS.");
        }

        let screen = find_screen(services)?;

        let drive = open_drive(image, services)?;
        let kernel_file = read_file(services, drive, &KERNEL_PATH);
        let test_file = read_file(services, drive, &TEST_PATH);
        let first_programs = match read_file(services, drive, &FIRST_PROGRAMS_PATH) {
            Read::All(file) => file,
            Read::NotThere => &[],
            Read::Failed => {
                ((*drive).close)(drive);
                return Err("The First Programs file could not be read.");
            }
        };
        ((*drive).close)(drive);
        let kernel_file = match kernel_file {
            Read::All(file) => file,
            Read::NotThere => {
                return Err("The kernel was not found at \\xOS\\Kernel on the drive xOS was started from.");
            }
            Read::Failed => return Err("The kernel's file could not be read."),
        };

        // The first map: all of memory, the screen, and the kernel.
        let list = ListOfMemory::make_room(services)?;
        let mut map = FirstMap::new(services)?;
        map.show_memory(0, list.end_of_memory(services)?)?;
        map.show_memory(
            screen.address,
            screen.address + screen.row_length as u64 * screen.height as u64 * 4,
        )?;
        let kernel = place_kernel(services, &mut map, kernel_file)?;

        let stack = allocate(services, STACK_PAGES)?;
        let top_of_stack = stack + STACK_PAGES * PAGE;
        let free_memory = allocate(services, LIST_PAGES)? as *mut Stretch;
        let handover = allocate(services, 1)? as *mut Handover;

        let mut test = [0; 32];
        let mut test_length = 0;
        if let Read::All(file) = test_file {
            for &byte in file.trim_ascii().iter().take(test.len()) {
                test[test_length] = byte;
                test_length += 1;
            }
        }

        let entries = leave_uefi(image, services, &list)?;

        // From here the computer is xOS's, and no more memory can be asked
        // for. What is left is to tell the kernel what it has been given.
        let (free_memory_count, low_page) = list_free_memory(entries, free_memory);
        handover.write(Handover {
            screen,
            free_memory: free_memory as u64,
            free_memory_count,
            low_page,
            firmware_tables: find_firmware_tables(system_table),
            test,
            test_length: test_length as u64,
            first_programs: first_programs.as_ptr() as u64,
            first_programs_length: first_programs.len() as u64,
        });

        // Interrupts are turned away until the kernel is ready for them. The
        // processor is told to honour what the map says may not be run and
        // may not be changed, and its vector registers are switched on,
        // because the kernel is built to use them. Then the map is
        // switched, the kernel is given its stack, and it begins. It never
        // returns.
        asm!(
            "cli",
            // In register 0xC0000080, bit 11 lets the map say what may not
            // be run.
            "mov ecx, 0xC0000080",
            "rdmsr",
            "or eax, 0x800",
            "wrmsr",
            // In cr0, bit 16 holds the kernel itself to what the map says
            // may not be changed. Bit 2 is cleared and bits 1 and 5 set,
            // which is what the processor asks before its registers for
            // fractions and vectors are used.
            "mov rax, cr0",
            "and rax, -5",
            "or rax, 0x10022",
            "mov cr0, rax",
            // In cr4, bits 9, 10 and 18 switch those registers on. Bit 5
            // allows the kind of map 64-bit code uses, and bit 6 has the
            // processor report a fault in the hardware. The register is
            // given exactly these and nothing the firmware happened to
            // leave, so that every core has the same: the kernel gives the
            // cores it starts this same number.
            "mov eax, 0x40660",
            "mov cr4, rax",
            // The first three bits of the register xcr0 say which of them
            // are in use: those for fractions, and both halves of those
            // for vectors.
            "xor ecx, ecx",
            "xor edx, edx",
            "mov eax, 7",
            "xsetbv",
            "mov cr3, r8",
            "mov rsp, r9",
            "call r10",
            in("r8") map.address(),
            in("r9") for_kernel(top_of_stack),
            in("r10") kernel,
            in("rdi") for_kernel(handover as u64),
            options(noreturn),
        )
    }
}

/// Whether the processor is an x86-64-v3 one: whether it has everything that
/// level adds to the plainest x86-64 processor. The processor says what it
/// has when asked with the instruction `cpuid`, a bit for each thing.
fn processor_is_new_enough() -> bool {
    let has = |value: u32, bits: &[u32]| bits.iter().all(|bit| value & 1 << bit != 0);

    // What level 2 adds, and most of level 3: SSE3, SSSE3, FMA, CMPXCHG16B,
    // SSE4.1, SSE4.2, MOVBE, POPCNT, XSAVE, AVX and F16C.
    let first = __cpuid(1);
    if !has(first.ecx, &[0, 9, 12, 13, 19, 20, 22, 23, 26, 28, 29]) {
        return false;
    }
    // BMI1, AVX2 and BMI2 are listed further on, where the processor has
    // that much to list.
    if __cpuid(0).eax < 7 || !has(__cpuid_count(7, 0).ebx, &[3, 5, 8]) {
        return false;
    }
    // LAHF in 64-bit code, and LZCNT, are in a list of their own.
    __cpuid(0x8000_0000).eax >= 0x8000_0001 && has(__cpuid(0x8000_0001).ecx, &[0, 5])
}

/// Asks UEFI for the basic picture.
unsafe fn find_screen(services: &BootServices) -> Result<Screen, Reason> {
    unsafe {
        let mut found = ptr::null_mut();
        let status = (services.locate_protocol)(&uefi::GRAPHICS_OUTPUT, ptr::null_mut(), &mut found);
        if !status.worked() {
            return Err("This computer's firmware offers no screen to draw on.");
        }
        let graphics = &*(found as *const uefi::GraphicsOutput);
        let mode = &*graphics.mode;
        let information = &*mode.info;

        let format = information.pixel_format;
        if format != uefi::PIXEL_RED_GREEN_BLUE && format != uefi::PIXEL_BLUE_GREEN_RED {
            return Err("This computer's screen cannot be drawn on in the way xOS draws.");
        }
        Ok(Screen {
            address: mode.frame_buffer_base,
            width: information.horizontal_resolution,
            height: information.vertical_resolution,
            row_length: information.pixels_per_scan_line,
        })
    }
}

/// Finds where the firmware's tables begin, or zero if it has none.
fn find_firmware_tables(system_table: &SystemTable) -> u64 {
    for index in 0..system_table.number_of_table_entries {
        // Safety: the system table says how many of these there are.
        let table = unsafe { &*system_table.configuration_table.add(index) };
        if table.vendor_guid == uefi::ACPI_TABLES {
            return table.vendor_table as u64;
        }
    }
    0
}

/// Opens the top folder of the drive this program was started from. The
/// caller closes it.
unsafe fn open_drive(image: Handle, services: &BootServices) -> Result<*mut uefi::File, Reason> {
    const NO_DRIVE: Reason = "The drive xOS was started from could not be read.";

    unsafe {
        let mut found = ptr::null_mut();
        let status = (services.handle_protocol)(image, &uefi::LOADED_IMAGE, &mut found);
        if !status.worked() {
            return Err(NO_DRIVE);
        }
        let drive = (*(found as *const uefi::LoadedImage)).device_handle;

        let status = (services.handle_protocol)(drive, &uefi::SIMPLE_FILE_SYSTEM, &mut found);
        if !status.worked() {
            return Err(NO_DRIVE);
        }
        let file_system = found as *mut uefi::SimpleFileSystem;

        let mut top_folder = ptr::null_mut();
        let status = ((*file_system).open_volume)(file_system, &mut top_folder);
        if !status.worked() {
            return Err(NO_DRIVE);
        }
        Ok(top_folder)
    }
}

/// What came of reading a file.
enum Read {
    All(&'static [u8]),
    NotThere,
    Failed,
}

/// Reads the whole of a file on the drive into memory.
unsafe fn read_file(services: &BootServices, drive: *mut uefi::File, path: &[u16]) -> Read {
    unsafe {
        let mut file = ptr::null_mut();
        let status = ((*drive).open)(drive, &mut file, path.as_ptr(), uefi::FILE_MODE_READ, 0);
        if !status.worked() {
            return Read::NotThere;
        }
        let contents = read_all(services, file);
        ((*file).close)(file);
        match contents {
            Some(contents) => Read::All(contents),
            None => Read::Failed,
        }
    }
}

/// Reads an open file from its first byte to its last. `None` means the
/// file could not be read; the caller closes it either way.
unsafe fn read_all(services: &BootServices, file: *mut uefi::File) -> Option<&'static [u8]> {
    unsafe {
        // The length of a file is where its end is.
        let mut length = 0;
        let worked = ((*file).set_position)(file, uefi::END_OF_FILE).worked()
            && ((*file).get_position)(file, &mut length).worked()
            && ((*file).set_position)(file, 0).worked();
        if !worked || length == 0 {
            return None;
        }

        let memory = allocate(services, length.div_ceil(PAGE)).ok()?;
        let mut read = usize::try_from(length).ok()?;
        let status = ((*file).read)(file, &mut read, memory as *mut c_void);
        if !status.worked() || read as u64 != length {
            return None;
        }
        Some(slice::from_raw_parts(memory as *const u8, read))
    }
}

/// Puts the kernel in memory and in the map, ready to run, and says where
/// it begins.
///
/// The kernel's file is in the form Rust's tools produce, called ELF. It
/// lists the pieces of the kernel, where each sits relative to the others,
/// and what each may be used for. The kernel is built to run wherever it is
/// put, so the file also lists the places inside it that hold an address,
/// each of which has to be adjusted by where the kernel ended up.
unsafe fn place_kernel(
    services: &BootServices,
    map: &mut FirstMap,
    file: &[u8],
) -> Result<u64, Reason> {
    // The start of the file says what it is.
    const ELF: [u8; 4] = [0x7F, b'E', b'L', b'F'];
    const SIXTY_FOUR_BIT: u8 = 2;
    const LOW_BYTE_FIRST: u8 = 1;
    const RUNS_ANYWHERE: u16 = 3;
    const X86_64: u16 = 62;

    // The kinds of piece that matter.
    const TO_LOAD: u32 = 1;
    const NOTES_FOR_LOADING: u32 = 2;

    // What a piece may be used for.
    const MAY_BE_RUN: u32 = 1;
    const MAY_BE_CHANGED: u32 = 2;

    if file.get(0..4) != Some(&ELF[..])
        || byte(file, 4)? != SIXTY_FOUR_BIT
        || byte(file, 5)? != LOW_BYTE_FIRST
        || number::<2>(file, 18)? as u16 != X86_64
    {
        return Err(DAMAGED);
    }
    if number::<2>(file, 16)? as u16 != RUNS_ANYWHERE {
        return Err(TOO_MUCH_ASKED);
    }
    let beginning = number::<8>(file, 24)?;
    let list_of_pieces = number::<8>(file, 32)?;
    let size_of_entry = number::<2>(file, 54)?;
    let count_of_pieces = number::<2>(file, 56)?;

    // One entry of the list, by its place in the list.
    let piece = |index: u64| -> Result<Piece, Reason> {
        let entry = index
            .checked_mul(size_of_entry)
            .and_then(|offset| offset.checked_add(list_of_pieces))
            .ok_or(DAMAGED)?;
        Ok(Piece {
            kind: number::<4>(file, entry)? as u32,
            uses: number::<4>(file, entry + 4)? as u32,
            place_in_file: number::<8>(file, entry + 8)?,
            address: number::<8>(file, entry + 16)?,
            size_in_file: number::<8>(file, entry + 32)?,
            size_in_memory: number::<8>(file, entry + 40)?,
        })
    };

    // How much memory do the pieces span, from the lowest to the highest?
    let mut lowest = u64::MAX;
    let mut highest = 0;
    for index in 0..count_of_pieces {
        let piece = piece(index)?;
        if piece.kind == TO_LOAD {
            let end = piece.address.checked_add(piece.size_in_memory).ok_or(DAMAGED)?;
            lowest = lowest.min(piece.address);
            highest = highest.max(end);
        }
    }
    if lowest >= highest {
        return Err(DAMAGED);
    }
    let lowest = lowest - lowest % PAGE;
    let span = highest - lowest;
    // The kernel has the top two gigabytes of all addresses to sit in.
    if span > 2 << 30 {
        return Err(TOO_MUCH_ASKED);
    }

    unsafe {
        let memory = allocate(services, span.div_ceil(PAGE))?;
        ptr::write_bytes(memory as *mut u8, 0, span as usize);

        // An address in the file, checked to lie wholly inside the kernel,
        // becomes a place in memory.
        let place = |address: u64, size: u64| -> Result<*mut u8, Reason> {
            let end = address.checked_add(size).ok_or(DAMAGED)?;
            if address < lowest || end > highest {
                return Err(DAMAGED);
            }
            Ok((memory + (address - lowest)) as *mut u8)
        };
        // What has to be added to an address in the file to get the address
        // the kernel runs at.
        let moved_by = KERNEL.wrapping_sub(lowest);

        let mut notes = None;
        for index in 0..count_of_pieces {
            let piece = piece(index)?;
            if piece.kind == TO_LOAD {
                if piece.size_in_file > piece.size_in_memory {
                    return Err(DAMAGED);
                }
                let from = part(file, piece.place_in_file, piece.size_in_file)?;
                let to = place(piece.address, piece.size_in_file)?;
                ptr::copy_nonoverlapping(from.as_ptr(), to, from.len());

                // Each page the piece touches goes in the map, allowed what
                // the piece is allowed.
                let mut page = piece.address - piece.address % PAGE;
                while page < piece.address + piece.size_in_memory {
                    map.show_page(
                        page.wrapping_add(moved_by),
                        memory + (page - lowest),
                        piece.uses & MAY_BE_CHANGED != 0,
                        piece.uses & MAY_BE_RUN != 0,
                    )?;
                    page += PAGE;
                }
            } else if piece.kind == NOTES_FOR_LOADING {
                notes = Some(part(file, piece.place_in_file, piece.size_in_file)?);
            }
        }

        if let Some(notes) = notes {
            adjust_addresses(notes, moved_by, &place)?;
        }

        // The kernel has to begin inside itself.
        place(beginning, 1)?;
        Ok(beginning.wrapping_add(moved_by))
    }
}

/// One entry in the kernel file's list of pieces.
struct Piece {
    kind: u32,
    uses: u32,
    place_in_file: u64,
    address: u64,
    size_in_file: u64,
    size_in_memory: u64,
}

/// Adjusts every place in the kernel that holds an address.
///
/// `notes` is the part of the file that says where the list of such places
/// is. There is one way of listing them that the starting piece knows, and
/// one kind of adjustment: add where the kernel was put. Anything else is
/// refused.
unsafe fn adjust_addresses(
    notes: &[u8],
    moved_by: u64,
    place: &dyn Fn(u64, u64) -> Result<*mut u8, Reason>,
) -> Result<(), Reason> {
    // The notes this function acts on.
    const END: u64 = 0;
    const LIST: u64 = 7;
    const SIZE_OF_LIST: u64 = 8;
    const SIZE_OF_ENTRY: u64 = 9;
    // Notes that ask for something the starting piece does not do: another
    // file to be loaded with the kernel, or addresses listed in another way.
    const REFUSED: [u64; 8] = [1, 2, 17, 18, 19, 23, 35, 36];

    // The one kind of adjustment.
    const ADD_WHERE_IT_WAS_PUT: u64 = 8;

    let mut list = None;
    let mut size_of_list = 0;
    let mut size_of_entry = 0;
    let mut at = 0;
    loop {
        let note = number::<8>(notes, at)?;
        let value = number::<8>(notes, at + 8)?;
        match note {
            END => break,
            LIST => list = Some(value),
            SIZE_OF_LIST => size_of_list = value,
            SIZE_OF_ENTRY => size_of_entry = value,
            _ if REFUSED.contains(&note) => return Err(TOO_MUCH_ASKED),
            _ => {}
        }
        at += 16;
    }

    let Some(list) = list else {
        return Ok(());
    };
    if size_of_entry != 24 {
        return Err(TOO_MUCH_ASKED);
    }
    for index in 0..size_of_list / size_of_entry {
        unsafe {
            let entry = place(list + index * size_of_entry, size_of_entry)?;
            let address = (entry as *const u64).read_unaligned();
            let kind = (entry.add(8) as *const u64).read_unaligned() & 0xFFFF_FFFF;
            let add = (entry.add(16) as *const u64).read_unaligned();
            if kind != ADD_WHERE_IT_WAS_PUT {
                return Err(TOO_MUCH_ASKED);
            }
            let target = place(address, 8)? as *mut u64;
            target.write_unaligned(add.wrapping_add(moved_by));
        }
    }
    Ok(())
}

/// Room for UEFI's list of memory, which says what every stretch of the
/// computer's memory is used for.
struct ListOfMemory {
    room: *mut u8,
    size_of_room: usize,
}

/// UEFI's list of memory as it stood when it was last asked for.
struct Entries {
    first: *const u8,
    size_of_list: usize,
    size_of_entry: usize,
    /// UEFI asks to be shown this, to prove that the caller knows the
    /// current state of memory.
    key: usize,
}

impl Iterator for Entries {
    type Item = &'static uefi::MemoryDescriptor;

    fn next(&mut self) -> Option<Self::Item> {
        if self.size_of_entry == 0 || self.size_of_list < self.size_of_entry {
            return None;
        }
        // Safety: UEFI wrote this many entries of this size.
        let entry = unsafe { &*(self.first as *const uefi::MemoryDescriptor) };
        self.first = unsafe { self.first.add(self.size_of_entry) };
        self.size_of_list -= self.size_of_entry;
        Some(entry)
    }
}

impl ListOfMemory {
    unsafe fn make_room(services: &BootServices) -> Result<Self, Reason> {
        unsafe {
            let mut size = 0;
            let mut key = 0;
            let mut size_of_entry = 0;
            let mut version = 0;
            // Asked with no room at all, UEFI says how much room its list
            // needs.
            let status = (services.get_memory_map)(
                &mut size,
                ptr::null_mut(),
                &mut key,
                &mut size_of_entry,
                &mut version,
            );
            if status != Status::BUFFER_TOO_SMALL {
                return Err(REFUSED);
            }
            // Everything the starting piece asks for after this makes the
            // list longer, so there is room to spare.
            let pages = (size as u64).div_ceil(PAGE) + 4;
            Ok(Self {
                room: allocate(services, pages)? as *mut u8,
                size_of_room: (pages * PAGE) as usize,
            })
        }
    }

    unsafe fn read(&self, services: &BootServices) -> Result<Entries, Reason> {
        let mut size_of_list = self.size_of_room;
        let mut key = 0;
        let mut size_of_entry = 0;
        let mut version = 0;
        let status = unsafe {
            (services.get_memory_map)(
                &mut size_of_list,
                self.room as *mut c_void,
                &mut key,
                &mut size_of_entry,
                &mut version,
            )
        };
        if !status.worked() {
            return Err(REFUSED);
        }
        Ok(Entries { first: self.room, size_of_list, size_of_entry, key })
    }

    /// Where the computer's memory ends. Stretches that are not memory at
    /// all, but other hardware reached by address, are left out; the first
    /// four gigabytes always count, because the hardware the kernel needs
    /// first is reached there.
    unsafe fn end_of_memory(&self, services: &BootServices) -> Result<u64, Reason> {
        const NOT_MEMORY: [u32; 5] = [0, 8, 11, 12, 13];

        let mut end = FOUR_GIGABYTES;
        for entry in unsafe { self.read(services)? } {
            if !NOT_MEMORY.contains(&entry.kind) {
                end = end.max(entry.physical_start + entry.number_of_pages * PAGE);
            }
        }
        Ok(end)
    }
}

const REFUSED: Reason = "The firmware would not hand over the computer.";

/// Tells UEFI that xOS is taking over. After this, UEFI's services are gone
/// and all of the computer's memory is xOS's to manage. Gives back UEFI's
/// list of memory as it stood at that moment.
///
/// Asking for the list can itself change memory, so the key may be stale on
/// the first try.
unsafe fn leave_uefi(
    image: Handle,
    services: &BootServices,
    list: &ListOfMemory,
) -> Result<Entries, Reason> {
    unsafe {
        for _ in 0..4 {
            let entries = list.read(services)?;
            let status = (services.exit_boot_services)(image, entries.key);
            if status.worked() {
                UEFI_HAS_BEEN_LEFT.store(true, Ordering::Release);
                return Ok(entries);
            }
            if status != Status::INVALID_PARAMETER {
                break;
            }
        }
        Err(REFUSED)
    }
}

/// Writes the kernel's list of unused memory, and picks a page of memory
/// below the first megabyte for starting cores in. Says how long the list
/// is and where the page is, or zero for the page if there is none.
///
/// Only memory that UEFI itself never used goes on the list. The first
/// megabyte is left off it: old hardware has claims on parts of it.
unsafe fn list_free_memory(entries: Entries, list: *mut Stretch) -> (u64, u64) {
    let room = LIST_PAGES * PAGE / size_of::<Stretch>() as u64;
    let mut count = 0;
    // The page for starting cores: unused memory for preference, and
    // otherwise memory that UEFI's own services used and no longer need.
    let mut low_page = 0;
    let mut low_page_was_unused = false;

    for entry in entries {
        let start = entry.physical_start;
        let end = start + entry.number_of_pages * PAGE;
        let unused = entry.kind == uefi::UNUSED;
        let was_uefi = entry.kind == uefi::BOOT_SERVICES_CODE || entry.kind == uefi::BOOT_SERVICES_DATA;

        if unused && end > MEGABYTE && count < room {
            let start = start.max(MEGABYTE);
            unsafe { list.add(count as usize).write(Stretch { start, pages: (end - start) / PAGE }) };
            count += 1;
        }

        // The page at address zero is never used, so that an address of
        // zero can always mean "nothing".
        let page = start.max(PAGE);
        if (unused || was_uefi) && page + PAGE <= end.min(MEGABYTE) && (low_page == 0 || unused && !low_page_was_unused) {
            low_page = page;
            low_page_was_unused = unused;
        }
    }
    (count, low_page)
}

/// Asks UEFI for memory, by the page, and says where it is.
unsafe fn allocate(services: &BootServices, pages: u64) -> Result<u64, Reason> {
    let mut address = 0;
    // Safety: a service of UEFI, called as the specification lays down.
    let status = unsafe {
        (services.allocate_pages)(uefi::ANY_PAGES, uefi::LOADER_DATA, pages as usize, &mut address)
    };
    if status.worked() { Ok(address) } else { Err(NO_MEMORY) }
}

/// A stretch of a file, or the reason that the file is damaged if the
/// stretch runs past its end.
fn part(file: &[u8], start: u64, size: u64) -> Result<&[u8], Reason> {
    let start = usize::try_from(start).map_err(|_| DAMAGED)?;
    let size = usize::try_from(size).map_err(|_| DAMAGED)?;
    let end = start.checked_add(size).ok_or(DAMAGED)?;
    file.get(start..end).ok_or(DAMAGED)
}

fn byte(file: &[u8], at: u64) -> Result<u8, Reason> {
    Ok(part(file, at, 1)?[0])
}

/// A number of `SIZE` bytes in a file, lowest byte first.
fn number<const SIZE: usize>(file: &[u8], at: u64) -> Result<u64, Reason> {
    let mut bytes = [0; 8];
    bytes[..SIZE].copy_from_slice(part(file, at, SIZE as u64)?);
    Ok(u64::from_le_bytes(bytes))
}

/// Writes a message on the screen through UEFI. This works only while
/// UEFI's services are still there.
fn say(system_table: &SystemTable, message: &str) {
    let console = system_table.console_out;
    if console.is_null() {
        return;
    }
    // UEFI takes text sixteen bits to a character with a zero to end, so
    // the message is passed on a stretch at a time.
    let mut stretch = [0u16; 64];
    let mut used = 0;
    for character in message.encode_utf16() {
        stretch[used] = character;
        used += 1;
        if used == stretch.len() - 1 {
            // Safety: a service of UEFI, called as the specification lays
            // down, with text that ends in a zero.
            unsafe { ((*console).output_string)(console, stretch.as_ptr()) };
            stretch = [0; 64];
            used = 0;
        }
    }
    // Safety: as above.
    unsafe { ((*console).output_string)(console, stretch.as_ptr()) };
}

/// Text in the form UEFI takes it, made while xOS is being built.
const fn for_uefi<const SIZE: usize>(text: &str) -> [u16; SIZE] {
    let text = text.as_bytes();
    assert!(text.len() + 1 == SIZE, "SIZE is the length of the text and one more");
    let mut result = [0; SIZE];
    let mut index = 0;
    while index < text.len() {
        assert!(text[index] < 128, "only plain characters are handled");
        result[index] = text[index] as u16;
        index += 1;
    }
    result
}

/// Rust requires every program to say what happens when it fails. If this
/// program's own code fails while UEFI's services are still there, it says
/// so, leaves that up for as long as any other message, and gives the
/// computer back to the firmware. Once UEFI has been left there is no means
/// left to say anything, and it can only stop.
#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    let system_table = SYSTEM_TABLE.load(Ordering::Acquire);
    if !system_table.is_null() && !UEFI_HAS_BEEN_LEFT.load(Ordering::Acquire) {
        // Safety: UEFI handed over a true system table, and its services
        // stay in place until UEFI has been left.
        unsafe {
            let system_table = &*system_table;
            say(system_table, "xOS cannot start. The starting piece failed.\r\n");
            let services = &*system_table.boot_services;
            (services.stall)(TIME_TO_READ);
            (services.exit)(IMAGE.load(Ordering::Acquire), Status::LOAD_ERROR, 0, ptr::null());
        }
    }
    loop {
        core::hint::spin_loop();
    }
}
