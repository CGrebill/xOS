//! The last-resort screen writer.
//!
//! It draws text straight onto the basic picture that UEFI provides, white
//! on black. It needs no driver and nothing else in xOS, so it still works
//! when everything else has failed.

use core::fmt;
use core::sync::atomic::{AtomicPtr, Ordering};

use crate::cores::Lock;
use crate::handover::{ALL_MEMORY, Screen};
use crate::letters::{FIRST, HEIGHT, LETTERS, WIDTH};

const BLACK: u32 = 0x0000_0000;
const WHITE: u32 = 0x00FF_FFFF;

/// The screen as the starting piece described it. A kernel that has failed
/// makes itself a new writer from this, without waiting for anything.
static SCREEN: AtomicPtr<Screen> = AtomicPtr::new(core::ptr::null_mut());

/// The one writer, which the cores take turns with.
static WRITER: Lock<Option<LastResort>> = Lock::new(None);

/// Takes over the screen and clears it.
///
/// # Safety
///
/// `screen` has to describe the real screen, and nothing else may draw on
/// it from now on.
pub unsafe fn begin(screen: &'static Screen) {
    SCREEN.store(screen as *const Screen as *mut Screen, Ordering::Release);
    *WRITER.hold() = Some(LastResort::new(screen));
}

/// Writes text, starting where the last text ended.
pub fn write(text: fmt::Arguments) {
    if let Some(writer) = WRITER.hold().as_mut() {
        let _ = fmt::Write::write_fmt(writer, text);
    }
}

/// Writes text as the whole of one line, counted from the top of the screen
/// with the top line as 0, in place of whatever was on that line. A line
/// the screen has no room for is not written.
pub fn write_line(line: usize, text: fmt::Arguments) {
    if let Some(writer) = WRITER.hold().as_mut() {
        writer.write_line(line, text);
    }
}

/// How many lines of text the screen holds.
pub fn lines() -> usize {
    WRITER.hold().as_ref().map_or(0, |writer| writer.lines)
}

/// Keeps every other core from the screen for as long as what this gives
/// back is held.
pub fn hold() -> impl Drop {
    WRITER.hold()
}

/// Makes a new writer on a cleared screen, whoever was writing before. This
/// is for a kernel that has failed: it waits for nothing and no one.
///
/// # Safety
///
/// Every other core has to have been stopped.
pub unsafe fn take_by_force() -> Option<LastResort> {
    let screen = SCREEN.load(Ordering::Acquire);
    // Safety: `begin` stored a screen that lasts for good, or nothing.
    unsafe { screen.as_ref() }.map(LastResort::new)
}

pub struct LastResort {
    first_dot: *mut u32,
    row_length: usize,
    /// How many dots the screen shows, across and down.
    width: usize,
    height: usize,
    /// How many letters fit across the screen, and how many lines down.
    columns: usize,
    lines: usize,
    /// Where the next letter goes.
    column: usize,
    line: usize,
    /// How far along each line there is writing, for the lines this has room
    /// to keep note of. It saves clearing the whole of a line that is
    /// written afresh, which matters when many cores each write a line.
    ends: [u16; LINES_NOTED],
}

const LINES_NOTED: usize = 128;

// Safety: the writer holds only the address of the screen, which is the
// same for every core.
unsafe impl Send for LastResort {}

impl LastResort {
    fn new(screen: &Screen) -> Self {
        let mut writer = Self {
            first_dot: (ALL_MEMORY + screen.address) as *mut u32,
            row_length: screen.row_length as usize,
            width: screen.width as usize,
            height: screen.height as usize,
            columns: screen.width as usize / WIDTH,
            lines: screen.height as usize / HEIGHT,
            column: 0,
            line: 0,
            ends: [0; LINES_NOTED],
        };
        writer.clear();
        writer
    }

    /// Writes text, starting where the last text ended. A word that does
    /// not fit on what is left of a line goes on the next.
    pub fn write(&mut self, text: &str) {
        let mut rest = text;
        while !rest.is_empty() {
            let end = rest.find([' ', '\n']).unwrap_or(rest.len());
            let (word, after) = rest.split_at(end);
            let length = word.chars().count();
            if self.column > 0 && self.column + length > self.columns && length <= self.columns {
                self.next_line();
            }
            for character in word.chars() {
                self.put(character);
            }

            let mut after = after.chars();
            match after.next() {
                Some('\n') => self.next_line(),
                // A space at the very end of a line is not needed.
                Some(_) if self.column < self.columns => self.put(' '),
                _ => {}
            }
            rest = after.as_str();
        }
    }

    fn write_line(&mut self, line: usize, text: fmt::Arguments) {
        if line >= self.lines {
            return;
        }
        let (column, usual_line) = (self.column, self.line);
        (self.column, self.line) = (0, line);
        // What was on the line before is cleared only as far as it went.
        let end_before = self.ends.get(line).map_or(self.columns, |end| *end as usize);
        if let Some(end) = self.ends.get_mut(line) {
            *end = 0;
        }
        let _ = fmt::Write::write_fmt(&mut OneLine(self), text);
        while self.column < end_before {
            self.draw(' ');
            self.column += 1;
        }
        (self.column, self.line) = (column, usual_line);
    }

    /// Puts one letter where the next letter goes, on a new line if the
    /// line is full.
    fn put(&mut self, character: char) {
        if self.column == self.columns {
            self.next_line();
        }
        self.draw(character);
        self.column += 1;
    }

    fn next_line(&mut self) {
        self.column = 0;
        self.line += 1;
        // When the screen is full, start again from an empty one. The
        // newest words are the ones that matter.
        if self.line == self.lines {
            self.clear();
        }
    }

    /// Makes the whole screen black, including the strips at the right and
    /// the foot that are too narrow to hold a letter.
    fn clear(&mut self) {
        for row in 0..self.height {
            for dot in 0..self.width {
                self.set(row, dot, BLACK);
            }
        }
        self.column = 0;
        self.line = 0;
        self.ends = [0; LINES_NOTED];
    }

    /// Draws one letter where the next letter goes.
    fn draw(&mut self, character: char) {
        if character != ' '
            && let Some(end) = self.ends.get_mut(self.line)
        {
            *end = (*end).max(self.column as u16 + 1);
        }
        // A character there is no letter for is drawn as a question mark.
        let number = (character as usize).wrapping_sub(FIRST as usize);
        let letter = LETTERS
            .get(number)
            .unwrap_or(&LETTERS['?' as usize - FIRST as usize]);
        for (row, dots) in letter.iter().enumerate() {
            for dot in 0..WIDTH {
                let drawn = dots & (0x8000 >> dot) != 0;
                self.set(
                    self.line * HEIGHT + row,
                    self.column * WIDTH + dot,
                    if drawn { WHITE } else { BLACK },
                );
            }
        }
    }

    /// Gives one dot of the screen a colour. `row` counts down from the top
    /// and `dot` counts across from the left.
    fn set(&mut self, row: usize, dot: usize, colour: u32) {
        if row >= self.height || dot >= self.width {
            return;
        }
        // Safety: the writer was made from a true description of the
        // screen, and the dot is within what the screen shows.
        unsafe {
            self.first_dot
                .add(row * self.row_length + dot)
                .write_volatile(colour);
        }
    }
}

impl fmt::Write for LastResort {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.write(text);
        Ok(())
    }
}

/// Writes on one line only: what does not fit on the line is left off.
struct OneLine<'a>(&'a mut LastResort);

impl fmt::Write for OneLine<'_> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for character in text.chars() {
            if self.0.column == self.0.columns {
                break;
            }
            self.0.draw(character);
            self.0.column += 1;
        }
        Ok(())
    }
}
