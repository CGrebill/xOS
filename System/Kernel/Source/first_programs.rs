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
//!     the form         1; any change to this layout makes it another number
//!     how many entries
//! the entries: 64 bytes and four numbers each
//!     the name         what the program is called, as text, with zeros
//!                      after it to fill 64 bytes
//!     name length      how many of those bytes are the name
//!     the level        1, 2 or 3 for a program: which of the three levels
//!                      it is given processor time at. 0 for the library,
//!                      which is not a program and has no level.
//!     place in file    where the entry's program file is in this file
//!     size in file     how long it is
//! the program files
//! ```
//!
//! The kernel reads this form, and the Workshop writes it, from this one
//! file. Like a program's file, it comes from outside the kernel and is
//! checked before it is believed.

pub const MARK: [u8; 8] = *b"xOSfirst";
pub const FORM: u64 = 1;

/// How many bytes the header takes, each entry, and the name in an entry.
pub const HEADER: u64 = 3 * 8;
pub const ENTRY: u64 = NAME + 4 * 8;
pub const NAME: u64 = 64;

/// The level that marks the library.
pub const THE_LIBRARY: u64 = 0;

/// One entry in the file.
pub struct Entry<'a> {
    pub name: &'a str,
    pub level: u64,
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
            if entry.name.is_empty() || entry.level > 3 {
                return None;
            }
            if entry.level == THE_LIBRARY {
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
        let place = usize::try_from(number(self.file, entry as u64 + NAME + 16)?).ok()?;
        let size = usize::try_from(number(self.file, entry as u64 + NAME + 24)?).ok()?;
        Some(Entry {
            name: core::str::from_utf8(self.file.get(entry..entry + name_length)?).ok()?,
            level: number(self.file, entry as u64 + NAME + 8)?,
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
