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

use crate::{calls, cores, failure, last_resort, memory, programs, protections, time};

/// The number the kernel gives each core's timer, and the number an
/// interrupt has when the controller raised it by mistake. The numbers
/// below 32 are the processor's own, for faults. The last is not an
/// interrupt at all: it marks an arrival that is a program asking the
/// kernel for something.
pub const TIMER: u64 = 32;
const BY_MISTAKE: u64 = 255;
const A_CALL: u64 = 256;

/// The number of the nudge: the signal one core sends another to have it
/// look at once, where otherwise it would look only at its next beat.
pub const NUDGE: u64 = 33;

/// The numbers between, which the kernel gives to nothing so far. An
/// interrupt that arrives with one of them is one nobody asked for.
pub const FIRST_NOT_ASKED_FOR: u64 = 34;
pub const LAST_NOT_ASKED_FOR: u64 = 254;

/// The fault the processor raises when memory that was reached for is not
/// in the map, and three that cannot be trusted to an ordinary stack: an
/// interrupt that cannot be turned away, a second fault during a first, and
/// a fault in the hardware itself.
pub const NOT_IN_THE_MAP: u64 = 14;
pub const CANNOT_BE_TURNED_AWAY: u64 = 2;
const SECOND_FAULT: u64 = 8;
const HARDWARE_FAULT: u64 = 18;

/// The kernel's code and data, as the processor's table of segments numbers
/// them, then a program's data and code, and after them that table's entry
/// for the stacks below. The lowest two bits of a program's numbers say
/// that it has none of the kernel's power.
const CODE: u16 = 0x08;
const DATA: u16 = 0x10;
pub const PROGRAM_DATA: u64 = 0x18 | 3;
pub const PROGRAM_CODE: u64 = 0x20 | 3;
const STACKS: u16 = 0x28;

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

impl Stopped {
    /// Whether what was stopped was a program, and not the kernel.
    pub fn was_a_program(&self) -> bool {
        self.code_segment & 3 != 0
    }
}

/// The tables each core has for itself.
#[repr(C)]
pub struct Tables {
    /// The table of segments. The processor insists on one. Its entries
    /// cover all of memory, so it serves only to say whether code is the
    /// kernel's or a program's, and to lead to the table of stacks.
    segments: [u64; 7],
    stacks: Stacks,
}

/// The table of stacks. It names the stack for the processor to switch to
/// when it arrives in the kernel from a program, and a stack for the faults
/// that cannot be trusted to whatever stack was in use.
#[repr(C, packed)]
struct Stacks {
    reserved_0: u32,
    for_arrivals_from_programs: [u64; 3],
    reserved_1: u64,
    for_faults: [u64; 7],
    reserved_2: u64,
    reserved_3: u16,
    ports: u16,
}

impl Tables {
    pub const fn new() -> Self {
        Self {
            segments: [0; 7],
            stacks: Stacks {
                reserved_0: 0,
                for_arrivals_from_programs: [0; 3],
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
    /// for each number an interrupt can have.
    static interrupt_arrivals: [u64; 256];
    /// The piece of code a program's call arrives at.
    static call_arrival: u8;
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
    // Every number has somewhere to go. An interrupt with a number that
    // had nowhere would be refused by the processor as a fault of whatever
    // was running at that moment, which had nothing to do with it.
    for number in 0..=BY_MISTAKE {
        fill(number, arrivals[number as usize]);
    }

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
            // The same two for programs, data first.
            0x00CF_F300_0000_FFFF,
            0x00AF_FB00_0000_FFFF,
            // The table of stacks: its size and address, in the pieces the
            // processor wants them in.
            size | (address & 0xFF_FFFF) << 16 | 0x89 << 40 | (address >> 24 & 0xFF) << 56,
            address >> 32,
        ];

        let segments = TableAt {
            size: size_of::<[u64; 7]>() as u16 - 1,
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

        // How a program asks the kernel for something: the instruction
        // `syscall`, which the processor carries out as four of its
        // registers say. In 0xC0000080, bit 0 allows the instruction. In
        // 0xC0000081 are the segments to take up, the kernel's. In
        // 0xC0000082 is where to go. In 0xC0000084 are the flags to clear
        // on the way: bit 9, so that interrupts are turned away, and bits
        // 8, 10, 14 and 18, each of which a program can set for itself and
        // could otherwise use to trip the kernel.
        set_register(0xC000_0080, register(0xC000_0080) | 1);
        set_register(0xC000_0081, (CODE as u64) << 32 | (DATA as u64) << 48);
        set_register(0xC000_0082, &raw const call_arrival as u64);
        set_register(0xC000_0084, 1 << 8 | 1 << 9 | 1 << 10 | 1 << 14 | 1 << 18);
    }
}

/// Says which stack the processor is to switch to when it next arrives in
/// the kernel from a program, on the core this code is running on.
///
/// # Safety
///
/// `tables` has to be this core's, and `stack` the top of a stack that
/// nothing else is using.
pub unsafe fn set_stack_for_arrivals(tables: *mut Tables, stack: u64) {
    unsafe { (&raw mut (*tables).stacks.for_arrivals_from_programs[0]).write_unaligned(stack) };
}

/// Reads one of the processor's own numbered registers.
pub fn register(number: u32) -> u64 {
    let (low, high): (u32, u32);
    // Safety: the registers the kernel reads are ones every x86-64-v3
    // processor has, or ones the processor has said it has.
    unsafe { asm!("rdmsr", in("ecx") number, out("eax") low, out("edx") high, options(nomem, nostack)) };
    (high as u64) << 32 | low as u64
}

/// Writes one of the processor's own numbered registers.
///
/// # Safety
///
/// What these registers hold decides how the processor behaves.
pub unsafe fn set_register(number: u32, value: u64) {
    unsafe {
        asm!(
            "wrmsr",
            in("ecx") number,
            in("eax") value as u32,
            in("edx") (value >> 32) as u32,
            options(nomem, nostack),
        );
    }
}

/// Where the processor arrives on every fault, interrupt and call, by way
/// of the code at the foot of this file. `stopped` is what the processor
/// was doing, kept on the stack. What this gives back is what the processor
/// is to go on with: the same, or what another thread was doing when it was
/// stopped, which is how the kernel moves a core from one thread to
/// another.
extern "sysv64" fn arrive(stopped: &mut Stopped) -> *mut Stopped {
    match stopped.number {
        TIMER => {
            finished();
            time::tick(stopped)
        }
        A_CALL => calls::answer(stopped),
        NUDGE => {
            finished();
            cores::nudged(stopped)
        }
        BY_MISTAKE => stopped,
        FIRST_NOT_ASKED_FOR..=LAST_NOT_ASKED_FOR => not_asked_for(stopped),
        // A core that has failed stops the others this way.
        CANNOT_BE_TURNED_AWAY if failure::under_way() => failure::rest_forever(),
        // The hardware reporting trouble is the kernel's to deal with,
        // whatever was running. So is a second fault during a first: the
        // first was on its way to the kernel, and it is the kernel's
        // handling of it that failed. Any other fault in a program stops
        // that program and nothing else.
        CANNOT_BE_TURNED_AWAY | HARDWARE_FAULT | SECOND_FAULT => failure::fault(stopped),
        _ if stopped.was_a_program() => programs::fault(stopped),
        _ => failure::fault(stopped),
    }
}

/// How many interrupts have arrived that nobody asked for, on every core
/// together.
static NOT_ASKED_FOR: AtomicU64 = AtomicU64::new(0);

/// Where an interrupt that nobody asked for ends up. It is counted and
/// turned away, and whatever was running goes on as it was.
fn not_asked_for(stopped: &mut Stopped) -> *mut Stopped {
    NOT_ASKED_FOR.fetch_add(1, Ordering::Relaxed);
    // The controller keeps note of each interrupt it has passed on, a bit
    // for each number, and passes on no other of that standing or lower
    // until it is told the interrupt has been dealt with. It is told only
    // if this one came through it, which the bit says.
    if controller_is_known() {
        let passed_on = read_controller(PASSED_ON + stopped.number / 32 * 0x10);
        if passed_on & 1 << (stopped.number % 32) != 0 {
            finished();
        }
    }
    stopped
}

/// Writes on the last line of the screen how many interrupts have arrived
/// that nobody asked for, if any have. Called once a second by whatever is
/// rewriting the screen.
pub fn show_not_asked_for() {
    let count = NOT_ASKED_FOR.load(Ordering::Relaxed);
    let lines = last_resort::lines();
    if count != 0 && lines != 0 {
        last_resort::write_line(lines - 1, format_args!("Interrupts nobody asked for: {count}"));
    }
}

/// Sends the core this code is running on an interrupt of the given number,
/// through its own controller. For the kernel's test of an interrupt nobody
/// asked for.
pub fn send_to_self(number: u64) {
    // Bit 18 says the signal is for the core that sends it.
    write_controller(SEND, 1 << 18 | number as u32);
    while read_controller(SEND) & 1 << 12 != 0 {
        core::hint::spin_loop();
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
const PASSED_ON: u64 = 0x100;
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
pub const NUDGE_SIGNAL: u32 = 0x4000 | NUDGE as u32;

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
///
/// The processor keeps two addresses for each core, in its registers number
/// 0xC0000101 and 0xC0000102, and the instruction `swapgs` exchanges them.
/// While the kernel runs, the first is where the core's own things are.
/// While a program runs, the two are exchanged, so that the program cannot
/// see or change the kernel's, and the code at the foot of this file
/// exchanges them back on every arrival from a program.
pub fn set_own(address: u64) {
    // Safety: every x86-64 processor has these registers.
    unsafe {
        set_register(0xC000_0101, address);
        set_register(0xC000_0102, 0);
    }
}

/// The address `set_own` was given on this core, or zero if it has not been
/// called yet.
///
/// A kernel that has failed asks this, and it can have failed at a moment
/// when the two addresses were exchanged. The kernel's is always in the top
/// half of all addresses, and a program has no means of putting one there,
/// so whichever of the two is in the top half is the kernel's.
pub fn own() -> u64 {
    let first = register(0xC000_0101);
    if first >> 63 != 0 { first } else { register(0xC000_0102) }
}

// The code the processor arrives at. There is a piece for each number. Each
// notes its number, and a zero for the faults that have nothing more to
// say, so that what is on the stack is the same shape for all of them. Then
// all of them save what the processor was doing, call `arrive`, put
// everything back and let the processor go on.
//
// What the processor was doing includes its registers for fractions and
// vectors. The kernel is built to use those, so whatever was in them is
// saved before any of the kernel's own code runs, in room made on the
// stack, and put back after. The processor wants that room to begin at a
// multiple of 64, and to have zeros in one part of it that it reads but
// does not itself write.
global_asm!(
    r#"
.macro arrival_without_detail number
    .balign 16
interrupt_arrival_\number:
    push 0
    push \number
    jmp interrupt_arrival
.endm

# Where the processor goes when a program asks the kernel for something. It
# arrives still on the program's stack, with the place to go back to in rcx
# and the program's flags in r11. This exchanges the core's two addresses,
# moves to the kernel's stack for this thread, which the core's own things
# hold eight bytes in, and lays out there just what the processor itself
# lays out for an interrupt, so that everything after is the same for both.
    .balign 16
.global call_arrival
call_arrival:
    swapgs
    mov gs:[16], rsp
    mov rsp, gs:[8]
    push 0x1B
    push qword ptr gs:[16]
    push r11
    push 0x23
    push rcx
    push 0
    push 256
    jmp interrupt_arrival_from_kernels_side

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

# The nudge, 33, and the numbers the kernel gives to nothing so far, 34 to
# 254, each have a piece like the others. They are written out by counting.
.altmacro
.set number, 33
.rept 222
    arrival_without_detail %number
    .set number, number + 1
.endr

arrival_without_detail 255

interrupt_arrival:
    # An arrival from a program comes with the core's two addresses
    # exchanged. The lowest two bits of the code segment say whether it was
    # a program.
    test byte ptr [rsp + 24], 3
    jz interrupt_arrival_from_kernels_side
    swapgs
interrupt_arrival_from_kernels_side:
    # A program can set, for itself, the flag that lifts the protection
    # which holds the kernel back from a program's memory. Where the
    # processor has that protection, the flag is cleared before anything
    # else is done. The flags of whatever was stopped are already kept.
    cmp byte ptr [rip + {holds_kernel_back}], 0
    je 3f
    clac
3:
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
    mov rbp, rsp
    sub rsp, 1024
    and rsp, -64
    xor eax, eax
    mov [rsp + 512], rax
    mov [rsp + 520], rax
    mov [rsp + 528], rax
    mov [rsp + 536], rax
    mov [rsp + 544], rax
    mov [rsp + 552], rax
    mov [rsp + 560], rax
    mov [rsp + 568], rax
    mov eax, 7
    xor edx, edx
    xsave64 [rsp]
    mov rdi, rbp
    cld
    call {arrive}
    # What comes back is what to go on with, which may be another thread's.
    # Its registers for fractions and vectors are where they were put when
    # it was stopped: in the same place below it.
    mov rbp, rax
    lea rsp, [rbp - 1024]
    and rsp, -64
    mov eax, 7
    xor edx, edx
    xrstor64 [rsp]
    mov rsp, rbp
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
    # Going back to a program, the processor's small buffers are emptied
    # first, where it offers that, so that nothing of the kernel's or of
    # another program's is left in them. Then the core's two addresses are
    # exchanged again.
    test byte ptr [rsp + 24], 3
    jz 2f
    cmp byte ptr [rip + {empties_buffers}], 0
    je 4f
    verw word ptr [rip + {segment_for_emptying}]
4:
    swapgs
2:
    add rsp, 16
    iretq

.section .data.rel.ro.interrupt_arrivals, "aw"
.balign 8
.global interrupt_arrivals
interrupt_arrivals:
.macro address_of_arrival number
    .quad interrupt_arrival_\number
.endm
.set number, 0
.rept 256
    address_of_arrival %number
    .set number, number + 1
.endr
.noaltmacro
.text
"#,
    arrive = sym arrive,
    holds_kernel_back = sym protections::HOLDS_KERNEL_BACK,
    empties_buffers = sym protections::EMPTIES_BUFFERS,
    segment_for_emptying = sym protections::SEGMENT_FOR_EMPTYING,
);
