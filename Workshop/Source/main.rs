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
//! `cargo prepare-usb` can be followed by the name of a test, as in `cargo
//! prepare-usb fault`. The drive then tells the kernel to make that test of
//! itself.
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
use std::process::{Child, Command, ExitCode};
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

/// Where on the drive each thing goes. UEFI dictates the name and place of
/// the starting piece. The starting piece looks for the kernel at the
/// second, and for the test file, which need not be there, at the third.
const STARTER_ON_DRIVE: &str = "EFI/BOOT/BOOTX64.EFI";
const KERNEL_ON_DRIVE: &str = "xOS/Kernel";
const TEST_ON_DRIVE: &str = "xOS/Test";

/// The test the kernel can be told to make of itself, as the test file
/// names it: count for five seconds, then cause a fault on purpose.
const FAULT: &str = "Fault";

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

/// How much memory the computer in QEMU has, and how many cores.
const MEMORY: &str = "2G";
const CORES: usize = 4;

/// The screen of the computer in QEMU, in dots across and down. Its height
/// is not a whole number of lines of letters, so that the strip left over
/// at the foot of a screen is tested too.
const SCREEN: &str = "VGA,xres=1920,yres=1080";

/// The first line the kernel writes.
const FIRST_LINE: &str = "The xOS kernel has started.";

/// What the kernel writes when it stops, and what it says of the fault it
/// causes on purpose.
const STOPPED: &str = "The xOS kernel has stopped.";
const WHAT_HAPPENED: &str =
    "What happened: The kernel reached for memory that is not there (page fault).";

/// How long a test may take, and how often it looks at the screen.
const TIME_LIMIT: Duration = Duration::from_secs(40);
const LOOK_EVERY: Duration = Duration::from_millis(100);

/// How many seconds a test watches the cores count for, and how far the
/// count may be from the workshop's own clock over that time.
const SECONDS_WATCHED: u64 = 5;
const SLACK: Duration = Duration::from_millis(500);

/// How long the kernel is given to write its message once it has failed.
const TIME_TO_WRITE: Duration = Duration::from_secs(3);

const USAGE: &str = "\
The workshop is run through one of these:

    cargo build-xos      builds xOS
    cargo start-xos      builds xOS, then starts it in QEMU, in a window
    cargo test-xos       builds xOS, then starts it in QEMU with no window
                         and reads what is reported
    cargo prepare-usb    builds xOS, then puts it on the USB drive that is
                         plugged in, to start a real computer from

To have the kernel on the USB drive make a test of itself, name the test:

    cargo prepare-usb fault    the cores count for five seconds, then the
                               kernel causes a fault on purpose";

fn main() -> ExitCode {
    let mut words = env::args().skip(1);
    let command = words.next();
    let more = words.next();
    let result = in_repository().and_then(|()| match (command.as_deref(), more.as_deref()) {
        (Some("build"), None) => build(),
        (Some("start"), None) => build().and_then(|()| start()),
        (Some("test"), None) => build().and_then(|()| test()),
        (Some("prepare-usb"), None) => build().and_then(|()| prepare_usb(None)),
        (Some("prepare-usb"), Some(test)) if test.eq_ignore_ascii_case(FAULT) => {
            build().and_then(|()| prepare_usb(Some(FAULT)))
        }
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

/// Builds every part of xOS and lays the drive out, with no test file.
fn build() -> Result<(), String> {
    KERNEL.build()?;
    STARTER.build()?;
    STARTER.put_on_drive(STARTER_ON_DRIVE)?;
    KERNEL.put_on_drive(KERNEL_ON_DRIVE)?;
    put_test_on_drive(None)
}

/// Puts the test file on the drive, naming a test, or takes it off.
fn put_test_on_drive(test: Option<&str>) -> Result<(), String> {
    let place = Path::new(DRIVE).join(TEST_ON_DRIVE);
    let done = match test {
        Some(test) => fs::write(&place, test),
        None if place.exists() => fs::remove_file(&place),
        None => Ok(()),
    };
    done.map_err(|error| format!("{} could not be changed: {error}", place.display()))
}

/// Puts xOS on the USB drive that is plugged in, with or without a test.
fn prepare_usb(test: Option<&str>) -> Result<(), String> {
    put_test_on_drive(test)?;
    let result = match test {
        Some(_) => usb_drive::prepare(DRIVE, &[STARTER_ON_DRIVE, KERNEL_ON_DRIVE, TEST_ON_DRIVE], &[]),
        None => usb_drive::prepare(DRIVE, &[STARTER_ON_DRIVE, KERNEL_ON_DRIVE], &[TEST_ON_DRIVE]),
    };
    put_test_on_drive(None)?;
    result?;
    match test {
        Some(test) => println!("The drive tells the kernel to make this test of itself: {test}."),
        None => println!("The drive asks the kernel for no test."),
    }
    Ok(())
}

/// Starts xOS in QEMU, in a window, and waits until the window is closed.
fn start() -> Result<(), String> {
    let status = qemu(CORES)?.status().map_err(qemu_did_not_run)?;
    if !status.success() {
        return Err("QEMU stopped with an error.".to_string());
    }
    Ok(())
}

/// Runs every test.
fn test() -> Result<(), String> {
    counting(CORES)?;
    counting(1)?;
    fault(CORES)?;
    println!("\nEvery test passed. The last picture of the screen is at {PICTURE}");
    Ok(())
}

/// Tests that the kernel starts, and that every core counts the seconds on
/// the screen at the right speed.
fn counting(cores: usize) -> Result<(), String> {
    println!("\nTest: the kernel starts and counts seconds on {}.", how_many(cores));
    put_test_on_drive(None)?;
    let mut qemu = Running::start(cores)?;
    let failed = |seen: &[String]| {
        format!(
            "Test failed. The screen in QEMU should show \"{FIRST_LINE}\", then a line for each \
             of {} counting seconds in step with the clock, and nothing else. It showed:\n\n{}",
            how_many(cores),
            indented(seen)
        )
    };

    // The moment at which the first core was seen to reach some number of
    // seconds, and that number.
    let mut first_seen: Option<(Instant, u64)> = None;
    let mut seconds_before = None;
    loop {
        let seen = qemu.look()?;
        match seconds_counted(&seen, cores) {
            Some(seconds) => {
                // The cores start within a moment of each other, so their
                // counts never differ by more than one.
                if seconds.iter().max().unwrap() - seconds.iter().min().unwrap() > 1 {
                    return Err(failed(&seen));
                }
                let now = seconds[0];
                // Only a look that catches the count changing says when it
                // changed.
                if seconds_before.is_some_and(|before| before != now) {
                    match first_seen {
                        None => first_seen = Some((Instant::now(), now)),
                        Some((then, first)) if now >= first + SECONDS_WATCHED => {
                            let by_the_clock = then.elapsed();
                            let counted = Duration::from_secs(now - first);
                            if by_the_clock.abs_diff(counted) > SLACK {
                                return Err(format!(
                                    "Test failed. The kernel counted {} seconds while {:.1} seconds \
                                     passed by the workshop's clock.",
                                    counted.as_secs(),
                                    by_the_clock.as_secs_f64()
                                ));
                            }
                            println!(
                                "Passed. The screen showed this and nothing else, and the count \
                                 kept step with the clock:\n\n{}",
                                indented(&seen)
                            );
                            return Ok(());
                        }
                        Some(_) => {}
                    }
                }
                seconds_before = Some(now);
            }
            // Before the kernel has written anything the screen holds the
            // firmware's writing. Once counting has been seen, anything
            // else is a failure.
            None if seconds_before.is_some() => return Err(failed(&seen)),
            None => {}
        }
        if qemu.out_of_time() {
            return Err(failed(&seen));
        }
    }
}

/// Tests that a fault caused on purpose stops the kernel with a message that
/// stands alone and says what happened and where.
fn fault(cores: usize) -> Result<(), String> {
    println!("\nTest: the cores count, then the kernel causes a fault on purpose.");
    // QEMU reads the drive's folder a moment after it starts, so the test
    // file stays there until the test is over.
    put_test_on_drive(Some(FAULT))?;
    let result = Running::start(cores).and_then(|qemu| watch_fault(qemu, cores));
    put_test_on_drive(None)?;
    result
}

fn watch_fault(mut qemu: Running, cores: usize) -> Result<(), String> {
    let failed = |seen: &[String]| {
        format!(
            "Test failed. The cores should count, and then the screen in QEMU should show \
             \"{STOPPED}\", what happened and where, and nothing else. It showed:\n\n{}",
            indented(seen)
        )
    };

    let mut counting_was_seen = false;
    // When the screen was first seen to show neither the counting nor the
    // whole message. That is how it looks while the message is being
    // written, which takes a moment.
    let mut in_between_since: Option<Instant> = None;
    loop {
        let seen = qemu.look()?;
        if seconds_counted(&seen, cores).is_some() {
            counting_was_seen = true;
        } else if says_what_happened(&seen, cores) {
            if !counting_was_seen {
                return Err(failed(&seen));
            }
            // The message has to stay. Cores that were still counting would
            // write over it within a second.
            thread::sleep(Duration::from_millis(1500));
            let later = qemu.look()?;
            if later != seen {
                return Err(failed(&later));
            }
            println!("Passed. The cores counted, and then the screen showed this and nothing else:\n\n{}", indented(&seen));
            return Ok(());
        } else if counting_was_seen {
            let since = *in_between_since.get_or_insert_with(Instant::now);
            if since.elapsed() > TIME_TO_WRITE {
                return Err(failed(&seen));
            }
        }
        if qemu.out_of_time() {
            return Err(failed(&seen));
        }
    }
}

/// If the screen shows the kernel's first line, then one line for each core
/// counting seconds, and nothing else, this gives each core's count.
fn seconds_counted(lines: &[String], cores: usize) -> Option<Vec<u64>> {
    let (first, rest) = lines.split_first()?;
    if first != FIRST_LINE || rest.len() < cores || !rest[cores..].iter().all(String::is_empty) {
        return None;
    }
    rest[..cores]
        .iter()
        .enumerate()
        .map(|(index, line)| {
            let count = line.strip_prefix(&format!("Core {}: ", index + 1))?;
            let (seconds, unit) = count.split_once(' ')?;
            let seconds: u64 = seconds.parse().ok()?;
            (unit == if seconds == 1 { "second" } else { "seconds" }).then_some(seconds)
        })
        .collect()
}

/// Whether the screen shows the kernel's message for the fault it causes on
/// purpose, and nothing else. The last core causes it, by reaching for the
/// address 8.
fn says_what_happened(lines: &[String], cores: usize) -> bool {
    let [stopped, blank, what, place, rest @ ..] = lines else {
        return false;
    };
    let place_is_right = || {
        let Some(place) = place.strip_prefix("Where: the instruction at ") else {
            return false;
        };
        let Some((instruction, rest)) = place.split_at_checked(16) else {
            return false;
        };
        instruction.chars().all(|digit| digit.is_ascii_hexdigit())
            && rest == format!(", reaching for 0000000000000008, on core {cores}.")
    };
    stopped == STOPPED
        && blank.is_empty()
        && what == WHAT_HAPPENED
        && place_is_right()
        && rest.iter().all(String::is_empty)
}

fn how_many(cores: usize) -> String {
    if cores == 1 { "one core".to_string() } else { format!("{cores} cores") }
}

/// xOS running in QEMU with no window. QEMU is stopped when this is let go.
struct Running {
    qemu: Child,
    deadline: Instant,
}

impl Running {
    fn start(cores: usize) -> Result<Self, String> {
        let _ = fs::remove_file(MONITOR);
        let qemu = qemu(cores)?
            .args(["-display", "none"])
            .args(["-monitor", &format!("unix:{},server=on,wait=off", in_option(MONITOR))])
            .spawn()
            .map_err(qemu_did_not_run)?;
        Ok(Self { qemu, deadline: Instant::now() + TIME_LIMIT })
    }

    /// Waits a moment, then reads what the screen shows.
    fn look(&mut self) -> Result<Vec<String>, String> {
        loop {
            thread::sleep(LOOK_EVERY);
            match screen::take_picture(Path::new(MONITOR), Path::new(PICTURE)) {
                // Anything in the strips at the edges of the screen, where
                // no letter fits, shows the screen was not cleared.
                Ok(picture) if !picture.edges_are_black() => {
                    return Ok(vec!["(the edges of the screen are not black)".to_string()]);
                }
                Ok(picture) => return Ok(picture.read()),
                // QEMU takes a moment to start listening.
                Err(_) if matches!(self.qemu.try_wait(), Ok(None)) && !self.out_of_time() => {}
                Err(problem) => {
                    return Err(format!("Test failed. QEMU stopped by itself, or gave no picture: {problem}"));
                }
            }
        }
    }

    fn out_of_time(&self) -> bool {
        Instant::now() >= self.deadline
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.qemu.kill();
        let _ = self.qemu.wait();
        let _ = fs::remove_file(MONITOR);
    }
}

/// QEMU, set up as a UEFI computer with an x86-64-v3 processor of the given
/// number of cores and the drive that xOS starts from.
fn qemu(cores: usize) -> Result<Command, String> {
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
        .args(["-smp", &cores.to_string()])
        // A computer that resets itself has failed too badly to say so.
        // QEMU is told to stop then, so that a test fails at once.
        .arg("-no-reboot")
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
