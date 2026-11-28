//! The last-resort screen writer.
//!
//! It draws text straight onto the basic picture that UEFI provides, white
//! on black. It needs no driver and nothing else in xOS, so it still works
//! when everything else has failed.

use crate::handover::Screen;
use crate::letters::{FIRST, HEIGHT, LETTERS, WIDTH};

const BLACK: u32 = 0x0000_0000;
const WHITE: u32 = 0x00FF_FFFF;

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
}

impl LastResort {
    /// Takes over the screen and clears it.
    ///
    /// # Safety
    ///
    /// `screen` has to describe the real screen, and nothing else may draw
    /// on it from now on.
    pub unsafe fn new(screen: &Screen) -> Self {
        let mut writer = Self {
            first_dot: screen.address as *mut u32,
            row_length: screen.row_length as usize,
            width: screen.width as usize,
            height: screen.height as usize,
            columns: screen.width as usize / WIDTH,
            lines: screen.height as usize / HEIGHT,
            column: 0,
            line: 0,
        };
        writer.clear();
        writer
    }

    /// Writes text, starting where the last text ended.
    pub fn write(&mut self, text: &str) {
        for character in text.chars() {
            if character == '\n' {
                self.next_line();
                continue;
            }
            if self.column == self.columns {
                self.next_line();
            }
            self.draw(character);
            self.column += 1;
        }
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
    }

    /// Draws one letter where the next letter goes.
    fn draw(&mut self, character: char) {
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
        debug_assert!(row < self.height && dot < self.width);
        // Safety: `new` was promised that this is the screen, and the dot is
        // within what the screen shows.
        unsafe {
            self.first_dot
                .add(row * self.row_length + dot)
                .write_volatile(colour);
        }
    }
}
