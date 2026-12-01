//! Converts programs into xOS's own form, and packs the first programs
//! together.
//!
//! Rust's tools produce a program as a file in the form called ELF. xOS has
//! a form of its own for a program's file, laid down in the kernel's
//! `program_file.rs`, which holds only what xOS uses. This takes the one
//! and writes the other.
//!
//! It also writes the First Programs file, laid down in the kernel's
//! `first_programs.rs`: the programs the kernel starts with, until xOS has
//! a filesystem to keep programs in.

// The Workshop writes these two forms and reads them back only to check
// what it wrote, so some of what the kernel uses to read them goes unused
// here.
#[allow(dead_code)]
#[path = "../../System/Kernel/Source/first_programs.rs"]
mod first_programs;
#[allow(dead_code)]
#[path = "../../System/Kernel/Source/program_file.rs"]
mod program_file;

use program_file::{MAY_BE_CHANGED, MAY_BE_RUN, PAGE};
pub use program_file::{LIBRARY, PROGRAM};

/// The level that marks the library in the First Programs file.
pub const THE_LIBRARY: u64 = first_programs::THE_LIBRARY;

/// The mark of a program that is none of xOS's named services, and the
/// marks of the two that have stand-ins so far.
pub const NO_PART: u64 = first_programs::NO_PART;
pub const SUPERVISOR: u64 = first_programs::SUPERVISOR;
pub const ACCESS: u64 = first_programs::ACCESS;

/// One thing to go in the First Programs file: a program, or the library.
pub struct Packed<'a> {
    pub name: &'a str,
    /// Which level it is given processor time at, or `THE_LIBRARY`.
    pub level: u64,
    /// Which of xOS's named services it is, or `NO_PART`.
    pub part: u64,
    /// Whether the kernel starts it as it starts itself.
    pub starts_at_once: bool,
    /// Its file, in xOS's own form.
    pub file: Vec<u8>,
}

/// One piece of a program, as it will be written.
struct Piece {
    place: u64,
    size: u64,
    contents: Vec<u8>,
    uses: u64,
}

/// Converts a program from the form Rust's tools produce into xOS's own.
/// `kind` says whether it is a program or the library.
pub fn convert(elf: &[u8], kind: u64) -> Result<Vec<u8>, String> {
    // The library says where its one place that asks the kernel is, by a
    // name the rest of its file is found by. A program has no such place.
    let asking_place = match kind {
        LIBRARY => named(elf, "xos_asking_place")?.ok_or_else(|| {
            "The library Rust's tools produced does not say where it asks the kernel.".to_string()
        })?,
        _ => 0,
    };
    // The start of the file says what it is: 64-bit, lowest byte first, for
    // x86-64, and built to run wherever it is put.
    let wrong = |what: &str| format!("The file Rust's tools produced {what}.");
    if elf.get(..4) != Some(b"\x7FELF") || elf.get(4..6) != Some(&[2, 1]) {
        return Err(wrong("is not a 64-bit program"));
    }
    if number(elf, 18, 2)? != 62 {
        return Err(wrong("is not for x86-64"));
    }
    if number(elf, 16, 2)? != 3 {
        return Err(wrong("is not built to run wherever it is put"));
    }
    let beginning = number(elf, 24, 8)?;
    let list = number(elf, 32, 8)?;
    let size_of_entry = number(elf, 54, 2)?;
    let count = number(elf, 56, 2)?;

    // The file lists its pieces. The ones to be put in memory become xOS's
    // pieces, and one of the others says where the addresses are listed.
    const TO_LOAD: u64 = 1;
    const NOTES_FOR_LOADING: u64 = 2;
    let mut pieces = Vec::new();
    let mut notes = None;
    for index in 0..count {
        let entry = list + index * size_of_entry;
        let place_in_file = number(elf, entry + 8, 8)?;
        let address = number(elf, entry + 16, 8)?;
        let size_in_file = number(elf, entry + 32, 8)?;
        let size_in_memory = number(elf, entry + 40, 8)?;
        match number(elf, entry, 4)? {
            TO_LOAD => {
                let allowed = number(elf, entry + 4, 4)?;
                let mut uses = 0;
                if allowed & 1 != 0 {
                    uses |= MAY_BE_RUN;
                }
                if allowed & 2 != 0 {
                    uses |= MAY_BE_CHANGED;
                }
                if uses == MAY_BE_RUN | MAY_BE_CHANGED {
                    return Err(wrong("has a piece that may be both run and changed"));
                }
                // A piece of xOS's starts at the start of a page. Where
                // this one starts part-way into a page, zeros fill the gap.
                let gap = address % PAGE;
                let mut contents = vec![0; gap as usize];
                contents.extend(part(elf, place_in_file, size_in_file)?);
                pieces.push(Piece { place: address - gap, size: gap + size_in_memory, contents, uses });
            }
            NOTES_FOR_LOADING => notes = Some(part(elf, place_in_file, size_in_file)?),
            _ => {}
        }
    }
    pieces.sort_by_key(|piece| piece.place);
    let (Some(first), Some(last)) = (pieces.first(), pieces.last()) else {
        return Err(wrong("has nothing in it to put in memory"));
    };
    // Everything is counted from where the first piece starts.
    let start = first.place;
    let size = (last.place + last.size - start).div_ceil(PAGE) * PAGE;
    for piece in &mut pieces {
        piece.place -= start;
    }

    // The places that hold an address. The notes say where the list of them
    // is, how long it is, and how long each entry is. Any other way of
    // listing them, or a need for another file, is refused.
    let mut addresses = Vec::new();
    if let Some(notes) = notes {
        let (mut list, mut size_of_list, mut size_of_entry) = (None, 0, 0);
        for at in (0..notes.len() as u64).step_by(16) {
            let value = number(notes, at + 8, 8)?;
            match number(notes, at, 8)? {
                0 => break,
                7 => list = Some(value),
                8 => size_of_list = value,
                9 => size_of_entry = value,
                1 | 2 | 17 | 18 | 19 | 23 | 35 | 36 => {
                    return Err(wrong("needs something xOS's form has no place for"));
                }
                _ => {}
            }
        }
        if let Some(list) = list {
            if size_of_entry != 24 {
                return Err(wrong("lists its addresses in a way xOS does not read"));
            }
            for index in 0..size_of_list / size_of_entry {
                // Each entry: where the place is, the kind of adjustment,
                // and the address the place is to hold. The list is in the
                // program's memory, so it is found through the pieces.
                let outside = || "The file Rust's tools produced lists its addresses outside itself.".to_string();
                let entry = list.checked_sub(start).ok_or_else(outside)? + index * size_of_entry;
                let place = in_pieces(&pieces, entry, 8)?.checked_sub(start).ok_or_else(outside)?;
                let kind = in_pieces(&pieces, entry + 8, 8)? & 0xFFFF_FFFF;
                let address = in_pieces(&pieces, entry + 16, 8)?.checked_sub(start).ok_or_else(outside)?;
                if kind != 8 {
                    return Err(wrong("needs an address adjusted in a way xOS does not do"));
                }
                // The place is written to hold the address, counted from
                // the program's start.
                let piece = pieces
                    .iter_mut()
                    .find(|piece| place >= piece.place && place + 8 <= piece.place + piece.size)
                    .ok_or_else(|| wrong("has an address outside its pieces"))?;
                let at = (place - piece.place) as usize;
                if piece.contents.len() < at + 8 {
                    piece.contents.resize(at + 8, 0);
                }
                piece.contents[at..at + 8].copy_from_slice(&address.to_le_bytes());
                addresses.push(place);
            }
        }
    }

    // Write it out: the header, the pieces, the addresses, the contents.
    let lists = program_file::HEADER + pieces.len() as u64 * program_file::PIECE + addresses.len() as u64 * 8;
    let mut file = Vec::new();
    file.extend(program_file::MARK);
    let asking_place = match asking_place {
        0 => 0,
        place => place.checked_sub(start).ok_or_else(|| wrong("names a place outside itself"))?,
    };
    let header = [
        program_file::FORM,
        kind,
        size,
        beginning - start,
        asking_place,
        pieces.len() as u64,
        addresses.len() as u64,
    ];
    for value in header {
        file.extend(value.to_le_bytes());
    }
    let mut place_in_file = lists;
    for piece in &pieces {
        for value in [piece.place, piece.size, place_in_file, piece.contents.len() as u64, piece.uses] {
            file.extend(value.to_le_bytes());
        }
        place_in_file += piece.contents.len() as u64;
    }
    for address in &addresses {
        file.extend(address.to_le_bytes());
    }
    for piece in &pieces {
        file.extend(&piece.contents);
    }

    // The kernel will check the file before believing it. If it would
    // refuse this one, better to hear so now.
    if program_file::ProgramFile::read(&file).is_none() {
        return Err("The program file the Workshop wrote is not as the form lays down.".to_string());
    }
    Ok(file)
}

/// Packs program files together as the First Programs file.
pub fn pack(programs: &[Packed]) -> Result<Vec<u8>, String> {
    let mut file = Vec::new();
    file.extend(first_programs::MARK);
    file.extend(first_programs::FORM.to_le_bytes());
    file.extend((programs.len() as u64).to_le_bytes());

    let mut place_in_file = first_programs::HEADER + programs.len() as u64 * first_programs::ENTRY;
    for program in programs {
        let name = program.name;
        if name.is_empty() || name.len() > first_programs::NAME as usize {
            return Err(format!("\"{name}\" is not a name the First Programs file has room for."));
        }
        let mut entry = [0; first_programs::NAME as usize];
        entry[..name.len()].copy_from_slice(name.as_bytes());
        file.extend(entry);
        let numbers = [
            name.len() as u64,
            program.level,
            program.part,
            program.starts_at_once as u64,
            place_in_file,
            program.file.len() as u64,
        ];
        for value in numbers {
            file.extend(value.to_le_bytes());
        }
        place_in_file += program.file.len() as u64;
    }
    for program in programs {
        file.extend(&program.file);
    }

    if first_programs::FirstPrograms::read(&file).is_none_or(|read| read.entries().count() != programs.len()) {
        return Err("The First Programs file the Workshop wrote is not as the form lays down.".to_string());
    }
    Ok(file)
}

/// The address the file gives a name, if the file has that name.
///
/// The form Rust's tools produce carries a list of the names in the
/// program, each with its address, in a table of its own, and the text of
/// the names in another. Both are found through the file's list of tables.
fn named(elf: &[u8], name: &str) -> Result<Option<u64>, String> {
    const LIST_OF_NAMES: u64 = 2;

    let tables = number(elf, 40, 8)?;
    let size_of_table = number(elf, 58, 2)?;
    let count = number(elf, 60, 2)?;
    for index in 0..count {
        let table = tables + index * size_of_table;
        if number(elf, table + 4, 4)? != LIST_OF_NAMES {
            continue;
        }
        let names = part(elf, number(elf, table + 24, 8)?, number(elf, table + 32, 8)?)?;
        // Which table holds the text of these names.
        let texts = tables + number(elf, table + 40, 4)? * size_of_table;
        let texts = part(elf, number(elf, texts + 24, 8)?, number(elf, texts + 32, 8)?)?;
        // Each entry: where its text starts, then other things, then its
        // address eight bytes in.
        for entry in names.chunks_exact(24) {
            let text_at = number(entry, 0, 4)? as usize;
            let text = texts.get(text_at..).unwrap_or_default();
            let text = &text[..text.iter().position(|byte| *byte == 0).unwrap_or(text.len())];
            if text == name.as_bytes() {
                return Ok(Some(number(entry, 8, 8)?));
            }
        }
    }
    Ok(None)
}

/// A stretch of a file.
fn part(file: &[u8], start: u64, size: u64) -> Result<&[u8], String> {
    start
        .checked_add(size)
        .and_then(|end| file.get(start as usize..end as usize))
        .ok_or_else(|| "The file Rust's tools produced is cut short.".to_string())
}

/// A number of `size` bytes in a file, lowest byte first.
fn number(file: &[u8], at: u64, size: u64) -> Result<u64, String> {
    let mut bytes = [0; 8];
    bytes[..size as usize].copy_from_slice(part(file, at, size)?);
    Ok(u64::from_le_bytes(bytes))
}

/// A number of eight bytes at a place in a program's memory, read from the
/// pieces that will fill that memory. `place` is counted from the start of
/// the program.
fn in_pieces(pieces: &[Piece], place: u64, size: u64) -> Result<u64, String> {
    let piece = pieces
        .iter()
        .find(|piece| place >= piece.place && place + size <= piece.place + piece.contents.len() as u64)
        .ok_or_else(|| "The file Rust's tools produced lists its addresses outside itself.".to_string())?;
    let at = (place - piece.place) as usize;
    Ok(u64::from_le_bytes(piece.contents[at..at + 8].try_into().expect("eight bytes")))
}
