//! Each core's timer, and how long a second is.
//!
//! Every core has a timer of its own in its interrupt controller, which can
//! interrupt the core at a steady beat. The timer counts at a speed that
//! differs from one computer to the next and is not written down anywhere,
//! so each core first measures its timer against a clock whose speed is
//! known.
//!
//! That clock is the one called HPET, which the firmware's tables describe.
//! It counts upward, and says of itself how long each count takes. The
//! IA-PC HPET Specification, version 1.0a, lays down how it is read.
//!
//! The beat only prompts a core to look at the clock. How much time has
//! passed is always read from the clock itself, so a beat that arrives late,
//! or is missed while a core is busy, costs nothing.

use core::sync::atomic::{AtomicU64, Ordering};

use crate::acpi::Tables;
use crate::interrupts::{self, Stopped, TIMER, TIMER_DIVIDE, TIMER_NOW, TIMER_SETTING, TIMER_START};
use crate::{cores, memory, schedule};

/// How many times a second each core's timer interrupts it.
pub const BEATS_A_SECOND: u64 = 100;

/// Where the clock is, how long one of its counts takes, in millionths of
/// a billionth of a second, and how many of its counts make a second.
static CLOCK: AtomicU64 = AtomicU64::new(0);
static LENGTH_OF_A_COUNT: AtomicU64 = AtomicU64::new(0);
static COUNTS_A_SECOND: AtomicU64 = AtomicU64::new(0);

/// The clock's registers, by how far each is from its start. (IA-PC HPET
/// Specification, section 2.3.)
const ABOUT_THE_CLOCK: u64 = 0x00;
const SETTINGS: u64 = 0x10;
const COUNT: u64 = 0xF0;

/// A microsecond is a millionth of a second, which is a billion millionths
/// of a billionth of a second. A second is a million of those.
const MICROSECOND: u64 = 1_000_000_000;
const SECOND: u64 = 1_000_000 * MICROSECOND;

/// Finds the clock and sets it counting. Done once, by the first core.
pub fn begin(tables: &Tables) {
    let Some(clock) = tables.clock else {
        panic!("This computer has no clock of the kind xOS knows how to read.");
    };
    let clock: *mut u64 = memory::at(clock);
    // Safety: the firmware's tables gave the clock's true address.
    unsafe {
        // The top half of this register is how long one count takes. The
        // specification allows nothing longer than a tenth of a millionth
        // of a second.
        let length_of_a_count = clock.byte_add(ABOUT_THE_CLOCK as usize).read_volatile() >> 32;
        if length_of_a_count == 0 || length_of_a_count > 100_000_000 {
            panic!("This computer's clock does not say how fast it counts.");
        }
        LENGTH_OF_A_COUNT.store(length_of_a_count, Ordering::Relaxed);
        COUNTS_A_SECOND.store(SECOND / length_of_a_count, Ordering::Relaxed);
        CLOCK.store(clock as u64, Ordering::Relaxed);

        // Bit 0 of the settings sets the clock counting.
        let settings = clock.byte_add(SETTINGS as usize);
        settings.write_volatile(settings.read_volatile() | 1);
    }

    // Everything that waits, waits on this clock, so a clock that stood
    // still would stop the kernel without a word. It is watched for long
    // enough that any clock that counts at all is seen to.
    let start = count();
    let mut looks = 0;
    while count() == start {
        looks += 1;
        if looks == 10_000_000 {
            panic!("This computer's clock is not counting.");
        }
        core::hint::spin_loop();
    }
}

/// How many of the clock's counts make a second.
pub fn counts_a_second() -> u64 {
    COUNTS_A_SECOND.load(Ordering::Relaxed)
}

/// What the clock's count stands at.
pub fn count() -> u64 {
    let clock = CLOCK.load(Ordering::Relaxed) as *const u64;
    // Safety: `begin` stored the clock's true address.
    unsafe { clock.byte_add(COUNT as usize).read_volatile() }
}

/// Waits for a number of microseconds, doing nothing else.
pub fn wait(microseconds: u64) {
    let counts = microseconds * MICROSECOND / LENGTH_OF_A_COUNT.load(Ordering::Relaxed);
    let start = count();
    while counts_since(start) < counts {
        core::hint::spin_loop();
    }
}

/// How far the clock has counted since it stood at `before`.
///
/// Some clocks count in 32 bits and start again from zero when those are
/// full. Taking the difference in 32 bits is right for both kinds, as long
/// as less time has passed than the clock takes to fill, which is several
/// minutes on the slowest.
pub fn counts_since(before: u64) -> u64 {
    count().wrapping_sub(before) as u32 as u64
}

/// Measures the timer of the core this code is running on, and sets it
/// interrupting the core at a steady beat.
pub fn start_timer_on_this_core() {
    // How long the timer is measured for.
    const MEASURE: u64 = 10_000; // microseconds

    // Bit 16 keeps the timer from interrupting while it is measured.
    interrupts::write_controller(TIMER_SETTING, 1 << 16);
    // The timer counts down, one count for every sixteen beats of the
    // core's own clock.
    interrupts::write_controller(TIMER_DIVIDE, 0b0011);
    interrupts::write_controller(TIMER_START, u32::MAX);
    wait(MEASURE);
    let counted = (u32::MAX - interrupts::read_controller(TIMER_NOW)) as u64;

    let counts_a_beat = counted * 1_000_000 / MEASURE / BEATS_A_SECOND;
    if counts_a_beat == 0 || counts_a_beat > u32::MAX as u64 {
        panic!("The timer of a core could not be measured.");
    }
    // This core counts its time from here.
    cores::this().clock_before.store(count(), Ordering::Relaxed);
    // Bit 17 has the timer start again each time it reaches zero.
    interrupts::write_controller(TIMER_SETTING, 1 << 17 | TIMER as u32);
    interrupts::write_controller(TIMER_START, counts_a_beat as u32);
}

/// Called on a core each time its timer interrupts it. `stopped` is what
/// the core was doing, and what this gives back is what it is to go on
/// with.
pub fn tick(stopped: &mut Stopped) -> *mut Stopped {
    // With programs to run, the beat is the schedule's.
    if schedule::has_programs() {
        return schedule::beat(stopped);
    }

    let core = cores::this();
    // Add what the clock has counted since this core last looked.
    let now = count();
    let before = core.clock_before.swap(now, Ordering::Relaxed);
    let passed = now.wrapping_sub(before) as u32 as u64;
    let counted = core.counted.fetch_add(passed, Ordering::Relaxed) + passed;

    let seconds = counted / COUNTS_A_SECOND.load(Ordering::Relaxed);
    if core.seconds.swap(seconds, Ordering::Relaxed) != seconds {
        cores::a_second_has_passed(core, seconds);
    }
    stopped
}
