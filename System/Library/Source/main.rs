//! The library every program is joined to.
//!
//! The library is where a program asks the kernel for things: each thing
//! the library offers is an ordinary function a program can call, and
//! behind it the library asks the kernel in the one way the processor
//! provides.
//!
//! The library has exactly one instruction that asks the kernel, at the
//! foot of this file, and the kernel answers only a call made from there.
//! The library's file tells the kernel where that place is.
//!
//! There is one copy of the library. The kernel puts it in every program's
//! memory at the same address, and starts every program's first thread
//! here, in `_start`.

#![no_std]
#![no_main]

extern crate alloc;

mod heap;
mod messages;
mod offers;

use core::alloc::{GlobalAlloc, Layout};
use core::arch::global_asm;
use core::panic::PanicInfo;

use offers::{Offers, RawNews};

static OFFERS: Offers = Offers {
    start_thread,
    end_thread,
    end_program,
    wait,
    take_memory,
    return_memory,
    allocate,
    free,
    start_program,
    end_another_program,
    make_connection,
    remove_connection,
    next_news,
    send_message,
    leave_connection: leave,
    lend_memory,
    lent_memory,
    release_memory,
};

/// The program's heap. It is in the part of the library each program has a
/// copy of its own of, so every program has a heap to itself.
static HEAP: heap::Heap = heap::Heap::new();

/// The library's own growable lists use the same heap.
struct OwnHeap;

// Safety: the heap gives each piece to one asker at a time, of at least the
// size asked for and at an address that is a multiple of what was asked.
unsafe impl GlobalAlloc for OwnHeap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        allocate(layout.size(), layout.align())
    }

    unsafe fn dealloc(&self, piece: *mut u8, layout: Layout) {
        free(piece, layout.size(), layout.align());
    }
}

#[global_allocator]
static OWN_HEAP: OwnHeap = OwnHeap;

/// The connections the program holds, and what is waiting in them.
static MESSAGES: messages::Messages = messages::Messages::new();

/// The calls a program can make to the kernel, by the numbers the kernel
/// knows them by.
const START_THREAD: u64 = 1;
const END_THREAD: u64 = 2;
const END_PROGRAM: u64 = 3;
const WAIT: u64 = 4;
const TAKE_MEMORY: u64 = 5;
const RETURN_MEMORY: u64 = 6;
const START_PROGRAM: u64 = 7;
const END_ANOTHER_PROGRAM: u64 = 8;
const MAKE_CONNECTION: u64 = 9;
const REMOVE_CONNECTION: u64 = 10;
const AWAIT_NEWS: u64 = 11;
const SIGNAL_SIDE: u64 = 12;
const LEAVE_CONNECTION: u64 = 13;
const LEND_MEMORY: u64 = 14;
const RELEASE_MEMORY: u64 = 15;

/// Where every program's first thread begins. The kernel comes here with
/// the place the program itself begins. The program is handed the list of
/// what the library offers, and when it comes back, the program ends.
#[unsafe(no_mangle)]
pub extern "sysv64" fn _start(program: extern "sysv64" fn(&'static Offers)) -> ! {
    program(&OFFERS);
    end_program()
}

extern "sysv64" fn start_thread(begin: extern "sysv64" fn(u64), with: u64) -> bool {
    // The new thread begins in the library, in `thread_begins`, so that the
    // library can end it properly when the program's own code comes back.
    // The kernel answers 0 when it has started the thread.
    call(START_THREAD, thread_begins as *const () as u64, begin as *const () as u64, with) == 0
}

/// Where every thread but a program's first begins.
extern "sysv64" fn thread_begins(begin: extern "sysv64" fn(u64), with: u64) -> ! {
    begin(with);
    end_thread()
}

extern "sysv64" fn end_thread() -> ! {
    call(END_THREAD, 0, 0, 0);
    unreachable!("the kernel does not come back from ending a thread")
}

extern "sysv64" fn end_program() -> ! {
    call(END_PROGRAM, 0, 0, 0);
    unreachable!("the kernel does not come back from ending a program")
}

extern "sysv64" fn wait(microseconds: u64) {
    call(WAIT, microseconds, 0, 0);
}

extern "sysv64" fn take_memory(pages: u64) -> *mut u8 {
    // The kernel answers with where the memory is, or 0 for none.
    call(TAKE_MEMORY, pages, 0, 0) as *mut u8
}

extern "sysv64" fn return_memory(address: *mut u8, pages: u64) -> bool {
    // The kernel answers 0 when it has taken the memory back.
    call(RETURN_MEMORY, address as u64, pages, 0) == 0
}

extern "sysv64" fn allocate(size: usize, align: usize) -> *mut u8 {
    HEAP.allocate(size, align, |pages| take_memory(pages))
}

extern "sysv64" fn free(piece: *mut u8, size: usize, align: usize) {
    HEAP.free(piece, size, align, |address, pages| {
        return_memory(address, pages);
    });
}

extern "sysv64" fn start_program(name: *const u8, length: usize) -> u64 {
    call(START_PROGRAM, name as u64, length as u64, 0)
}

extern "sysv64" fn end_another_program(number: u64) -> bool {
    // The kernel answers 0 when it has ended the program.
    call(END_ANOTHER_PROGRAM, number, 0, 0) == 0
}

extern "sysv64" fn make_connection(program: u64, service: u64) -> u64 {
    call(MAKE_CONNECTION, program, service, 0)
}

extern "sysv64" fn remove_connection(connection: u64) -> bool {
    call(REMOVE_CONNECTION, connection, 0, 0) == 0
}

extern "sysv64" fn next_news(microseconds: u64, news: *mut RawNews) -> bool {
    // Safety: the program hands over room for one piece of news.
    MESSAGES.next_news(microseconds, unsafe { &mut *news })
}

extern "sysv64" fn send_message(place: u64, kind: u32, number: u64, content: *const u8, length: usize) -> u64 {
    // Safety: the program hands over content of its own, of this length.
    MESSAGES.send(place, kind, number, unsafe { core::slice::from_raw_parts(content, length) })
}

extern "sysv64" fn leave(place: u64) -> bool {
    MESSAGES.leave(place)
}

extern "sysv64" fn lend_memory(place: u64, address: *mut u8, pages: u64) -> u64 {
    MESSAGES.lend(place, address as u64, pages)
}

extern "sysv64" fn lent_memory(place: u64, piece: u64, address: *mut *const u8, length: *mut usize) -> bool {
    let Some((at, bytes)) = MESSAGES.lent(place, piece) else {
        return false;
    };
    // Safety: the program hands over room for an address and a length.
    unsafe {
        address.write(at as *const u8);
        length.write(bytes as usize);
    }
    true
}

extern "sysv64" fn release_memory(place: u64, piece: u64) -> bool {
    MESSAGES.release(place, piece)
}

/// Rests the thread until the kernel has news of one of the program's
/// connections, or for a number of millionths of a second at most. Gives
/// the news as the kernel does, or 0 for none.
fn await_news(microseconds: u64) -> u64 {
    call(AWAIT_NEWS, microseconds, 0, 0)
}

/// Tells whoever is on the other side of a connection to look.
fn signal_side(place: u64) {
    call(SIGNAL_SIDE, place, 0, 0);
}

/// Finishes, in the kernel, with a connection that was cut.
fn leave_connection(place: u64) {
    call(LEAVE_CONNECTION, place, 0, 0);
}

/// Has the kernel lend pages of this program's to the service on a
/// connection. Gives the piece's number, or 0.
fn lend_pages(place: u64, address: u64, pages: u64) -> u64 {
    call(LEND_MEMORY, place, address, pages)
}

/// Tells the kernel this program has finished with a piece it was lent.
/// Says whether there was such a piece.
fn release_piece(place: u64, piece: u64) -> bool {
    call(RELEASE_MEMORY, place, piece, 0) == 0
}

/// Asks the kernel for something, by number, with up to three values, and
/// gives back the kernel's answer.
fn call(number: u64, first: u64, second: u64, third: u64) -> u64 {
    // Safety: the code at the foot of this file takes these four values as
    // any function does, and gives the kernel's answer back.
    unsafe { xos_ask(number, first, second, third) }
}

unsafe extern "sysv64" {
    fn xos_ask(number: u64, first: u64, second: u64, third: u64) -> u64;
}

// The one place in the library that asks the kernel.
//
// `syscall` is the instruction the processor provides for asking. The
// kernel wants the number of what is asked for in `rax` and up to three
// values in `rdi`, `rsi` and `rdx`, and leaves its answer in `rax`, which
// is where a function's answer goes. The processor itself uses `rcx` and
// `r11` on the way, which a function is free to lose.
//
// The kernel is told where `xos_asking_place` is: the place the processor
// comes back to, straight after the instruction. A call that comes back
// to anywhere else did not come through the library, and is refused.
global_asm!(
    r#"
.global xos_ask
.global xos_asking_place
xos_ask:
    mov rax, rdi
    mov rdi, rsi
    mov rsi, rdx
    mov rdx, rcx
    syscall
xos_asking_place:
    ret
"#
);

/// Rust requires every program to say what happens when it fails. If the
/// library itself fails, the program it is part of ends.
#[panic_handler]
fn failed(_: &PanicInfo) -> ! {
    loop {
        call(END_PROGRAM, 0, 0, 0);
    }
}
