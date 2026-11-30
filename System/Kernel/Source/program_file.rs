//! The form of a program's file.
//!
//! A program's file holds the program as the processor runs it. The form is
//! xOS's own. It holds only what xOS uses: a short header, the pieces of the
//! program, the places in it that hold an address, and the contents of the
//! pieces. The library every program is joined to is a file of the same
//! form.
//!
//! Every number in the file is eight bytes, lowest byte first. The file is
//! laid out as:
//!
//! ```text
//! the header: eight numbers
//!     the mark         the eight letters "xOS code"
//!     the form         2; any change to this layout makes it another number
//!     the kind         1 for a program, 2 for the library
//!     the size         how much memory the program spans, in bytes; a whole
//!                      number of pages
//!     the beginning    where the program begins, counted from its start
//!     the asking place for the library, the one place in it that asks the
//!                      kernel for things, counted from its start; 0 where
//!                      there is none, as in every program
//!     how many pieces
//!     how many addresses
//! the pieces: five numbers each
//!     where            where the piece goes, counted from the program's
//!                      start; a whole number of pages
//!     size in memory   how much memory the piece takes
//!     place in file    where the piece's contents are in this file
//!     size in file     how long those contents are; the rest of the piece
//!                      starts as zeros
//!     uses             1 if the piece may be run, 2 if it may be changed,
//!                      0 if it may only be read; never both
//! the addresses: one number each
//!     where            a place in the program, counted from its start, that
//!                      holds an address. In the file the place holds the
//!                      address counted from the program's start. Whoever
//!                      puts the program in memory adds where it was put.
//! the contents of the pieces
//! ```
//!
//! The kernel reads this form, and the Workshop writes it, from this one
//! file. A program's file comes from outside the kernel and is not trusted:
//! `read` checks all of it, and gives nothing back if any part is wrong.

pub const MARK: [u8; 8] = *b"xOS code";
pub const FORM: u64 = 2;

/// The kinds of file.
pub const PROGRAM: u64 = 1;
pub const LIBRARY: u64 = 2;

/// What a piece may be used for.
pub const MAY_BE_RUN: u64 = 1;
pub const MAY_BE_CHANGED: u64 = 2;

/// How many bytes the header takes, and each piece's entry.
pub const HEADER: u64 = 8 * 8;
pub const PIECE: u64 = 5 * 8;

/// How memory is counted when it is handed out.
pub const PAGE: u64 = 4096;

/// The most memory a program's file may ask for. It keeps a file from
/// asking for more than could ever be meant.
const LARGEST: u64 = 1 << 30;

/// One piece of a program.
#[derive(Clone, Copy)]
pub struct Piece<'a> {
    /// Where the piece goes, counted from the program's start.
    pub place: u64,
    pub size: u64,
    /// What the piece starts out holding. The rest of it is zeros.
    pub contents: &'a [u8],
    pub may_be_run: bool,
    pub may_be_changed: bool,
}

/// A program's file that has been checked.
pub struct ProgramFile<'a> {
    file: &'a [u8],
    pub kind: u64,
    /// How much memory the program spans.
    pub size: u64,
    /// Where it begins, counted from its start.
    pub beginning: u64,
    /// The one place in the library that asks the kernel for things,
    /// counted from its start, or zero where there is none.
    pub asking_place: u64,
    pieces: u64,
    addresses: u64,
}

impl<'a> ProgramFile<'a> {
    /// Checks a file, and gives it back as a program only if every part of
    /// it is as the form lays down.
    pub fn read(file: &'a [u8]) -> Option<Self> {
        if file.get(..8)? != MARK || number(file, 8)? != FORM {
            return None;
        }
        let program = Self {
            file,
            kind: number(file, 16)?,
            size: number(file, 24)?,
            beginning: number(file, 32)?,
            asking_place: number(file, 40)?,
            pieces: number(file, 48)?,
            addresses: number(file, 56)?,
        };
        if program.kind != PROGRAM && program.kind != LIBRARY {
            return None;
        }
        if program.size == 0 || program.size % PAGE != 0 || program.size > LARGEST {
            return None;
        }
        // The two lists have to fit in the file.
        let length = file.len() as u64;
        let lists = program.pieces.checked_mul(PIECE)?.checked_add(program.addresses.checked_mul(8)?)?;
        if HEADER.checked_add(lists)? > length {
            return None;
        }

        // The pieces come in order, none reaching into the page where the
        // next begins, and all inside the program.
        let mut next_free = 0;
        for index in 0..program.pieces {
            let piece = program.piece_unchecked(index)?;
            if piece.place % PAGE != 0 || piece.place < next_free || piece.size == 0 {
                return None;
            }
            let end = piece.place.checked_add(piece.size)?;
            if end > program.size || piece.contents.len() as u64 > piece.size {
                return None;
            }
            if piece.may_be_run && piece.may_be_changed {
                return None;
            }
            next_free = end.div_ceil(PAGE) * PAGE;
        }

        // Each place that holds an address lies wholly inside a piece. The
        // address it holds is not checked. It is the program's own affair:
        // a program with an address that leads outside itself reaches for
        // memory it does not have, and is stopped like any other that does.
        for index in 0..program.addresses {
            let place = program.address(index);
            let inside = (0..program.pieces).any(|index| {
                let piece = program.piece(index);
                place >= piece.place && place.checked_add(8).is_some_and(|end| end <= piece.place + piece.size)
            });
            if !inside {
                return None;
            }
        }

        // It begins inside a piece that may be run.
        let begins_in_code = (0..program.pieces).any(|index| {
            let piece = program.piece(index);
            piece.may_be_run && program.beginning >= piece.place && program.beginning < piece.place + piece.size
        });
        if !begins_in_code {
            return None;
        }

        // Only the library has a place that asks the kernel, and it lies
        // inside a piece that may be run.
        if program.asking_place != 0 {
            let asks_in_code = (0..program.pieces).any(|index| {
                let piece = program.piece(index);
                piece.may_be_run
                    && program.asking_place >= piece.place
                    && program.asking_place < piece.place + piece.size
            });
            if program.kind != LIBRARY || !asks_in_code {
                return None;
            }
        }
        Some(program)
    }

    pub fn pieces(&self) -> impl Iterator<Item = Piece<'a>> + '_ {
        (0..self.pieces).map(|index| self.piece(index))
    }

    /// The places that hold an address, each counted from the program's
    /// start.
    pub fn addresses(&self) -> impl Iterator<Item = u64> + '_ {
        (0..self.addresses).map(|index| self.address(index))
    }

    fn piece(&self, index: u64) -> Piece<'a> {
        self.piece_unchecked(index).expect("`read` checked every piece")
    }

    fn piece_unchecked(&self, index: u64) -> Option<Piece<'a>> {
        let entry = HEADER + index * PIECE;
        let place_in_file = usize::try_from(number(self.file, entry + 16)?).ok()?;
        let size_in_file = usize::try_from(number(self.file, entry + 24)?).ok()?;
        let uses = number(self.file, entry + 32)?;
        if uses & !(MAY_BE_RUN | MAY_BE_CHANGED) != 0 {
            return None;
        }
        Some(Piece {
            place: number(self.file, entry)?,
            size: number(self.file, entry + 8)?,
            contents: self.file.get(place_in_file..place_in_file.checked_add(size_in_file)?)?,
            may_be_run: uses & MAY_BE_RUN != 0,
            may_be_changed: uses & MAY_BE_CHANGED != 0,
        })
    }

    fn address(&self, index: u64) -> u64 {
        let entry = HEADER + self.pieces * PIECE + index * 8;
        number(self.file, entry).expect("`read` checked that the lists fit")
    }
}

/// The number at a place in a file, if the file reaches that far.
fn number(file: &[u8], place: u64) -> Option<u64> {
    let place = usize::try_from(place).ok()?;
    let bytes = file.get(place..place.checked_add(8)?)?;
    Some(u64::from_le_bytes(bytes.try_into().ok()?))
}
