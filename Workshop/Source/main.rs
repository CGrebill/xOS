//! The workshop builds xOS, starts it in QEMU and tests it there.
//!
//! It runs on the computer xOS is built on, and is never part of xOS. It is
//! reached through three commands, which `.cargo/config.toml` sets up:
//!
//! ```text
//! cargo build-xos    builds xOS
//! cargo start-xos    builds xOS, then starts it in QEMU, in a window
//! cargo test-xos     builds xOS, then starts it in QEMU with no window
//!                    and reads what is reported
//! ```
//!
//! QEMU is a program that stands in for a whole computer. UEFI is the
//! firmware a modern computer starts with, and OVMF is the UEFI firmware
//! made for QEMU.

use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

/// Rust's name for an x86-64 processor with no operating system underneath.
const KERNEL_TARGET: &str = "x86_64-unknown-none";

const QEMU: &str = "qemu-system-x86_64";

/// OVMF, where Ubuntu installs it. The first file is the firmware itself.
/// The second holds the firmware's settings as they are when new.
const FIRMWARE: &str = "/usr/share/OVMF/OVMF_CODE_4M.fd";
const FIRMWARE_SETTINGS: &str = "/usr/share/OVMF/OVMF_VARS_4M.fd";

/// The firmware writes to its settings, so QEMU is given a copy of its own.
const SETTINGS_COPY: &str = "Build/QEMU/Variables.fd";

/// An x86-64-v3 processor and nothing more: the plainest x86-64 processor
/// QEMU has, with exactly the features that levels 2 and 3 add to it. xOS
/// cannot come to lean on anything newer without failing here.
const PROCESSOR: &str = "qemu64,\
    +cx16,+lahf-lm,+popcnt,+pni,+ssse3,+sse4.1,+sse4.2,\
    +avx,+avx2,+bmi1,+bmi2,+f16c,+fma,+abm,+movbe,+xsave";

/// How much memory the computer in QEMU has.
const MEMORY: &str = "2G";

/// What the firmware says once it has started and found nothing to start.
/// Until stage 1 gives it xOS to start, hearing this is the whole test.
const EXPECTED: &str = "No bootable option or device was found";

/// How long a test may wait to hear what it expects.
const TIME_LIMIT: Duration = Duration::from_secs(60);

const USAGE: &str = "\
The workshop is run through one of these:

    cargo build-xos    builds xOS
    cargo start-xos    builds xOS, then starts it in QEMU, in a window
    cargo test-xos     builds xOS, then starts it in QEMU with no window
                       and reads what is reported";

fn main() -> ExitCode {
    let command = env::args().nth(1);
    let result = match command.as_deref() {
        Some("build") => build(),
        Some("start") => build().and_then(|()| start()),
        Some("test") => build().and_then(|()| test()),
        _ => Err(USAGE.to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

/// The folder this repository is in.
fn repository() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the workshop sits in a folder inside the repository")
}

/// Builds every part of xOS. So far the kernel is the only part.
fn build() -> Result<(), String> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo)
        .current_dir(repository())
        .args(["build", "--package", "kernel", "--target", KERNEL_TARGET])
        .status()
        .map_err(|error| format!("cargo could not be run: {error}"))?;
    if !status.success() {
        return Err("xOS did not build.".to_string());
    }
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

/// Starts xOS in QEMU with no window, and listens on the computer's serial
/// port, a simple wire for text, until the expected words arrive or time
/// runs out.
fn test() -> Result<(), String> {
    let mut qemu = qemu()?
        .args(["-display", "none"])
        .args(["-serial", "stdio"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(qemu_did_not_run)?;
    let mut serial_port = qemu.stdout.take().expect("QEMU's output was asked for");

    // Reading waits for as long as there is nothing to read, so it is done
    // on a thread of its own and the time limit is kept here.
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut buffer = [0; 4096];
        while let Ok(count) = serial_port.read(&mut buffer) {
            if count == 0 || sender.send(buffer[..count].to_vec()).is_err() {
                break;
            }
        }
    });

    let deadline = Instant::now() + TIME_LIMIT;
    let mut heard = Vec::new();
    let passed = loop {
        let time_left = deadline.saturating_duration_since(Instant::now());
        match receiver.recv_timeout(time_left) {
            Ok(bytes) => heard.extend(bytes),
            // Time ran out, or QEMU stopped by itself.
            Err(_) => break false,
        }
        if words(&heard).contains(EXPECTED) {
            break true;
        }
    };

    let _ = qemu.kill();
    let _ = qemu.wait();

    let heard = indented(&words(&heard));
    if passed {
        println!("Test passed. QEMU started as a UEFI computer with no window, and this was heard from it:\n\n{heard}");
        Ok(())
    } else {
        Err(format!(
            "Test failed. \"{EXPECTED}\" was not heard within {} seconds. This was heard:\n\n{heard}",
            TIME_LIMIT.as_secs()
        ))
    }
}

/// QEMU, set up as a UEFI computer with an x86-64-v3 processor.
fn qemu() -> Result<Command, String> {
    for file in [FIRMWARE, FIRMWARE_SETTINGS] {
        if !Path::new(file).exists() {
            return Err(format!(
                "The UEFI firmware for QEMU was not found at {file}.\n\
                 On Ubuntu it is installed with: sudo apt install ovmf"
            ));
        }
    }

    let settings = repository().join(SETTINGS_COPY);
    if !settings.exists() {
        let folder = settings.parent().expect("the copy sits in a folder");
        fs::create_dir_all(folder)
            .and_then(|()| fs::copy(FIRMWARE_SETTINGS, &settings))
            .map_err(|error| format!("{} could not be made: {error}", settings.display()))?;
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
        // No network card. Without this the firmware spends a long time
        // trying to start from the network.
        .args(["-nic", "none"])
        .args(["-drive", &format!("if=pflash,format=raw,unit=0,readonly=on,file={FIRMWARE}")])
        .args(["-drive", &format!("if=pflash,format=raw,unit=1,file={}", in_option(&settings))]);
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
fn in_option(path: &Path) -> String {
    path.display().to_string().replace(',', ",,")
}

/// The firmware's text arrives mixed with codes that clear the screen and
/// move the cursor. This keeps the words and drops the codes.
fn words(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let mut words = String::new();
    let mut characters = text.chars().peekable();
    while let Some(character) = characters.next() {
        if character == '\u{1b}' {
            // A code is the escape character, then `[`, then everything up
            // to the first character from `@` to `~`.
            if characters.next_if_eq(&'[').is_some() {
                for character in characters.by_ref() {
                    if ('@'..='~').contains(&character) {
                        break;
                    }
                }
            }
        } else if character == '\n' || !character.is_control() {
            words.push(character);
        }
    }
    words
}

fn indented(text: &str) -> String {
    text.lines().map(|line| format!("    {line}\n")).collect()
}
