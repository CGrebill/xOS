//! The workshop builds xOS, starts it in QEMU and tests it there.
//!
//! It runs on the computer xOS is built on, and is never part of xOS. It is
//! reached through four commands, which `.cargo/config.toml` sets up:
//!
//! ```text
//! cargo build-xos      builds xOS
//! cargo start-xos      builds xOS, then starts it in QEMU, in a window
//! cargo test-xos       builds xOS, then starts it in QEMU with no window
//!                      and reads what is reported
//! cargo prepare-usb    builds xOS, then puts it on the USB drive that is
//!                      plugged in, to start a real computer from
//! ```
//!
//! QEMU is a program that stands in for a whole computer. UEFI is the
//! firmware a modern computer starts with, and OVMF is the UEFI firmware
//! made for QEMU.

mod screen;
mod usb_drive;

use std::env;
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, ExitCode};
use std::thread;
use std::time::{Duration, Instant};

/// The parts of xOS, each with Rust's name for what it is built for.
///
/// The kernel is built for an x86-64 processor with no operating system
/// underneath. The starting piece is built to be started by UEFI.
const KERNEL: Part = Part { package: "kernel", target: "x86_64-unknown-none", file: "kernel" };
const STARTER: Part = Part { package: "starter", target: "x86_64-unknown-uefi", file: "starter.efi" };

/// The folder QEMU shows to xOS as its drive. The same files, copied to a
/// USB drive, start xOS on a real computer.
const DRIVE: &str = "Build/Drive";

/// Where on the drive each part goes. UEFI dictates the name and place of
/// the starting piece. The starting piece looks for the kernel at the other.
const STARTER_ON_DRIVE: &str = "EFI/BOOT/BOOTX64.EFI";
const KERNEL_ON_DRIVE: &str = "xOS/Kernel";

const QEMU: &str = "qemu-system-x86_64";

/// OVMF, where Ubuntu installs it. The first file is the firmware itself.
/// The second holds the firmware's settings as they are when new.
const FIRMWARE: &str = "/usr/share/OVMF/OVMF_CODE_4M.fd";
const FIRMWARE_SETTINGS: &str = "/usr/share/OVMF/OVMF_VARS_4M.fd";

/// The firmware writes to its settings, so QEMU is given a copy of its own.
const SETTINGS_COPY: &str = "Build/QEMU/Variables.fd";

/// How the workshop asks a running QEMU for a picture of its screen, and
/// where the latest picture is kept.
const MONITOR: &str = "Build/QEMU/Monitor";
const PICTURE: &str = "Build/QEMU/Screen.ppm";

/// An x86-64-v3 processor and nothing more: the plainest x86-64 processor
/// QEMU has, with exactly the features that levels 2 and 3 add to it. xOS
/// cannot come to lean on anything newer without failing here.
const PROCESSOR: &str = "qemu64,\
    +cx16,+lahf-lm,+popcnt,+pni,+ssse3,+sse4.1,+sse4.2,\
    +avx,+avx2,+bmi1,+bmi2,+f16c,+fma,+abm,+movbe,+xsave";

/// How much memory the computer in QEMU has.
const MEMORY: &str = "2G";

/// The screen of the computer in QEMU, in dots across and down. Its height
/// is not a whole number of lines of letters, so that the strip left over
/// at the foot of a screen is tested too.
const SCREEN: &str = "VGA,xres=1920,yres=1080";

/// What the screen has to show for the test to pass: this one line, written
/// by the kernel, and nothing else.
const EXPECTED: &str = "The xOS kernel has started.";

/// How long a test may wait to see what it expects, and how often it looks.
const TIME_LIMIT: Duration = Duration::from_secs(60);
const LOOK_EVERY: Duration = Duration::from_millis(250);

const USAGE: &str = "\
The workshop is run through one of these:

    cargo build-xos      builds xOS
    cargo start-xos      builds xOS, then starts it in QEMU, in a window
    cargo test-xos       builds xOS, then starts it in QEMU with no window
                         and reads what is reported
    cargo prepare-usb    builds xOS, then puts it on the USB drive that is
                         plugged in, to start a real computer from";

fn main() -> ExitCode {
    let command = env::args().nth(1);
    let result = in_repository().and_then(|()| match command.as_deref() {
        Some("build") => build(),
        Some("start") => build().and_then(|()| start()),
        Some("test") => build().and_then(|()| test()),
        Some("prepare-usb") => build()
            .and_then(|()| usb_drive::prepare(DRIVE, &[STARTER_ON_DRIVE, KERNEL_ON_DRIVE])),
        _ => Err(USAGE.to_string()),
    });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

/// Works from the top folder of the repository from here on, wherever the
/// command was typed, so that every path in this file starts from there.
fn in_repository() -> Result<(), String> {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the workshop sits in a folder inside the repository");
    env::set_current_dir(repository)
        .map_err(|error| format!("{} could not be entered: {error}", repository.display()))
}

/// One part of xOS that is built by itself.
struct Part {
    /// The part's package name.
    package: &'static str,
    /// Rust's name for what the part is built for.
    target: &'static str,
    /// The name of the file that building produces.
    file: &'static str,
}

impl Part {
    fn build(&self) -> Result<(), String> {
        let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let status = Command::new(cargo)
            .args(["build", "--package", self.package, "--target", self.target])
            .status()
            .map_err(|error| format!("cargo could not be run: {error}"))?;
        if !status.success() {
            return Err("xOS did not build.".to_string());
        }
        Ok(())
    }

    /// Copies what building produced to its place on the drive.
    fn put_on_drive(&self, place: &str) -> Result<(), String> {
        let built = Path::new("Build").join(self.target).join("debug").join(self.file);
        let place = Path::new(DRIVE).join(place);
        let folder = place.parent().expect("a place on the drive is inside a folder");
        fs::create_dir_all(folder)
            .and_then(|()| fs::copy(&built, &place))
            .map_err(|error| format!("{} could not be made: {error}", place.display()))?;
        Ok(())
    }
}

/// Builds every part of xOS and lays the drive out.
fn build() -> Result<(), String> {
    KERNEL.build()?;
    STARTER.build()?;
    STARTER.put_on_drive(STARTER_ON_DRIVE)?;
    KERNEL.put_on_drive(KERNEL_ON_DRIVE)?;
    Ok(())
}

/// Starts xOS in QEMU, in a window, and waits until the window is closed.
fn start() -> Result<(), String> {
    let status = qemu()?.status().map_err(qemu_did_not_run)?;
    if !status.success() {
        return Err("QEMU stopped with an error.".to_string());
    }
    Ok(())
}

/// Starts xOS in QEMU with no window, and looks at the screen until it
/// shows what is expected or time runs out.
fn test() -> Result<(), String> {
    let _ = fs::remove_file(MONITOR);
    let mut qemu = qemu()?
        .args(["-display", "none"])
        .args(["-monitor", &format!("unix:{},server=on,wait=off", in_option(MONITOR))])
        .spawn()
        .map_err(qemu_did_not_run)?;

    let deadline = Instant::now() + TIME_LIMIT;
    let mut seen;
    let passed = loop {
        thread::sleep(LOOK_EVERY);
        let picture = screen::take_picture(Path::new(MONITOR), Path::new(PICTURE));
        let edges_are_black = picture.as_ref().is_ok_and(|picture| picture.edges_are_black());
        seen = picture.map(|picture| picture.read());
        if edges_are_black && seen.as_ref().is_ok_and(|lines| shows_what_is_expected(lines)) {
            break true;
        }
        // Stop when time runs out, or when QEMU has stopped by itself.
        if Instant::now() >= deadline || !matches!(qemu.try_wait(), Ok(None)) {
            break false;
        }
    };

    let _ = qemu.kill();
    let _ = qemu.wait();
    let _ = fs::remove_file(MONITOR);

    let seen = match seen {
        Ok(lines) => indented(&lines),
        Err(problem) => format!("    Nothing, because: {problem}\n"),
    };
    if passed {
        println!(
            "Test passed. The screen in QEMU shows this and nothing else:\n\n{seen}\n\
             The picture of the screen is at {PICTURE}"
        );
        Ok(())
    } else {
        Err(format!(
            "Test failed. The screen in QEMU did not come to show \"{EXPECTED}\" and nothing else \
             within {} seconds. It showed:\n\n{seen}\n\
             The picture of the screen is at {PICTURE}",
            TIME_LIMIT.as_secs()
        ))
    }
}

/// Whether the first line on the screen is the expected one and every other
/// line is empty.
fn shows_what_is_expected(lines: &[String]) -> bool {
    match lines.split_first() {
        Some((first, others)) => first == EXPECTED && others.iter().all(String::is_empty),
        None => false,
    }
}

/// QEMU, set up as a UEFI computer with an x86-64-v3 processor and the
/// drive that xOS starts from.
fn qemu() -> Result<Command, String> {
    for file in [FIRMWARE, FIRMWARE_SETTINGS] {
        if !Path::new(file).exists() {
            return Err(format!(
                "The UEFI firmware for QEMU was not found at {file}.\n\
                 On Ubuntu it is installed with: sudo apt install ovmf"
            ));
        }
    }

    let settings = Path::new(SETTINGS_COPY);
    if !settings.exists() {
        let folder = settings.parent().expect("the copy sits in a folder");
        fs::create_dir_all(folder)
            .and_then(|()| fs::copy(FIRMWARE_SETTINGS, settings))
            .map_err(|error| format!("{SETTINGS_COPY} could not be made: {error}"))?;
    }

    let mut qemu = Command::new(QEMU);
    qemu
        // q35 is the more recent of the two kinds of PC that QEMU can be.
        .args(["-machine", "q35"])
        // Run on this computer's own processor where that is allowed, which
        // is far faster, and otherwise imitate a processor in software.
        .args(["-accel", "kvm", "-accel", "tcg"])
        .args(["-cpu", PROCESSOR])
        .args(["-m", MEMORY])
        .args(["-vga", "none"])
        .args(["-device", SCREEN])
        // No network card. Without this the firmware spends a long time
        // trying to start from the network.
        .args(["-nic", "none"])
        .args(["-drive", &format!("if=pflash,format=raw,unit=0,readonly=on,file={FIRMWARE}")])
        .args(["-drive", &format!("if=pflash,format=raw,unit=1,file={}", in_option(SETTINGS_COPY))])
        // QEMU shows the folder as a USB drive in the one format UEFI reads,
        // which is how xOS is started on a real computer too. xOS can read
        // the drive and cannot change it.
        .args(["-drive", &format!("if=none,id=drive,format=raw,readonly=on,file=fat:{}", in_option(DRIVE))])
        .args(["-device", "qemu-xhci"])
        .args(["-device", "usb-storage,drive=drive"]);
    Ok(qemu)
}

fn qemu_did_not_run(error: io::Error) -> String {
    format!(
        "QEMU could not be run: {error}\n\
         On Ubuntu it is installed with: sudo apt install qemu-system-x86"
    )
}

/// QEMU separates the parts of an option with commas, so a comma inside a
/// path has to be written twice.
fn in_option(path: &str) -> String {
    path.replace(',', ",,")
}

fn indented(lines: &[String]) -> String {
    // The empty lines at the foot of the screen are left out.
    let used = lines.iter().rposition(|line| !line.is_empty()).map_or(0, |last| last + 1);
    lines[..used].iter().map(|line| format!("    {line}\n")).collect()
}
