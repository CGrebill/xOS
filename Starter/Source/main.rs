//! The starting piece of xOS.
//!
//! UEFI, the firmware a computer starts with, starts this program. It finds
//! the screen, reads the kernel from the drive it was itself started from,
//! puts the kernel in memory, tells UEFI that xOS is taking over, and hands
//! the computer to the kernel.
//!
//! It reads the drive and never writes to it.

#![no_std]
#![no_main]

#[path = "../../System/Kernel/Source/handover.rs"]
mod handover;
mod uefi;

use core::arch::asm;
use core::convert::Infallible;
use core::ffi::c_void;
use core::panic::PanicInfo;
use core::ptr;
use core::slice;

use handover::{Handover, Screen};
use uefi::{BootServices, Handle, PAGE, Status, SystemTable};

/// Where the kernel is on the drive, in the form UEFI takes a path: sixteen
/// bits to a character, folders parted by backslashes, and a zero to end.
static KERNEL_PATH: [u16; 12] = for_uefi("\\xOS\\Kernel");

/// How much memory the kernel is given as its stack, the working space every
/// running piece of code needs.
const STACK_PAGES: usize = 16;

/// How long a message stays on the screen before the computer is given back
/// to the firmware.
const TIME_TO_READ: usize = 10_000_000; // microseconds

type Reason = &'static str;

const DAMAGED: Reason = "The kernel's file is damaged.";
const TOO_MUCH_ASKED: Reason = "The kernel's file needs something the starting piece cannot do.";
const NO_MEMORY: Reason = "There is not enough memory.";

/// Where UEFI starts this program.
#[unsafe(no_mangle)]
pub extern "efiapi" fn efi_main(image: Handle, system_table: *const SystemTable) -> Status {
    // Safety: UEFI hands every program a true system table, and its
    // services stay in place until `leave_uefi` succeeds.
    let system_table = unsafe { &*system_table };
    let services = unsafe { &*system_table.boot_services };

    let Err(reason) = unsafe { start(image, services) };

    say(system_table, "xOS cannot start. ");
    say(system_table, reason);
    say(system_table, "\r\n");
    // Safety: a service of UEFI, called as the specification lays down.
    unsafe { (services.stall)(TIME_TO_READ) };
    Status::LOAD_ERROR
}

/// Does everything, in order. When all goes well this never comes back,
/// because the kernel has the computer.
unsafe fn start(image: Handle, services: &BootServices) -> Result<Infallible, Reason> {
    unsafe {
        let screen = find_screen(services)?;
        let file = read_kernel(image, services)?;
        let kernel = place_kernel(services, file)?;

        let stack = allocate(services, uefi::LOADER_DATA, STACK_PAGES)?;
        let top_of_stack = stack + (STACK_PAGES * PAGE) as u64;

        let handover = allocate(services, uefi::LOADER_DATA, 1)? as *mut Handover;
        handover.write(Handover { screen });

        leave_uefi(image, services)?;

        // From here the computer is xOS's. Interrupts are turned away until
        // the kernel is ready for them, the kernel is given its stack, and
        // it begins. It never returns.
        asm!(
            "cli",
            "mov rsp, {stack}",
            "call {kernel}",
            stack = in(reg) top_of_stack,
            kernel = in(reg) kernel,
            in("rdi") handover,
            options(noreturn),
        )
    }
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

/// Reads the whole of the kernel's file into memory.
unsafe fn read_kernel(image: Handle, services: &BootServices) -> Result<&'static [u8], Reason> {
    const NO_DRIVE: Reason = "The drive xOS was started from could not be read.";
    const NOT_READ: Reason = "The kernel's file could not be read.";

    unsafe {
        // Which drive was this program started from?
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

        let mut file = ptr::null_mut();
        let status = ((*top_folder).open)(
            top_folder,
            &mut file,
            KERNEL_PATH.as_ptr(),
            uefi::FILE_MODE_READ,
            0,
        );
        ((*top_folder).close)(top_folder);
        if !status.worked() {
            return Err("The kernel was not found at \\xOS\\Kernel on the drive xOS was started from.");
        }

        let contents = read_all(services, file);
        ((*file).close)(file);
        contents.ok_or(NOT_READ)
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
        let length = usize::try_from(length).ok()?;
        if !worked || length == 0 {
            return None;
        }

        let memory = allocate(services, uefi::LOADER_DATA, length.div_ceil(PAGE)).ok()?;
        let mut read = length;
        let status = ((*file).read)(file, &mut read, memory as *mut c_void);
        if !status.worked() || read != length {
            return None;
        }
        Some(slice::from_raw_parts(memory as *const u8, length))
    }
}

/// Puts the kernel in memory, ready to run, and says where it begins.
///
/// The kernel's file is in the form Rust's tools produce, called ELF. It
/// lists the pieces of the kernel and where each sits relative to the
/// others. The kernel is built to run wherever in memory it is put, so the
/// file also lists the places inside it that hold an address, each of which
/// has to be adjusted by where the kernel ended up.
unsafe fn place_kernel(services: &BootServices, file: &[u8]) -> Result<u64, Reason> {
    // The start of the file says what it is.
    const ELF: [u8; 4] = [0x7F, b'E', b'L', b'F'];
    const SIXTY_FOUR_BIT: u8 = 2;
    const LOW_BYTE_FIRST: u8 = 1;
    const RUNS_ANYWHERE: u16 = 3;
    const X86_64: u16 = 62;

    // The kinds of piece that matter.
    const TO_LOAD: u32 = 1;
    const NOTES_FOR_LOADING: u32 = 2;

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
    let lowest = lowest - lowest % PAGE as u64;
    let span = usize::try_from(highest - lowest).map_err(|_| NO_MEMORY)?;

    unsafe {
        let memory = allocate(services, uefi::LOADER_CODE, span.div_ceil(PAGE))?;
        ptr::write_bytes(memory as *mut u8, 0, span);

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
        // in memory.
        let moved_by = memory.wrapping_sub(lowest);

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

/// Tells UEFI that xOS is taking over. After this, UEFI's services are gone
/// and all of the computer's memory is xOS's to manage.
///
/// UEFI asks to be shown that the caller knows the current state of memory,
/// by a key that comes with its list of memory. Asking for the list can
/// itself change memory, so the key may be stale on the first try.
unsafe fn leave_uefi(image: Handle, services: &BootServices) -> Result<(), Reason> {
    const REFUSED: Reason = "The firmware would not hand over the computer.";

    unsafe {
        let mut size = 0;
        let mut key = 0;
        let mut size_of_entry = 0;
        let mut version = 0;

        // Asked with no room at all, UEFI says how much room its list needs.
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
        // Making room for the list makes the list longer, so make extra.
        let pages = size.div_ceil(PAGE) + 2;
        let list = allocate(services, uefi::LOADER_DATA, pages)? as *mut c_void;

        for _ in 0..4 {
            let mut size = pages * PAGE;
            let status = (services.get_memory_map)(
                &mut size,
                list,
                &mut key,
                &mut size_of_entry,
                &mut version,
            );
            if !status.worked() {
                return Err(REFUSED);
            }
            let status = (services.exit_boot_services)(image, key);
            if status.worked() {
                return Ok(());
            }
            if status != Status::INVALID_PARAMETER {
                break;
            }
        }
        Err(REFUSED)
    }
}

/// Asks UEFI for memory, by the page, and says where it is.
unsafe fn allocate(services: &BootServices, kind: u32, pages: usize) -> Result<u64, Reason> {
    let mut address = 0;
    // Safety: a service of UEFI, called as the specification lays down.
    let status = unsafe { (services.allocate_pages)(uefi::ANY_PAGES, kind, pages, &mut address) };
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

/// Rust requires every program to say what happens when it fails.
#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
