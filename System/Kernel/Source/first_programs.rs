//! The form of the First Programs file.
//!
//! Until xOS has a filesystem of its own, the first programs come packed
//! together in one file on the drive xOS is started from. The Workshop
//! packs it, the starting piece puts it in memory, and the kernel starts
//! what is in it. The library every program is joined to travels in it too.
//!
//! Every number in the file is eight bytes, lowest byte first. The file is
//! laid out as:
//!
//! ```text
//! the header: three numbers
//!     the mark         the eight letters "xOSfirst"
//!     the form         2; any change to this layout makes it another number
//!     how many entries
//! the entries: 64 bytes and six numbers each
//!     the name         what the program is called, as text, with zeros
//!                      after it to fill 64 bytes
//!     name length      how many of those bytes are the name
//!     the level        1, 2 or 3 for a program: which of the three levels
//!                      it is given processor time at. 0 for the library,
//!                      which is not a program and has no level.
//!     the part         which of xOS's named services the program is: 1
//!                      Supervisor, 2 Access, 3 Display, 4 Resources, 5
//!                      Filesystem, 6 Logging. 0 for any other program, and
//!                      for the library.
//!     starts at once   1 if the kernel starts the program as it starts
//!                      itself, 0 if the program waits to be started. 0 for
//!                      the library.
//!     place in file    where the entry's program file is in this file
//!     size in file     how long it is
//! the program files
//! ```
//!
//! The kernel reads this form, and the Workshop writes it, from this one
//! file. Like a program's file, it comes from outside the kernel and is
//! checked before it is believed.

pub const MARK: [u8; 8] = *b"xOSfirst";
pub const FORM: u64 = 2;

/// How many bytes the header takes, each entry, and the name in an entry.
pub const HEADER: u64 = 3 * 8;
pub const ENTRY: u64 = NAME + 6 * 8;
pub const NAME: u64 = 64;

/// The level that marks the library.
pub const THE_LIBRARY: u64 = 0;

/// The parts of xOS a program can be marked as: the named services, for
/// which alone the kernel does certain things. Any other program is none.
///
/// All six are named here so that the form is whole. The kernel does
/// nothing yet for most of them, which is why they may go unused.
pub const NO_PART: u64 = 0;
#[allow(dead_code)]
pub const SUPERVISOR: u64 = 1;
#[allow(dead_code)]
pub const ACCESS: u64 = 2;
#[allow(dead_code)]
pub const DISPLAY: u64 = 3;
#[allow(dead_code)]
pub const RESOURCES: u64 = 4;
#[allow(dead_code)]
pub const FILESYSTEM: u64 = 5;
pub const LOGGING: u64 = 6;

/// One entry in the file.
pub struct Entry<'a> {
    pub name: &'a str,
    pub level: u64,
    /// Which of xOS's named services it is, or `NO_PART`.
    pub part: u64,
    /// Whether the kernel starts it as it starts itself.
    pub starts_at_once: bool,
    /// The entry's program file.
    pub file: &'a [u8],
}

/// A First Programs file that has been checked.
pub struct FirstPrograms<'a> {
    file: &'a [u8],
    entries: u64,
}

impl<'a> FirstPrograms<'a> {
    /// Checks a file, and gives it back only if every part of it is as the
    /// form lays down.
    pub fn read(file: &'a [u8]) -> Option<Self> {
        if file.get(..8)? != MARK || number(file, 8)? != FORM {
            return None;
        }
        let programs = Self { file, entries: number(file, 16)? };
        if HEADER.checked_add(programs.entries.checked_mul(ENTRY)?)? > file.len() as u64 {
            return None;
        }
        let mut libraries = 0;
        for index in 0..programs.entries {
            let entry = programs.entry_unchecked(index)?;
            if entry.name.is_empty() || entry.level > 3 || entry.part > LOGGING {
                return None;
            }
            if entry.level == THE_LIBRARY {
                // The library is no part of its own and is never started.
                if entry.part != NO_PART || entry.starts_at_once {
                    return None;
                }
                libraries += 1;
            }
        }
        // There is one library. A file with two does not say which is meant.
        if libraries > 1 {
            return None;
        }
        Some(programs)
    }

    pub fn entries(&self) -> impl Iterator<Item = Entry<'a>> + '_ {
        (0..self.entries).map(|index| self.entry_unchecked(index).expect("`read` checked every entry"))
    }

    fn entry_unchecked(&self, index: u64) -> Option<Entry<'a>> {
        let entry = usize::try_from(HEADER + index * ENTRY).ok()?;
        let name_length = usize::try_from(number(self.file, entry as u64 + NAME)?).ok()?;
        if name_length > NAME as usize {
            return None;
        }
        let starts_at_once = match number(self.file, entry as u64 + NAME + 24)? {
            0 => false,
            1 => true,
            _ => return None,
        };
        let place = usize::try_from(number(self.file, entry as u64 + NAME + 32)?).ok()?;
        let size = usize::try_from(number(self.file, entry as u64 + NAME + 40)?).ok()?;
        Some(Entry {
            name: core::str::from_utf8(self.file.get(entry..entry + name_length)?).ok()?,
            level: number(self.file, entry as u64 + NAME + 8)?,
            part: number(self.file, entry as u64 + NAME + 16)?,
            starts_at_once,
            file: self.file.get(place..place.checked_add(size)?)?,
        })
    }
}

/// The number at a place in a file, if the file reaches that far.
fn number(file: &[u8], place: u64) -> Option<u64> {
    let place = usize::try_from(place).ok()?;
    let bytes = file.get(place..place.checked_add(8)?)?;
    Some(u64::from_le_bytes(bytes.try_into().ok()?))
}
