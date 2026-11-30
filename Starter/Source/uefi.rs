//! UEFI's tables, as far as the starting piece uses them.
//!
//! UEFI is the firmware a computer starts with. It offers its services as
//! tables of functions, and the UEFI Specification, version 2.10, lays down
//! the order of every entry in every table. These definitions are written
//! from that specification and follow its order exactly. The section a
//! definition comes from is named beside it.
//!
//! An entry the starting piece does not call is still listed, as `Unused`,
//! because the entries after it are found by counting past it.

// Most of what is listed here is never read, and is here to keep the order.
#![allow(dead_code)]

use core::ffi::c_void;

/// Stands for a function the starting piece does not call. Every entry in a
/// table is the same size, whatever function it is.
pub type Unused = usize;

/// UEFI's name for a thing it looks after, such as a drive or a program.
pub type Handle = *mut c_void;

/// How UEFI measures memory when handing it out.
pub const PAGE: usize = 4096;

/// What a UEFI function answers: whether it worked, and if not, why.
/// (Appendix D.)
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Status(pub usize);

impl Status {
    /// A failure has the highest bit set.
    const FAILURE: usize = 1 << (usize::BITS - 1);

    pub const SUCCESS: Status = Status(0);
    pub const LOAD_ERROR: Status = Status(Self::FAILURE | 1);
    pub const INVALID_PARAMETER: Status = Status(Self::FAILURE | 2);
    pub const BUFFER_TOO_SMALL: Status = Status(Self::FAILURE | 5);

    pub fn worked(self) -> bool {
        self == Self::SUCCESS
    }
}

/// The number by which UEFI knows each kind of service or table.
#[repr(C)]
#[derive(PartialEq, Eq)]
pub struct Guid(pub u32, pub u16, pub u16, pub [u8; 8]);

/// The start of every table. (Section 4.2.)
#[repr(C)]
pub struct TableHeader {
    pub signature: u64,
    pub revision: u32,
    pub header_size: u32,
    pub crc32: u32,
    pub reserved: u32,
}

/// The table every UEFI program is handed as it starts. (Section 4.3.)
#[repr(C)]
pub struct SystemTable {
    pub header: TableHeader,
    pub firmware_vendor: *const u16,
    pub firmware_revision: u32,
    pub console_in_handle: Handle,
    pub console_in: *mut c_void,
    pub console_out_handle: Handle,
    pub console_out: *mut TextOutput,
    pub standard_error_handle: Handle,
    pub standard_error: *mut TextOutput,
    pub runtime_services: *mut c_void,
    pub boot_services: *mut BootServices,
    pub number_of_table_entries: usize,
    pub configuration_table: *const ConfigurationTable,
}

/// One of the tables the firmware leaves for the operating system, known by
/// its number. (Section 4.6.)
#[repr(C)]
pub struct ConfigurationTable {
    pub vendor_guid: Guid,
    pub vendor_table: *mut c_void,
}

/// The number of the tables that list the processor's cores and the
/// computer's clocks, called ACPI. (Section 4.6, `EFI_ACPI_TABLE_GUID`.)
pub const ACPI_TABLES: Guid = Guid(
    0x8868E871,
    0xE4F1,
    0x11D3,
    [0xBC, 0x22, 0x00, 0x80, 0xC7, 0x3C, 0x88, 0x81],
);

/// The services UEFI offers until the operating system takes over.
/// (Section 4.4, with each function described in chapter 7.)
#[repr(C)]
pub struct BootServices {
    pub header: TableHeader,

    // Task priority services
    pub raise_tpl: Unused,
    pub restore_tpl: Unused,

    // Memory services
    pub allocate_pages: unsafe extern "efiapi" fn(
        allocate_type: u32,
        memory_type: u32,
        pages: usize,
        memory: *mut u64,
    ) -> Status,
    pub free_pages: Unused,
    pub get_memory_map: unsafe extern "efiapi" fn(
        memory_map_size: *mut usize,
        memory_map: *mut c_void,
        map_key: *mut usize,
        descriptor_size: *mut usize,
        descriptor_version: *mut u32,
    ) -> Status,
    pub allocate_pool: Unused,
    pub free_pool: Unused,

    // Event and timer services
    pub create_event: Unused,
    pub set_timer: Unused,
    pub wait_for_event: Unused,
    pub signal_event: Unused,
    pub close_event: Unused,
    pub check_event: Unused,

    // Protocol handler services
    pub install_protocol_interface: Unused,
    pub reinstall_protocol_interface: Unused,
    pub uninstall_protocol_interface: Unused,
    pub handle_protocol: unsafe extern "efiapi" fn(
        handle: Handle,
        protocol: *const Guid,
        interface: *mut *mut c_void,
    ) -> Status,
    pub reserved: Unused,
    pub register_protocol_notify: Unused,
    pub locate_handle: Unused,
    pub locate_device_path: Unused,
    pub install_configuration_table: Unused,

    // Image services
    pub load_image: Unused,
    pub start_image: Unused,
    pub exit: unsafe extern "efiapi" fn(
        image: Handle,
        status: Status,
        exit_data_size: usize,
        exit_data: *const u16,
    ) -> Status,
    pub unload_image: Unused,
    pub exit_boot_services: unsafe extern "efiapi" fn(image: Handle, map_key: usize) -> Status,

    // Miscellaneous services
    pub get_next_monotonic_count: Unused,
    pub stall: unsafe extern "efiapi" fn(microseconds: usize) -> Status,
    pub set_watchdog_timer: Unused,

    // Driver support services
    pub connect_controller: Unused,
    pub disconnect_controller: Unused,

    // Open and close protocol services
    pub open_protocol: Unused,
    pub close_protocol: Unused,
    pub open_protocol_information: Unused,

    // Library services
    pub protocols_per_handle: Unused,
    pub locate_handle_buffer: Unused,
    pub locate_protocol: unsafe extern "efiapi" fn(
        protocol: *const Guid,
        registration: *mut c_void,
        interface: *mut *mut c_void,
    ) -> Status,
    pub install_multiple_protocol_interfaces: Unused,
    pub uninstall_multiple_protocol_interfaces: Unused,

    // 32-bit CRC services
    pub calculate_crc32: Unused,

    // Miscellaneous services
    pub copy_mem: Unused,
    pub set_mem: Unused,
    pub create_event_ex: Unused,
}

/// For `allocate_pages`: let UEFI choose where the memory is, or have it
/// choose somewhere below the address it is given.
/// (Section 7.2.1, `AllocateAnyPages` and `AllocateMaxAddress`.)
pub const ANY_PAGES: u32 = 0;
pub const BELOW_AN_ADDRESS: u32 = 1;

/// For `allocate_pages`: what the memory is for. Memory marked as code may
/// be run; some firmware refuses to run anything else.
/// (Section 7.2.1, `EfiLoaderCode` and `EfiLoaderData`.)
pub const LOADER_CODE: u32 = 1;
pub const LOADER_DATA: u32 = 2;

/// One entry in UEFI's list of memory: a stretch of memory and what it is
/// used for. (Section 7.2.3.)
///
/// UEFI says how large an entry is when it gives the list, and that may be
/// larger than this, so the entries are found by that size and not by this
/// one.
#[repr(C)]
pub struct MemoryDescriptor {
    pub kind: u32,
    pub physical_start: u64,
    pub virtual_start: u64,
    pub number_of_pages: u64,
    pub attribute: u64,
}

/// What a stretch of memory is used for. Memory UEFI's own services used is
/// no longer needed once UEFI has been left, and unused memory never was.
/// (Section 7.2.1, `EfiBootServicesCode`, `EfiBootServicesData` and
/// `EfiConventionalMemory`.)
pub const BOOT_SERVICES_CODE: u32 = 3;
pub const BOOT_SERVICES_DATA: u32 = 4;
pub const UNUSED: u32 = 7;

/// UEFI's own way of writing text on the screen. (Section 12.4.)
#[repr(C)]
pub struct TextOutput {
    pub reset: Unused,
    pub output_string:
        unsafe extern "efiapi" fn(this: *mut TextOutput, string: *const u16) -> Status,
    pub test_string: Unused,
    pub query_mode: Unused,
    pub set_mode: Unused,
    pub set_attribute: Unused,
    pub clear_screen: Unused,
    pub set_cursor_position: Unused,
    pub enable_cursor: Unused,
    pub mode: *mut c_void,
}

/// What UEFI knows about a program it has started, including which drive
/// the program came from. (Section 9.1.)
#[repr(C)]
pub struct LoadedImage {
    pub revision: u32,
    pub parent_handle: Handle,
    pub system_table: *mut SystemTable,
    pub device_handle: Handle,
    pub file_path: *mut c_void,
    pub reserved: *mut c_void,
    pub load_options_size: u32,
    pub load_options: *mut c_void,
    pub image_base: *mut c_void,
    pub image_size: u64,
    pub image_code_type: u32,
    pub image_data_type: u32,
    pub unload: Unused,
}

pub const LOADED_IMAGE: Guid = Guid(
    0x5B1B31A1,
    0x9562,
    0x11D2,
    [0x8E, 0x3F, 0x00, 0xA0, 0xC9, 0x69, 0x72, 0x3B],
);

/// The basic picture: a screen that can be drawn on with no driver.
/// (Section 12.9.)
#[repr(C)]
pub struct GraphicsOutput {
    pub query_mode: Unused,
    pub set_mode: Unused,
    pub blt: Unused,
    pub mode: *mut GraphicsMode,
}

#[repr(C)]
pub struct GraphicsMode {
    pub max_mode: u32,
    pub mode: u32,
    pub info: *mut GraphicsModeInformation,
    pub size_of_info: usize,
    pub frame_buffer_base: u64,
    pub frame_buffer_size: usize,
}

#[repr(C)]
pub struct GraphicsModeInformation {
    pub version: u32,
    pub horizontal_resolution: u32,
    pub vertical_resolution: u32,
    pub pixel_format: u32,
    pub pixel_information: PixelBitmask,
    pub pixels_per_scan_line: u32,
}

#[repr(C)]
pub struct PixelBitmask {
    pub red_mask: u32,
    pub green_mask: u32,
    pub blue_mask: u32,
    pub reserved_mask: u32,
}

/// The two forms of dot the starting piece accepts. In both a dot is four
/// bytes, three of them its colours. The other forms are a dot laid out some
/// other way, and a screen that cannot be drawn on directly at all.
/// (Section 12.9, `PixelRedGreenBlueReserved8BitPerColor` and
/// `PixelBlueGreenRedReserved8BitPerColor`.)
pub const PIXEL_RED_GREEN_BLUE: u32 = 0;
pub const PIXEL_BLUE_GREEN_RED: u32 = 1;

pub const GRAPHICS_OUTPUT: Guid = Guid(
    0x9042A9DE,
    0x23DC,
    0x4A38,
    [0x96, 0xFB, 0x7A, 0xDE, 0xD0, 0x80, 0x51, 0x6A],
);

/// A drive whose files UEFI can read. (Section 13.4.)
#[repr(C)]
pub struct SimpleFileSystem {
    pub revision: u64,
    pub open_volume:
        unsafe extern "efiapi" fn(this: *mut SimpleFileSystem, root: *mut *mut File) -> Status,
}

// The page of the specification prints this number with a digit too many
// (0x0964e5b22). This is the number without the extra zero. It is one more
// than the number printed beside it for reading a drive in blocks.
pub const SIMPLE_FILE_SYSTEM: Guid = Guid(
    0x964E5B22,
    0x6459,
    0x11D2,
    [0x8E, 0x39, 0x00, 0xA0, 0xC9, 0x69, 0x72, 0x3B],
);

/// An open file or folder. (Section 13.5.)
#[repr(C)]
pub struct File {
    pub revision: u64,
    pub open: unsafe extern "efiapi" fn(
        this: *mut File,
        new_handle: *mut *mut File,
        file_name: *const u16,
        open_mode: u64,
        attributes: u64,
    ) -> Status,
    pub close: unsafe extern "efiapi" fn(this: *mut File) -> Status,
    pub delete: Unused,
    pub read: unsafe extern "efiapi" fn(
        this: *mut File,
        buffer_size: *mut usize,
        buffer: *mut c_void,
    ) -> Status,
    pub write: Unused,
    pub get_position: unsafe extern "efiapi" fn(this: *mut File, position: *mut u64) -> Status,
    pub set_position: unsafe extern "efiapi" fn(this: *mut File, position: u64) -> Status,
    pub get_info: Unused,
    pub set_info: Unused,
    pub flush: Unused,
    pub open_ex: Unused,
    pub read_ex: Unused,
    pub write_ex: Unused,
    pub flush_ex: Unused,
}

/// For `open`: open the file to read it, and for nothing else.
/// (Section 13.5, `EFI_FILE_MODE_READ`.)
pub const FILE_MODE_READ: u64 = 1;

/// For `set_position`: the end of the file. (Section 13.5.)
pub const END_OF_FILE: u64 = 0xFFFF_FFFF_FFFF_FFFF;
