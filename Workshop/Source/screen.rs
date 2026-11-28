//! Takes pictures of QEMU's screen and reads the letters off them.
//!
//! The kernel reports by writing on the screen and in no other way, so a
//! test learns what xOS said by looking. The last-resort writer draws a
//! known set of letters on a fixed grid, which makes its writing exact
//! enough to read back dot for dot.

#[path = "../../System/Kernel/Source/letters.rs"]
mod letters;

use std::fs;
use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use letters::{FIRST, HEIGHT, LETTERS, WIDTH};

/// What QEMU's monitor writes when it is ready for a command. The monitor
/// is how a running QEMU is told to do things.
const READY: &[u8] = b"(qemu) ";

/// How long the monitor is given to answer.
const PATIENCE: Duration = Duration::from_secs(5);

/// A picture of the screen: three bytes to a dot, for its red, green and
/// blue, row after row from the top left.
pub struct Picture {
    width: usize,
    height: usize,
    dots: Vec<u8>,
}

/// Asks QEMU, through its monitor, to save a picture of its screen, then
/// reads the picture.
pub fn take_picture(monitor: &Path, picture: &Path) -> Result<Picture, String> {
    let _ = fs::remove_file(picture);

    let failed = |error: io::Error| format!("QEMU's monitor did not answer: {error}");
    let mut monitor = UnixStream::connect(monitor).map_err(failed)?;
    monitor.set_read_timeout(Some(PATIENCE)).map_err(failed)?;
    wait_until_ready(&mut monitor).map_err(failed)?;
    let command = format!("screendump \"{}\"\n", in_quotes(picture));
    monitor.write_all(command.as_bytes()).map_err(failed)?;
    // The monitor is ready again only once the picture is saved.
    wait_until_ready(&mut monitor).map_err(failed)?;

    let file = fs::read(picture)
        .map_err(|error| format!("{} could not be read: {error}", picture.display()))?;
    Picture::from_ppm(&file)
        .ok_or_else(|| format!("{} is not a picture in the form expected.", picture.display()))
}

fn wait_until_ready(monitor: &mut UnixStream) -> io::Result<()> {
    let mut heard = Vec::new();
    let mut buffer = [0; 1024];
    while !heard.ends_with(READY) {
        let count = monitor.read(&mut buffer)?;
        if count == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        heard.extend(&buffer[..count]);
    }
    Ok(())
}

/// The monitor takes a path inside quotes, where a quote or a backslash
/// that belongs to the path has a backslash put before it.
fn in_quotes(path: &Path) -> String {
    path.display().to_string().replace('\\', "\\\\").replace('"', "\\\"")
}

impl Picture {
    /// Reads a picture in the form QEMU saves it, called PPM: the letters
    /// `P6`, then the width, the height and the brightest value a colour can
    /// have, as written numbers with a space or a new line after each, and
    /// then the dots.
    fn from_ppm(file: &[u8]) -> Option<Picture> {
        let mut rest = file;
        let mut word = || {
            let end = rest.iter().position(u8::is_ascii_whitespace)?;
            let word = std::str::from_utf8(&rest[..end]).ok()?;
            rest = &rest[end + 1..];
            Some(word)
        };
        if word()? != "P6" {
            return None;
        }
        let width: usize = word()?.parse().ok()?;
        let height: usize = word()?.parse().ok()?;
        if word()? != "255" || rest.len() != width * height * 3 {
            return None;
        }
        Some(Picture { width, height, dots: rest.to_vec() })
    }

    /// Reads the writing on the screen, a line of text for each line of
    /// letters, without the empty space at the end of a line. A place on the
    /// grid that holds something other than one of the letters reads as `�`.
    pub fn read(&self) -> Vec<String> {
        (0..self.height / HEIGHT)
            .map(|line| {
                let text: String = (0..self.width / WIDTH)
                    .map(|column| self.letter_at(line, column))
                    .collect();
                text.trim_end_matches(' ').to_string()
            })
            .collect()
    }

    /// Whether the strips at the right and the foot of the screen, which are
    /// too narrow to hold a letter, are black.
    pub fn edges_are_black(&self) -> bool {
        let right = self.width / WIDTH * WIDTH;
        let foot = self.height / HEIGHT * HEIGHT;
        (0..self.height).all(|row| {
            (0..self.width)
                .filter(|dot| row >= foot || *dot >= right)
                .all(|dot| {
                    let at = (row * self.width + dot) * 3;
                    self.dots[at..at + 3] == [0, 0, 0]
                })
        })
    }

    fn letter_at(&self, line: usize, column: usize) -> char {
        const UNKNOWN: char = '\u{FFFD}';

        let mut seen = [0u16; HEIGHT];
        for (row, dots) in seen.iter_mut().enumerate() {
            for dot in 0..WIDTH {
                let at = ((line * HEIGHT + row) * self.width + column * WIDTH + dot) * 3;
                match self.dots[at..at + 3] {
                    [0, 0, 0] => {}
                    [255, 255, 255] => *dots |= 0x8000 >> dot,
                    // The writer draws in black and white only.
                    _ => return UNKNOWN,
                }
            }
        }
        match LETTERS.iter().position(|letter| *letter == seen) {
            Some(number) => char::from_u32(FIRST as u32 + number as u32).unwrap_or(UNKNOWN),
            None => UNKNOWN,
        }
    }
}
