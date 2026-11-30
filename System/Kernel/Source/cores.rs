//! Finds the processor's cores and starts each one.
//!
//! xOS calls each thing that can run code at one moment a core. A processor
//! whose cores each run two things at once has, as xOS counts them, twice as
//! many cores as its maker says.
//!
//! The firmware starts the computer on one core and leaves the rest
//! waiting. This file keeps what each core has for itself, wakes the
//! waiting ones, and holds the lock that keeps cores from tripping over one
//! another.

use core::arch::{asm, global_asm};
use core::cell::UnsafeCell;
use core::ops::{Deref, DerefMut};
use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU8, AtomicU64, AtomicUsize, Ordering};

use crate::acpi::{MOST_CORES, Tables};
use crate::handover::{Handover, PAGE};
use crate::interrupts::{self, CANNOT_BE_TURNED_AWAY_SIGNAL, NUDGE_SIGNAL, RESET, START_AT, Stopped};
use crate::programs::Thread;
use crate::{last_resort, memory, schedule, time};

/// How large a stack each core is given, and how large a stack it is given
/// for the faults that cannot trust the stack in use.
const STACK_PAGES: u64 = 16;
const STACK_PAGES_FOR_FAULTS: u64 = 4;

/// How long a core is given to start, in microseconds.
const TIME_TO_START: u64 = 1_000_000;

/// What each core has for itself.
#[repr(C)]
pub struct Core {
    /// Where this is in memory. It comes first, which lets a core find its
    /// own in one step: see `this`.
    this: *const Core,
    /// The top of the kernel's stack for the thread this core is running,
    /// and room to keep a program's own stack pointer for a moment. The
    /// code a program's call arrives at finds these two by how far they are
    /// from the start: 8 and 16 bytes. See `interrupts`.
    stack_for_calls: AtomicU64,
    kept_for_a_moment: AtomicU64,
    /// The thread this core is running, or nothing if it is resting.
    thread: AtomicPtr<Thread>,
    /// A thread that ended on this core, whose stack the core was still on
    /// when it did.
    ended: AtomicPtr<Thread>,
    /// What the core was doing when it was last taken from its rest.
    resting_place: AtomicPtr<Stopped>,
    /// What the clock stood at when the core was last given something.
    given_at: AtomicU64,
    /// The core's number as a person would count: the first core is 1.
    pub number: usize,
    /// The processor's own name for the core.
    name: u32,
    /// What the clock stood at when the core last looked at it, how far the
    /// clock has counted in all since the core's timer was started, and how
    /// many whole seconds that comes to.
    pub clock_before: AtomicU64,
    pub counted: AtomicU64,
    pub seconds: AtomicU64,
    /// The core's tables for faults and interrupts.
    tables: interrupts::Tables,
    /// Set by the core itself once it is running in the kernel.
    has_arrived: AtomicBool,
    /// Set by another core that has nudged this one and not yet been
    /// heeded, so that a core is not nudged twice over for one thing.
    nudged: AtomicBool,
    /// The real address of the map of memory this core is on, and whether
    /// another core has asked this one to forget what it has noted of that
    /// map. A processor keeps notes of what it has looked up in a map, and
    /// goes on using them after the map has changed, until it is told to
    /// read the map afresh.
    map: AtomicU64,
    asked_to_forget: AtomicBool,
}

impl Core {
    const fn new() -> Self {
        Self {
            this: core::ptr::null(),
            stack_for_calls: AtomicU64::new(0),
            kept_for_a_moment: AtomicU64::new(0),
            thread: AtomicPtr::new(core::ptr::null_mut()),
            ended: AtomicPtr::new(core::ptr::null_mut()),
            resting_place: AtomicPtr::new(core::ptr::null_mut()),
            given_at: AtomicU64::new(0),
            number: 0,
            name: 0,
            clock_before: AtomicU64::new(0),
            counted: AtomicU64::new(0),
            seconds: AtomicU64::new(0),
            tables: interrupts::Tables::new(),
            has_arrived: AtomicBool::new(false),
            nudged: AtomicBool::new(false),
            map: AtomicU64::new(0),
            asked_to_forget: AtomicBool::new(false),
        }
    }
}

impl Core {
    /// The thread this core is running, or nothing if it is resting.
    pub fn thread(&self) -> *mut Thread {
        self.thread.load(Ordering::Relaxed)
    }

    /// Notes the thread this core is about to run, and has the processor
    /// arrive on the kernel's stack for that thread when it next comes from
    /// the program.
    pub fn set_thread(&self, thread: *mut Thread, stack: u64) {
        self.thread.store(thread, Ordering::Relaxed);
        self.stack_for_calls.store(stack, Ordering::Relaxed);
        // Safety: these are this core's own tables, and the stack is the
        // thread's, which no other core is running.
        unsafe { interrupts::set_stack_for_arrivals(&raw const self.tables as *mut interrupts::Tables, stack) };
    }

    pub fn keep_ended(&self, thread: *mut Thread) {
        self.ended.store(thread, Ordering::Relaxed);
    }

    pub fn take_ended(&self) -> *mut Thread {
        self.ended.swap(core::ptr::null_mut(), Ordering::Relaxed)
    }

    pub fn keep_resting_place(&self, stopped: *mut Stopped) {
        self.resting_place.store(stopped, Ordering::Relaxed);
    }

    pub fn resting_place(&self) -> *mut Stopped {
        self.resting_place.load(Ordering::Relaxed)
    }

    pub fn note_given(&self, clock: u64) {
        self.given_at.store(clock, Ordering::Relaxed);
    }

    pub fn given_at(&self) -> u64 {
        self.given_at.load(Ordering::Relaxed)
    }

    /// Notes the map of memory this core is about to switch to. It is noted
    /// before the switch, so that a core changing that map never misses a
    /// core that is on it.
    pub fn note_map(&self, map: u64) {
        self.map.store(map, Ordering::SeqCst);
    }
}

/// Every core that is running, but for the one this code is running on.
fn others() -> impl Iterator<Item = &'static Core> {
    let own = this() as *const Core;
    CORES[..COUNT.load(Ordering::Acquire)]
        .iter()
        .map(|core| core.load(Ordering::Acquire) as *const Core)
        .filter(move |core| !core.is_null() && *core != own)
        // Safety: a listed core's own things stay where they are for good.
        .map(|core| unsafe { &*core })
}

/// Nudges one core that is resting, if there is one, so that it looks for
/// work now and not at its next beat. Whoever calls this holds the
/// schedule, which is what a core's thread is changed under.
pub fn nudge_a_resting_core() {
    for core in others() {
        if core.thread().is_null() && !core.nudged.swap(true, Ordering::AcqRel) {
            interrupts::signal(core.name, NUDGE_SIGNAL);
            return;
        }
    }
}

/// Where a nudge arrives. `stopped` is what the core was doing, and what
/// this gives back is what it is to go on with.
pub fn nudged(stopped: &mut Stopped) -> *mut Stopped {
    this().nudged.store(false, Ordering::Release);
    forget_if_asked();
    schedule::nudged(stopped)
}

/// Has every other core that is on a map of memory forget what it has
/// noted of it, and waits until each has. Whoever calls this has already
/// changed the map.
///
/// A core that is asked may be waiting for a lock with interrupts turned
/// away, perhaps the very lock the asker holds. So a core heeds the asking
/// while it waits for a lock, as well as when the nudge arrives.
///
/// Nothing asks for this yet. Giving memory back is the first thing to.
#[allow(dead_code)]
pub fn have_others_forget(map: u64) {
    for core in others() {
        if core.map.load(Ordering::SeqCst) == map {
            core.asked_to_forget.store(true, Ordering::SeqCst);
            interrupts::signal(core.name, NUDGE_SIGNAL);
        }
    }
    for core in others() {
        while core.asked_to_forget.load(Ordering::SeqCst) {
            // Another core may be asking this one at this very moment, and
            // waiting in its turn. Each heeds the other while it waits, or
            // both would wait for ever.
            forget_if_asked();
            core::hint::spin_loop();
        }
    }
}

/// Reads the map afresh on this core, if another core has asked it to.
pub fn forget_if_asked() {
    if this().asked_to_forget.load(Ordering::SeqCst) {
        memory::read_map_afresh();
        this().asked_to_forget.store(false, Ordering::SeqCst);
    }
}

/// How many cores are running.
pub fn count() -> usize {
    COUNT.load(Ordering::Acquire)
}

/// The first core's own things, and its stack for faults. The first core
/// needs them before there is any memory to hand out.
static mut FIRST: Core = Core::new();
static mut FIRST_STACK_FOR_FAULTS: [u8; (STACK_PAGES_FOR_FAULTS * PAGE) as usize] =
    [0; (STACK_PAGES_FOR_FAULTS * PAGE) as usize];

/// Every core that is running, in order of its number, and how many there
/// are.
static CORES: [AtomicPtr<Core>; MOST_CORES] = [const { AtomicPtr::new(core::ptr::null_mut()) }; MOST_CORES];
static COUNT: AtomicUsize = AtomicUsize::new(0);

/// Set once every core is running and the map of memory has its final
/// form. The other cores wait for it.
static ALL_STARTED: AtomicBool = AtomicBool::new(false);

/// The tests the kernel can be told to make of itself.
const NO_TEST: u8 = 0;
const FAULT: u8 = 1;
const INTERRUPT: u8 = 2;
static TEST: AtomicU8 = AtomicU8::new(NO_TEST);

/// How many seconds the cores count before the test of a fault causes one,
/// and before the test of an interrupt nobody asked for starts sending
/// them.
const SECONDS_BEFORE_FAULT: u64 = 5;
const SECONDS_BEFORE_INTERRUPTS: u64 = 3;

/// Gives the first core its own things, so that from here on the kernel can
/// deal with a fault and say which core it happened on.
///
/// # Safety
///
/// This has to be the first thing the kernel does, and done once.
pub unsafe fn begin_first() {
    unsafe {
        let first = &raw mut FIRST;
        (*first).this = first;
        (*first).number = 1;
        interrupts::begin();
        let stack_for_faults = (&raw const FIRST_STACK_FOR_FAULTS).add(1) as u64;
        become_core(first, stack_for_faults);
        CORES[0].store(first, Ordering::Release);
        COUNT.store(1, Ordering::Release);
    }
}

/// Makes the core this code is running on the one described.
unsafe fn become_core(core: *mut Core, stack_for_faults: u64) {
    unsafe {
        interrupts::begin_on_this_core(&raw mut (*core).tables, stack_for_faults);
        interrupts::set_own(core as u64);
    }
}

/// Gives the core this code is running on a stack of the kernel's making,
/// and carries on from the given place on that stack.
pub fn carry_on_with_own_stack(
    next: extern "sysv64" fn(&'static Handover) -> !,
    handover: &'static Handover,
) -> ! {
    let stack = memory::make_stack(STACK_PAGES);
    // Safety: nothing on the old stack is needed again, because this never
    // returns.
    unsafe {
        asm!(
            "mov rsp, {stack}",
            "call {next}",
            stack = in(reg) stack,
            next = in(reg) next,
            in("rdi") handover,
            options(noreturn),
        )
    }
}

/// The own things of the core this code is running on.
pub fn this() -> &'static Core {
    let core: *const Core;
    // Safety: each core's own things begin with their own address, and the
    // processor keeps that address for the core where `gs` finds it.
    unsafe {
        asm!("mov {}, gs:[0]", out(reg) core, options(nostack, readonly));
        &*core
    }
}

/// The number of the core this code is running on. Unlike `this`, it can be
/// asked at any moment, which a kernel that has failed needs: before the
/// first core has its own things, it is the only core there is.
pub fn number_of_this_core() -> usize {
    match interrupts::own() {
        0 => 1,
        // Safety: once set, the address is that of the core's own things.
        core => unsafe { (*(core as *const Core)).number },
    }
}

/// Notes which test, if any, the test file on the drive asked for.
pub fn choose_test(name: &[u8]) {
    let test = match name {
        b"" => NO_TEST,
        b"Fault" => FAULT,
        b"Interrupt" => INTERRUPT,
        _ => panic!("The test file on the drive names a test the kernel does not know."),
    };
    TEST.store(test, Ordering::Relaxed);
}

/// Starts every core but the first, and gives the map of memory its final
/// form.
pub fn start_the_others(tables: &Tables, low_page: u64) {
    interrupts::switch_on_controller();
    let own_name = interrupts::name_of_this_core();
    // Safety: no other core is running yet.
    unsafe { (*(&raw mut FIRST)).name = own_name };

    let others = tables.cores[..tables.core_count].iter().filter(|name| **name != own_name);
    if others.clone().next().is_some() {
        if low_page == 0 {
            panic!("There is no memory in the first megabyte to start the processor's other cores in.");
        }
        let start = Start::prepare(low_page);
        for &name in others {
            start.one(name);
        }
    }

    memory::close_bottom_half();
    memory::read_map_afresh();
    ALL_STARTED.store(true, Ordering::Release);
}

/// The code a core begins in, copied to a page in the first megabyte.
struct Start {
    page: u64,
}

impl Start {
    fn prepare(page: u64) -> Self {
        // Safety: the page is unused memory handed over for this, and the
        // code is described at the foot of this file.
        unsafe {
            let code = &raw const core_start as *const u8;
            let length = &raw const core_start_end as usize - code as usize;
            memory::at::<u8>(page).copy_from_nonoverlapping(code, length);
        }
        let start = Self { page };
        // The code needs four addresses that depend on where it was put and
        // on where the kernel is.
        let top_table: u64;
        // Safety: reads a register and touches no memory.
        unsafe { asm!("mov {}, cr3", out(reg) top_table, options(nomem, nostack)) };
        // Safety: the places are inside the code just copied.
        unsafe {
            start.place::<u32>(&raw const core_start_segments_at).byte_add(2).write_unaligned(
                (page + (&raw const core_start_segments as u64 - &raw const core_start as u64)) as u32,
            );
            start.place::<u32>(&raw const core_start_to_32).write_unaligned(
                (page + (&raw const core_start_32 as u64 - &raw const core_start as u64)) as u32,
            );
            start.place::<u32>(&raw const core_start_to_64).write_unaligned(
                (page + (&raw const core_start_64 as u64 - &raw const core_start as u64)) as u32,
            );
            start.place::<u64>(&raw const core_start_map).write_unaligned(top_table);
            start.place::<u64>(&raw const core_start_kernel).write_unaligned(begin_other as *const () as u64);
        }
        start
    }

    /// Where something in the code is, in the copy.
    fn place<T>(&self, original: *const u8) -> *mut T {
        memory::at(self.page + (original as u64 - &raw const core_start as u64))
    }

    /// Starts one core, by the processor's name for it, and waits until it
    /// is running in the kernel.
    fn one(&self, name: u32) {
        let number = COUNT.load(Ordering::Acquire) + 1;
        // The core's own things go in a page of their own.
        let core: *mut Core = memory::at(memory::take_page());
        // Safety: the page is this core's alone until the core is listed.
        unsafe {
            core.write(Core::new());
            (*core).this = core;
            (*core).number = number;
            (*core).name = name;
            self.place::<u64>(&raw const core_start_stack).write_unaligned(memory::make_stack(STACK_PAGES));
            self.place::<u64>(&raw const core_start_core).write_unaligned(core as u64);
        }

        // A waiting core is woken by being reset and then told, twice over,
        // which page to begin at. The waits between are the ones the
        // processor's makers lay down.
        interrupts::signal(name, RESET);
        time::wait(10_000);
        for _ in 0..2 {
            interrupts::signal(name, START_AT | (self.page / PAGE) as u32);
            time::wait(200);
        }

        let mut waited = 0;
        // Safety: the core's own things stay where they are for good.
        while !unsafe { (*core).has_arrived.load(Ordering::Acquire) } {
            if waited >= TIME_TO_START {
                panic!("Core {number} of the processor did not start.");
            }
            time::wait(100);
            waited += 100;
        }
        CORES[number - 1].store(core, Ordering::Release);
        COUNT.store(number, Ordering::Release);
    }
}

/// Where a core other than the first begins in the kernel, arriving from
/// the code at the foot of this file on the stack made for it.
extern "sysv64" fn begin_other(core: *mut Core) -> ! {
    // Safety: the first core made these for this core and no other.
    unsafe {
        become_core(core, memory::make_stack(STACK_PAGES_FOR_FAULTS));
        crate::protections::switch_on();
        interrupts::switch_on_controller();
        (*core).has_arrived.store(true, Ordering::Release);
    }
    // The map of memory changes once every core is running. This core waits
    // for that, and then reads the map afresh.
    while !ALL_STARTED.load(Ordering::Acquire) {
        core::hint::spin_loop();
    }
    memory::read_map_afresh();
    run()
}

/// What every core does once the kernel has started. With programs to run,
/// it runs them. With none, it counts the seconds on the screen.
pub fn run() -> ! {
    if schedule::has_programs() {
        schedule::run(this());
    }
    show(this(), 0);
    time::start_timer_on_this_core();
    interrupts::let_in();
    loop {
        interrupts::rest();
    }
}

/// Called on a core each time another second has passed on it.
pub fn a_second_has_passed(core: &Core, seconds: u64) {
    show(core, seconds);

    // The test of a fault: the last core causes one, while it has the
    // screen to itself. A kernel that waited for the screen before saying
    // what happened would then wait for ever.
    let is_last = core.number == COUNT.load(Ordering::Acquire);
    if is_last {
        interrupts::show_not_asked_for();
    }

    // The test of an interrupt nobody asked for: each second, the last core
    // sends itself one, by turns the lowest and the highest of the numbers
    // the kernel gives to nothing. The cores are to go on counting.
    if TEST.load(Ordering::Relaxed) == INTERRUPT && is_last && seconds >= SECONDS_BEFORE_INTERRUPTS {
        let number = if seconds % 2 == 1 { interrupts::FIRST_NOT_ASKED_FOR } else { interrupts::LAST_NOT_ASKED_FOR };
        interrupts::send_to_self(number);
    }

    if TEST.load(Ordering::Relaxed) == FAULT && is_last && seconds >= SECONDS_BEFORE_FAULT {
        let _screen = last_resort::hold();
        // Safety: there is none. Nothing is at this address, which is the
        // point.
        unsafe { (8 as *mut u8).write_volatile(0) };
    }
}

/// Writes a core's line on the screen. The top line is the kernel's first
/// words, and each core has the line below that matches its number.
fn show(core: &Core, seconds: u64) {
    let lines = last_resort::lines();
    let count = COUNT.load(Ordering::Acquire);
    // When there are more cores than lines, the last line says how many
    // cores are not shown.
    let shown = if count < lines { count } else { lines.saturating_sub(2) };
    if core.number <= shown {
        let unit = if seconds == 1 { "second" } else { "seconds" };
        last_resort::write_line(core.number, format_args!("Core {}: {seconds} {unit}", core.number));
    } else if core.number == shown + 1 {
        let more = count - shown;
        let unit = if more == 1 { "core" } else { "cores" };
        last_resort::write_line(lines - 1, format_args!("And {more} more {unit}."));
    }
}

/// Stops every other core for good. For a kernel that has failed.
pub fn stop_the_others() {
    if !interrupts::controller_is_known() {
        // Nothing has been started yet.
        return;
    }
    let own = interrupts::own() as *const Core;
    for core in &CORES[..COUNT.load(Ordering::Acquire)] {
        let core = core.load(Ordering::Acquire) as *const Core;
        if !core.is_null() && core != own {
            // Each core rests when this arrives; see `interrupts::arrive`.
            // Safety: a listed core's own things stay where they are.
            interrupts::signal(unsafe { (*core).name }, CANNOT_BE_TURNED_AWAY_SIGNAL);
        }
    }
    // The others stop within a few millionths of a second. This gives them
    // far longer, without relying on a clock that may be what failed.
    for _ in 0..1_000_000 {
        core::hint::spin_loop();
    }
}

/// Keeps cores from tripping over one another: only one core at a time can
/// hold what is inside. A core that wants it while another holds it waits,
/// doing nothing else. Interrupts are turned away from a core for as long
/// as it holds a lock, so that nothing arriving on that core can want the
/// same lock and wait for ever.
pub struct Lock<T> {
    held: AtomicBool,
    inside: UnsafeCell<T>,
}

// Safety: the lock lets one core at a time reach what is inside.
unsafe impl<T: Send> Sync for Lock<T> {}

impl<T> Lock<T> {
    pub const fn new(inside: T) -> Self {
        Self { held: AtomicBool::new(false), inside: UnsafeCell::new(inside) }
    }

    pub fn hold(&self) -> Held<'_, T> {
        let interrupts_were_let_in = interrupts::turn_away();
        while self.held.compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
            // Interrupts are turned away here, so a nudge cannot arrive. A
            // core that is asked to forget a map heeds it while it waits,
            // or the asker, who may hold this lock, would wait for ever.
            forget_if_asked();
            core::hint::spin_loop();
        }
        Held { lock: self, interrupts_were_let_in }
    }
}

/// What is inside a lock, for as long as this is kept.
pub struct Held<'a, T> {
    lock: &'a Lock<T>,
    interrupts_were_let_in: bool,
}

impl<T> Deref for Held<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        // Safety: this core holds the lock.
        unsafe { &*self.lock.inside.get() }
    }
}

impl<T> DerefMut for Held<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // Safety: this core holds the lock.
        unsafe { &mut *self.lock.inside.get() }
    }
}

impl<T> Drop for Held<'_, T> {
    fn drop(&mut self) {
        self.lock.held.store(false, Ordering::Release);
        if self.interrupts_were_let_in {
            interrupts::let_in();
        }
    }
}

unsafe extern "C" {
    static core_start: u8;
    static core_start_32: u8;
    static core_start_64: u8;
    static core_start_segments: u8;
    static core_start_segments_at: u8;
    static core_start_to_32: u8;
    static core_start_to_64: u8;
    static core_start_map: u8;
    static core_start_stack: u8;
    static core_start_core: u8;
    static core_start_kernel: u8;
    static core_start_end: u8;
}

// The code a core begins in when it is started.
//
// A core wakes as a processor of forty years ago would: running 16-bit
// code, able to reach only the first megabyte of memory, with no map. This
// code takes it, in three steps, to where the first core already is: 32-bit
// code, then 64-bit code with the kernel's map, then the kernel itself.
//
// It is copied to a page in the first megabyte before it is used, and it
// finds its own data by where it was copied to, which the core has in `cs`
// when it wakes. The places marked "filled in" are written by `Start`.
global_asm!(
    r#"
.section .rodata.core_start, "a"
.balign 16
.global core_start, core_start_32, core_start_64, core_start_segments
.global core_start_segments_at, core_start_to_32, core_start_to_64
.global core_start_map, core_start_stack, core_start_core
.global core_start_kernel, core_start_end

.code16
core_start:
    cli
    cld
    # Keep where this code was copied to, in a form that lasts: in %ebx.
    movw %cs, %ax
    movw %ax, %ds
    xorl %ebx, %ebx
    movw %cs, %bx
    shll $4, %ebx
    # Step one: a table of segments, and 32-bit code.
    lgdtl core_start_segments_at - core_start
    movl %cr0, %eax
    orl $1, %eax
    movl %eax, %cr0
    ljmpl *(core_start_to_32 - core_start)

.code32
core_start_32:
    movw $0x10, %ax
    movw %ax, %ds
    movw %ax, %es
    movw %ax, %ss
    # Step two: the kernel's map, and 64-bit code. Bit 5 of cr4 allows the
    # kind of map 64-bit code uses. Bit 6 has the processor report a fault
    # in the hardware. Bits 9, 10 and 18 switch on the registers for
    # fractions and vectors, which the kernel is built to use. It is the
    # same number the starting piece gave the first core.
    movl $0x40660, %eax
    movl %eax, %cr4
    movl (core_start_map - core_start)(%ebx), %eax
    movl %eax, %cr3
    # In register 0xC0000080, bit 8 asks for 64-bit code and bit 11 lets the
    # map say what may not be run.
    movl $0xC0000080, %ecx
    rdmsr
    orl $0x900, %eax
    wrmsr
    # In cr0, bit 31 switches the map on, and bit 16 holds the kernel
    # itself to what the map says may not be changed. Bits 29 and 30 are
    # cleared: a core wakes with them set, which keeps it from using its
    # fast memory and makes it many times slower. Bit 2 is cleared and bits
    # 1 and 5 set, which is what the processor asks before the registers
    # for fractions and vectors are used.
    movl %cr0, %eax
    andl $0x9FFFFFFB, %eax
    orl $0x80010022, %eax
    movl %eax, %cr0
    ljmpl *(core_start_to_64 - core_start)(%ebx)

.code64
core_start_64:
    # Step three: the stack made for this core, and the kernel. First the
    # register xcr0 is told which of the registers for fractions and
    # vectors are in use: all three kinds.
    movl %ebx, %ebx
    xorl %ecx, %ecx
    xorl %edx, %edx
    movl $7, %eax
    xsetbv
    movq (core_start_stack - core_start)(%rbx), %rsp
    movq (core_start_core - core_start)(%rbx), %rdi
    movq (core_start_kernel - core_start)(%rbx), %rax
    callq *%rax
1:  hlt
    jmp 1b

.balign 8
# The table of segments for the steps above: none, 32-bit code, data, and
# 64-bit code.
core_start_segments:
    .quad 0
    .quad 0x00CF9A000000FFFF
    .quad 0x00CF92000000FFFF
    .quad 0x00AF9A000000FFFF
# The size of that table, less one, and its address (filled in).
core_start_segments_at:
    .word 31
    .long 0
.balign 4
# Where step one goes to: the address of core_start_32 (filled in), in the
# segment for 32-bit code.
core_start_to_32:
    .long 0
    .word 0x08
.balign 4
# Where step two goes to: the address of core_start_64 (filled in), in the
# segment for 64-bit code.
core_start_to_64:
    .long 0
    .word 0x18
.balign 8
# The real address of the kernel's map (filled in).
core_start_map:
    .quad 0
# The top of this core's stack (filled in for each core).
core_start_stack:
    .quad 0
# This core's own things (filled in for each core).
core_start_core:
    .quad 0
# Where the kernel takes over: `begin_other` (filled in).
core_start_kernel:
    .quad 0
core_start_end:

.code64
.text
"#,
    options(att_syntax),
);
