//! What the kernel does when it fails.
//!
//! It stops every core, clears the screen, and has the last-resort writer
//! say what happened and where. Then it does nothing more.
//!
//! The kernel can fail in two ways. It can notice for itself that it cannot
//! go on, or the processor can refuse to go on and report a fault. Both
//! end here, and neither waits for anything on the way: not for the screen,
//! and not for another core.

use core::fmt::{self, Write};
use core::panic::PanicInfo;
use core::sync::atomic::{AtomicBool, Ordering};

use crate::interrupts::{self, Stopped};
use crate::{cores, last_resort};

/// Whether the kernel has failed.
static UNDER_WAY: AtomicBool = AtomicBool::new(false);

pub fn under_way() -> bool {
    UNDER_WAY.load(Ordering::SeqCst)
}

/// Where the kernel failed.
enum Place<'a> {
    /// A line of the kernel's own code.
    Line { file: &'a str, line: u32 },
    /// An instruction, and for a fault over memory, the memory it reached
    /// for.
    Instruction { address: u64, reaching_for: Option<u64> },
    Unknown,
}

impl fmt::Display for Place<'_> {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Place::Line { file, line } => write!(to, "{file}, line {line}"),
            Place::Instruction { address, reaching_for: None } => {
                write!(to, "the instruction at {address:016X}")
            }
            Place::Instruction { address, reaching_for: Some(memory) } => {
                write!(to, "the instruction at {address:016X}, reaching for {memory:016X}")
            }
            Place::Unknown => write!(to, "a place the kernel could not tell"),
        }
    }
}

/// Stops the kernel and says why.
fn stop(what_happened: fmt::Arguments, place: Place) -> ! {
    interrupts::turn_away();
    // Only the first failure is reported. A core that fails while another
    // is already saying why, or that fails again while saying why itself,
    // rests.
    if UNDER_WAY.swap(true, Ordering::SeqCst) {
        rest_forever();
    }
    let core = cores::number_of_this_core();
    cores::stop_the_others();

    // The whole message is put together first and written in one piece, so
    // that the writer can keep whole words on a line.
    let mut message = Message::new();
    let _ = write!(
        message,
        "The xOS kernel has stopped.\n\nWhat happened: {what_happened}\nWhere: {place}, on core {core}."
    );
    // Safety: the other cores have been stopped.
    if let Some(mut screen) = unsafe { last_resort::take_by_force() } {
        screen.write(message.text());
    }
    rest_forever()
}

/// Rests this core for good.
pub fn rest_forever() -> ! {
    loop {
        interrupts::turn_away();
        interrupts::rest();
    }
}

/// Where a failure the kernel notices for itself ends up. Rust calls this.
#[panic_handler]
fn noticed(failure: &PanicInfo) -> ! {
    let place = match failure.location() {
        Some(location) => Place::Line { file: location.file(), line: location.line() },
        None => Place::Unknown,
    };
    stop(format_args!("{}", failure.message()), place)
}

/// Where a fault the processor reports ends up.
pub fn fault(stopped: &Stopped) -> ! {
    // The memory the processor could not reach, when that was the trouble,
    // is left by the processor in its register `cr2`.
    let reaching_for = (stopped.number == interrupts::NOT_IN_THE_MAP).then(|| {
        let memory: u64;
        // Safety: reads a register and touches no memory.
        unsafe { core::arch::asm!("mov {}, cr2", out(reg) memory, options(nomem, nostack)) };
        memory
    });
    let place = Place::Instruction { address: stopped.instruction, reaching_for };

    // For a fault over memory, the detail says what kind: bit 0, that the
    // memory was in the map but not allowed; bit 1, that it was being
    // changed; bit 4, that it was being run.
    let detail = stopped.detail;
    let what_happened = match stopped.number {
        0 => "The kernel divided by zero (divide error).",
        1 => "The processor stopped for a debugger, and there is none (debug exception).",
        2 => "The computer's hardware reported a serious fault (non-maskable interrupt).",
        3 => "The kernel reached a stopping point left for a debugger, and there is none (breakpoint).",
        4 => "A sum in the kernel went past what its number can hold (overflow).",
        5 => "The kernel went past the end of a list (bound range exceeded).",
        6 => "The kernel reached an instruction the processor does not know (invalid opcode).",
        7 => "The kernel used a part of the processor that is switched off (device not available).",
        8 => "A second fault happened while the processor was dealing with a first (double fault).",
        10 => "The processor's table of stacks is wrong (invalid TSS).",
        11 => "The processor's table of segments is wrong (segment not present).",
        12 => "The kernel's stack is not where the processor was told (stack-segment fault).",
        13 => "The kernel did something the processor does not allow (general protection fault).",
        14 if detail & 1 << 4 != 0 => "The kernel tried to run memory that may not be run (page fault).",
        14 if detail & 1 << 0 == 0 => "The kernel reached for memory that is not there (page fault).",
        14 if detail & 1 << 1 != 0 => "The kernel tried to change memory that may only be read (page fault).",
        14 => "The kernel reached for memory it is not allowed (page fault).",
        16 => "A calculation with fractions failed (x87 floating-point exception).",
        17 => "The kernel reached for memory at an address the processor will not take (alignment check).",
        18 => "The processor found a fault in the computer's hardware (machine check).",
        19 => "A calculation on many numbers at once failed (SIMD floating-point exception).",
        number => stop(
            format_args!("The processor reported a fault xOS has no words for (exception {number})."),
            place,
        ),
    };
    stop(format_args!("{what_happened}"), place)
}

/// Room to put a message together in. What does not fit is left off.
struct Message {
    letters: [u8; 1024],
    length: usize,
}

impl Message {
    fn new() -> Self {
        Self { letters: [0; 1024], length: 0 }
    }

    fn text(&self) -> &str {
        // Only whole characters are ever put in.
        core::str::from_utf8(&self.letters[..self.length]).unwrap_or("")
    }
}

impl Write for Message {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for character in text.chars() {
            let size = character.len_utf8();
            if self.length + size > self.letters.len() {
                break;
            }
            character.encode_utf8(&mut self.letters[self.length..]);
            self.length += size;
        }
        Ok(())
    }
}
