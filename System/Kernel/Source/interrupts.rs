//! Where the processor goes on a fault or an interrupt.
//!
//! A fault is the processor refusing to go on: the code in front of it
//! divided by zero, or reached for memory that is not there. An interrupt is
//! hardware asking for attention, such as a timer that has run out. For
//! both, the processor stops what it is doing and goes to a place the kernel
//! has named in a table. This file makes those tables and is where the
//! processor arrives.
//!
//! It also speaks to the interrupt controller, the part of each core that
//! receives interrupts and can send them to other cores.

use core::arch::{asm, global_asm};
use core::sync::atomic::{AtomicU64, Ordering};

use crate::{failure, memory, time};

/// The number the kernel gives each core's timer, and the number an
/// interrupt has when the controller raised it by mistake. The numbers
/// below 32 are the processor's own, for faults.
pub const TIMER: u64 = 32;
const BY_MISTAKE: u64 = 255;

/// The fault the processor raises when memory that was reached for is not
/// in the map, and three that cannot be trusted to an ordinary stack: an
/// interrupt that cannot be turned away, a second fault during a first, and
/// a fault in the hardware itself.
pub const NOT_IN_THE_MAP: u64 = 14;
pub const CANNOT_BE_TURNED_AWAY: u64 = 2;
const SECOND_FAULT: u64 = 8;
const HARDWARE_FAULT: u64 = 18;

/// The kernel's code and data, as the processor's table of segments numbers
/// them, and after them that table's entry for the stacks below.
const CODE: u16 = 0x08;
const DATA: u16 = 0x10;
const STACKS: u16 = 0x18;

/// What the processor was doing when it was stopped, as the code at the
/// foot of this file leaves it on the stack.
#[repr(C)]
pub struct Stopped {
    pub r15: u64,
    pub r14: u64,
    pub r13: u64,
    pub r12: u64,
    pub r11: u64,
    pub r10: u64,
    pub r9: u64,
    pub r8: u64,
    pub rbp: u64,
    pub rdi: u64,
    pub rsi: u64,
    pub rdx: u64,
    pub rcx: u64,
    pub rbx: u64,
    pub rax: u64,
    /// Which fault or interrupt this is.
    pub number: u64,
    /// More about a fault, for the faults that have more to say.
    pub detail: u64,
    /// The instruction the processor was at.
    pub instruction: u64,
    pub code_segment: u64,
    pub flags: u64,
    pub stack: u64,
    pub stack_segment: u64,
}

/// The tables each core has for itself.
#[repr(C)]
pub struct Tables {
    /// The table of segments. The processor insists on one. The kernel's
    /// entries cover all of memory, so it serves only to say that the code
    /// is the kernel's and to lead to the table of stacks.
    segments: [u64; 5],
    stacks: Stacks,
}

/// The table of stacks. It names a stack for the processor to switch to
/// for the faults that cannot be trusted to whatever stack was in use.
#[repr(C, packed)]
struct Stacks {
    reserved_0: u32,
    for_less_trusted_code: [u64; 3],
    reserved_1: u64,
    for_faults: [u64; 7],
    reserved_2: u64,
    reserved_3: u16,
    ports: u16,
}

impl Tables {
    pub const fn new() -> Self {
        Self {
            segments: [0; 5],
            stacks: Stacks {
                reserved_0: 0,
                for_less_trusted_code: [0; 3],
                reserved_1: 0,
                for_faults: [0; 7],
                reserved_2: 0,
                reserved_3: 0,
                ports: size_of::<Stacks>() as u16,
            },
        }
    }
}

/// One entry in the table of where to go.
#[repr(C)]
#[derive(Clone, Copy)]
struct WhereToGo {
    address_low: u16,
    segment: u16,
    stack: u8,
    kind: u8,
    address_middle: u16,
    address_high: u32,
    reserved: u32,
}

/// The table of where to go, one entry for each number a fault or an
/// interrupt can have. Every core uses this one table.
static mut WHERE_TO_GO: [WhereToGo; 256] = [WhereToGo {
    address_low: 0,
    segment: 0,
    stack: 0,
    kind: 0,
    address_middle: 0,
    address_high: 0,
    reserved: 0,
}; 256];

/// What the processor is given to find a table: its size, less one, and
/// its address.
#[repr(C, packed)]
struct TableAt {
    size: u16,
    address: u64,
}

unsafe extern "C" {
    /// The addresses of the pieces of code at the foot of this file: one
    /// for each of the numbers 0 to 32, then one for `BY_MISTAKE`.
    static interrupt_arrivals: [u64; 34];
}

/// Fills in the table of where to go. Done once, by the first core.
///
/// # Safety
///
/// No other core may be running yet.
pub unsafe fn begin() {
    let fill = |number: u64, arrival: u64| {
        // The three faults that cannot trust the stack in use switch to the
        // first stack in the table of stacks.
        let own_stack = matches!(number, CANNOT_BE_TURNED_AWAY | SECOND_FAULT | HARDWARE_FAULT);
        let entry = WhereToGo {
            address_low: arrival as u16,
            segment: CODE,
            stack: own_stack as u8,
            // Present, for the kernel only, and with interrupts turned away
            // on arrival.
            kind: 0x8E,
            address_middle: (arrival >> 16) as u16,
            address_high: (arrival >> 32) as u32,
            reserved: 0,
        };
        // Safety: the caller promises nothing else is looking.
        unsafe { (&raw mut WHERE_TO_GO[number as usize]).write(entry) };
    };
    // Safety: the code at the foot of this file provides the list.
    let arrivals = unsafe { &*&raw const interrupt_arrivals };
    for number in 0..=TIMER {
        fill(number, arrivals[number as usize]);
    }
    fill(BY_MISTAKE, arrivals[33]);

    // Before each core had an interrupt controller of its own, a PC had one
    // older controller for the whole computer, and every PC still has it.
    // The firmware can leave it sending interrupts, under numbers that mean
    // faults here. Writing all ones to its two masks tells it to send none.
    // Safety: these two ports are that controller's masks on every PC.
    unsafe { asm!("out 0x21, al", "out 0xA1, al", in("al") 0xFFu8, options(nomem, nostack)) };
}

/// Gives the core this code is running on its tables.
///
/// # Safety
///
/// `tables` has to stay where it is for as long as the computer runs, and
/// `stack_for_faults` has to be the top of a stack nothing else uses.
pub unsafe fn begin_on_this_core(tables: *mut Tables, stack_for_faults: u64) {
    unsafe {
        let stacks = &raw mut (*tables).stacks;
        (&raw mut (*stacks).for_faults[0]).write_unaligned(stack_for_faults);

        let address = stacks as u64;
        let size = size_of::<Stacks>() as u64 - 1;
        (*tables).segments = [
            0,
            // Code: 64-bit, the kernel's, may be run and read.
            0x00AF_9B00_0000_FFFF,
            // Data: the kernel's, may be read and changed.
            0x00CF_9300_0000_FFFF,
            // The table of stacks: its size and address, in the pieces the
            // processor wants them in.
            size | (address & 0xFF_FFFF) << 16 | 0x89 << 40 | (address >> 24 & 0xFF) << 56,
            address >> 32,
        ];

        let segments = TableAt {
            size: size_of::<[u64; 5]>() as u16 - 1,
            address: &raw const (*tables).segments as u64,
        };
        let where_to_go = TableAt {
            size: size_of::<[WhereToGo; 256]>() as u16 - 1,
            address: &raw const WHERE_TO_GO as u64,
        };
        asm!(
            "lgdt [{segments}]",
            // The processor takes up a new code segment only when it comes
            // back from somewhere, so the kernel pretends to.
            "push {code}",
            "lea {scratch}, [rip + 2f]",
            "push {scratch}",
            "retfq",
            "2:",
            "mov ds, {data:x}",
            "mov es, {data:x}",
            "mov ss, {data:x}",
            "mov fs, {nothing:x}",
            "mov gs, {nothing:x}",
            "ltr {stacks:x}",
            "lidt [{where_to_go}]",
            segments = in(reg) &segments,
            where_to_go = in(reg) &where_to_go,
            code = const CODE as u64,
            data = in(reg) DATA as u64,
            nothing = in(reg) 0u64,
            stacks = in(reg) STACKS as u64,
            scratch = out(reg) _,
        );
    }
}

/// Where the processor arrives on every fault and interrupt, by way of the
/// code at the foot of this file.
extern "sysv64" fn arrive(stopped: &Stopped) {
    match stopped.number {
        TIMER => {
            time::tick();
            finished();
        }
        BY_MISTAKE => {}
        // A core that has failed stops the others this way.
        CANNOT_BE_TURNED_AWAY if failure::under_way() => failure::rest_forever(),
        _ => failure::fault(stopped),
    }
}

/// Turns interrupts away from this core, and says whether they were being
/// let in before.
pub fn turn_away() -> bool {
    let flags: u64;
    // Safety: reads the processor's flags and turns interrupts away. It
    // uses the stack for a moment and gives it back as it was.
    unsafe { asm!("pushfq", "pop {flags}", "cli", flags = out(reg) flags) };
    flags & 1 << 9 != 0
}

/// Lets interrupts in to this core.
pub fn let_in() {
    // Safety: the tables for interrupts are in place before this is called.
    unsafe { asm!("sti", options(nomem, nostack)) };
}

/// Rests this core until an interrupt arrives.
pub fn rest() {
    // Safety: touches no memory.
    unsafe { asm!("hlt", options(nomem, nostack)) };
}

// The interrupt controller. Each core has one, and each core finds its own
// at the same address.

/// Where the interrupt controller is.
static CONTROLLER: AtomicU64 = AtomicU64::new(0);

/// The controller's registers, by how far each is from its start.
const NAME: u64 = 0x20;
const FINISHED: u64 = 0xB0;
const BY_MISTAKE_AND_ON: u64 = 0xF0;
const SEND: u64 = 0x300;
const SEND_TO: u64 = 0x310;
pub const TIMER_SETTING: u64 = 0x320;
pub const TIMER_START: u64 = 0x380;
pub const TIMER_NOW: u64 = 0x390;
pub const TIMER_DIVIDE: u64 = 0x3E0;

/// The kinds of signal one core can send another.
pub const RESET: u32 = 0x4500;
pub const START_AT: u32 = 0x4600;
pub const CANNOT_BE_TURNED_AWAY_SIGNAL: u32 = 0x4400;

/// Notes where the interrupt controller is. Done once, by the first core.
pub fn begin_controller(real_address: u64) {
    CONTROLLER.store(memory::at::<u32>(real_address) as u64, Ordering::Relaxed);
}

/// Whether the controller has been found yet.
pub fn controller_is_known() -> bool {
    CONTROLLER.load(Ordering::Relaxed) != 0
}

/// Switches on the controller of the core this code is running on.
pub fn switch_on_controller() {
    // The processor keeps a switch for the controller in one of its own
    // registers, number 0x1B, where bit 11 is the switch.
    // Safety: every x86-64 processor has this register.
    unsafe {
        let (low, high): (u32, u32);
        asm!("rdmsr", in("ecx") 0x1B, out("eax") low, out("edx") high, options(nomem, nostack));
        // Bit 10 says the firmware has put the controller in a newer mode,
        // in which it is spoken to in another way. Computers with more
        // cores than this kernel can start use it.
        if low & 1 << 10 != 0 {
            panic!("This computer's interrupt controller is set up in a way xOS cannot use yet.");
        }
        asm!("wrmsr", in("ecx") 0x1B, in("eax") low | 1 << 11, in("edx") high, options(nomem, nostack));
    }
    // Bit 8 switches the controller on. The low bits are the number it
    // gives an interrupt it raises by mistake.
    write_controller(BY_MISTAKE_AND_ON, 1 << 8 | BY_MISTAKE as u32);
}

pub fn read_controller(register: u64) -> u32 {
    let controller = CONTROLLER.load(Ordering::Relaxed) as *const u32;
    // Safety: `begin_controller` was given the controller's true address.
    unsafe { controller.byte_add(register as usize).read_volatile() }
}

pub fn write_controller(register: u64, value: u32) {
    let controller = CONTROLLER.load(Ordering::Relaxed) as *mut u32;
    // Safety: as above.
    unsafe { controller.byte_add(register as usize).write_volatile(value) };
}

/// The name the processor has for the core this code is running on.
pub fn name_of_this_core() -> u32 {
    read_controller(NAME) >> 24
}

/// Tells the controller that the interrupt in hand has been dealt with.
fn finished() {
    write_controller(FINISHED, 0);
}

/// Sends a signal to another core, by the processor's name for it.
pub fn signal(name: u32, signal: u32) {
    write_controller(SEND_TO, name << 24);
    write_controller(SEND, signal);
    // Bit 12 stays set until the signal has gone.
    while read_controller(SEND) & 1 << 12 != 0 {
        core::hint::spin_loop();
    }
}

/// Used by `cores` to keep to one core's own things.
pub fn set_own(address: u64) {
    // The processor keeps an address for each core in its register number
    // 0xC0000101, which the kernel uses to find that core's own things.
    // Safety: every x86-64 processor has this register.
    unsafe {
        asm!(
            "wrmsr",
            in("ecx") 0xC000_0101u32,
            in("eax") address as u32,
            in("edx") (address >> 32) as u32,
            options(nomem, nostack),
        );
    }
}

/// The address `set_own` was given on this core, or zero if it has not been
/// called yet.
pub fn own() -> u64 {
    let (low, high): (u32, u32);
    // Safety: as above.
    unsafe {
        asm!("rdmsr", in("ecx") 0xC000_0101u32, out("eax") low, out("edx") high, options(nomem, nostack));
    }
    (high as u64) << 32 | low as u64
}

// The code the processor arrives at. There is a piece for each number. Each
// notes its number, and a zero for the faults that have nothing more to
// say, so that what is on the stack is the same shape for all of them. Then
// all of them save what the processor was doing, call `arrive`, put
// everything back and let the processor go on.
global_asm!(
    r#"
.macro arrival_without_detail number
    .balign 16
interrupt_arrival_\number:
    push 0
    push \number
    jmp interrupt_arrival
.endm

.macro arrival_with_detail number
    .balign 16
interrupt_arrival_\number:
    push \number
    jmp interrupt_arrival
.endm

arrival_without_detail 0
arrival_without_detail 1
arrival_without_detail 2
arrival_without_detail 3
arrival_without_detail 4
arrival_without_detail 5
arrival_without_detail 6
arrival_without_detail 7
arrival_with_detail 8
arrival_without_detail 9
arrival_with_detail 10
arrival_with_detail 11
arrival_with_detail 12
arrival_with_detail 13
arrival_with_detail 14
arrival_without_detail 15
arrival_without_detail 16
arrival_with_detail 17
arrival_without_detail 18
arrival_without_detail 19
arrival_without_detail 20
arrival_with_detail 21
arrival_without_detail 22
arrival_without_detail 23
arrival_without_detail 24
arrival_without_detail 25
arrival_without_detail 26
arrival_without_detail 27
arrival_without_detail 28
arrival_with_detail 29
arrival_with_detail 30
arrival_without_detail 31
arrival_without_detail 32
arrival_without_detail 255

interrupt_arrival:
    push rax
    push rbx
    push rcx
    push rdx
    push rsi
    push rdi
    push rbp
    push r8
    push r9
    push r10
    push r11
    push r12
    push r13
    push r14
    push r15
    mov rdi, rsp
    cld
    call {arrive}
    pop r15
    pop r14
    pop r13
    pop r12
    pop r11
    pop r10
    pop r9
    pop r8
    pop rbp
    pop rdi
    pop rsi
    pop rdx
    pop rcx
    pop rbx
    pop rax
    add rsp, 16
    iretq

.section .data.rel.ro.interrupt_arrivals, "aw"
.balign 8
.global interrupt_arrivals
interrupt_arrivals:
    .quad interrupt_arrival_0, interrupt_arrival_1, interrupt_arrival_2
    .quad interrupt_arrival_3, interrupt_arrival_4, interrupt_arrival_5
    .quad interrupt_arrival_6, interrupt_arrival_7, interrupt_arrival_8
    .quad interrupt_arrival_9, interrupt_arrival_10, interrupt_arrival_11
    .quad interrupt_arrival_12, interrupt_arrival_13, interrupt_arrival_14
    .quad interrupt_arrival_15, interrupt_arrival_16, interrupt_arrival_17
    .quad interrupt_arrival_18, interrupt_arrival_19, interrupt_arrival_20
    .quad interrupt_arrival_21, interrupt_arrival_22, interrupt_arrival_23
    .quad interrupt_arrival_24, interrupt_arrival_25, interrupt_arrival_26
    .quad interrupt_arrival_27, interrupt_arrival_28, interrupt_arrival_29
    .quad interrupt_arrival_30, interrupt_arrival_31, interrupt_arrival_32
    .quad interrupt_arrival_255
.text
"#,
    arrive = sym arrive,
);
