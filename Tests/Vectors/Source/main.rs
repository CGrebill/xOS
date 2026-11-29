//! A test program: eight threads, each of which keeps a number of its own
//! in the processor's vector registers and checks for ever that it is still
//! there.
//!
//! The kernel moves threads on and off cores a hundred times a second, and
//! uses the vector registers itself. Each thread's are to be exactly as the
//! thread left them whenever it runs again. If a number is ever wrong, the
//! thread stops the program where it can be seen.

#![no_std]
#![no_main]

xos::program!(main);

use core::arch::asm;
use core::sync::atomic::{AtomicU64, Ordering};

const THREADS: u64 = 8;

/// Gives each thread a number of its own.
static NEXT: AtomicU64 = AtomicU64::new(1);

fn main() {
    // This thread is one of them.
    for _ in 1..THREADS {
        xos::start_thread(keep);
    }
    keep();
}

fn keep() {
    let number = NEXT.fetch_add(1, Ordering::Relaxed) * 0x0101_0101_0101_0101;
    loop {
        let wrong: u64;
        // The number is put in every part of ten of the vector registers.
        // Then the thread does nothing but count for long enough to be
        // moved off its core several times, with the number held in those
        // registers and nowhere else. Then each register is compared with
        // the number.
        // Safety: uses only registers, all of which it names.
        unsafe {
            asm!(
                "vmovq xmm6, {number}",
                "vpbroadcastq ymm6, xmm6",
                "vmovdqa ymm7, ymm6",
                "vmovdqa ymm8, ymm6",
                "vmovdqa ymm9, ymm6",
                "vmovdqa ymm10, ymm6",
                "vmovdqa ymm11, ymm6",
                "vmovdqa ymm12, ymm6",
                "vmovdqa ymm13, ymm6",
                "vmovdqa ymm14, ymm6",
                "vmovdqa ymm15, ymm6",
                "2:",
                "dec {count}",
                "jnz 2b",
                "vmovq xmm0, {number}",
                "vpbroadcastq ymm0, xmm0",
                "vpcmpeqq ymm6, ymm6, ymm0",
                "vpcmpeqq ymm7, ymm7, ymm0",
                "vpcmpeqq ymm8, ymm8, ymm0",
                "vpcmpeqq ymm9, ymm9, ymm0",
                "vpcmpeqq ymm10, ymm10, ymm0",
                "vpcmpeqq ymm11, ymm11, ymm0",
                "vpcmpeqq ymm12, ymm12, ymm0",
                "vpcmpeqq ymm13, ymm13, ymm0",
                "vpcmpeqq ymm14, ymm14, ymm0",
                "vpcmpeqq ymm15, ymm15, ymm0",
                "vpand ymm6, ymm6, ymm7",
                "vpand ymm8, ymm8, ymm9",
                "vpand ymm10, ymm10, ymm11",
                "vpand ymm12, ymm12, ymm13",
                "vpand ymm14, ymm14, ymm15",
                "vpand ymm6, ymm6, ymm8",
                "vpand ymm10, ymm10, ymm12",
                "vpand ymm6, ymm6, ymm10",
                "vpand ymm6, ymm6, ymm14",
                "vpmovmskb {wrong:e}, ymm6",
                "not {wrong:e}",
                number = in(reg) number,
                count = inout(reg) 100_000_000u64 => _,
                wrong = out(reg) wrong,
                out("ymm0") _, out("ymm6") _, out("ymm7") _, out("ymm8") _, out("ymm9") _,
                out("ymm10") _, out("ymm11") _, out("ymm12") _, out("ymm13") _, out("ymm14") _,
                out("ymm15") _,
                options(nomem, nostack),
            );
        }
        if wrong as u32 != 0 {
            // Safety: there is none. This is an instruction the processor
            // does not know, which stops the program where it can be seen.
            unsafe { asm!("ud2") };
        }
    }
}
