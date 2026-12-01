//! A program: its map of memory and its threads.
//!
//! A program runs outside the kernel, with none of the kernel's power. It
//! has a map of memory of its own, in which it can reach its own memory,
//! the library's, and nothing else. It has one thread or more, each of
//! which is something a core can be running.
//!
//! The kernel starts the programs in the First Programs file and no others.
//! From stage 5 that will be Supervisor alone, which starts the rest.
//!
//! What is here is kept in order by `schedule`. Once the cores are running
//! programs, nothing in this file is touched unless the schedule is held.
//! Before that, while the first core alone makes the first programs, there
//! is no other core to keep out.

use core::fmt;
use core::sync::atomic::{AtomicU64, Ordering};

use crate::first_programs::Entry;
use crate::handover::PAGE;
use crate::interrupts::{PROGRAM_CODE, PROGRAM_DATA, Stopped};
use crate::program_file::{LIBRARY, PROGRAM, ProgramFile};
use crate::{failure, memory, schedule};

/// Where in a program's half of all addresses each thing goes. They are the
/// same in every program, since every program has a map of its own.
const PROGRAM_AT: u64 = 0x0000_0000_0040_0000;
const MEMORY_AT: u64 = 0x0000_1000_0000_0000;
const LIBRARY_AT: u64 = 0x0000_7000_0000_0000;
const STACKS_AT: u64 = 0x0000_7800_0000_0000;

/// How many pages of addresses are set aside, from `MEMORY_AT`, for the
/// memory a program is given as it runs: a terabyte's worth.
const MEMORY_SPAN: u64 = 1 << 28;

/// How many stretches of those addresses the kernel keeps note of as given
/// back and free to be used again.
const FREE_STRETCHES: usize = 128;

/// How large a stack each thread has in its program, and how large a stack
/// the kernel keeps for it, for when the thread is in the kernel.
const STACK_PAGES: u64 = 16;
const KERNELS_STACK_PAGES: u64 = 8;

/// The most threads one program can have.
pub const MOST_THREADS: usize = 1024;

/// The one place in the library that asks the kernel, as an address in a
/// program: where the processor goes back to after such a call. It is the
/// same in every program. Zero until the library has been read.
static ASKING_PLACE: AtomicU64 = AtomicU64::new(0);

/// Where a call to the kernel has to go back to, to have come through the
/// library.
pub fn asking_place() -> u64 {
    ASKING_PLACE.load(Ordering::Relaxed)
}

/// How a program stands.
#[derive(Clone, Copy, PartialEq)]
pub enum State {
    /// It is in the First Programs file and has not been started.
    NotStarted,
    Running,
    /// It ended by its own choice.
    Ended,
    /// Supervisor had it ended.
    EndedBySupervisor,
    /// The kernel stopped it, for the reason given.
    Stopped(&'static str),
}

pub struct Program {
    name: [u8; 64],
    name_length: usize,
    /// Which of xOS's named services it is, as the First Programs file
    /// marks it, or none.
    pub part: u64,
    /// Its file, as it is in the First Programs file, which the kernel
    /// keeps in memory. A program is started from this, each time.
    file: &'static [u8],
    /// Which of the three levels it is given processor time at.
    pub level: usize,
    pub state: State,
    /// The real address of the top table of its map.
    pub map: u64,
    /// Which line of the screen is its.
    pub line: usize,
    /// How many threads it has.
    pub threads: usize,
    /// Its threads that are ready to run, in the order they will.
    pub first_ready: *mut Thread,
    pub last_ready: *mut Thread,
    /// How much processor time it has had, for sharing, and how much in the
    /// second now passing, for showing. Both in counts of the clock.
    pub used: u64,
    pub used_this_second: u64,
    /// Which of the places for a thread's stack in its memory are in use,
    /// a bit for each. A thread that ends leaves its place, and the memory
    /// in it, for the next thread the program starts, so a program that
    /// starts and ends threads for ever never has more stacks than it has
    /// had threads at one time.
    stacks_in_use: [u64; MOST_THREADS / 64],
    /// How much memory of its own it has, in pages: what its file laid out,
    /// its copy of the library's changing parts, its threads' stacks, and
    /// what it has been given as it ran.
    pub pages: u64,
    /// How many times it has been started. Memory it lent is still lent
    /// after it has ended, and is told apart from the memory of the same
    /// program started again by this.
    pub starts: u64,
    /// How many connections it holds, and the connections themselves.
    pub connections: usize,
    pub held: crate::connections::Held,
    /// How far the addresses for memory given as it runs have been used, in
    /// pages from `MEMORY_AT`, and the stretches before that point that
    /// were given back: where each starts, in pages from `MEMORY_AT`, and
    /// how many pages long it is. Addresses are used again before new ones,
    /// so that the tables of the map do not grow without end.
    memory_used_to: u64,
    free_stretches: [(u64, u64); FREE_STRETCHES],
    free_stretch_count: usize,
}

impl Program {
    pub fn name(&self) -> &str {
        core::str::from_utf8(&self.name[..self.name_length]).unwrap_or("?")
    }

    /// Whether nothing of it is left running or in memory, so that it can
    /// be started. A program just ended can still have a thread on another
    /// core for a moment, and is not gone until that thread is.
    pub fn is_gone(&self) -> bool {
        self.state != State::Running && self.threads == 0 && self.map == 0
    }

    /// Notes that a thread of this program has ended, and that the place
    /// its stack had is free.
    pub fn thread_has_ended(&mut self, thread: &Thread) {
        self.threads -= 1;
        self.stacks_in_use[thread.place_of_stack / 64] &= !(1 << (thread.place_of_stack % 64));
    }
}

/// A thread: something a core can be running. It sits at the top of the
/// stack the kernel keeps for it.
pub struct Thread {
    pub program: *mut Program,
    /// Which place for a stack in its program's memory is this thread's.
    place_of_stack: usize,
    /// What the thread was doing when it was last stopped, kept on the
    /// kernel's stack for it.
    pub stopped: *mut Stopped,
    /// The next thread in whichever line this one is waiting in.
    pub next: *mut Thread,
    /// When a thread that is waiting is to go on, by the schedule's clock.
    pub wake_at: u64,
    /// Whether it is waiting for news of its program's connections, and so
    /// is to go on as soon as there is some.
    pub awaits_news: bool,
}

impl Thread {
    /// The top of the kernel's stack for this thread, which is where the
    /// thread itself begins.
    pub fn stack(&self) -> u64 {
        self as *const Thread as u64
    }
}

/// The library, put in memory once and shared by every program.
pub struct Library {
    /// Where its code begins every program's first thread, as an address in
    /// a program.
    beginning: u64,
    /// One entry for each page of it: where the page goes, the real address
    /// of the page, and what it may be used for.
    pages: *mut LibraryPage,
    count: usize,
}

#[derive(Clone, Copy)]
struct LibraryPage {
    address: u64,
    page: u64,
    may_be_run: bool,
    may_be_changed: bool,
}

impl Library {
    pub const fn none() -> Self {
        Self { beginning: 0, pages: core::ptr::null_mut(), count: 0 }
    }

    /// Puts the library in memory from its file.
    pub fn read(file: &[u8]) -> Self {
        let Some(library) = ProgramFile::read(file).filter(|library| library.kind == LIBRARY) else {
            panic!("The library in the First Programs file is damaged.");
        };
        // A library that does not say where it asks the kernel is one no
        // program could ask anything through.
        if library.asking_place == 0 {
            panic!("The library in the First Programs file is damaged.");
        }
        ASKING_PLACE.store(LIBRARY_AT + library.asking_place, Ordering::Relaxed);
        // The list of its pages is kept in one page.
        let pages: *mut LibraryPage = memory::at(memory::take_page());
        let room = PAGE as usize / size_of::<LibraryPage>();
        let mut count = 0;

        for piece in library.pieces() {
            for start in (0..piece.size).step_by(PAGE as usize) {
                if count == room {
                    panic!("The library in the First Programs file is larger than the kernel has room for.");
                }
                let page = memory::take_page();
                fill(page, piece.contents, start);
                let entry = LibraryPage {
                    address: LIBRARY_AT + piece.place + start,
                    page,
                    may_be_run: piece.may_be_run,
                    may_be_changed: piece.may_be_changed,
                };
                // Safety: the list has room for `room` entries.
                unsafe { pages.add(count).write(entry) };
                count += 1;
            }
        }

        let library_pages = Self { beginning: LIBRARY_AT + library.beginning, pages, count };
        // The places in it that hold an address are given the library's own
        // address, which is the same in every program.
        for place in library.addresses() {
            // The address is added a byte at a time, since a place can lie
            // across two pages. What does not fit in one byte is carried to
            // the next.
            let mut carry = 0;
            for byte in 0..8 {
                let (page, within) = library_pages.find(LIBRARY_AT + place + byte);
                // Safety: the page is the library's, and nothing else has
                // it yet.
                unsafe {
                    let at: *mut u8 = memory::at(page + within);
                    let sum = at.read() as u64 + (LIBRARY_AT >> (byte * 8) & 0xFF) + carry;
                    at.write(sum as u8);
                    carry = sum >> 8;
                }
            }
        }
        library_pages
    }

    /// The real address of the page holding an address in the library, and
    /// how far into the page it is.
    fn find(&self, address: u64) -> (u64, u64) {
        for index in 0..self.count {
            // Safety: `count` entries were written.
            let entry = unsafe { self.pages.add(index).read() };
            if address >= entry.address && address < entry.address + PAGE {
                return (entry.page, address - entry.address);
            }
        }
        panic!("The library in the First Programs file is damaged.");
    }

    /// Joins a program to the library: the parts that never change are the
    /// very same memory in every program, and each program gets a copy of
    /// its own of the parts that do. Says how many pages were copied.
    fn join(&self, map: u64) -> u64 {
        let mut copied = 0;
        for index in 0..self.count {
            // Safety: `count` entries were written.
            let entry = unsafe { self.pages.add(index).read() };
            if entry.may_be_changed {
                let copy = memory::take_page();
                // Safety: both pages are whole pages the kernel holds.
                unsafe {
                    memory::at::<u8>(copy).copy_from_nonoverlapping(memory::at::<u8>(entry.page), PAGE as usize);
                }
                memory::show_page_to_program(map, entry.address, copy, true, false, true);
                copied += 1;
            } else {
                memory::show_page_to_program(map, entry.address, entry.page, false, entry.may_be_run, false);
            }
        }
        copied
    }
}

/// Fills a fresh page with the part of a piece's contents that falls in it.
/// `start` is how far into the piece the page begins.
fn fill(page: u64, contents: &[u8], start: u64) {
    let Some(rest) = contents.get(start as usize..) else {
        return;
    };
    let part = &rest[..rest.len().min(PAGE as usize)];
    // Safety: the page is a whole page nothing else has yet.
    unsafe { memory::at::<u8>(page).copy_from_nonoverlapping(part.as_ptr(), part.len()) };
}

/// Notes a program from an entry in the First Programs file, not yet started.
/// Its file is checked now, so that starting it later cannot find the file
/// damaged. `line` is the line of the screen that will be its.
pub fn note(entry: &Entry<'static>, line: usize) -> *mut Program {
    if ProgramFile::read(entry.file).filter(|file| file.kind == PROGRAM).is_none() {
        panic!("The program \"{}\" in the First Programs file is damaged.", entry.name);
    }
    // The program itself goes in a page of its own.
    let program: *mut Program = memory::at(memory::take_page());
    let mut name = [0; 64];
    name[..entry.name.len()].copy_from_slice(entry.name.as_bytes());
    // Safety: the page is this program's alone.
    unsafe {
        program.write(Program {
            name,
            name_length: entry.name.len(),
            part: entry.part,
            file: entry.file,
            level: entry.level as usize,
            state: State::NotStarted,
            map: 0,
            line,
            threads: 0,
            first_ready: core::ptr::null_mut(),
            last_ready: core::ptr::null_mut(),
            used: 0,
            used_this_second: 0,
            stacks_in_use: [0; MOST_THREADS / 64],
            pages: 0,
            starts: 0,
            connections: 0,
            held: crate::connections::Held::nothing(),
            memory_used_to: 0,
            free_stretches: [(0, 0); FREE_STRETCHES],
            free_stretch_count: 0,
        });
    }
    program
}

/// Starts a program that `note` noted and that is not running: puts it in
/// memory of its own from its file, joined to the library, with its first
/// thread ready to run. A program can be started again once it has ended
/// and nothing of it is left.
pub fn start(program: *mut Program, library: &Library) {
    // Safety: whoever calls this has the program to itself.
    let program_now = unsafe { &mut *program };
    let file = ProgramFile::read(program_now.file).expect("`note` checked the file");

    let map = memory::make_map();
    // How many pages of its own the program starts with.
    let mut pages = 0;
    for piece in file.pieces() {
        for start in (0..piece.size).step_by(PAGE as usize) {
            pages += 1;
            let page = memory::take_page();
            fill(page, piece.contents, start);
            memory::show_page_to_program(
                map,
                PROGRAM_AT + piece.place + start,
                page,
                piece.may_be_changed,
                piece.may_be_run,
                true,
            );
        }
    }
    // The places in it that hold an address are given the program's own.
    for place in file.addresses() {
        let mut carry = 0;
        for byte in 0..8 {
            let at: *mut u8 = memory::in_program(map, PROGRAM_AT + place + byte)
                .expect("the program file was checked to have memory here");
            // Safety: the memory is the program's, which has not started.
            unsafe {
                let sum = at.read() as u64 + (PROGRAM_AT >> (byte * 8) & 0xFF) + carry;
                at.write(sum as u8);
                carry = sum >> 8;
            }
        }
    }
    pages += library.join(map);

    program_now.state = State::Running;
    program_now.map = map;
    program_now.pages = pages;
    program_now.starts += 1;
    program_now.connections = 0;
    program_now.held = crate::connections::Held::nothing();
    program_now.memory_used_to = 0;
    program_now.free_stretch_count = 0;
    program_now.stacks_in_use = [0; MOST_THREADS / 64];
    // Its first thread begins in the library, which is told where the
    // program itself begins.
    let _ = start_thread(program, core::ptr::null_mut(), library.beginning, PROGRAM_AT + file.beginning, 0);
}

/// Makes a new thread of a program, ready to run. It begins at `beginning`,
/// an address in the program, with `first` and `second` handed to it.
///
/// `stack` is a stack of the kernel's that is no longer in use, to be used
/// again for this thread, or nothing, in which case one is made.
///
/// Gives back the thread, or nothing if the program has as many as it may.
pub fn start_thread(
    program: *mut Program,
    stack: *mut Thread,
    beginning: u64,
    first: u64,
    second: u64,
) -> Option<*mut Thread> {
    // Safety: the schedule is held, or no other core is running yet, so
    // this caller alone has the program.
    let program_now = unsafe { &mut *program };
    if program_now.threads == MOST_THREADS {
        return None;
    }

    // The thread's stack in its program goes in the first place for one
    // that is free. Below each place a page is left out of the map, so that
    // a stack that grows too far is caught at once. A place that has been
    // used before still has its memory.
    let place_of_stack = (0..MOST_THREADS)
        .find(|place| program_now.stacks_in_use[place / 64] & 1 << (place % 64) == 0)
        .expect("a program with fewer threads than it may have has a place free");
    program_now.stacks_in_use[place_of_stack / 64] |= 1 << (place_of_stack % 64);
    let bottom = STACKS_AT + place_of_stack as u64 * (STACK_PAGES + 1) * PAGE + PAGE;
    if memory::in_program::<u8>(program_now.map, bottom).is_none() {
        for page in 0..STACK_PAGES {
            memory::show_page_to_program(program_now.map, bottom + page * PAGE, memory::take_page(), true, false, true);
        }
        program_now.pages += STACK_PAGES;
    }
    let top = bottom + STACK_PAGES * PAGE;

    // The kernel's stack for the thread. The thread itself sits at its top,
    // and below that, what the thread was "doing" when it was "stopped": it
    // has done nothing yet, so this is made up, to be what it begins with.
    let thread = if stack.is_null() {
        let top = memory::make_stack(KERNELS_STACK_PAGES);
        (top - size_of::<Thread>().next_multiple_of(64) as u64) as *mut Thread
    } else {
        stack
    };
    let stopped = (thread as u64 - size_of::<Stopped>() as u64) as *mut Stopped;
    // Safety: the stack is this thread's alone.
    unsafe {
        // The registers for fractions and vectors are kept below what was
        // stopped. Zeros there mean "as when new", except for one number,
        // 24 bytes in, that says how arithmetic on fractions behaves.
        let registers = (stopped as u64 - 1024 & !63) as *mut u8;
        registers.write_bytes(0, stopped as usize - registers as usize);
        (registers.add(24) as *mut u32).write(0x1F80);

        stopped.write_bytes(0, 1);
        (*stopped).instruction = beginning;
        (*stopped).rdi = first;
        (*stopped).rsi = second;
        (*stopped).code_segment = PROGRAM_CODE;
        (*stopped).stack_segment = PROGRAM_DATA;
        // A thread begins in a function, and a function expects its stack
        // as it is just after being called: eight bytes below a multiple of
        // sixteen, where the place to go back to would be.
        (*stopped).stack = top - 8;
        // Bit 9 lets interrupts in while the thread runs. Bit 1 is always
        // set.
        (*stopped).flags = 1 << 9 | 1 << 1;

        thread.write(Thread {
            program,
            place_of_stack,
            stopped,
            next: core::ptr::null_mut(),
            wake_at: 0,
            awaits_news: false,
        });
    }
    program_now.threads += 1;
    schedule::make_ready(thread);
    Some(thread)
}

/// Sets aside addresses for more memory for a program, and counts the memory
/// as the program's. Gives the address, or nothing if the program would
/// then have more than it may, or has no addresses left. The memory itself
/// is put there afterwards, by `fill_memory`, without the schedule held,
/// since that takes a while. Until then nothing is at the addresses.
pub fn set_aside_memory(program: *mut Program, pages: u64) -> Option<u64> {
    // Safety: the schedule is held, so this caller alone has the program.
    let program = unsafe { &mut *program };
    let most = memory::most_for_one_program();
    if pages == 0 || pages > most || program.pages + pages > most {
        return None;
    }

    // A stretch that was given back is used again if one is long enough.
    let free = &mut program.free_stretches[..program.free_stretch_count];
    let start = match free.iter().position(|stretch| stretch.1 >= pages) {
        Some(index) => {
            let start = free[index].0;
            free[index] = (start + pages, free[index].1 - pages);
            if free[index].1 == 0 {
                program.free_stretch_count -= 1;
                program.free_stretches[index] = program.free_stretches[program.free_stretch_count];
            }
            start
        }
        None => {
            if program.memory_used_to + pages > MEMORY_SPAN {
                return None;
            }
            program.memory_used_to += pages;
            program.memory_used_to - pages
        }
    };
    program.pages += pages;
    Some(MEMORY_AT + start * PAGE)
}

/// Puts memory at addresses that `set_aside_memory` set aside.
pub fn fill_memory(map: u64, address: u64, pages: u64) {
    for page in 0..pages {
        memory::show_page_to_program(map, address + page * PAGE, memory::take_page(), true, false, true);
    }
}

/// Whether a stretch of whole pages is memory a program was given as it
/// ran, all of it still the program's own.
pub fn is_given_memory(program: *mut Program, address: u64, pages: u64) -> bool {
    // Safety: the schedule is held, so this caller alone has the program.
    let program = unsafe { &*program };
    if address % PAGE != 0 || address < MEMORY_AT || pages == 0 || pages > MEMORY_SPAN {
        return false;
    }
    (address - MEMORY_AT) / PAGE + pages <= program.memory_used_to
        && (0..pages).all(|page| memory::is_programs_own(program.map, address + page * PAGE))
}

/// Takes back memory a program was given as it ran. Says whether it could:
/// every page has to be memory the program was given that way and still
/// has. Every core that is running the program is made to forget where the
/// memory was before any of it is handed out again.
pub fn return_memory(program: *mut Program, address: u64, pages: u64) -> bool {
    // Memory that is lent is not the program's own for the time being, so
    // it is not taken back either.
    if !is_given_memory(program, address, pages) {
        return false;
    }
    // Safety: the schedule is held, so this caller alone has the program.
    let program = unsafe { &mut *program };
    let start = (address - MEMORY_AT) / PAGE;

    for page in 0..pages {
        memory::hide_from_program(program.map, address + page * PAGE);
    }
    crate::cores::have_others_forget(program.map);
    memory::read_map_afresh();
    for page in 0..pages {
        memory::take_hidden(program.map, address + page * PAGE);
    }
    program.pages -= pages;

    // The addresses are free to be used again. A stretch that touches one
    // already noted is joined to it. If there is no room to note another,
    // these addresses are simply not used again.
    let free = &mut program.free_stretches[..program.free_stretch_count];
    if let Some(before) = free.iter().position(|stretch| stretch.0 + stretch.1 == start) {
        free[before].1 += pages;
        if let Some(after) = free.iter().position(|stretch| stretch.0 == start + pages) {
            free[before].1 += free[after].1;
            program.free_stretch_count -= 1;
            program.free_stretches[after] = program.free_stretches[program.free_stretch_count];
        }
    } else if let Some(after) = free.iter().position(|stretch| stretch.0 == start + pages) {
        free[after] = (start, free[after].1 + pages);
    } else if program.free_stretch_count < FREE_STRETCHES {
        program.free_stretches[program.free_stretch_count] = (start, pages);
        program.free_stretch_count += 1;
    }
    true
}

/// Where a fault in a program ends up: the program is stopped, and the core
/// goes on with something else.
pub fn fault(stopped: &mut Stopped) -> *mut Stopped {
    let reason = failure::what_happened_to_a_program(stopped);
    schedule::leave(stopped, schedule::Leaving::EndProgram(State::Stopped(reason)))
}

/// Writes how much memory a number of pages is: in kilobytes, or in
/// megabytes or gigabytes where the number would otherwise run to more
/// than four figures.
struct Memory(u64);

impl fmt::Display for Memory {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result {
        let kilobytes = self.0 * (PAGE / 1024);
        match kilobytes {
            0..10_000 => write!(to, "{kilobytes} KB"),
            10_000..10_240_000 => write!(to, "{} MB", kilobytes / 1024),
            _ => write!(to, "{} GB", kilobytes / 1024 / 1024),
        }
    }
}

/// Writes a program's line on the screen.
pub struct Line<'a> {
    pub program: &'a Program,
    /// How many hundredths of the whole processor it had in the last second.
    pub hundredths: u64,
}

impl fmt::Display for Line<'_> {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result {
        let program = self.program;
        match program.state {
            State::Running => {
                let unit = if program.threads == 1 { "thread" } else { "threads" };
                let joined = if program.connections == 1 { "connection" } else { "connections" };
                write!(
                    to,
                    "{}: {}% of the processor, {} {unit}, {} {joined}, {}",
                    program.name(),
                    self.hundredths,
                    program.threads,
                    program.connections,
                    Memory(program.pages)
                )
            }
            State::NotStarted => write!(to, "{}: not started.", program.name()),
            State::Ended => write!(to, "{}: ended.", program.name()),
            State::EndedBySupervisor => write!(to, "{}: ended by Supervisor.", program.name()),
            State::Stopped(reason) => write!(to, "{}: stopped. {reason}", program.name()),
        }
    }
}
