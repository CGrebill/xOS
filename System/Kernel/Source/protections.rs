//! The processor's own protections.
//!
//! Some processors can be made to leak memory from one program to another,
//! or from the kernel to a program, by way of the guesses a processor makes
//! to save time. Processors also offer to hold the kernel itself back from
//! a program's memory, so that a mistake in the kernel cannot be turned
//! into a way in. Each of these is something the processor offers and the
//! kernel has to switch on. The kernel switches on all that a processor
//! offers, on every core.
//!
//! What a processor offers, it says when asked with the instruction
//! `cpuid`, a bit for each thing. The bits and the registers named here are
//! laid down in Intel's Software Developer's Manual, volume 3, sections 2.5
//! and 4.6, and its volume 4 for the numbered registers; and in AMD's
//! Architecture Programmer's Manual, volume 3, appendix E.4.7.
//!
//! Three leaks have no switch, and are not covered here: see the known
//! issues.

use core::arch::asm;
use core::arch::x86_64::{__cpuid, __cpuid_count};
use core::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use crate::interrupts::{register, set_register};

/// Whether the processor holds the kernel back from a program's memory.
/// The code the processor arrives at reads this: a program can set, for
/// itself, the one flag that lifts that protection, so the flag is cleared
/// on every arrival, by an instruction only such a processor knows.
pub static HOLDS_KERNEL_BACK: AtomicU8 = AtomicU8::new(0);

/// Whether the processor's small buffers are to be emptied on the way back
/// to a program, which the code that goes back reads.
pub static EMPTIES_BUFFERS: AtomicU8 = AtomicU8::new(0);

/// Whether the processor can be told to forget its guesses, which is done
/// when a core changes from one program to another.
static FORGETS_GUESSES: AtomicBool = AtomicBool::new(false);

/// The instruction that empties the buffers takes the name of a segment,
/// and it has to be one that may be changed: the kernel's own data.
pub static SEGMENT_FOR_EMPTYING: u16 = 0x10;

/// In the processor's register `cr4`: the kernel never runs a program's
/// memory, the kernel never touches a program's memory, and a program
/// cannot ask where the kernel's tables are.
const NEVER_RUNS_A_PROGRAMS: u64 = 1 << 20;
const NEVER_TOUCHES_A_PROGRAMS: u64 = 1 << 21;
const TABLES_KEPT_FROM_PROGRAMS: u64 = 1 << 11;

/// The numbered register that governs guessing, and its bits: guesses of
/// what runs next kept apart between a program and the kernel, kept apart
/// between a core and its twin, and no guessing past a write that has not
/// finished.
const GUESSING: u32 = 0x48;
const KEPT_APART: u64 = 1 << 0;
const KEPT_FROM_THE_TWIN: u64 = 1 << 1;
const NOT_PAST_A_WRITE: u64 = 1 << 2;

/// The numbered register that has the processor forget its guesses, when
/// its lowest bit is written.
const FORGET: u32 = 0x49;

/// Where some AMD processors, and computers that stand in for them, keep
/// "no guessing past a write" when the register above does not have it.
const GUESSING_ELSEWHERE: u32 = 0xC001_011F;

/// What the processor offers.
struct Offered {
    /// The bits to set in `cr4`.
    in_cr4: u64,
    holds_kernel_back: bool,
    /// The bits to set in the register that governs guessing.
    in_guessing: u64,
    not_past_a_write_elsewhere: bool,
    forgets_guesses: bool,
    empties_buffers: bool,
}

fn offered() -> Offered {
    let has = |value: u32, bit: u32| value & 1 << bit != 0;

    // One list says what the processor has in the way of holding the kernel
    // back, and, on Intel's processors, in the way of guessing.
    let list = __cpuid_count(7, 0);
    let (holds_back_from_running, holds_kernel_back, keeps_tables) =
        (has(list.ebx, 7), has(list.ebx, 20), has(list.ecx, 2));
    // AMD's processors say what they have in the way of guessing in a list
    // of their own, where the processor has that list.
    let amds = if __cpuid(0x8000_0000).eax >= 0x8000_0008 { __cpuid(0x8000_0008).ebx } else { 0 };

    let mut in_cr4 = 0;
    if holds_back_from_running {
        in_cr4 |= NEVER_RUNS_A_PROGRAMS;
    }
    if holds_kernel_back {
        in_cr4 |= NEVER_TOUCHES_A_PROGRAMS;
    }
    if keeps_tables {
        in_cr4 |= TABLES_KEPT_FROM_PROGRAMS;
    }

    let mut in_guessing = 0;
    if has(list.edx, 26) || has(amds, 14) {
        in_guessing |= KEPT_APART;
    }
    if has(list.edx, 27) || has(amds, 15) {
        in_guessing |= KEPT_FROM_THE_TWIN;
    }
    if has(list.edx, 31) || has(amds, 24) {
        in_guessing |= NOT_PAST_A_WRITE;
    }

    Offered {
        in_cr4,
        holds_kernel_back,
        in_guessing,
        not_past_a_write_elsewhere: in_guessing & NOT_PAST_A_WRITE == 0 && has(amds, 25),
        forgets_guesses: has(list.edx, 26) || has(amds, 12),
        empties_buffers: has(list.edx, 10),
    }
}

/// Switches on, on the core this code is running on, every protection the
/// processor offers, and checks that each one took.
pub fn switch_on() {
    let offered = offered();

    if offered.in_cr4 != 0 {
        let now: u64;
        // Safety: every bit set here is one the processor has just said it
        // has, and the kernel neither runs nor touches a program's memory
        // by a program's own addresses.
        unsafe {
            asm!(
                "mov {scratch}, cr4",
                "or {scratch}, {wanted}",
                "mov cr4, {scratch}",
                "mov {now}, cr4",
                scratch = out(reg) _,
                wanted = in(reg) offered.in_cr4,
                now = out(reg) now,
                options(nomem, nostack),
            );
        }
        check(now & offered.in_cr4 == offered.in_cr4);
    }
    if offered.holds_kernel_back {
        // Safety: the instruction is one a processor with this protection
        // knows. It clears the flag that lifts the protection.
        unsafe { asm!("clac", options(nomem, nostack)) };
        HOLDS_KERNEL_BACK.store(1, Ordering::Release);
    }

    if offered.in_guessing != 0 {
        // Safety: the processor has said it has this register and these
        // bits of it.
        unsafe { set_register(GUESSING, register(GUESSING) | offered.in_guessing) };
        check(register(GUESSING) & offered.in_guessing == offered.in_guessing);
    }
    if offered.not_past_a_write_elsewhere {
        // Safety: the processor has said it has this register.
        unsafe { set_register(GUESSING_ELSEWHERE, register(GUESSING_ELSEWHERE) | NOT_PAST_A_WRITE) };
        check(register(GUESSING_ELSEWHERE) & NOT_PAST_A_WRITE != 0);
    }

    FORGETS_GUESSES.store(offered.forgets_guesses, Ordering::Release);
    EMPTIES_BUFFERS.store(offered.empties_buffers as u8, Ordering::Release);
}

fn check(took: bool) {
    if !took {
        panic!("The processor would not switch on a protection it offers.");
    }
}

/// Has the processor forget its guesses about what runs next. Done on a
/// core as it changes from one program to another, so that what the first
/// taught the processor cannot steer it while the second runs.
pub fn forget_guesses() {
    if FORGETS_GUESSES.load(Ordering::Acquire) {
        // Safety: the processor has said it has this register.
        unsafe { set_register(FORGET, 1) };
    }
}
