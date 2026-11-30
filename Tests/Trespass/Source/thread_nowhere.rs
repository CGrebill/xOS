//! A test program: it asks for a thread that begins where there is nothing,
//! through the library's own asking place. The kernel is to stop it when
//! the thread faults.

#![no_std]
#![no_main]

use xos::offers::Offers;

/// Where the library comes to start the program. This program keeps the
/// list of what the library offers for itself, to find the library by.
#[unsafe(no_mangle)]
pub extern "sysv64" fn _start(offers: &'static Offers) {
    xos::keep(offers);
    // Call 1 is Start Thread. Nothing is at this address.
    ask(offers, 1, 0x10);
    loop {
        xos::wait(1_000_000);
    }
}

/// Asks the kernel for something through the library's own asking place,
/// with values of this program's choosing. The library has one instruction
/// that asks the kernel, and the kernel answers only a call made from
/// there. A program cannot call the kernel from its own code, but nothing
/// stops it going to that instruction with whatever it likes in the
/// registers. So the kernel still has to trust nothing it is handed.
fn ask(offers: &Offers, number: u64, first: u64) -> u64 {
    /// Where every program finds the library.
    const LIBRARY: usize = 0x0000_7000_0000_0000;
    /// The instruction `syscall`, and the return that follows it.
    const ASKING: [u8; 3] = [0x0F, 0x05, 0xC3];

    // The library's code runs from where the library starts to somewhere
    // past the last thing it offers.
    let offered =
        [offers.start_thread as usize, offers.end_thread as usize, offers.end_program as usize, offers.wait as usize];
    let end = (offered.into_iter().max().unwrap_or(LIBRARY) | 0xFFF) + 1;
    // Safety: the library's memory can be read by every program.
    let code = unsafe { core::slice::from_raw_parts(LIBRARY as *const u8, end - LIBRARY) };
    let Some(place) = code.windows(ASKING.len()).position(|bytes| bytes == ASKING) else {
        // Not found: the program ends, and the test sees it was not stopped.
        xos::end_program();
    };

    let answer;
    // Safety: there is none. This goes to the library's one asking place as
    // a function is gone to, so that its return comes back here.
    unsafe {
        core::arch::asm!(
            "call {place}",
            place = in(reg) LIBRARY + place,
            inlateout("rax") number => answer,
            in("rdi") first,
            in("rsi") 0u64,
            in("rdx") 0u64,
            out("rcx") _,
            out("r11") _,
        );
    }
    answer
}
