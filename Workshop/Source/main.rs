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
//! `cargo prepare-usb` can be followed by `fault` or `programs`. The drive
//! then has the kernel cause a fault on purpose, or run the programs that
//! show it sharing the processor.
//!
//! QEMU is a program that stands in for a whole computer. UEFI is the
//! firmware a modern computer starts with, and OVMF is the UEFI firmware
//! made for QEMU.

mod packing;
mod screen;
mod usb_drive;

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode};
use std::thread;
use std::time::{Duration, Instant};

/// The description of xOS that Rust builds for: an x86-64-v3 processor, with
/// xOS as the operating system. The kernel, the library and every program
/// are built for it.
const XOS: &str = "System/Library/x86_64-xos.json";

/// The parts of xOS that the Workshop builds by name.
///
/// The starting piece is the one part not built for xOS: it is built to be
/// started by UEFI, which Rust has a name for.
const KERNEL: Part = Part { package: "kernel", target: XOS, file: "kernel" };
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

/// Where on the drive the first programs go, packed together, when the
/// kernel is to have programs to run.
const FIRST_PROGRAMS_ON_DRIVE: &str = "xOS/First Programs";

/// The library every program is joined to. It travels in the First Programs
/// file until xOS has a filesystem.
const LIBRARY: Part = Part { package: "xos", target: XOS, file: "library" };

/// A program for the First Programs file: the name it goes by on the
/// screen, the level it is given processor time at, and the name of the
/// file it is built as. The programs are the test programs in `Tests`.
type Program = (&'static str, u64, &'static str);

/// The programs that are all built from the one package, `trespass`. Every
/// other test program is a package of its own, of the same name as its
/// file.
const TRESPASS: &[&str] = &[
    "reads_kernel",
    "writes_kernel",
    "runs_kernel_instruction",
    "jumps_into_kernel",
    "asks_for_nothing",
    "thread_in_kernel",
    "thread_nowhere",
    "stack_nowhere",
    "changes_gs",
    "crowd_crashes",
    "keeper",
    "sets_flag",
    "stack_beyond",
    "waits_for_ever",
    "starts_after_stop",
    "asks_where_tables_are",
    "sets_access_flag",
    "calls_directly",
    "pretender",
];

/// The programs that are all built from the one package, `connections`.
const CONNECTIONS: &[&str] =
    &["hoarder", "listener", "revoked", "outsider", "talker", "flooder", "slow_reader", "lender", "meddler"];

/// The programs that are all built from the one package,
/// `supervisor_stand_in`: one for each test that needs Supervisor's place
/// taken.
const SUPERVISOR_STAND_IN: &[&str] =
    &["starts_and_ends", "starts_again_at_once", "joins_and_cuts", "serves_access"];

/// The programs that are all built from the one package, `access_stand_in`:
/// one for each test that needs Access's place taken.
const ACCESS_STAND_IN: &[&str] = &["joins", "revokes", "floods", "joins_slow", "lends"];

/// A program for the First Programs file, with everything the file says of
/// it: besides its name, level and file, which of xOS's named services it
/// is, and whether the kernel starts it at once or it waits to be started.
#[derive(Clone, Copy)]
struct Listed {
    name: &'static str,
    level: u64,
    file: &'static str,
    part: u64,
    starts_at_once: bool,
}

impl Listed {
    /// An ordinary program, which the kernel starts as it starts itself.
    const fn ordinary((name, level, file): Program) -> Self {
        Self { name, level, file, part: packing::NO_PART, starts_at_once: true }
    }

    /// A program that waits until Supervisor has it started.
    const fn waiting(name: &'static str, level: u64, file: &'static str) -> Self {
        Self { name, level, file, part: packing::NO_PART, starts_at_once: false }
    }

    /// The stand-in for Supervisor, by the file of the one a test wants.
    /// It is a part of xOS, so it is at the first level, and the kernel
    /// starts it.
    const fn supervisor_stand_in(file: &'static str) -> Self {
        Self { name: "Supervisor Stand In", level: 1, file, part: packing::SUPERVISOR, starts_at_once: true }
    }

    /// The stand-in for Access, by the file of the one a test wants. It is
    /// a part of xOS too, and Supervisor's stand-in starts it.
    const fn access_stand_in(file: &'static str) -> Self {
        Self { name: "Access Stand In", level: 1, file, part: packing::ACCESS, starts_at_once: false }
    }

    /// The two stand-ins as they work together: Supervisor's serving
    /// Access's, and Access's following the timetable of one test.
    const fn stand_ins(access: &'static str) -> [Self; 2] {
        [Self::supervisor_stand_in("serves_access"), Self::access_stand_in(access)]
    }
}

/// The programs that show what stage 3 has to: two programs that both want
/// every core, one with far more threads than the other, and a third that
/// crashes.
const PROGRAMS: &[Program] =
    &[("Few Threads", 3, "few_threads"), ("Many Threads", 3, "many_threads"), ("Crash", 3, "crash")];

/// The programs that show what stage 4 has to first: the two stand-ins,
/// then a program that asks, a service that answers, and a third program
/// that is given no connection. Access's stand-in connects the first two,
/// and four seconds later removes the connection.
const TALKING: [Listed; 5] = {
    let [supervisor, access] = Listed::stand_ins("joins");
    [
        supervisor,
        access,
        Listed::waiting("Listener", 3, "listener"),
        Listed::waiting("Talker", 3, "talker"),
        Listed::waiting("Outsider", 3, "outsider"),
    ]
};

/// The programs that show a cut coming while a program is sending: the two
/// stand-ins, the service, and a program that sends on nine threads.
/// Access's stand-in connects the two, and three seconds later removes the
/// connection.
const REVOKING: [Listed; 4] = {
    let [supervisor, access] = Listed::stand_ins("revokes");
    [supervisor, access, Listed::waiting("Listener", 3, "listener"), Listed::waiting("Revoked", 3, "revoked")]
};

/// The programs that show memory being lent: the two stand-ins, the
/// service, a program that lends and one that changes what it lent.
const LENDING: [Listed; 5] = {
    let [supervisor, access] = Listed::stand_ins("lends");
    [
        supervisor,
        access,
        Listed::waiting("Listener", 3, "listener"),
        Listed::waiting("Lender", 3, "lender"),
        Listed::waiting("Meddler", 3, "meddler"),
    ]
};

/// What the kernel says of a program it stopped for reaching for memory
/// that is not there.
const REACHED_FOR_NOTHING: &str = "It reached for memory that is not there (page fault).";

/// The tests the kernel can be told to make of itself, as the test file
/// names them. Fault: count for five seconds, then cause a fault on
/// purpose. Interrupt: count for three seconds, then send the last core an
/// interrupt nobody asked for each second.
const FAULT: &str = "Fault";
const INTERRUPT: &str = "Interrupt";

/// What the kernel writes on the last line of the screen, before the
/// number, once an interrupt nobody asked for has arrived.
const NOT_ASKED_FOR: &str = "Interrupts nobody asked for: ";

/// The most threads the kernel lets one program have.
const MOST_THREADS: u64 = 1024;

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

/// The processor's own protections, which the kernel switches on wherever
/// a processor offers them: by the name this computer's processor has for
/// each, and the names QEMU has for the same thing. QEMU can offer only
/// what this computer's own processor has.
///
/// In order: the kernel never runs a program's memory, never touches it,
/// and a program cannot ask where the kernel's tables are; the processor
/// can be told to forget its guesses; its guesses are kept apart, kept from
/// a core's twin, and not made past a write that has not finished; and its
/// small buffers can be emptied. Intel's processors and AMD's list the
/// middle four differently.
const PROTECTIONS: &[(&str, &[&str], &[&str])] = &[
    ("smep", &["smep"], &["smep"]),
    ("smap", &["smap"], &["smap"]),
    ("umip", &["umip"], &["umip"]),
    ("ibpb", &["spec-ctrl"], &["ibpb"]),
    ("ibrs", &["spec-ctrl"], &["ibrs"]),
    ("stibp", &["stibp"], &["amd-stibp"]),
    ("ssbd", &["ssbd"], &["amd-ssbd", "virt-ssbd"]),
    ("md_clear", &["md-clear"], &[]),
];

/// The processor QEMU is to be: the plain one, or the plain one with every
/// protection this computer's own processor has.
fn processor(with_protections: bool) -> String {
    let mut processor = PROCESSOR.to_string();
    if with_protections {
        let about = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
        let line = |name: &str| {
            about.lines().find(|line| line.starts_with(name)).unwrap_or_default().to_string()
        };
        let is_amds = line("vendor_id").contains("AMD");
        let flags = line("flags");
        let has: Vec<&str> = flags.split_whitespace().collect();
        for (own_name, intels, amds) in PROTECTIONS {
            if has.contains(own_name) {
                for name in if is_amds { *amds } else { *intels } {
                    let feature = format!(",+{name}");
                    if !processor.contains(&feature) {
                        processor.push_str(&feature);
                    }
                }
            }
        }
    }
    processor
}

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

/// How long QEMU's firmware is given to start xOS, how long a test may take
/// once the kernel has written its first words, and how often a test looks
/// at the screen. The first is generous, because the firmware's pace
/// depends on how busy this computer is and says nothing about xOS.
const TIME_TO_START: Duration = Duration::from_secs(120);
const TIME_LIMIT: Duration = Duration::from_secs(40);
const LOOK_EVERY: Duration = Duration::from_millis(100);

/// How soon a second picture is taken to check the first against, and the
/// most pictures one look takes before it gives up waiting for two alike.
const LOOK_AGAIN_AFTER: Duration = Duration::from_millis(30);
const MOST_PICTURES_A_LOOK: usize = 6;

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

To have the USB drive show something more, name it:

    cargo prepare-usb fault       the cores count for five seconds, then
                                  the kernel causes a fault on purpose
    cargo prepare-usb programs    the kernel runs three programs: two that
                                  share the processor, and one that crashes
    cargo prepare-usb connections Talker and Listener exchange messages, an
                                  Outsider cannot reach them, and then the
                                  connection is removed
    cargo prepare-usb revoking    Revoked is sending on nine threads as its
                                  connection is cut, and goes on running;
                                  Listener reads what it had
    cargo prepare-usb lending     Lender lends memory to Listener and cannot
                                  change it until Listener has finished;
                                  Meddler tries, and is stopped";

fn main() -> ExitCode {
    let mut words = env::args().skip(1);
    let command = words.next();
    let more = words.next();
    let result = in_repository().and_then(|()| match (command.as_deref(), more.as_deref()) {
        (Some("build"), None) => build(),
        (Some("start"), None) => build().and_then(|()| start()),
        (Some("test"), None) => build().and_then(|()| test()),
        (Some("prepare-usb"), None) => build().and_then(|()| prepare_usb(Showing::Counting)),
        (Some("prepare-usb"), Some(what)) if what.eq_ignore_ascii_case("fault") => {
            build().and_then(|()| prepare_usb(Showing::Fault))
        }
        (Some("prepare-usb"), Some(what)) if what.eq_ignore_ascii_case("programs") => {
            build().and_then(|()| prepare_usb(Showing::Programs))
        }
        (Some("prepare-usb"), Some(what)) if what.eq_ignore_ascii_case("connections") => {
            build().and_then(|()| prepare_usb(Showing::Connections))
        }
        (Some("prepare-usb"), Some(what)) if what.eq_ignore_ascii_case("revoking") => {
            build().and_then(|()| prepare_usb(Showing::Revoking))
        }
        (Some("prepare-usb"), Some(what)) if what.eq_ignore_ascii_case("lending") => {
            build().and_then(|()| prepare_usb(Showing::Lending))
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
        let mut build = Command::new(cargo);
        build.args(["build", "--quiet", "--package", self.package, "--target", self.target]);
        if self.target == XOS {
            // Rust comes with its core library ready-made only for the
            // systems it knows. For xOS that library is built afresh, with
            // its own means of copying and clearing memory, which a program
            // with nothing underneath it has to bring. So is `alloc`, the
            // part of Rust's own library that provides growable lists and
            // text on top of whatever hands out memory.
            build
                .arg("-Zjson-target-spec")
                .arg("-Zbuild-std=core,compiler_builtins,alloc")
                .arg("-Zbuild-std-features=compiler-builtins-mem");
        }
        let status = build
            .status()
            .map_err(|error| format!("cargo could not be run: {error}"))?;
        if !status.success() {
            return Err("xOS did not build.".to_string());
        }
        Ok(())
    }

    /// Where building puts the part. Rust names the folder after what the
    /// part was built for, which for xOS is the name of its description.
    fn built(&self) -> PathBuf {
        let built_for = Path::new(self.target).file_stem().expect("a target has a name");
        Path::new("Build").join(built_for).join("debug").join(self.file)
    }

    /// Copies what building produced to its place on the drive.
    fn put_on_drive(&self, place: &str) -> Result<(), String> {
        let built = self.built();
        let place = Path::new(DRIVE).join(place);
        let folder = place.parent().expect("a place on the drive is inside a folder");
        fs::create_dir_all(folder)
            .and_then(|()| fs::copy(&built, &place))
            .map_err(|error| format!("{} could not be made: {error}", place.display()))?;
        Ok(())
    }
}

/// Builds the kernel and the starting piece and lays the drive out, with no
/// test file and no programs. The library and the programs are built when
/// programs are wanted; see `put_programs_on_drive`.
fn build() -> Result<(), String> {
    KERNEL.build()?;
    STARTER.build()?;
    STARTER.put_on_drive(STARTER_ON_DRIVE)?;
    KERNEL.put_on_drive(KERNEL_ON_DRIVE)?;
    put_test_on_drive(None)?;
    put_programs_on_drive(None)
}

/// Builds the given programs and the library, converts each into xOS's own
/// form, packs them together and puts the result on the drive as the First
/// Programs file. Given nothing, takes that file off the drive.
fn put_programs_on_drive(programs: Option<&[Program]>) -> Result<(), String> {
    let listed: Option<Vec<Listed>> = programs.map(|programs| programs.iter().map(|program| Listed::ordinary(*program)).collect());
    put_listed_on_drive(listed.as_deref())
}

/// The same, for programs with everything the First Programs file says of
/// each.
fn put_listed_on_drive(programs: Option<&[Listed]>) -> Result<(), String> {
    let place = Path::new(DRIVE).join(FIRST_PROGRAMS_ON_DRIVE);
    let changed = |error: io::Error| format!("{} could not be changed: {error}", place.display());
    let Some(programs) = programs else {
        return if place.exists() { fs::remove_file(&place).map_err(changed) } else { Ok(()) };
    };

    let read = |part: &Part| {
        let built = part.built();
        fs::read(&built).map_err(|error| format!("{} could not be read: {error}", built.display()))
    };
    LIBRARY.build()?;
    let mut packed = vec![packing::Packed {
        name: "Library",
        level: packing::THE_LIBRARY,
        part: packing::NO_PART,
        starts_at_once: false,
        file: packing::convert(&read(&LIBRARY)?, packing::LIBRARY)?,
    }];
    for program in programs {
        let package = match program.file {
            file if TRESPASS.contains(&file) => "trespass",
            file if CONNECTIONS.contains(&file) => "connections",
            file if SUPERVISOR_STAND_IN.contains(&file) => "supervisor_stand_in",
            file if ACCESS_STAND_IN.contains(&file) => "access_stand_in",
            file => file,
        };
        let part = Part { package, target: XOS, file: program.file };
        part.build()?;
        packed.push(packing::Packed {
            name: program.name,
            level: program.level,
            part: program.part,
            starts_at_once: program.starts_at_once,
            file: packing::convert(&read(&part)?, packing::PROGRAM)?,
        });
    }
    fs::write(&place, packing::pack(&packed)?).map_err(changed)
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

/// What a USB drive can be prepared to show, besides xOS as it is.
enum Showing {
    /// xOS with no programs: every core counts the seconds.
    Counting,
    /// The same, and then a fault caused on purpose.
    Fault,
    /// The programs that show what stage 3 has to.
    Programs,
    /// The programs that show what stage 4 has to first.
    Connections,
    /// The programs that show a cut coming while a program is sending.
    Revoking,
    /// The programs that show memory being lent.
    Lending,
}

/// Puts xOS on the USB drive that is plugged in, set up to show one thing.
fn prepare_usb(showing: Showing) -> Result<(), String> {
    // Each of the two files that need not be there is either put on the
    // drive or taken off it.
    let mut wanted = vec![STARTER_ON_DRIVE, KERNEL_ON_DRIVE];
    let mut not_wanted = vec![];
    match showing {
        Showing::Counting => not_wanted.extend([TEST_ON_DRIVE, FIRST_PROGRAMS_ON_DRIVE]),
        Showing::Fault => {
            put_test_on_drive(Some(FAULT))?;
            wanted.push(TEST_ON_DRIVE);
            not_wanted.push(FIRST_PROGRAMS_ON_DRIVE);
        }
        Showing::Programs => {
            put_programs_on_drive(Some(PROGRAMS))?;
            wanted.push(FIRST_PROGRAMS_ON_DRIVE);
            not_wanted.push(TEST_ON_DRIVE);
        }
        Showing::Connections | Showing::Revoking | Showing::Lending => {
            let programs: &[Listed] = match showing {
                Showing::Connections => &TALKING,
                Showing::Revoking => &REVOKING,
                _ => &LENDING,
            };
            put_listed_on_drive(Some(programs))?;
            wanted.push(FIRST_PROGRAMS_ON_DRIVE);
            not_wanted.push(TEST_ON_DRIVE);
        }
    }
    let result = usb_drive::prepare(DRIVE, &wanted, &not_wanted);
    put_test_on_drive(None)?;
    put_programs_on_drive(None)?;
    result?;
    match showing {
        Showing::Counting => println!("Started from the drive, every core counts the seconds."),
        Showing::Fault => println!("Started from the drive, the cores count for five seconds, and then the kernel causes a fault on purpose."),
        Showing::Programs => println!("Started from the drive, the kernel runs three programs: two that share the processor, and one that crashes."),
        Showing::Connections => println!("Started from the drive, Talker and Listener exchange messages, an Outsider cannot reach them, and four seconds later the connection is removed."),
        Showing::Revoking => println!("Started from the drive, Revoked is sending on nine threads as its connection is cut, three seconds in, and goes on running; Listener reads what it had."),
        Showing::Lending => println!("Started from the drive, Lender lends memory to Listener and cannot change it until Listener has finished; Meddler tries, and is stopped."),
    }
    Ok(())
}

/// Starts xOS in QEMU, in a window, and waits until the window is closed.
fn start() -> Result<(), String> {
    let status = qemu(CORES, true)?.status().map_err(qemu_did_not_run)?;
    if !status.success() {
        return Err("QEMU stopped with an error.".to_string());
    }
    Ok(())
}

/// Runs every test.
fn test() -> Result<(), String> {
    counting(CORES)?;
    counting(1)?;
    counting_on_the_plain_processor()?;
    counting_with_the_library_alone()?;
    fault(CORES)?;
    interrupt(CORES)?;
    sharing()?;
    spare_cores()?;
    levels()?;
    in_use_with_one_thread()?;
    other_with_one_thread()?;
    waiting()?;
    nudge()?;
    memory()?;
    starting_and_ending()?;
    starting_again_at_once()?;
    connecting()?;
    talking()?;
    revoking()?;
    flooding()?;
    not_reading()?;
    lending()?;
    thread_limit()?;
    the_wall()?;
    vector_registers()?;
    coming_and_going()?;
    println!("\nEvery test passed. The last picture of the screen is at {PICTURE}");
    Ok(())
}

/// What a program's line on the screen says.
#[derive(Debug, PartialEq)]
enum Line {
    /// How many hundredths of the whole processor it had in the last
    /// second, how many threads it has, and the rest.
    Running(u64, u64, More),
    /// It waits to be started.
    NotStarted,
    Ended,
    EndedBySupervisor,
    /// The kernel stopped it, for the reason given.
    Stopped(String),
}

/// What else the line of a running program says: how many connections it
/// holds, and how much memory it has, in kilobytes.
#[derive(Debug, PartialEq, Clone, Copy)]
struct More {
    connections: u64,
    kilobytes: u64,
}

/// If the screen shows the kernel's first line, then one line for each of
/// the named programs in order, and nothing else, this gives what each
/// program's line says.
fn program_lines(lines: &[String], names: &[&str]) -> Option<Vec<Line>> {
    let (first, rest) = lines.split_first()?;
    if first != FIRST_LINE || rest.len() < names.len() || !rest[names.len()..].iter().all(String::is_empty) {
        return None;
    }
    names
        .iter()
        .zip(rest)
        .map(|(name, line)| {
            let said = line.strip_prefix(&format!("{name}: "))?;
            match said {
                "not started." => return Some(Line::NotStarted),
                "ended." => return Some(Line::Ended),
                "ended by Supervisor." => return Some(Line::EndedBySupervisor),
                _ => {}
            }
            if let Some(reason) = said.strip_prefix("stopped. ") {
                return Some(Line::Stopped(reason.to_string()));
            }
            let (share, rest) = said.split_once("% of the processor, ")?;
            let mut parts = rest.split(", ");
            // A number and the word for it, which differs for one.
            let counted = |part: &str, one: &str, many: &str| -> Option<u64> {
                let (number, unit) = part.split_once(' ')?;
                let number: u64 = number.parse().ok()?;
                (unit == if number == 1 { one } else { many }).then_some(number)
            };
            let threads = counted(parts.next()?, "thread", "threads")?;
            let connections = counted(parts.next()?, "connection", "connections")?;
            let (memory, unit) = parts.next()?.split_once(' ')?;
            let memory: u64 = memory.parse().ok()?;
            let kilobytes = match unit {
                "KB" => memory,
                "MB" => memory * 1024,
                "GB" => memory * 1024 * 1024,
                _ => return None,
            };
            parts.next().is_none().then_some(Line::Running(
                share.parse().ok()?,
                threads,
                More { connections, kilobytes },
            ))
        })
        .collect()
}

/// Whether a share of the processor is within a few hundredths of what it
/// should be.
fn near(share: u64, wanted: u64) -> bool {
    share.abs_diff(wanted) <= 4
}

/// Whether a share of the processor is what it should be, to within the one
/// hundredth that rounding can cost. For the shares that are small, or that
/// a fault has been seen to get a little wrong.
fn very_near(share: u64, wanted: u64) -> bool {
    share.abs_diff(wanted) <= 1
}

/// Whether a small share of the processor is what it should be. A share
/// that should be something is never right at nothing: `near` cannot tell
/// a program that has a few hundredths from one that is given no time at
/// all.
fn small_share(share: u64, wanted: u64) -> bool {
    share.abs_diff(wanted) <= 2 && (share > 0 || wanted == 0)
}

/// Runs xOS with the given programs and watches their lines until `right`
/// is satisfied with them, and stays satisfied for a second and a half.
/// `expected` says in words what that is. `right` is shown every look at
/// the lines, in order, so it can keep note of what came before.
fn programs_test(
    title: &str,
    expected: &str,
    programs: &[Program],
    right: impl FnMut(&[Line]) -> bool,
) -> Result<(), String> {
    programs_test_for(Duration::from_millis(1500), title, expected, programs, right)
}

/// The same, where the lines have to stay right for a given length of time.
fn programs_test_for(
    how_long: Duration,
    title: &str,
    expected: &str,
    programs: &[Program],
    right: impl FnMut(&[Line]) -> bool,
) -> Result<(), String> {
    let listed: Vec<Listed> = programs.iter().map(|program| Listed::ordinary(*program)).collect();
    listed_test_for(how_long, title, expected, &listed, right)
}

/// The same, for programs with everything the First Programs file says of
/// each.
fn listed_test_for(
    how_long: Duration,
    title: &str,
    expected: &str,
    programs: &[Listed],
    mut right: impl FnMut(&[Line]) -> bool,
) -> Result<(), String> {
    println!("\nTest: {title}");
    let names: Vec<&str> = programs.iter().map(|program| program.name).collect();
    // QEMU reads the drive's folder a moment after it starts, so the
    // programs stay there until the test is over.
    put_listed_on_drive(Some(programs))?;
    let result = Running::start(CORES).and_then(|mut qemu| {
        // When the lines were first seen to be right, without having been
        // seen to be wrong since.
        let mut right_since: Option<Instant> = None;
        loop {
            let seen = qemu.look()?;
            match program_lines(&seen, &names) {
                Some(lines) if right(&lines) => {
                    if right_since.get_or_insert_with(Instant::now).elapsed() >= how_long {
                        println!("Passed. The screen showed this and nothing else:\n\n{}", indented(&seen));
                        return Ok(());
                    }
                }
                _ => right_since = None,
            }
            if qemu.out_of_time() {
                return Err(format!(
                    "Test failed. The screen in QEMU should show \"{FIRST_LINE}\", then {expected}, and \
                     nothing else. It showed:\n\n{}",
                    indented(&seen)
                ));
            }
        }
    });
    put_programs_on_drive(None)?;
    result
}

/// Tests what stage 3 is done when it shows: two programs take turns, a
/// program with a hundred threads gets no more than its share, and a
/// program that crashes leaves the others running.
fn sharing() -> Result<(), String> {
    programs_test(
        "two programs share the processor equally, and a third crashes.",
        "Few Threads and Many Threads with half of the processor each, and Crash stopped",
        PROGRAMS,
        |lines| {
            matches!(lines, [Line::Running(few, 32, _), Line::Running(many, 100, _), Line::Stopped(reason)]
                if near(*few, 50) && near(*many, 50) && reason == REACHED_FOR_NOTHING)
        },
    )
}

/// Tests that a core a program cannot use goes to a program that can.
fn spare_cores() -> Result<(), String> {
    let one_core = 100 / CORES as u64;
    programs_test(
        "a program with one thread has one core, and the rest go to a program that can use them.",
        "One Thread with one core's worth of the processor and Many Threads with all the rest",
        &[("One Thread", 3, "one_thread"), ("Many Threads", 3, "many_threads")],
        |lines| {
            matches!(lines, [Line::Running(one, 1, _), Line::Running(many, 100, _)]
                if near(*one, one_core) && near(*many, 100 - one_core))
        },
    )
}

/// Tests the three levels: a part of xOS has what it asks for, and of what
/// is left, the program in use has nine tenths and everything else shares
/// one tenth.
fn levels() -> Result<(), String> {
    let one_core = 100 / CORES as u64;
    let left = 100 - one_core;
    programs_test(
        "the three levels: a part of xOS first, then nine tenths to the program in use.",
        "Part Of xOS with one core's worth, In Use with nine tenths of the rest, and the two Others sharing one tenth",
        &[
            ("Part Of xOS", 1, "one_thread"),
            ("In Use", 2, "many_threads"),
            ("Other 1", 3, "few_threads"),
            ("Other 2", 3, "few_threads"),
        ],
        |lines| {
            matches!(lines, [Line::Running(part, 1, _), Line::Running(in_use, 100, _), Line::Running(first, 32, _), Line::Running(second, 32, _)]
                if near(*part, one_core)
                    && near(*in_use, left * 9 / 10)
                    && small_share(*first, left / 20)
                    && small_share(*second, left / 20))
        },
    )
}

/// Tests that a level with one thread, which is on a core whenever it can
/// be, has what the levels give it: the program in use keeps a whole core
/// beside a busy program at the level below.
fn in_use_with_one_thread() -> Result<(), String> {
    // One thread can use one core and no more. That is less than the nine
    // tenths its level may have, on any computer with two cores or more.
    let in_use = (100 / CORES as u64).min(90);
    programs_test(
        "the program in use has one thread, and keeps a whole core beside a busy program.",
        "In Use with one core's worth of the processor and Other with the rest",
        &[("In Use", 2, "one_thread"), ("Other", 3, "few_threads")],
        |lines| {
            matches!(lines, [Line::Running(first, 1, _), Line::Running(second, 32, _)]
                if very_near(*first, in_use) && very_near(*second, 100 - in_use))
        },
    )
}

/// The same from the other side: a program that is not the one in use, with
/// one thread, has its tenth beside a busy program in use.
fn other_with_one_thread() -> Result<(), String> {
    // A tenth, or one core's worth where a core is less than a tenth.
    let other = (100 / CORES as u64).min(10);
    programs_test(
        "a program not in use has one thread, and has its tenth beside a busy program in use.",
        "In Use with nine tenths of the processor and Other with one tenth",
        &[("In Use", 2, "many_threads"), ("Other", 3, "one_thread")],
        |lines| {
            matches!(lines, [Line::Running(first, 100, _), Line::Running(second, 1, _)]
                if very_near(*first, 100 - other) && very_near(*second, other))
        },
    )
}

/// Tests that a program that waits uses none of the processor, that its
/// wait lasts as long as it asked, and that a program that comes to its end
/// is said to have ended.
fn waiting() -> Result<(), String> {
    let one_core = 100 / CORES as u64;
    // The program's line is first written a second after the kernel starts,
    // and is rewritten each second. The program waits three seconds in all,
    // so its line says it has ended about three seconds after the line was
    // first seen. A wait that came back at once would end it at once.
    let mut first_seen: Option<Instant> = None;
    let mut ended_after: Option<Duration> = None;
    let mut used_something = false;
    programs_test(
        "a program waits three seconds, using nothing, and then ends.",
        "Waiting with none of the processor for three seconds and then ended, and One Thread with one core's worth",
        &[("Waiting", 3, "waiting"), ("One Thread", 3, "one_thread")],
        |lines| match lines {
            [Line::Running(waiting, 1, _), Line::Running(_, 1, _)] => {
                first_seen.get_or_insert_with(Instant::now);
                used_something |= *waiting != 0;
                false
            }
            [Line::Ended, Line::Running(one, 1, _)] => {
                let after = *ended_after
                    .get_or_insert_with(|| first_seen.map_or(Duration::ZERO, |seen| seen.elapsed()));
                !used_something
                    && after >= Duration::from_secs(2)
                    && after <= Duration::from_millis(4500)
                    && near(*one, one_core)
            }
            _ => false,
        },
    )
}

/// Tests that a thread that becomes ready is given a resting core at once:
/// that one core nudges another. The program starts two thousand threads
/// one after another, waiting for each to run, and ends. With every new
/// thread picked up at once that is over in a fraction of a second.
fn nudge() -> Result<(), String> {
    // The program's line is first written a second after the kernel starts.
    // By then the program has usually ended already.
    let mut first_seen: Option<Instant> = None;
    let mut ended_after: Option<Duration> = None;
    programs_test(
        "a thread that becomes ready is given a resting core at once.",
        "Relay ended, within two and a half seconds of its line first showing",
        &[("Relay", 3, "relay")],
        |lines| match lines {
            [Line::Running(_, _, _)] => {
                first_seen.get_or_insert_with(Instant::now);
                false
            }
            [Line::Ended] => {
                let after = *ended_after
                    .get_or_insert_with(|| first_seen.map_or(Duration::ZERO, |seen| seen.elapsed()));
                after <= Duration::from_millis(2500)
            }
            _ => false,
        },
    )
}

/// Tests starting and ending programs at Supervisor's word. A stand-in for
/// Supervisor starts a program that was waiting, ends it, and starts it
/// again, two seconds apart. The program's line is to say each in turn.
fn starting_and_ending() -> Result<(), String> {
    // Each thing Late Starter's line has said, in order.
    let mut said: Vec<&str> = Vec::new();
    listed_test_for(
        Duration::from_millis(1500),
        "a program waits to be started, is started, ended and started again, at Supervisor's word.",
        "Late Starter not started, then running, then ended by Supervisor, then running again, beside Supervisor Stand In",
        &[Listed::supervisor_stand_in("starts_and_ends"), Listed::waiting("Late Starter", 3, "one_thread")],
        |lines| {
            let [Line::Running(_, 1, _), late] = lines else {
                return false;
            };
            let now = match late {
                Line::NotStarted => "not started",
                Line::Running(_, 1, _) => "running",
                Line::EndedBySupervisor => "ended by Supervisor",
                _ => return false,
            };
            if said.last() != Some(&now) {
                said.push(now);
            }
            said == ["not started", "running", "ended by Supervisor", "running"]
        },
    )
}

/// Tests two things the kernel has to refuse Supervisor itself. A program
/// just ended cannot be started until its last thread has gone, which the
/// stand-in checks for itself, stopping another way if it is wrong. And a
/// name that is not in the asker's own memory stops the asker.
fn starting_again_at_once() -> Result<(), String> {
    listed_test_for(
        Duration::from_millis(1500),
        "a program just ended is not started until it has gone, and a name from outside the asker's memory stops the asker.",
        "Supervisor Stand In stopped for handing over memory that is not its own, and Late Starter running",
        // Late Starter has more threads than there are cores, so that some
        // are on a core at the moment it is ended.
        &[Listed::supervisor_stand_in("starts_again_at_once"), Listed::waiting("Late Starter", 3, "few_threads")],
        |lines| {
            matches!(lines, [Line::Stopped(reason), Line::Running(late, 32, _)]
                if reason == "It handed the kernel memory that is not its own." && near(*late, 100))
        },
    )
}

/// Tests connections in the kernel alone, before any message goes through
/// one. A stand-in for Supervisor starts three programs, connects two of
/// them, and three seconds later cuts the connection.
///
/// Both of the two are to show a connection. Revoked writes to the
/// connection's memory on eight threads without stopping, and is to go on
/// running after the cut, with no connection. Listener ends only if what
/// Revoked wrote reached it, and nothing more did once it had been told of
/// the cut. Outsider, which holds no connection, is to be stopped for using
/// one.
fn connecting() -> Result<(), String> {
    let mut both_were_connected = false;
    listed_test_for(
        Duration::from_millis(1500),
        "two programs are connected, a third is not, and a cut takes the connection at once.",
        "Listener ended, Revoked still running with no connection, and Outsider stopped for using a connection it does not hold",
        &[
            Listed::supervisor_stand_in("joins_and_cuts"),
            Listed::waiting("Listener", 3, "listener"),
            Listed::waiting("Revoked", 3, "revoked"),
            Listed::waiting("Outsider", 3, "outsider"),
        ],
        |lines| match lines {
            [Line::Running(_, 1, _), Line::Running(_, 1, listener), Line::Running(_, _, revoked), _] => {
                both_were_connected |= listener.connections == 1 && revoked.connections == 1;
                false
            }
            [Line::Running(_, 1, _), Line::Ended, Line::Running(_, 9, revoked), Line::Stopped(reason)] => {
                both_were_connected
                    && revoked.connections == 0
                    && reason == "It asked about a connection it does not hold."
            }
            _ => false,
        },
    )
}

/// The lines of the two stand-ins, when both are running with the
/// connection between them.
fn stand_ins_are_well(lines: &[Line]) -> bool {
    matches!(lines, [Line::Running(_, 1, supervisor), Line::Running(_, 1, access)]
        if supervisor.connections == 1 && access.connections == 1)
}

/// Tests what stage 4 is done when it shows first: two programs exchange
/// messages once given a capability, and a third without one cannot reach
/// either. Talker asks Listener a thousand questions and ends only if every
/// answer was right, and a question after the cut was refused. Listener
/// ends once its one connection has been cut and left. Outsider is stopped.
fn talking() -> Result<(), String> {
    let mut both_were_connected = false;
    listed_test_for(
        Duration::from_millis(1500),
        "two programs exchange messages once connected, and a third cannot reach either.",
        "Talker and Listener ended, and Outsider stopped for using a connection it does not hold",
        &TALKING,
        |lines| {
            if !stand_ins_are_well(&lines[..2]) {
                return false;
            }
            match &lines[2..] {
                [Line::Running(_, 1, listener), Line::Running(_, 1, talker), _] => {
                    both_were_connected |= listener.connections == 1 && talker.connections == 1;
                    false
                }
                [Line::Ended, Line::Ended, Line::Stopped(reason)] => {
                    both_were_connected && reason == "It asked about a connection it does not hold."
                }
                _ => false,
            }
        },
    )
}

/// Tests a cut that comes while a program is sending. Revoked sends through
/// the library and writes to the connection's memory on eight more threads.
/// After the cut it is to be refused, as an ordinary error, and to go on
/// running with no connection. Listener ends only if every message that
/// reached it was in order, nothing reached it after it had been told of
/// the cut, and it could still read what was in the queue.
fn revoking() -> Result<(), String> {
    listed_test_for(
        Duration::from_secs(3),
        "a program sending as its connection is cut is refused and goes on, and the service reads what it had.",
        "Listener ended, and Revoked still running with nine threads and no connection",
        &REVOKING,
        |lines| {
            stand_ins_are_well(&lines[..2])
                && matches!(&lines[2..], [Line::Ended, Line::Running(_, 9, revoked)] if revoked.connections == 0)
        },
    )
}

/// Tests that a message sent to a full connection is held and arrives
/// later. Flooder sends three times what a queue holds while Listener
/// rests, and ends only if Listener then counted every one. Listener checks
/// they came in order, and ends when Flooder has.
fn flooding() -> Result<(), String> {
    let [supervisor, access] = Listed::stand_ins("floods");
    listed_test_for(
        Duration::from_millis(1500),
        "messages sent to a full connection are held and arrive later.",
        "Listener and Flooder ended",
        &[supervisor, access, Listed::waiting("Listener", 3, "listener"), Listed::waiting("Flooder", 3, "flooder")],
        |lines| stand_ins_are_well(&lines[..2]) && matches!(&lines[2..], [Line::Ended, Line::Ended]),
    )
}

/// Tests that a program that never reads its answers slows only itself.
/// Slow Reader asks Listener two thousand questions and reads nothing.
/// Talker, connected to the same Listener a second later, is to have every
/// one of its answers all the same.
fn not_reading() -> Result<(), String> {
    let [supervisor, access] = Listed::stand_ins("joins_slow");
    listed_test_for(
        Duration::from_millis(1500),
        "a program that never reads its answers does not hold the service up for another.",
        "Talker ended, with Listener and Slow Reader still running and connected, Slow Reader using nothing",
        &[
            supervisor,
            access,
            Listed::waiting("Listener", 3, "listener"),
            Listed::waiting("Slow Reader", 3, "slow_reader"),
            Listed::waiting("Talker", 3, "talker"),
        ],
        |lines| {
            stand_ins_are_well(&lines[..2])
                && matches!(&lines[2..], [Line::Running(_, 1, listener), Line::Running(0, 1, slow), Line::Ended]
                    if listener.connections == 1 && slow.connections == 1)
        },
    )
}

/// Tests that what a program lent a service cannot be changed until the
/// service has finished with it, and that what is lent outlives a cut and
/// outlives its lender. See `lender.rs` and `meddler.rs` in
/// `Tests/Connections/Source` for what the programs do.
///
/// Meddler writes to a page it lent, and is to be stopped. Lender ends
/// only if everything it was to be refused was refused, and it could write
/// again to what it lent each time the service had finished, the second
/// time after its connection was cut. Listener ends only if every piece it
/// was lent read the same twice, the last of them after Lender had ended.
fn lending() -> Result<(), String> {
    listed_test_for(
        Duration::from_millis(1500),
        "what a program lent cannot be changed until the service has finished, even if the program ends first.",
        "Listener and Lender ended, and Meddler stopped for changing memory that may only be read",
        &LENDING,
        |lines| {
            stand_ins_are_well(&lines[..2])
                && matches!(&lines[2..], [Line::Ended, Line::Ended, Line::Stopped(reason)]
                    if reason == "It tried to change memory that may only be read (page fault).")
        },
    )
}

/// Tests that a program is given more memory and gives it back, that the
/// heap works, and that memory given back is gone from every core at once.
/// See `Tests/Connections/Source/hoarder.rs` for what the program does. Its
/// line is to show a megabyte more, then a megabyte less, and at the last
/// the program is to be stopped by its second thread's write to memory that
/// was given back.
fn memory() -> Result<(), String> {
    // Each amount of memory the line has shown, in order.
    let mut shown: Vec<u64> = Vec::new();
    programs_test(
        "a program is given more memory and gives it back.",
        "Hoarder with a megabyte more, then a megabyte less, and then stopped for writing to memory it gave back",
        &[("Hoarder", 3, "hoarder")],
        |lines| match lines {
            [Line::Running(_, _, more)] => {
                if shown.last() != Some(&more.kilobytes) {
                    shown.push(more.kilobytes);
                }
                false
            }
            [Line::Stopped(reason)] => {
                // Somewhere it rose by a megabyte, and later came back to
                // what it was before.
                let rose_and_fell = shown.iter().enumerate().any(|(index, before)| {
                    let rest = &shown[index + 1..];
                    rest.iter()
                        .position(|after| *after == before + 1024)
                        .is_some_and(|rose| rest[rose + 1..].contains(before))
                });
                rose_and_fell && reason == REACHED_FOR_NOTHING
            }
            _ => false,
        },
    )
}

/// Tests that a program is told when a thread it asked for was not started.
/// The program starts threads until it is told so, and then ends. It is to
/// be seen with as many threads as a program may have, and then to end.
fn thread_limit() -> Result<(), String> {
    let mut was_full = false;
    programs_test(
        "a program asks for threads until it is told one was not started, then ends.",
        "Thread Limit with as many threads as a program may have, and then ended",
        &[("Thread Limit", 3, "thread_limit")],
        |lines| match lines {
            [Line::Running(_, threads, _)] => {
                was_full |= *threads == MOST_THREADS;
                false
            }
            [Line::Ended] => was_full,
            _ => false,
        },
    )
}

/// Tests that the kernel starts, and that every core counts the seconds on
/// the screen at the right speed.
fn counting(cores: usize) -> Result<(), String> {
    println!("\nTest: the kernel starts and counts seconds on {}.", how_many(cores));
    put_test_on_drive(None)?;
    watch_counting(Running::start(cores)?, cores)
}

/// The same, on the plain processor, which offers none of the protections
/// the kernel switches on. The kernel is to start all the same.
fn counting_on_the_plain_processor() -> Result<(), String> {
    println!("\nTest: the kernel starts and counts seconds on a processor that offers no protections.");
    put_test_on_drive(None)?;
    watch_counting(Running::start_plain(CORES)?, CORES)
}

/// Tests that a First Programs file holding the library and no programs is
/// taken as no programs: the cores count, as they do with no file at all.
fn counting_with_the_library_alone() -> Result<(), String> {
    println!("\nTest: handed the library and no programs, the cores count seconds.");
    put_test_on_drive(None)?;
    // QEMU reads the drive's folder a moment after it starts, so the file
    // stays there until the test is over.
    put_programs_on_drive(Some(&[]))?;
    let result = Running::start(CORES).and_then(|qemu| watch_counting(qemu, CORES));
    put_programs_on_drive(None)?;
    result
}

fn watch_counting(mut qemu: Running, cores: usize) -> Result<(), String> {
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

/// Tests that an interrupt nobody asked for is counted and turned away, and
/// harms nothing. The kernel is told to send its last core one each second.
/// The count is to show on the last line and climb, and every core, the
/// last one too, is to go on counting the seconds after it shows.
fn interrupt(cores: usize) -> Result<(), String> {
    println!("\nTest: the cores count, and go on counting through interrupts nobody asked for.");
    // QEMU reads the drive's folder a moment after it starts, so the test
    // file stays there until the test is over.
    put_test_on_drive(Some(INTERRUPT))?;
    let result = Running::start(cores).and_then(|qemu| watch_interrupts(qemu, cores));
    put_test_on_drive(None)?;
    result
}

fn watch_interrupts(mut qemu: Running, cores: usize) -> Result<(), String> {
    // How many have to be counted, which is enough for the lowest and the
    // highest number each to have arrived twice, and how many seconds every
    // core has to go on counting after the first is shown.
    const ENOUGH: u64 = 4;
    const SECONDS_AFTER: u64 = 3;

    let failed = |seen: &[String]| {
        format!(
            "Test failed. The cores should count, then the last line of the screen in QEMU should say \
             \"{NOT_ASKED_FOR}\" and a number that climbs, with every core still counting. It showed:\n\n{}",
            indented(seen)
        )
    };

    let mut counting_alone_was_seen = false;
    // What the last core had counted to when the count of interrupts was
    // first shown.
    let mut seconds_when_shown = None;
    loop {
        let seen = qemu.look()?;
        // The count, if the last line holds it, and the screen without it.
        let (count, rest) = match seen.split_last() {
            Some((last, rest)) => match last.strip_prefix(NOT_ASKED_FOR).map(str::parse::<u64>) {
                Some(Ok(count)) => (Some(count), rest),
                Some(Err(_)) => return Err(failed(&seen)),
                None => (None, &seen[..]),
            },
            None => (None, &seen[..]),
        };
        match (seconds_counted(rest, cores), count) {
            (Some(_), None) if seconds_when_shown.is_none() => counting_alone_was_seen = true,
            (Some(seconds), Some(count)) if counting_alone_was_seen => {
                if seconds.iter().max().unwrap() - seconds.iter().min().unwrap() > 1 {
                    return Err(failed(&seen));
                }
                let last_core = seconds[cores - 1];
                let then = *seconds_when_shown.get_or_insert(last_core);
                if count >= ENOUGH && last_core >= then + SECONDS_AFTER {
                    println!(
                        "Passed. The cores went on counting, and the screen showed this and nothing else:\n\n{}",
                        indented(&seen)
                    );
                    return Ok(());
                }
            }
            // Before the kernel has written anything the screen holds the
            // firmware's writing. Once counting has been seen, anything
            // else is a failure.
            _ if counting_alone_was_seen => return Err(failed(&seen)),
            _ => {}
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
    /// When QEMU was started, and when the kernel's first words were first
    /// seen on the screen.
    since: Instant,
    kernel_seen: Option<Instant>,
}

impl Running {
    fn start(cores: usize) -> Result<Self, String> {
        Self::start_on(cores, true)
    }

    /// Starts xOS on the plain processor, which offers no protections.
    fn start_plain(cores: usize) -> Result<Self, String> {
        Self::start_on(cores, false)
    }

    fn start_on(cores: usize, with_protections: bool) -> Result<Self, String> {
        let _ = fs::remove_file(MONITOR);
        let qemu = qemu(cores, with_protections)?
            .args(["-display", "none"])
            .args(["-monitor", &format!("unix:{},server=on,wait=off", in_option(MONITOR))])
            .spawn()
            .map_err(qemu_did_not_run)?;
        Ok(Self { qemu, since: Instant::now(), kernel_seen: None })
    }

    /// Waits a moment, then reads what the screen shows.
    ///
    /// A picture can catch the kernel part-way through writing: a letter
    /// half drawn, or a line half rewritten. So a reading is trusted only
    /// when two pictures in a row, a moment apart, read the same. If the
    /// screen will not hold still for that, the last reading is given as it
    /// is.
    fn look(&mut self) -> Result<Vec<String>, String> {
        let mut before: Option<Vec<String>> = None;
        let mut pictures = 0;
        loop {
            thread::sleep(if before.is_some() { LOOK_AGAIN_AFTER } else { LOOK_EVERY });
            match screen::take_picture(Path::new(MONITOR), Path::new(PICTURE)) {
                // Anything in the strips at the edges of the screen, where
                // no letter fits, shows the screen was not cleared.
                Ok(picture) if !picture.edges_are_black() => {
                    return Ok(vec!["(the edges of the screen are not black)".to_string()]);
                }
                Ok(picture) => {
                    let lines = picture.read();
                    pictures += 1;
                    if before.as_ref() != Some(&lines) && pictures < MOST_PICTURES_A_LOOK {
                        before = Some(lines);
                        continue;
                    }
                    // The kernel writes one of two lines at the top of the
                    // screen: that it has started, or that it has stopped.
                    let kernels = lines.first().is_some_and(|first| first == FIRST_LINE || first == STOPPED);
                    if kernels && self.kernel_seen.is_none() {
                        self.kernel_seen = Some(Instant::now());
                    }
                    return Ok(lines);
                }
                // QEMU takes a moment to start listening.
                Err(_) if matches!(self.qemu.try_wait(), Ok(None)) && !self.out_of_time() => {}
                Err(problem) => {
                    return Err(format!("Test failed. QEMU stopped by itself, or gave no picture: {problem}"));
                }
            }
        }
    }

    /// Whether the test has gone on too long: the firmware has not started
    /// xOS in the time it is given, or the kernel has been running for as
    /// long as a test may take.
    fn out_of_time(&self) -> bool {
        match self.kernel_seen {
            Some(seen) => seen.elapsed() >= TIME_LIMIT,
            None => {
                let late = self.since.elapsed() >= TIME_TO_START;
                if late {
                    eprintln!(
                        "QEMU's firmware did not start xOS within {} seconds. That is the firmware \
                         or this computer, not xOS.",
                        TIME_TO_START.as_secs()
                    );
                }
                late
            }
        }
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
/// number of cores and the drive that xOS starts from. The processor has
/// the protections the kernel switches on, or is the plain one without.
fn qemu(cores: usize, with_protections: bool) -> Result<Command, String> {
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
        .args(["-cpu", &processor(with_protections)])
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

/// Tests the wall between a program and everything else. Each of these
/// programs tries something a program must not be able to do, or must not
/// be able to harm the kernel by doing. Each is to be stopped, for the
/// right reason, with the kernel and every other program unharmed.
fn the_wall() -> Result<(), String> {
    const NOT_ALLOWED: &str = "It reached for memory it is not allowed (page fault).";
    const NOT_FOR_PROGRAMS: &str =
        "It did something the processor does not allow a program (general protection fault).";
    // What each program's line has to say.
    let stopped: &[(&str, &str, &str)] = &[
        ("Reads Kernel", "reads_kernel", NOT_ALLOWED),
        ("Writes Kernel", "writes_kernel", NOT_ALLOWED),
        ("Runs Kernel Instruction", "runs_kernel_instruction", NOT_FOR_PROGRAMS),
        ("Jumps Into Kernel", "jumps_into_kernel", NOT_ALLOWED),
        ("Asks For Nothing", "asks_for_nothing", "It asked the kernel for something the kernel does not offer."),
        ("Thread In Kernel", "thread_in_kernel", "It asked for a thread to begin outside its own memory."),
        ("Thread Nowhere", "thread_nowhere", REACHED_FOR_NOTHING),
        ("Stack Nowhere", "stack_nowhere", REACHED_FOR_NOTHING),
        ("Crowd Crashes", "crowd_crashes", REACHED_FOR_NOTHING),
        ("Starts After Stop", "starts_after_stop", REACHED_FOR_NOTHING),
        // Stopped only where the processor keeps this from programs, which
        // the kernel has it do wherever it can.
        ("Asks Where Tables Are", "asks_where_tables_are", NOT_FOR_PROGRAMS),
        (
            "Calls Directly",
            "calls_directly",
            "It asked the kernel for something without going through the library.",
        ),
        ("Pretender", "pretender", "It asked the kernel for something only a part of xOS may ask."),
    ];
    let mut programs: Vec<Program> = stopped.iter().map(|(name, package, _)| (*name, 3, *package)).collect();
    // These go on running: two that would stop themselves if either could
    // reach the other's memory, three that have meddled with something the
    // kernel relies on and then wait, one that waits for ever, one whose
    // stack points where no address can be, and one that only wants
    // processor time.
    programs.extend([
        ("Keeper 1", 3, "keeper"),
        ("Keeper 2", 3, "keeper"),
        ("Changes Gs", 3, "changes_gs"),
        ("Sets Flag", 3, "sets_flag"),
        ("Sets Access Flag", 3, "sets_access_flag"),
        ("Waits For Ever", 3, "waits_for_ever"),
        ("Stack Beyond", 3, "stack_beyond"),
        ("Few Threads", 3, "few_threads"),
    ]);

    let one_core = 100 / CORES as u64;
    programs_test_for(
        Duration::from_secs(4),
        "thirteen programs each try something forbidden, and eight others are left unharmed.",
        "each of the first thirteen programs stopped for the right reason, and the last eight still running",
        &programs,
        |lines| {
            let (stopped_lines, running) = lines.split_at(stopped.len());
            stopped_lines
                .iter()
                .zip(stopped)
                .all(|(line, (_, _, reason))| *line == Line::Stopped(reason.to_string()))
                // The two Keepers and Stack Beyond have one busy thread
                // each, so a core each. Changes Gs, Sets Flag, Sets Access
                // Flag and Waits For Ever wait, using nothing. Few Threads
                // has what is left.
                && matches!(running, [Line::Running(first, 1, _), Line::Running(second, 1, _), Line::Running(0, 1, _), Line::Running(0, 1, _), Line::Running(0, 1, _), Line::Running(0, 1, _), Line::Running(beyond, 1, _), Line::Running(few, 32, _)]
                    if near(*first, one_core)
                        && near(*second, one_core)
                        && near(*beyond, one_core)
                        && near(*few, 100 - 3 * one_core))
        },
    )
}

/// Tests that each thread's vector registers are its own, however the
/// kernel moves threads about. The program stops itself if a register is
/// ever wrong, so it has only to go on running.
fn vector_registers() -> Result<(), String> {
    programs_test_for(
        Duration::from_secs(8),
        "eight threads each keep a number in the vector registers, beside a program that wants every core.",
        "Vectors and Few Threads with half of the processor each, for eight seconds",
        &[("Vectors", 3, "vectors"), ("Few Threads", 3, "few_threads")],
        |lines| {
            matches!(lines, [Line::Running(vectors, 8, _), Line::Running(few, 32, _)] if near(*vectors, 50) && near(*few, 50))
        },
    )
}

/// Tests that a thread that ends gives back all it took, and that the time
/// the kernel spends starting and ending a program's threads is counted as
/// that program's. The program starts and ends threads without stopping,
/// beside a program that wants every core. A kernel that kept anything each
/// time would run out of memory and stop within a moment. A kernel that
/// counted its own time to nobody would show the two with less than the
/// whole processor between them.
fn coming_and_going() -> Result<(), String> {
    programs_test_for(
        Duration::from_secs(8),
        "a program starts and ends threads without stopping, and the kernel's time over it is counted.",
        "Coming And Going with no more than half of the processor, and Few Threads with all the rest, for eight seconds",
        &[("Coming And Going", 3, "coming_and_going"), ("Few Threads", 3, "few_threads")],
        |lines| {
            // The program cannot always keep its half of many cores busy,
            // and what it leaves is rightly the other's. So it is to have
            // no more than half, and the two are to have the whole
            // processor between them, to within the hundredth or two that
            // rounding and an uneven second can cost.
            matches!(lines, [Line::Running(coming, _, _), Line::Running(few, 32, _)]
                if *coming <= 52 && coming + few >= 98)
        },
    )
}
