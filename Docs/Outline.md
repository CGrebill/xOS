# xOS outline

This is the map of xOS: each area of the design, and what has been decided
in it. Decisions are recorded as the owner states them. Nothing here is
decided by convention or by default.

This document holds decisions and nothing else. Two others stand beside
it:

- [OpenDecisions.md](OpenDecisions.md) lists what the owner has not yet
  decided, area by area, so that nothing is missing silently.
- [KnownIssues.md](KnownIssues.md) lists where xOS does not yet do what was
  decided here, or does something wrong.

## Contents

- [Purpose](#purpose)
- [Principles](#principles)
- [Words used in this document](#words-used-in-this-document)
- [License](#license)
- [Hardware](#hardware)
- [Language](#language)
- [Starter](#starter)
- [Kernel](#kernel)
- [Drivers and system services](#drivers-and-system-services)
- [Access control and message passing](#access-control-and-message-passing)
- [Date and time](#date-and-time)
- [Memory](#memory)
- [Filesystem](#filesystem)
- [Users](#users)
- [Programs](#programs)
- [Built-in programs](#built-in-programs)
- [Interface](#interface)
- [Logging, tracing and debugging](#logging-tracing-and-debugging)
- [Installing xOS](#installing-xos)
- [Updating xOS](#updating-xos)
- [Repair](#repair)
- [Recovery](#recovery)
- [Building xOS](#building-xos)

## Purpose

xOS is a modern operating system for a modern computer.

- The first goal is general desktop use.
- xOS is built and run in QEMU first. The end goal is daily use on a real
  desktop.
- Beyond that, xOS aims to be secure, reliable, fast and responsive.

## Principles

- xOS starts fresh, so it carries no technical debt.
- xOS has no backwards compatibility. Programs are made to work with xOS;
  xOS is not bent to fit existing programs.
- No cruft and no excess.
- Nothing goes in because it is the convention. Every part has to earn its
  place.
- Programs obey the operating system, and not the other way around. What
  xOS requires of a program is a condition of running on xOS.
- xOS sets conventions of its own. One kit draws every program's interface,
  in one look, and every setting is in Settings. These are deliberate.
- Names throughout xOS are written in Pascal case, wherever a name is xOS's
  to choose and Pascal case suits it. This covers the whole system.
  Inside the code, Rust's own convention is followed: see
  [Language](#language).

## Words used in this document

Each of these is set out in full in its own section. They are gathered
here because many of them are used before that section is reached.

- **The owner.** The one person whose project xOS is, and who makes
  every decision.
- **Administrator.** A person marked as one, who makes the changes that
  affect the whole computer. See [Users](#users).
- **System service.** One of xOS's own parts, in `/System`, that provides
  part of the system, such as Filesystem or Display. See
  [Drivers and system services](#drivers-and-system-services). The system services
  are listed under
  [The folders of drivers and system services](#the-folders-of-drivers-and-system-services).
- **Background service.** An ordinary program with no window, which
  belongs to another program. See
  [Background services](#background-services).
- **Tool.** A program started by another program, with no window. See
  [A program that starts another](#a-program-that-starts-another).
- **Capability.** A key that lets a program use one thing. See
  [Capabilities](#capabilities).
- **Privileged control.** A control that Display draws inside a
  program's window, so that xOS knows a click on it was the person's.
  See [Capabilities](#capabilities).
- **System prompt.** xOS asking a person something. See
  [System prompts](#system-prompts).
- **The library.** The one piece of xOS that is joined to every program,
  through which a program reaches everything else. See
  [The executable file and the library](#the-executable-file-and-the-library).
- **`Info` folder.** The folder in which a program, a driver or a system
  service says what it is and what it needs. See
  [A program's folder](#a-programs-folder).
- **Parking.** Ending a program in such a way that it reopens exactly
  where the person was. See
  [How a program is parked](#how-a-program-is-parked).
- **Exception.** A program that a person has listed as never to be parked.
  See [Memory](#memory).
- **Snapshot and backup.** The same thing: how things were at one
  moment, kept so that it can be gone back to. See
  [Snapshots](#snapshots).
- **Environment.** The system service that provides the desktop. There are two,
  Taskbar and Dock. See [The two environments](#the-two-environments).
- **Starter.** The piece that UEFI starts, which shows the sign-in screen
  and loads the kernel. See [Starter](#starter).
- **Repair and Recovery.** Repair is the small part that starts when xOS
  cannot. Recovery is a full copy of xOS on a USB drive. See
  [Repair](#repair) and [Recovery](#recovery).
- **The recovery key.** A file that opens the drive in any computer, kept
  on a USB drive. See [The recovery key](#the-recovery-key).
- **Verified.** Said of a program that has kept to what xOS requires on
  this computer. See
  [What xOS requires of a program](#what-xos-requires-of-a-program).
- **Saved state.** What the library keeps of where a program was, so
  that it reopens where the person left it. See
  [How a program is parked](#how-a-program-is-parked).
- **Draft.** Work a person has not yet saved, which the library keeps
  until they do.
- **`State`.** The folder in which a program, or xOS, keeps things for
  each person and for the whole computer. See
  [A program's folder](#a-programs-folder).
- **`Deleted`.** The place at the top of each drive where a deleted file
  is kept for a time. See [Deleted files](#deleted-files).
- **Pick.** A person choosing a file or a folder in a window that xOS
  itself shows, which is what gives a program that file. See
  [Capabilities](#capabilities).
- **Program file.** The single file a program arrives in. See
  [Installing, updating and removing](#installing-updating-and-removing).
- **Helper.** A small part of xOS's own that holds nothing at all, and
  does the reading of what a stranger made. See
  [Drivers and system services](#drivers-and-system-services).
- **An administrator's reach.** An administrator opening what is another
  person's. It is always recorded. See
  [An administrator's reach](#an-administrators-reach).
- **Island.** A separate piece of dark glass with rounded corners, which
  floats clear of the edge of the screen. The desktop is made of them. See
  [Look](#look).
- **The fence.** The part of a processor that keeps a device to the
  memory its driver was given. See [Hardware](#hardware).
- **The security chip.** A chip in the computer that can keep a key and
  release it only when nothing has been tampered with. See
  [The security chip](#the-security-chip).
- **UEFI.** The firmware of a modern computer, which starts Starter.
- **The Meta key.** The key between Control and Alt, which carries the
  Windows mark on most keyboards.
- **QEMU.** A program that stands in for a whole computer, in which xOS
  is tried before it is tried on a real one.

## License

- xOS is licensed under the GNU General Public License, version 3 only. It
  is not offered under any later version. Whether xOS ever moves to another
  version is for the owner to decide.
- An exception is stated for xOS's library: a program may use the
  library whatever licence the program itself is under. xOS itself stays
  under the GPL.
- Driver code written by others can be used where its licence is
  compatible. It runs as an ordinary driver, outside the kernel and
  behind the fence.

## Hardware

- xOS runs on x86-64-v3 processors only.

  x86-64-v3 is the third level of the standard x86-64 feature levels. On
  top of the baseline it guarantees AVX, AVX2, BMI1, BMI2, FMA, F16C,
  LZCNT, MOVBE and OSXSAVE. In practice that means Intel processors from
  Haswell (2013) and AMD processors from Excavator (2015) and Zen (2017)
  onward. Some low-end chips newer than that lack AVX2 and are not
  supported.
- Programs use all of x86-64-v3, including its vector instructions: every
  level of SSE, AVX, AVX2, FMA and F16C.
- The kernel's own code uses them too.
- xOS starts by UEFI only. It does not support the older BIOS way of
  starting a computer.
- xOS requires the processor's fence for devices, the feature called an
  IOMMU. A fast device writes straight into memory without the processor
  checking each write. With the fence, the kernel limits each device to
  the memory its driver has been given. xOS does not start without it.
- xOS does not require a security chip. It uses one where the computer
  has one, and warns where it has none.

### The first real computer

After QEMU, the first real computer xOS is made to run on is the owner's
desktop. The makes and models of its parts are kept in a document that
stays on the owner's computer and is not part of the repository.

What is known of that computer here:

- Its processor is x86-64-v3, and has a security chip built in. The chip
  may need switching on in the motherboard's settings. So may the fence
  for devices.
- Its processor has no graphics of its own, so the picture always comes
  from the graphics card.
- Its motherboard has a wired network port and built-in sound.
- Its wired network port cannot be tested. On this computer the network
  means Wi-Fi.
- It has several drives. xOS is installed on a SATA SSD of its own, and
  writes to no other unless the owner picks it.

What follows from it:

- xOS can show a basic picture on the graphics card with no driver, by
  using what UEFI provides. Anything smooth needs a real driver for the
  card.
- Drivers for this computer are written in this order:
  1. the basic picture, through UEFI;
  2. the SATA drive;
  3. USB keyboard and mouse;
  4. USB storage;
  5. Wi-Fi;
  6. sound;
  7. the graphics card proper;
  8. Bluetooth.
- No driver is written for this computer's wired network port for now,
  because it cannot be tested.
- Network itself is built and tested in QEMU first, on QEMU's
  virtual network card.

## Language

- xOS is written in Rust.
- The code follows Rust's own naming convention: Pascal case for the names
  of types, and lower case with underscores for functions and variables.
- Programs for xOS are written in Rust to begin with. xOS provides one
  library that a program uses to describe its interface, ask for
  capabilities and exchange messages. Other languages can be added later by
  wrapping that same library.
- xOS may use Rust libraries written by other people, beyond the core
  library that comes with the Rust compiler, where a library is small, well
  kept and does one job. Each one is put to the owner by name, with what it
  does and its licence, and is approved before it is added.

## Starter

- The starting piece of xOS is named Starter. UEFI starts it. It finds the
  screen, reads the kernel from the drive it was itself started from, puts
  the kernel in memory, makes the kernel's first map of memory, tells UEFI
  that xOS is taking over, and hands the computer to the kernel.
- Starter reads the drive and never writes to it.
- Starter's definitions of UEFI's tables are written new, from the UEFI
  specification. They are not taken from a library.
- Until xOS has its own filesystem, the kernel is a file of its own on the
  drive xOS is started from, and Starter reads it through UEFI's file
  services. That drive is laid out as:

  ```
  EFI/
      BOOT/
          BOOTX64.EFI    Starter; UEFI dictates this name and place
  xOS/
      Kernel             the kernel
      First Programs     need not be there; the first programs, packed
                         together
      Test               need not be there; names a test for the kernel to
                         make of itself
  ```

- Until xOS has its own filesystem, the first programs and the library
  come packed together in the First Programs file. Each thing in it has a
  name, of up to 64 characters, and a level. The library is marked by
  having no level.
- Each thing in the First Programs file names which of xOS's named system
  services it is, if any: Supervisor, Access, Display, Resources,
  Filesystem or Logging. The kernel gives a program the powers of the
  system service it is marked as. There is no path in the kernel that only
  tests use.
- Each thing in the First Programs file says for itself whether the kernel
  starts it at once or it waits to be started.
- A First Programs file that holds the library and no programs gives the
  kernel no programs to run, the same as no file.
- Starter hands the kernel the name in the test file, and the First
  Programs file whole.
- Starter also hands the kernel the screen, the list of memory that is
  free, and where the firmware's tables are.
- The kernel's own file is in the form Rust's tools produce, called ELF,
  which Starter reads. Only programs and the library are in xOS's own
  form.
- Starter hands on the first 32 characters of a test's name and drops the
  rest without a word.
- A kernel or a First Programs file that is there and cannot be read stops
  Starter, with a message. A test file that cannot be read is taken as no
  test.
- When Starter cannot start xOS, it writes "xOS cannot start." and a
  reason, in the firmware's own letters, leaves it up for ten seconds, and
  then gives the computer back to the firmware. The reasons are worded as
  they are in `Starter/Source/main.rs`.
- Starter checks the processor before it uses anything x86-64-v3 adds. On
  a processor that is not x86-64-v3 it says: "xOS cannot start. This
  computer's processor is too old for xOS."
- When Starter's own code fails, it says "xOS cannot start. The starting
  piece failed.", where the firmware can still be reached.
- When the firmware will not hand the computer over, Starter says so
  through the firmware's own services.

Once xOS has its own filesystem:

- Everything of xOS that runs comes from `/System`, the kernel included. There
  is no second copy of the kernel, or of anything else, kept anywhere for
  starting up.
- Starter therefore reads xOS's own filesystem, and unlocks it. It loads
  from `/System` what xOS needs in order to reach its own drive: the
  kernel, the library, Supervisor, the driver for the drive, and
  Filesystem. Everything after that is started from `/System` by
  Supervisor.
- The code that reads xOS's filesystem is written once and built into
  both Starter and Filesystem, so that there are not two to keep in step.
- Nothing of the starting-up remains but what cannot be avoided. Starter
  is the only part of xOS that runs from outside `/System`.
- Starter hands the kernel the keys to the drive, and who signed in, once
  the person has signed in. The kernel gives both to Filesystem and to
  nothing else, and Filesystem tells Accounts whose lock it opened.
- What Starter hands the kernel is in a fixed form that carries a number,
  so that any Starter can start a kernel from before it or after it.
- Starter treats everything it reads from its own part of the drive as
  untrusted: the names, the layout and each person's locked key. It
  treats the kernel's note, which is in the firmware's small storage, the
  same way.
- Which snapshot Starter starts from is kept inside the locked drive,
  with the lowest version of xOS that may be started. Starter refuses to
  start an xOS older than that. Only an administrator's rollback lowers
  it. Filesystem writes both, at Updates' word. An administrator rolls
  xOS back from Settings.

## Kernel

- xOS's kernel is a microkernel: it is kept small, and drivers and system
  services run outside it as ordinary programs.
- The kernel may take on more than the bare minimum, but only functions
  that belong at that low a level.
- What is in `/System` is trusted by the system. Only an administrator or
  an update to xOS can put anything in `/System/Data`, where everything
  of xOS that runs is kept.
- The powerful things the kernel can be asked for, it does only for a
  short, named set of system services: Supervisor, which starts and
  ends programs; Access, which has connections made and removed; Display,
  which says which program is in use; Resources, which learns when memory is
  short and tells the kernel the exceptions; Filesystem; and Logging,
  which empties the kernel's buffer of its own records and can ask for
  nothing else. Their powers are fixed by what ships in `/System`. Nobody
  is asked, because there is nobody to ask before they are running. Any
  other program that asks is refused.
- Anything else that needs such a power is given it by Access, and only
  after an administrator has agreed. A driver installed later, reaching its
  device, is one case. The Debugger, pointed at a program, is another. For
  a driver that is at install, and Supervisor then gives the driver what
  was agreed each time it starts it.
- Supervisor and Access stay outside the kernel. The kernel enforces:
  where there is no capability, there is no connection. The deciding, and
  the starting and restarting, are theirs.
- The kernel does these things and nothing else:
  - hands out processor time, and keeps track of whose work each system service
    is doing;
  - hands out memory, and fences each device to the memory its driver has
    been given;
  - connects programs so that they can pass messages, wakes whoever a
    message is for, and freezes what a program hands over until the
    system service has finished with it;
  - routes hardware interrupts and timers, and answers what the time is;
  - powers the computer off and restarts it, at Supervisor's word;
  - writes to the firmware's small storage for Updates, when Supervisor
    asks;
  - starts the first programs, starts and ends programs at Supervisor's
    word, checks a program's file before using any of it, and asks
    Supervisor for a sign of life, restarting it when it stops or stays
    silent;
  - keeps in memory the files of the first programs, the ones Starter
    hands it, so that the driver for the drive and Filesystem can be
    restarted when the drive cannot be read;
  - keeps its own records in a small buffer of fixed size, which Logging
    empties;
  - ends the program holding the most memory itself, as a last line of
    defence, when memory has run out completely and Resources has not
    acted. It never ends a driver or a system service, and ends a program
    a person has listed as an exception only when nothing else is left;
  - tells the system services what only it can know: when a program stops
    or crashes, how much of the processor and of memory each program has
    used, and when memory is running short;
  - keeps the keys to the drive, which Starter hands it, and gives them to
    Filesystem each time Filesystem starts, and to nothing else. The
    kernel never restarts, so the keys are not lost when Filesystem is.
    It keeps the key of the person signed in the same way: Filesystem
    hands it over at signing in, and has it forgotten at signing out;
  - writes to the screen as a last resort, to say what happened when
    everything else has failed, and leaves what it said in the firmware's
    small storage. It leaves a note there too as it starts, which
    counts the starts that have failed in a row and is cleared once the
    desktop is up.
- Everything else runs outside the kernel as ordinary programs: drivers, the
  filesystem, networking and parking.
- The kernel's definitions of the firmware's tables, called ACPI, are
  written new, from the ACPI specification. They are not taken from a
  library.
- The kernel reads only the newer form of ACPI's tables, the one that has
  existed for as long as x86-64-v3 processors have. On a computer that
  offers only the older form it stops, with a message.
- The kernel tells the time by one kind of clock, the one called HPET. On
  a computer that has none it stops, with a message.
- The kernel leaves alone the memory that UEFI's own services used, but
  for one page: the page low in memory that the other cores are started in
  may be one of them.
- Until parking is built, the kernel stops, with a message, when the
  computer has no memory left to hand out.

### Cores

- xOS calls each thing that can run code at one moment a core. A processor
  whose cores each run two things at once has, as xOS counts them, twice as
  many cores as its maker says.
- Cores are numbered from 1.
- The kernel can use 255 cores. Cores past that number are left unused,
  without a word. On a computer whose firmware has set the interrupt
  controller up in the way that more cores need, the kernel stops with a
  message.
- When one of the processor's cores does not start, the kernel stops and
  says so.
- One core can nudge another. A thread that becomes ready is given a
  resting core at once, and news of a connection reaches a resting thread
  at once.

### Sharing out processor time

- The kernel shares out processor time fairly, by priority. There are three
  levels:
  1. the parts of xOS itself, meaning the desktop and the other essentials.
     They always get time, so that the system always responds;
  2. the program the person is using;
  3. everything else, sharing equally.
- The share is counted per program, not per thread. A program that starts a
  hundred threads gets the same share as a program with one.
- A program, its background services and any program it has started
  count as one program for the share. A program does not get more by
  splitting itself up.
- Shares matter only when there is not enough to go round. A core that
  would otherwise sit idle goes to whoever can use it.
- No processor time is counted to nothing.
- When the program the person is using and everything else both want more
  than there is, everything else has one tenth of what the parts of xOS
  itself leave, shared equally, and the program in use has the rest.
- The tenth is fixed in the kernel.
- Programs at the same level share equally, at every level, and any number
  of programs can be at any level.
- A program that did not use its share is not owed it later, beyond one
  second's worth. The same holds between the program in use and
  everything else, counted in the program in use's time, so that
  everything else is owed a ninth of a second's worth at most.
- A thread runs for a hundredth of a second before the kernel looks again
  at who should have the core.
- The kernel's own work in moving a core from one thread to the next is
  counted to the program that runs next.
- The program the person is using means any program the person can see in
  front or can hear. A program that is playing sound is treated as in
  use, and silence does not count as sound. Sound tells Display which
  programs are playing, and Display alone tells the kernel.
- Work a system service does for a program is charged to that program. It
  counts against that program's share and runs at that program's level, not
  at the system service's. A program that floods a system service with work
  slows only itself.
- The drive and the network are shared out as the processor is. Every queue
  in xOS is served by the same levels and shares, by whose work each
  request is, so that the program in use stays quick whatever runs behind
  it.
- A program that is waiting on a system service lends its level. While the
  program in use waits, whatever is in its way in that system service runs at
  the level of the program in use, until it is out of the way.
- The kernel keeps track of whose work each system service is doing.
  Activity can then show what a program really costs, the file work and the
  rest done for it included. Activity is given its figures by Resources,
  which the kernel tells.
- Until there is a desktop to say which program is in use, the First
  Programs file says which level each program is at.
- A stand-in is a test program that sits in the place of a part of xOS
  that does not exist yet. It is named after what it stands in for,
  followed by "Stand In".
- Once that file is gone and until there is a Display, a small test
  program, Display Stand In, sits in Display's place and tells the kernel
  which program is in use. Supervisor starts it. It is temporary, and
  Display takes its place:

  ```
  Tests/
      Display Stand In/    sits in Display's place until there is a Display
  ```

### Programs and the kernel

- The kernel starts the first programs, the ones it is handed as it
  starts, and no others. From there on, starting programs is Supervisor's.
- Access is the one door for having a program started. The launcher, Files,
  search, a notification's offer to reopen, and a program that may start
  another all ask Access, and Access asks Supervisor. So do Accounts at
  signing in, Resources after Hibernate and after an update, the Terminal's
  `Start Program`, and Settings.
- Access also works out which program opens a file, asks where there is
  no default, and has a link or a file opened in another program.
- Supervisor gives every program the six capabilities it starts with. A
  built-in program is also given the ones it ships with, once Updates has
  checked xOS's signature at install.
- Each time Supervisor has something started, it tells the kernel whether
  it is a part of xOS, which sets its level, and which program a
  background service, or a program started by another, counts with.
- Before Access is running, Supervisor makes the connections the first
  parts need.
- Every request to end a program goes to Supervisor. Display asks when a
  program's last window closes, and when a program has stopped answering
  and the person chooses to close it. An environment asks, through Access,
  when a person closes a background service from the system tray. Updates
  asks when a program is being removed. Resources asks when it parks a
  program. Activity and the Terminal ask when a person closes a program by
  hand. Accounts asks, for each of a person's programs, when that person
  signs out. A program asks, through Access, for a tool or a background
  service that it started.
- Supervisor remembers how each program last ended, whether closed,
  parked or crashed, and tells the library when the program next starts.
- A background service that its program started is not restarted by
  itself when it crashes. Its program is given an ordinary error, and can
  ask for it again. One that starts when a person signs in is started
  again after a crash, each time waiting a little longer.
- Supervisor restarts drivers and system services, and the kernel restarts
  Supervisor: when it stops, and also when it stays silent. The kernel asks
  Supervisor for a sign of life, as Supervisor asks everything else. When
  Supervisor keeps failing, each restart waits a little longer than the one
  before.
- A notification is shown each time Supervisor is restarted. Showing it is
  not the kernel's work. The kernel tells Supervisor, once it is back, that
  it was restarted and what is running. Supervisor sends the notification,
  and Display shows it like any other.
- The kernel gives up after ten tries, a number Settings can change. It
  then stops, and the last-resort writer says that Supervisor could not be
  restarted.
- When the computer is started again after that and works normally, what
  happened shows in Logs. Two things make sure of it:
  - each failed restart is handed to Logging as it happens, so it is on
    the drive before the kernel gives up;
  - a proper shutdown leaves a mark. Where the mark is missing at the next
    startup, Logging records that xOS did not shut down properly the time
    before.
- So far a program can make eleven calls to the kernel. The last of them
  is for the system service's side of a connection only:

  ```
  Start Thread        starts another thread of the program
  End Thread          ends the thread that asks
  End Program         ends the whole program that asks
  Wait                rests the thread that asks for a length of time
  Take Memory         gives the program more memory, by the page
  Return Memory       gives memory back
  Await News          rests the thread that asks until there is news of a
                      connection
  Signal Side         tells whoever is on the other side of a connection
                      to look
  Lend Memory         lends memory to the system service on a
                      connection, frozen until it has finished with it
  Leave Connection    finishes with a connection that was removed
  Release Memory      says the system service has finished with memory
                      that was lent
  ```

- So far the kernel answers four of the calls that only named system
  services may make. Every other waits for the stage that builds its system
  service:

  ```
  Make Connection        Access, Supervisor
  Remove Connection      Access, Supervisor
  Start Program          Supervisor
  End Another Program    Supervisor
  ```

- A program is told when a thread it asked for was not started.
- A program is given more memory by the page. It asks for a number of
  pages, the kernel chooses where they go and says where, and any stretch
  can be given back, in any order.
- A program may be given up to half of the computer's memory. That is a
  first number.
- Supervisor asks for a program to be started by the name the First
  Programs file gives. The kernel gives back a number for the running
  program, which the other named calls use.
- A program that has ended or been stopped can be started again, on the
  same line of the screen. Only one copy of each runs at a time. Asking
  for one that is running is answered no.
- A program that notices for itself that it cannot go on ends.
- A First Programs file that is damaged, or holds a library or a program
  that is damaged, or holds more programs than the kernel can run, stops
  the kernel, with a message that says which. A file that holds two
  libraries counts as damaged.

- Programs have no call for writing on the screen. Until there is a
  desktop, the kernel itself reports what each program is given.
- Nothing a program hands the kernel is trusted. A program that asks for
  something the kernel does not offer is stopped.
- The kernel refuses a call that does not come through the library.
- The library has exactly one instruction that asks the kernel, and the
  kernel answers only a call made from that exact place. The library's
  file tells the kernel where the place is.
- A program that makes a call that does not come through the library is
  stopped. So is a program that makes a named system service's call and is not
  that system service.
- A program's runnable code is fixed when it starts. The one exception is
  a program that holds the capability for making runnable code while it
  runs, as a browser engine and the compatibility program need.
- That capability is listed in the program's `Info` folder, is asked of an
  administrator when the program is installed, and shows in Settings, where it
  can be switched off for each program.
- Memory is never writable and runnable at the same moment. A program
  that makes code writes it first, and then has that memory made
  runnable.
- Some processors can be made to leak memory from one program to
  another. The kernel switches on the protections the processor itself
  offers against that.
- It switches on all that the processor offers, wherever the processor
  has them:
  - the kernel can never run a program's memory;
  - the kernel can never read or change a program's memory by accident;
  - a program cannot ask where the kernel's own tables are;
  - one program cannot steer the processor's guesses about what another,
    or the kernel, will run next: on the same core, on the core's twin,
    and across a change of program;
  - the processor does not guess past a write it has not finished;
  - the processor's small buffers are emptied on the way back to a
    program.
- A fault in a program stops that program and nothing else. There are two
  exceptions: trouble that the hardware itself reports, and a second fault
  during a first. Each stops the kernel, whatever was running.

### What the kernel writes on the screen

What follows is how the kernel reports until there is a Logging service to
take its records and a desktop to show them. After that the screen is
Display's, and the kernel writes on it only as a last resort.

- Until then, the kernel reports by writing on the screen and in no other
  way. It does not write to a serial port.
- The writing is done by the last-resort writer. It draws white letters on
  a black screen. It clears the screen first, then writes from the top
  left. When the screen is full, it clears it and starts again from the
  top.
- Its letters are Spleen, at 16 dots by 32: letters drawn as dots, every
  one the same width, made by Frederic Cambus. Spleen is not xOS's own
  work. It is used under its own licence, the BSD 2-Clause licence, and its
  copyright notice is kept with the letters.
- When the kernel has started, it writes this line: "The xOS kernel has
  started."
- When the kernel is handed no programs to run, every core counts the
  seconds on the screen, one line for each core under the kernel's first
  line:

  ```
  The xOS kernel has started.
  Core 1: 5 seconds
  Core 2: 5 seconds
  ```

- A core whose line the screen has no room for is not shown. The last line
  then says how many are not: "And 9 more cores."
- When the kernel is handed programs to run, it writes a line for each
  under its first line, rewritten every second: how much of the whole
  processor the program had over the last second and how many threads it
  has, or that it has ended, or that the kernel stopped it and why:

  ```
  The xOS kernel has started.
  Few Threads: 50% of the processor, 32 threads
  Waiting: ended.
  Crash: stopped. It reached for memory that is not there (page fault).
  ```

- A program's line also says how many connections the program holds and
  how much memory it has. A program that has not yet been started says so.
- A program that noticed for itself that it could not go on says "ended."
- A program's line is the one that matches its place in the First Programs
  file, and the name on it is the name the file gives. A program that has
  ended or been stopped keeps its line.
- Nothing is shown of a program whose line the screen has no room for, and
  no line says how many are not shown.
- For each kind of fault, and for each thing a program could wrongly ask
  of the kernel when stage 3 was finished, what the kernel says of a
  program it stopped is worded as it is in
  `System/Kernel/Source/failure.rs` and `System/Kernel/Source/calls.rs`.
- An interrupt that nothing asked for is turned away, and whatever was
  running goes on unharmed. Once one has arrived, the last line of the
  screen says how many have: "Interrupts nobody asked for: 3".
- When the last line of the screen is wanted twice over, by the count of
  interrupts nobody asked for and by a program's line or the line that
  says how many cores are not shown, whichever was written last stays.
- The last-resort writer has letters for the 95 plain characters of
  English and draws any other as a question mark. It keeps a word whole,
  moving it to the next line when it does not fit.

### When the kernel fails

- When the kernel fails, every core stops, the screen is cleared so that the
  message stands alone, and the last-resort writer says what happened and
  where. What happened is said in plain words, with the processor's own
  name for a fault in brackets. Where is the place in the kernel, and the
  core:

  ```
  The xOS kernel has stopped.

  What happened: The kernel reached for memory that is not there (page
  fault).
  Where: the instruction at FFFFFFFF80003E40, reaching for
  0000000000000008, on core 3.
  ```

- A failure the kernel notices for itself is reported the same way, with
  the file and the line of the kernel's code as the place.
- What the kernel says for each kind of fault, and for each failure it
  noticed for itself when stage 3 was finished, is worded as it is in
  `System/Kernel/Source/failure.rs` and beside each check the kernel makes
  of itself.
- Only the first failure is reported. After its message the kernel rests
  for good. Nothing restarts.
- The kernel also writes its message to the small storage the firmware
  keeps, which survives a restart. Starter reads it at the next start
  and hands it to the kernel with the rest. It goes into the kernel's
  records, which Logging empties, so that Logs can show what the kernel
  said.

### Testing itself

- The kernel can be told, as it starts, to make a test of itself. There
  are two tests so far:
  - Fault: the cores count for five seconds, and then the kernel causes a
    fault on purpose;
  - Interrupt: the cores count for three seconds, and then the last core
    sends itself an interrupt nobody asked for, once a second.
- A test is made only when the kernel is handed no programs to run.
- A test file that names a test the kernel does not know stops the kernel,
  with a message.

## Drivers and system services

- A driver is an ordinary program that runs outside the kernel. So is a
  system service. One that crashes does not take the computer down.
- There are two things called a service, and they are different. A
  system service is one of xOS's own, in `/System/Data/Services`. A
  background service is an ordinary program that runs with no window. It
  lives inside the folder of the program it belongs to, in `/Programs`.
  Each is always called by its full name.
- A driver's device can write only to the memory the kernel has fenced off
  for it. A driver that points its device anywhere else does no harm: the
  write is blocked, and the driver is stopped and restarted like any
  driver that crashes.
- When a driver or a system service crashes, Supervisor restarts it
  automatically, and xOS carries on.
- Supervisor asks each driver and each system service for a sign of life. One
  that stays silent is treated as one that crashed.
- A notification is shown every time a driver or a system service fails and is
  restarted.
- When one keeps failing, each restart waits a little longer than the one
  before.
- How drivers and system services are restarted can be changed in Settings.
- One key combination, Control, Alt and Delete, goes from the keyboard's
  driver straight to Supervisor, and not through Display. It restarts
  Display, for when Display has stopped answering.
- A program that was talking to a driver or a system service that crashed is
  connected to it again by the library, once it has been restarted. The
  program does not have to notice. Anything that was halfway through comes
  back to the program as an ordinary error.
- A driver that does not ship with xOS comes as a single signed file, as a
  program does. It is installed in `/Programs`, as a program is, and only
  an administrator can install one. It is not listed in the launcher.
- A driver installed this way is like any other driver: an ordinary program
  outside the kernel, holding only the capabilities its `Info` folder
  lists. Nothing installed is ever added to the kernel.
- A driver's `Info` folder lists the devices it runs. Supervisor matches
  a device to its driver by that list, and a driver is given no device
  that is not on it. An administrator installing a driver is shown the
  list, with what each device means in plain words, such as that a
  keyboard's driver sees every key typed.
- A driver that ships with xOS keeps its device unless an administrator
  replaces it by name.
- A snapshot is taken before a driver is installed. Every person is told at
  their next sign-in that a driver was installed or replaced since they
  last signed in.
- Some hardware does not work until a file from its maker is loaded onto
  it. xOS ships those files where a device needs one. They are not open
  source, and they are not part of xOS's code.
- xOS's parts tell each other what the others need to know. Supervisor
  tells Access when a program has ended. Accounts tells the system services who
  has signed in and out. Display tells Accounts when the person is idle.
  Filesystem tells Access when a file was last used, and tells Search what
  has changed. The library tells Access which files have a draft. Logging
  answers whether a program is verified. Accounts tells Supervisor when the
  screen is locked and unlocked. Display tells Access when a program comes
  to the front. Supervisor tells Updates when every part of xOS has
  started, and tells Access, Filesystem and Logging each day it counts.
- A helper is a system service that holds nothing at all.
  Supervisor starts one when the system service it belongs to asks, for one
  job, and it ends when the job is done. A helper is how a system service
  reads what a stranger made. A developer never makes one.

The system services are listed under
[The folders of drivers and system services](#the-folders-of-drivers-and-system-services).

## Access control and message passing

- What a program may do is controlled by capabilities.
- What a person may do with a file is controlled by the permissions in the
  file's metadata.
- Both apply at once. A program can do only what its own capabilities
  allow and what the person signed in is allowed. Before handing a file
  to any program, Filesystem compares the permissions in the file's
  metadata with the person who is signed in. So Files, which
  can see files, still shows a person only what that person may see.

### Capabilities

- A capability is a key. A program can use only the things it holds a
  capability for. A program does not get to do something merely because the
  person running it could.
- A capability is also what lets a program talk to something at all. A
  program cannot send a message to a system service unless it holds the
  capability for that system service. Having access to the network and
  being able to message Network are the same fact.
- Capabilities are enforced in two layers. The kernel decides which parts
  may talk to each other at all: where there is no capability, there is no
  connection. The detail within a connection is checked by the system
  service at the other end: which file, by Filesystem; which site, by
  Network; playing and recording, by Sound.
- Access decides every permission. It keeps the record of who has been
  given what, tells the system service concerned, and takes a permission
  back when it is revoked. A system service refuses whatever is not on the
  list Access gave it.
- The record is Access's own. It is kept inside each program's folder, in
  folders that are closed to the program, so a program cannot change it.
  When a program's folder is deleted, what the program had been given
  goes with it, and nothing is left behind.

What a program starts with:

- A program starts with six capabilities and nothing else:
  - to read its own `Data` and `Info`;
  - to read the current person's folder inside its own `State`, all
    but the `Logs` and `Access` folders in it, and to write there
    everything but the `Settings` file;
  - to show its interface;
  - to talk to the one system service that gives out capabilities;
  - to send records to Logging. It can only send. It cannot read anything
    back;
  - to hear from xOS. It can only receive. On it Supervisor and Resources
    tell the program how it last ended, that it is about to be ended, and
    that memory is wanted back. The program's side of it cannot be
    written to, and Supervisor and Resources never wait on it.

How a program is given more:

- Only xOS gives a program a capability, and only when a person acts.
  Programs never pass capabilities to each other. If a program holds
  something, a person gave it. The one exception is what a tool is lent for
  one run: see [A program that starts
  another](#a-program-that-starts-another).
- One system service, Access, gives out every capability that is asked for. A
  program asks it for what it wants, such as the window for picking a file,
  or the camera. Access decides, asks the person where that is called for,
  and keeps the record that Settings shows.
- A program gets one of a person's files by the person picking it. The
  program asks xOS to show the window for opening or saving. xOS shows that
  window itself, and the person's pick hands the program a capability for
  that one file. No system prompt is shown.
- Opening a file from Files counts as the person picking it, and
  so does dragging a file onto a program's window. In both cases xOS hands
  the program the capability. Opening a file from search, or from the
  desktop, counts in the same way.
- Access owns the window for picking a file and gives the capability.
  Display draws the window. When a file is dragged onto a window, Display
  tells Access what was dropped where, and Access gives the capability.
- The window for picking a file, and the system prompt an administrator
  approves, are shown only by xOS itself. A copy of either drawn by a
  program gives that program nothing.
- A capability for a file points at the file itself, by way of its
  metadata, and not at its name or its path. It follows the file when the
  file is renamed or moved. It stops while the file is in `Deleted`, and
  ends when the file is deleted for good. A different file put where the
  first one was is not reached by it.
- A program keeps a reference to a file as the file's ID and the name it
  last had.
- Opening a file in a program lets the program both read it and change
  it.
- A program is given a file as it is now. Older versions of a file are
  reached only by the person, through Files.
- A folder can be picked too. The program is then given everything in it,
  the folders inside it and files added later included.
- Filesystem tells a program or a background service that holds a folder
  when something in it changes.
- Some places can never be picked for a program: anything in `/System`,
  anything in `Deleted`, and the `Data`, `Content`, `Info`, `Access` and
  `Logs` folders of any program.
- A pick of a folder that holds one of these places is given without
  it. `/` cannot be picked.
- A program's `State`, or a folder inside it, is never picked for another
  program. A single file in it can be.
- A pick an administrator makes inside another person's folder lasts
  until the program closes, and is recorded as an administrator's reach.
  It is not kept in the list of recent files or in a saved state, and is
  not lent to a tool or given to a background service.
- A pick of something another person shared is an ordinary pick, and ends
  when the sharing stops.
- When a person stops sharing a file, that takes effect at once.
  Filesystem checks the person's permission each time a file is used.
- A program that works on many files at once, as a video project does,
  is given them by the person picking the folder they are in.
- A program can ask for the window for picking a file on behalf of one of
  its background services. The window says plainly which one will be
  able to use what is picked.
- A control whose click gives a program something is a privileged
  control. A program asks Access for one. Display draws it inside the
  program's window and takes the click itself, so xOS knows that the
  click was the person's. The library does not draw these.
- The privileged controls are Paste, a program's list of recent files, a
  file to be opened in another program, and a set of files that a document
  refers to, given back with one click, and a control that lets the program
  fill the screen. The control for a set of files names only files that
  this person has given this program before.
- Display writes on a privileged control what it does, such as the name
  of the file.
- A file opened in another program through a privileged control stays with
  that program only until it closes.
- A privileged control counts only once it has been wholly visible, still
  and of ordinary size for a moment. A system prompt takes no input for a
  moment after it appears. A dropped file counts only on a window that
  was there when the drag began.
- A program draws its own links. When a person clicks one, Display shows
  a small box of its own with the whole address and a button to open it.
  The click on that button is the one that counts.
- A capability for a file lasts until the person revokes it or it expires.
  Access keeps it, so a program's list of recent files works. It shows in
  Settings like any other capability.
- On a new installation, a capability for a file expires 30 days after
  the program last used it. Settings can change that.
- The 30 days do not run for a folder a person picked as a standing place,
  such as a music library or the folder downloads go to, or for a file that
  is in a saved state or has a draft. A standing place is a folder picked
  in Settings.
- Reopening a file from the list of recent files counts as the person
  picking it. A capability that has expired is given again by that
  click.
- A program lists the larger things it may want, such as the network, the
  camera, the microphone and playing sound, in its `Info` folder. It can
  never use one it has not listed.
- The first time a program reaches for one of those, xOS asks the person,
  and remembers the answer.
- Playing a sound is among them, and is asked about the first time as
  the camera is. The one sound that is not asked about is a
  notification's, which xOS plays.
- Having background services, and starting one when a person signs in,
  are listed in the program's `Info` folder too. They are asked about when
  the program is installed, in the same system prompt as the connection
  between a program and its background services. Settings shows them,
  where each person can switch them off for themselves. What matters is
  that they are always visible somewhere.
- Access to the network can be narrower than all or nothing. A program can
  list in its `Info` folder the sites it talks to, and is then able to
  reach those and no others.
- Nothing comes in from the network unless a program has been given a
  capability to accept it, which is asked about the first time. Network
  refuses everything else, so the capability is the firewall and there is
  no other.
- A person can remove sites from the list a program may reach, in Settings.
  Activity shows each program's connections.
- Settings shows each capability a program has been given. There the
  person can keep it or revoke it, and choose whether it expires on its own
  and when.

What every program may do without asking:

- Any program can show a notification. It is not asked about. It can be
  switched off, program by program, in Settings.
- The sound of a notification comes from the notification itself and not
  from the program. Display has Sound play it as it shows the
  notification.
- A program can have a link or a file opened in another program, but only
  as the result of the person's own click, and only through xOS. The
  click is on a privileged control, or on the box Display shows for a
  link. The program that asked is given nothing back.
- A program can list in its `Info` folder kinds of link that it opens.
  When such a link is clicked, Access asks the person with a system
  prompt, and then hands the program the address. This is how something
  comes back to a program from the Browser, as signing in to a mail
  account needs.
- The answer is remembered for that program and that kind of link.
  Settings can have it asked every time.
- Settings holds a default program for each kind of link, as for each
  type of file.
- A program cannot list a kind of link that xOS uses itself.
- The kinds a program lists are shown in the system prompt at install,
  marked where a program by another signer already lists one. The first
  program to list a kind stays its default until the person chooses another
  in Settings.

What is given without a person acting:

- The built-in programs need more than the six to do their jobs. Files
  has to see a person's files, Settings has to change settings, Converter
  has to read drives in other formats, and the Terminal has to reach
  everything. The same goes for Activity, Backup,
  Logs and the Debugger. They ship with those capabilities already given.
  Each lists them in its `Info` folder, like any other program.
- What makes a program one of xOS's own is its signature. xOS's own
  programs are signed with xOS's own key, the one that signs updates to
  xOS. Only a program with that signature can ship with capabilities
  already given. Any other program that lists such things in its `Info`
  folder has to be given them like anything else.
- A driver or a system service lists the capabilities it needs in its
  `Info` folder. Supervisor gives it exactly those when starting it. No
  person acts. Because drivers and system services live in `/System`, or
  were installed by an administrator, only an administrator or an update to
  xOS can change what they are given.

### Between programs

- What a person needs to move between programs goes through xOS. Copying
  hands the thing to xOS. A program receives it only at the moment the
  person pastes into it, so no program can quietly read what was copied.
  Dragging from one window to another works the same way.
- The clipboard is handled by Display, the system service that keeps the
  windows. Display also keeps the history of what was copied. See
  [Clipboard](#clipboard).
- Network refuses a connection from one program to another on the same
  computer, unless the person has allowed the program that receives it to
  serve other programs on this computer. A program lists that in its `Info`
  folder, and the person is asked the first time. The program that connects
  needs the network.
- No two programs can talk to each other of their own accord. A connection
  between two programs is only ever made by xOS itself, in the three
  cases that follow.

Settings:

- While Settings is open over a program, Access connects the two, so
  that the program can do the settings that need its own code. The
  connection ends when Settings closes.
- Access tells a running program when one of its settings is changed.

The Debugger:

- The Debugger, which only an administrator can use, watches the program
  it is pointed at. See [Debugger](#debugger).

Programs that work together:

- Two programs that are meant to work together can be connected, and only
  by asking Access. There are three kinds:
  - a program and one of its own background services;
  - a program that extends what another program does. The two can be by
    different authors;
  - a tool and the program that started it, for as long as the tool
    runs.
- Access makes the connection and then steps out. It does not carry the
  messages. This is how every connection that is asked for is made.
- Each of the two still has to be given its own capabilities, and neither
  has the other's.
- Access connects a program and one of its background services only
  where each names the other in its `Info` folder.
- Access connects a program to one that extends it only where the program
  says in its `Info` folder that it can be extended, and the extending
  program names it there. What the one offers has to meet what the other
  needs: see
  [The executable file and the library](#the-executable-file-and-the-library).
- The system prompt for a connection is shown once, when the program is
  installed. Nobody is asked again when the two are first connected.
- Capabilities cannot be passed between connected programs, but contents
  can. A program can hand a file a person picked to its extension, and an
  extension with the network could send it on. That is what connecting
  two programs means, and the system prompt at install says so plainly.
- The connection shows in Settings. Each person can switch it off for
  themselves.
- xOS's own programs cannot be extended.
- A program that extends another is started by Access when the program
  it extends asks. It runs as one of that program's background services
  does: it has no window, holds its own capabilities, keeps its
  connection while it runs, and counts with that program. It ends when
  that program ends.
- It is still a program of its own, in its own folder in `/Programs`,
  since it is installed and removed on its own.
- A program that only extends another is not listed in the launcher.

### Message passing

- Every message is asynchronous. A program sends a message and carries on.
  It does not stop and wait. An answer is simply another message that
  arrives later.
- Messages travel through memory that the two sides share. They are not
  copied from one side to the other by the kernel.
- The kernel sets up that shared memory when a capability is given, and
  takes it away when the capability is revoked. That is how a capability is
  enforced: where there is no capability, there is nothing to send through.
- When a capability is revoked, or a program ends, the shared memory is
  taken from the program at once, and it can send nothing more. The
  system service keeps its view of that memory until it has finished with what
  it was reading and lets go. A system service is never stopped by a revoke.
- Everything goes through shared memory and nothing else. The kernel's only
  part in a message is to wake whoever it is for, and to freeze what is
  handed over.
- A message is a short fixed header followed by its content. The header
  says what kind of message it is and how long it is, and carries a number
  that pairs an answer with its question.
- Anything large, such as the contents of a file or a picture, goes in a
  piece of shared memory of its own, which the message points at. Nothing
  large is ever copied.
- The shared memory of a connection is a fixed size. When it is full, a
  send is refused. The library holds the message and sends it as soon as
  the system service has made room. Nothing is lost, and a program that
  floods a system service fills only its own connection.
- When a program hands over something large, the kernel freezes it: the
  program can read that memory and cannot change it, until the system service
  has finished with it. What a system service checked is then what it uses.
- The kernel freezes only what a system service checks. The picture of a window
  that the library hands Display is not frozen.
- A system service copies a small message out of the shared memory before it
  checks it, so that it cannot be changed afterwards. The library does
  the copying.
- A program that is sending as its capability is revoked is given an
  ordinary error. It is not stopped.
- A program waits for an answer without stopping in Rust's own way of
  waiting, `async` and `.await`, with a small scheduler in the library
  inside each program.
- An ordinary message may be up to 4 kilobytes. Anything larger goes in a
  piece of its own. That is a first number.
- A connection is 64 kilobytes, holding a queue each way of about 32
  kilobytes. A program may hold 64 connections. A named system service may hold
  one for every program the kernel can run. These are first numbers.
- The first 256 bytes of every connection are bookkeeping: the form's
  number, how far each queue has been written and read, whether each side
  is resting and wants a nudge, how many questions are still waiting for
  an answer, and spare room, so that stage 5 fills in what it needs
  without the form changing.
- For a capability the kernel keeps only who is joined: which program,
  which system service, and which side is the system service's. The kernel
  tells the system service which program is on the other side. What the
  connection is for stays with Access and the system service.
- The two ends of a connection differ. The system service's side is fixed when
  the connection is made. Only the system service lets go after a revoke, and
  only the system service says it has finished with a piece that was handed
  over.
- The kernel keeps news for each program. Each connection a program holds
  has a number the kernel gives it. A thread with nothing to do rests in
  the kernel until there is news: a connection made, with who is on the
  other side; a connection removed; or the other side saying it has
  written something.
- When a capability is revoked, the kernel puts a dead copy where the
  shared memory was: memory of the program's own, leading nowhere. It
  nudges every core running the program. A program caught halfway through
  writing finishes into nothing, and the library then tells it the
  connection has gone. Every message still waiting for an answer comes
  back as an ordinary error.
- A program can hand over whole pages of the memory it was given as it ran,
  and nothing else: not its code, not a thread's stack, not the library.
  The kernel gives the piece a number, the message carries the number, and
  the system service sees the piece but cannot change it. The system
  service says it has finished with one call, and the program can change
  the piece again.
- If the capability is revoked or the program ends first, the system service
  keeps its view of the piece until it has finished, as with the
  connection itself.
- A program that writes to what it handed over while it is frozen is
  stopped, as for any attempt to change memory that may only be read.
- Something large goes from a system service to a program by the system
  service giving it away. The system service puts the thing in pages of its
  own and gives them to the program through the connection. From then on
  they are the program's memory, counted against its limit, in a place the
  kernel picks, and given back like any other. The system service no longer
  has them. A program at its limit is refused, and the system service is
  told.
- A system service does not pick up a new question from a connection whose
  answers have nowhere to go. The questions of a program that never reads
  its answers pile up on its own side and in its own library. The library
  does this for every system service.
- Each connection belongs to one program, so the kernel knows who is at the
  other end. Each time a system service picks up a piece of work, it names
  the connection the work came from, and the kernel counts the system
  service's work toward that program. The kernel checks that the system
  service holds that connection, so a system service cannot charge a
  program it is not serving.
- When a system service asks a driver for something, the name travels with the
  request, so that the driver's work is charged to the same program.
- The library does the naming for a system service. Nobody writes it by hand.

## Date and time

- xOS keeps one universal time inside itself, in files and in records. It
  is turned into the person's own time zone only when it is shown.
- The kernel answers what the time is. It already counts time for its own
  timers. Time zones, and how a date is written, are the library's work.
- A date is shown as day, month and year, with the day of the week:
  `Sunday 29-11-2026`. The year is left off where it is not needed.
- A date typed into search is written the same way.
- The time is shown on the 24-hour clock: `21:30`.
- The computer's own clock is read as universal time. On a computer that
  also runs Windows, Windows has to be set to do the same, or each system
  shows the wrong hour after the other has run.
- As xOS starts, Starter asks UEFI for the time and hands it to the
  kernel. A driver for the computer's clock is made when it is needed: to
  set the clock, to read it again after Sleep, and to wake at a set time.
- The clock is set from the network. Network fetches the time.
- A large jump in the time from the network is put to an administrator
  before it is taken.
- The time Starter hands over from the computer's own clock is held to
  the same rule. xOS keeps the last time it knew inside the locked drive,
  and a start that finds the clock before it, or far after it, is put to
  an administrator. Many small steps count as one large jump.
- What expires, and how long things are kept, is counted in days on
  which the computer was used, and not by the calendar. A clock set
  forward therefore expires nothing. Settings can change each number of
  days.
- The days are told by the kernel's own running clock, which never goes
  backwards.
- Supervisor counts the days on which the computer was used, and keeps the
  time last known. A day counts when the date is new and the computer has
  run for some hours since the last day counted.
- What is a person's is counted in that person's own days. A day counts for
  a person when they were signed in on it, so nothing of theirs expires
  while they are away. The computer's own count is kept for what belongs to
  the computer: the days after an update, and a program's verified mark.

## Memory

- There is no swap: xOS never moves memory out to the drive to make room.
- Parking exists so that the computer stays usable and no data is lost.
- One system service, Resources, looks after memory and the processor. The
  kernel tells it how much each part uses and when memory is running
  short. It does the parking, asks programs to give back memory they can
  rebuild, and watches the limits of drivers and system services.
- Resources and Activity are a pair, as Logging and Logs are. Resources
  is the system service that does the work, and Activity is the window a person
  opens onto it:

  ```
  /System/Data/Services/Resources/    looks after memory and the processor
  /Programs/Activity/                 the window a person opens onto it
  ```

- Supervisor owns whether a part is running: starting, ending and
  restarting. Resources owns how much each part uses. Neither does the
  other's work.
- Each driver reports to Resources how much its device is being used, and
  Supervisor tells Resources what is running. Activity gets every figure
  from Resources.
- xOS keeps some memory reserved for itself at all times: enough that
  parking and xOS's system services always have memory to work in, and not so
  much that it slows the computer. Resources keeps the reserve.
- When memory runs out, the program holding the most memory is parked.
  That holds even when it is the program in use.
- There is no other order. A person with programs open that fill memory
  can close them. Parking keeps their work when they do not.
- A program, its background services and any program it has started
  count as one program for memory. Parking a program ends them with it.
- Exceptions can be set in Settings. Each person sets their own. A program
  listed as an exception is never parked to free memory.
- When memory runs out and every program left is an exception, the
  program asking for more memory is refused. xOS notifies the person that
  memory is full, and names the exceptions holding it.
- Drivers and system services are never parked. Each says so in its `Info`
  folder. xOS honours that only for system services and for drivers, whether
  an administrator installed them later or they live in `/System`. For an
  ordinary program, a person sets an exception in Settings.
- A driver or a system service states a limit on its memory in its `Info`
  folder. Resources notices one that goes over and asks Supervisor, which
  restarts it as it does after a crash.
- Each program has a limit on memory too. A program that asks for more than
  its limit is refused, and is told, so that one that leaks stops at its
  own ceiling. A new installation sets each limit to a generous share of
  the computer's memory. When a program meets its limit, the person is
  asked once whether to raise it. Only when memory still runs out is the
  program holding the most parked.
- Memory a system service holds for a program counts as that program's. Each
  system service counts what it holds for each program and tells Resources. The
  library does the counting for a system service.
- A system service limits how much it will hold for any one program. It is
  restarted for going over its own limit only on memory that is its own.
- When memory has run out completely and Resources has not acted, the
  kernel ends the program holding the most memory itself. Resources decides
  in every ordinary case. The kernel never ends a driver or a system
  service, and ends a program listed as an exception only when nothing else
  is left. The kernel tells Supervisor, which notifies the person and
  remembers the program as parked.

### How a program is parked

- Through the library, every program can save where it is and pick up
  from there. The kernel takes no part: it does not freeze a program or
  copy its memory.
- The doing is the library's, so that every program behaves the same way.
  The responsibility is the developer's.
- Parking a program is ending it. Reopening it is starting it, and letting
  it pick up from what was saved.

The saved state:

- The library keeps one saved state for each program and each person. It
  has two parts:
  - what was open: the list of open documents and tabs;
  - exactly where the person was: the positions of windows, the scrolling,
    the cursor and everything else. The library collects most of this by
    itself, because it draws every part of the interface.
- Work not yet saved is kept apart from both parts, as drafts. A draft is
  an ordinary file of the document's own kind, so any version of the
  program can read it. Whichever part is used, or thrown away, the drafts
  remain, so that no work is lost.
- A draft comes back when the person next opens the document it belongs
  to.
- A draft of something that was never saved has no document to come back
  with. The program lists such drafts when it next starts. None is opened
  by itself: a program opened after being closed always starts with a
  clean slate.
- A draft is a file like any other, in a known place. The program
  provides a way to reopen one and to remove one. The person can also do
  either by hand, in Files or in the Terminal.
- Drafts follow whatever rule the rest of that person's folder in the
  program's `State` follows: the same lock, the same backing up, and the
  same end when the program or the person is removed.
- A program that opens nothing of its own, such as a calculator, says so.
  The library then keeps only the exact part for it, and the list of what
  was open is not used.
- The saved state and the drafts are kept in the program's own folder,
  with that person's settings for the program. The saved state is one
  file, and the drafts are a folder with one file for each document:

  ```
  /Programs/Example Program/State/User1/Saved State
  /Programs/Example Program/State/User1/Drafts/
  ```

- The saved state does not depend on anything beneath the library. It
  survives a restart of the computer, and an update to xOS does not
  disturb it.

What the developer does:

- The developer provides three things. Without them the program does not
  build:
  1. telling the library when something is opened or closed;
  2. telling the library when something changes, and handing over its
     content when asked;
  3. given a saved state back, opening what it lists.
- A program whose documents are too large to write whole provides a
  fourth thing: its changes, in a form that carries a number, for the
  library to keep between whole writes. Only that program reads such a
  draft.
- A program that draws an area for itself provides one thing more: its
  own state for that area, such as the place in a film or the last
  checkpoint of a game. The library keeps it with where the person was.
- A program can mark a part of what it hands the library as left out of
  the saved state, such as a password that was typed.

What the library does:

- The library does everything else. It writes the saved state five seconds
  after any change, and at once when the person switches away from the
  program. A crash at the worst moment therefore loses five seconds of work
  at most. Settings can change the five seconds.
- It writes once more before a program is closed, parked or ended by
  signing out, so that not even the last five seconds are lost. The library
  is told that the program is about to be ended, and has a short time for
  that last write. After it the program is ended, whether or not the write
  finished. Settings can change the time.
- When memory has run out there is no wait at all. What was saved within
  the last five seconds is used.
- It writes safely, so that a saved state is never left half written.
- A draft too large to write whole every five seconds is kept as the
  document and a running list of the changes since, with the whole
  written now and then. Where the copy on the drive is older than five
  seconds, the library tells the person how old it is.
- The saved state is therefore already on the drive when a program has to
  be parked. Parking for want of memory never waits on a program.
- On reopening, the library hands the saved state back, with the exact
  part first.

Which part is used:

- A program parked because memory ran out, or by Hibernate, or by the
  person with the Park button, is reopened from the exact part, exactly
  where it was.
- A program that crashed is reopened from the exact part once. If it
  crashes again on reopening, it is given only what was open, so that a
  bad state cannot trap it in a loop.
- A program that has been updated is reopened from the exact part if the
  new version can read it, and otherwise from what was open.
- After the power is cut, or xOS stops without shutting down, a program
  that was open is treated as one that crashed. Nothing reopens by
  itself.
- A program that is reopened is given its connections as any program is
  when it starts, and has its capabilities, which Access has kept. This is
  the same whether or not the computer was restarted in between.

What parking cannot do:

- How well a program picks up is as good as its own saving. xOS makes sure
  that saving is provided. It cannot make sure that it is done well.
- Work that was halfway through when a program was parked starts again,
  unless the program's author made it able to resume.
- None of this reaches a program running inside the compatibility
  program. xOS does nothing to save one. When it is parked it is ended,
  and what it had is lost.

### What the person sees

- A parked program looks as though it has closed. A notification tells the
  person it was parked, and offers to reopen it.
- The person can close other programs to free memory before reopening it.
- Whenever xOS changes the state of a program without the person having
  asked for it, as by a button on the program's window, a notification
  says so.
- Beside shutting down there is a separate choice, Hibernate, that parks
  every open program first, so that starting up brings everything back as
  it was. Shutting down itself does not do this.

## Filesystem

- The filesystem is copy on write: a change is written to a new place, and
  the old copy stays where it was. That is chosen for everything it makes
  convenient on a desktop a person relies on every day:
  - snapshots of the system that can be rolled back to;
  - older versions of a file that can be got back;
  - instant copies of large files.
- Wherever xOS keeps more than one version of a thing, it stores only
  what differs between them, and never the whole thing again. This holds
  for the versions of a file, for snapshots and for backups.
- Saving a file is all or nothing. If the power goes halfway through, the
  whole of the old file is there and none of the new one.
- Hardware is not shown as files.
- Files, and the window for picking a file, mark a file that has work in
  a draft not yet saved into it.
- A program can also write by adding to a file. What has been added is
  kept if the power goes. This is for a recording, a download and other
  files written over a long time.
- Filesystem checks everything it reads against what it wrote. Damage is
  reported, and the file is brought back from an older version or a backup
  where there is one. Filesystem checks a backup after it has been sent, at
  Backup's asking.
- From time to time, while the computer is idle, Filesystem checks the
  whole drive, so that damage to what is seldom read is found while a
  backup still holds a good copy.
- Filesystem keeps two copies of its own records, so that one damaged place
  cannot lose the whole tree. A drive's own warning that it is failing is
  shown as a notification.
- An older version protects against a mistake. Only a backup protects
  against damage, because the versions of a file share every part that did
  not change.
- The separate copy of Filesystem that is started for a drive tells what
  format the drive is in, and hands a drive in another format to the system
  service for it. The Filesystem that holds the keys never reads a drive it
  has not been told is xOS's own. Filesystem lays out a new drive in xOS's
  format.
- xOS has no hidden files. Nothing is hidden. Everything has its own place
  instead.

### Space and limits

- xOS keeps some of the drive's space reserved for itself, so that saving,
  recording and an update to xOS still work when the drive is full.
  Filesystem keeps the reserve.
- Each program has a limit, for each person, on how much that person's
  folder in its `State` can hold. Filesystem holds a program to it,
  and a program at its limit is refused more. Settings shows the limits
  and can change them.
- The library tells the person when a program is refused more.
- The saved state, the drafts, `Cache`, Access's record and xOS's own
  records about the program do not count toward that limit. There is still
  only one saved state for each program and person, and no versions of a
  draft are kept. The saved state and a program's own records each have a
  limit of their own, which Settings can change.
- Drafts have a generous limit of their own. The library tells the
  person when it is reached, and a draft past it is not kept. Settings
  shows the limit and can change it.
- When space runs low, Filesystem frees in this order: what programs keep
  in `Cache`, the oldest versions of files, and then old snapshots, those
  already sent to another drive first. It never frees a draft, a saved
  state or the newest snapshot of xOS.
- What is in `Deleted` is not freed to make room. It goes when its days are
  up, or when the person clears it.
- Space is freed for a person only from that person's own `Cache` and
  versions. Nobody else's writing frees them, and Filesystem refuses a
  write that would need it.
- The last snapshot sent to a backup drive is freed last of all, and a
  notification says so, since the next backup then has to be sent whole.
- Activity shows how much of the drive programs, file versions and
  snapshots hold.

### Deleted files

- A person's file that is deleted goes to `Deleted`, at the top of its
  drive, whichever program deleted it. `Delete Item` in the Terminal sends
  a file there too. It is kept there for 30 days and can be brought back.
  Filesystem removes it then. Settings can change the time.
- It goes to the folder of the person whose file it is, whoever deleted it.
  It is brought back to the place it came from, under another name where
  its own is taken. Moving a file to another drive is not deleting it.
- `Deleted` holds only a person's own files. What a program deletes
  inside its own folder does not go there, and a program's folder removed
  through Updates is gone at once.
- `Deleted` is isolated from the rest of the system, and nothing trusts
  what is in it. No program can be given anything in it. Nothing in it
  is opened, started or read inside until it has been brought back. Files
  shows it, and brings a file back.
- Search lists what is in `Deleted` by name and metadata only, and marks
  it as deleted.
- What programs had been given for a file stops while the file is in
  `Deleted`, and comes back with the file.
- A person deletes for good only by clearing their `Deleted`, or one file
  in it, which is done from Settings.
- The time a file stays in `Deleted`, and the limits on versions and on
  records, are each person's own, for their own files.

### File names

- Capital letters do not make two names different. `Report` and `report`
  are the same file. xOS keeps the name the way it was typed.
- A name may contain spaces.

### File metadata

- A file name does not carry the file's type as an ending.
- A file's type, its permissions and everything else about it are stored as
  metadata.
- Every file and every folder has an ID: a 64-bit number in its metadata
  that no other file or folder on that drive has, and that is never used
  again. It is what a capability for a file, and Access's record of a
  program's folder, point at.
- An ID counts only on the drive it was made on. A drive brought from
  elsewhere cannot carry an ID that xOS already trusts, and a file moved
  to another drive is a new file there.
- Restoring a drive keeps every ID. One file brought back from a backup
  while the original still exists is given a new ID.
- A folder brought in from `/Volumes` is a copy with a new ID, so it is
  never approved.
- A file's permissions say which people can see it, change it and so on.
  They are about people. What a program may do is a separate matter, decided
  by capabilities.

### File types

- Each program declares the file types it understands in its `Info` folder.
  Installing a program teaches the system its types. Deleting the program's
  folder removes them.
- xOS ships one list of names for the common file types. Every program uses
  those names, so that two programs that understand the same kind of file
  mean the same type.
- A file's type has two levels. The type says what kind of thing the file
  is, such as image, audio, text or data. The subtype says which format it
  is in. JPEG and PNG are both subtypes of image, and MP3 and WAV are both
  subtypes of audio.
- The table of types and subtypes is xOS's own, defined by xOS.
- Each subtype belongs to exactly one type.
- The types are:

  ```
  Image       Audio      Video    Text
  Document    Archive    Data     System
  ```

- `System` is for xOS's own files. Its subtypes are:

  ```
  Kernel    Library    Program    Saved State    Settings
  ```

- Only xOS writes a file of type `System`, and no program is ever given one
  by a pick. The one exception is a program's own `Saved State`, which the
  library writes from inside the program. The subtype `Program` is a
  program's executable file.
- A program can add a subtype, for a format of its own. It cannot add a
  type. It states in its `Info` folder the ending other systems use for
  that subtype, which joins Converter's table. Two programs that add a
  subtype of the same name share it.
- A program can open any file a person picks for it, whatever its type.
- A program can put on a file it writes only a type its `Info` folder
  declares. Anything else it writes has the type `Data`, and opens in
  Converter. Filesystem holds a program to this. The rule covers the files
  a program creates. A file that already exists keeps its type, whichever
  program changes it.
- The library tells a program the ending other systems use for a type,
  for when it sends a file out.
- The first time a program is to open a type of file, xOS asks, but not
  where it is the only program that understands the type. The types a
  program declares are listed in the system prompt at install.
- When several programs understand a type, the person chooses which one
  opens it by default. The choice is kept in their settings. Where there is
  no default, xOS asks which program to use.

### Files from other systems

- Files that cross between xOS and other systems are handled by Converter,
  which turns an ending into a type and back. It converts only the files
  the person chooses.
- Each format of another system has a system service of its own, which
  reads and writes that format and nothing else. The format UEFI reads is
  FAT32, so FAT Filesystem also serves Starter's part of the system's
  drive and a recovery drive.
- A drive in another system's format is reached only by Converter,
  through the system service for its format. No other program is given those
  system services. Updates, Accounts and Filesystem use FAT Filesystem for
  Starter's part of the drive and for a recovery drive.
- A separate copy of FAT Filesystem runs for each drive. The copy that
  serves Starter's part of the drive never serves a removable drive.
- Converter cannot reach Starter's part of the drive, or a recovery key.
  A recovery key is known by what is in the file, and not by its name or
  place.
- A file that arrives over the network, such as a download or an
  attachment, goes through Converter as well.
- Until it is converted, such a file keeps the name it arrived with, such
  as `Song.mp3`. Its type is `Data`, and Converter is the
  program that opens it. Opening it in Files converts it.
- Converter takes a whole folder at once, as the contents of
  an archive need.
- A setting has files converted as they arrive, without the person being
  asked each time. It is on in a new installation. Converting still goes
  through Converter.
- A person can make an exception of a file or a folder, so that it is not
  converted and keeps its names as they came. That is done from the menu
  the other mouse button brings up on it, and the exceptions show in
  Settings. It is for carrying files through xOS untouched, on their way to
  another system. Such a file is `Data`, and opens in Converter as any
  `Data` file does.
- The first formats of other systems are FAT32 and exFAT, which USB
  drives, cameras and phones use. NTFS comes second, for reading only.
  Writing to NTFS is left out.

### Directory hierarchy

- The hierarchy is custom, chosen by the owner. It does not follow an
  existing layout. Every part of it is approved by the owner before it is
  recorded here.
- A path stays unsplit for as long as possible.
- What is one thing is one file, with a type that says what it is, and not
  a folder that holds one file. A folder is used where there is more than
  one thing, as where a file is kept for each version. A layout that is the
  same everywhere stands even where it holds one thing, as a system service's
  `Data` does.
- Everything is placed with what it belongs to.

#### The top level

```
/System/      xOS itself
/Programs/    one folder per program
/Users/       one folder per person
/Volumes/     other storage: extra drives and removable storage
/Deleted/     each person's deleted files, kept for a time
```

- `/Volumes` holds only drives in xOS's own format. A drive in another
  system's format does not appear there.
- Every drive in xOS's own format but the system's own, a backup drive
  included, is read by a separate copy of Filesystem, which holds none of
  the system drive's keys. Supervisor starts the copy. A drive connected
  while the screen is locked is not read until the screen is unlocked.
- A removable drive carries no people. It has no permissions and no lock,
  and its `Deleted` has no folders inside. Nothing on it is private.
- A drive that stays in the computer, beside the system's, is encrypted
  with a key of its own, which Filesystem keeps on the system's drive and
  hands to that drive's copy. It carries each person's things under that
  person's lock. Moved to another computer, it opens only with the recovery
  key.
- Every drive in xOS's own format has a `Deleted` folder at its top. On the
  system's drive, and on a drive that stays in the computer, it holds one
  folder for each person, under that person's lock:

  ```
  /Deleted/
      User1/
  ```

#### A program's folder

```
/Programs/Example Program/
    Data/        the program itself: the executable and the files it ships with
    Content/     what the program fetches for the whole computer
    State/       one folder per person, for everything the program keeps
                 for them; and two folders of xOS's own
    Info/        information about the program, including the file
                 types it understands
```

- `Content` holds what a program fetches once for everyone who uses the
  computer, such as a game's downloaded content or a browser's lists for
  blocking advertisements. `Data` cannot be written to, and `State`
  has one folder for each person.
- A program can use its `Content` folder only where its `Info` folder
  lists it and an administrator agreed when the program was installed.
- An update to a program never touches `Content`. Removing the program
  deletes it.
- `Content` has a limit of its own on how much it can hold, and is under
  nobody's lock. It is the one place where one person's use of a program
  leaves something that another person's use reads.
- A program writes its `Content` only while an administrator is using it,
  or, in another person's use, once an administrator has confirmed that
  fetch. An administrator sets the limit, in Settings.
- A program's background services are kept in a `Services` folder inside
  the program's folder, one folder for each. Each background service is
  a program in its own right, with its own `Data`, `State` and `Info`.
  The folder is `Services` even where there is only one:

  ```
  /Programs/Example Program/
      Data/
      Content/
      State/
      Info/
      Services/
          Example Sync/
              Data/
              State/
              Info/
          Example Mail Check/
              Data/
              State/
              Info/
  ```

- Deleting the program's folder removes its background services with it.
- What a program keeps is kept apart for each person, inside the
  program's own folder. For example:
  `/Programs/Example Program/State/User1/`
- A program's `State` is laid out as:

  ```
  /Programs/Example Program/State/
      Access/            what an administrator agreed to at install
      Logs/              the program's record for the whole computer, and
                         whether it is verified
      User1/
          Settings       one file: that person's settings for the
                         program
          Saved State    one file: what the library saved of where the
                         program was
          Saves/         what the program keeps for that person
          Drafts/        that person's work not yet saved
          Cache/         what the program can fetch or make again
          Logs/          that person's records for the program
          Access/        what that person has given the program
  ```

- `Settings` is a file of type `System` and subtype `Settings`. Only the
  Settings program writes it, and the program reads it.
- `Saved State` is a file of type `System` and subtype `Saved State`. The
  library writes it.
- `Saves` holds what the program keeps for a person that is not one of
  that person's own files, such as a game's progress, a mail program's
  mail, or a browser's bookmarks and history. The program writes there.
- A program keeps what it can fetch or make again in `Cache`. `Cache` has a
  limit of its own, is the first thing freed when space runs low, and is
  left out of backups. Settings shows the limit and can change it.
- Each `Logs` folder is closed to the program itself. Only Logging writes
  there, and a person reads it through the Logs program.
- Both `Access` folders are closed to the program itself. Only Access
  writes there.
- A background service's `State` is laid out the same way.

#### A person's folder

```
/Users/User1/
    Desktop/
    Documents/
    Downloads/
    Music/
    Pictures/
    Videos/
```

- A person's folder in `/Users` starts with this set of standard folders.
  They are created automatically and are ordinary folders in every way. The
  person can delete them.

#### The system's folder

```
/System/
    Data/
        Kernel       the kernel, one file
        Library      the library every program is joined to when it
                     starts, one file
        Drivers/     the programs that run the hardware
        Services/    the programs that provide the rest of xOS
    State/           what xOS keeps for the whole computer, and one
                     folder per person for what it keeps for them
    Info/            information about this installation
```

- Inside `/System`, the system's own files are grouped by function in
  `Data`. The set is kept minimal. There are no catch-all folders kept out
  of convention.
- `/System` holds only what the computer cannot run without. The built-in
  programs a person sees, such as Files and Settings, live in `/Programs` like
  every other program.
- `/System` is closed to anyone who is not an administrator. They cannot
  open it, see inside it or change it. Filesystem enforces this, as it
  checks the person on every file. It is not done by encryption, because
  xOS has to read `/System` to run.
- A person's system settings, such as their environment and their default
  programs, are kept in their own folder inside the system's `State`.
  For example: `/System/State/User1/`
- That folder is the person's own to see and change, through Settings. The
  rest of `/System` stays closed to them.
- `/System/State` has one folder for the whole computer and one for
  each person. Inside each is a folder for every driver or system service that
  keeps anything there. For example:

  ```
  /System/State/
      Computer/          kept for the whole computer
          Accounts/      the people, their locked keys, and who is an
                         administrator
          Supervisor/    the mark of a proper shutdown
          Network/       the networks this computer knows
          Logs/          the records of the kernel, the drivers and
                         the services
      User1/             kept for one person, under their lock
          Accounts/      their environment, and the time before locking
          Access/        their default programs
          Display/       light or dark, and the accent colour
          Resources/     their exceptions, and what Hibernate parked
          Supervisor/    how each of their programs last ended
          Search/        the list of what is inside their files
          Logs/          the system's records about them, such as an
                         administrator's reach
  ```

- Settings writes a system service's settings itself, in one file of
  settings in that system service's folder, and writes nothing else there.
  Access tells the system service, which checks each value, and falls back
  to its own default for one that makes no sense.
- What is an action and not a setting goes through the system service that owns
  it: a new password, making an administrator, a new recovery key.
- A setting that only an administrator may change goes through its system
  service as an action too, after the system prompt.
- xOS's list of file types ships with xOS, in Filesystem's own `Data`.

#### The folders of drivers and system services

```
/System/Data/Services/Network/
    Data/    the system service itself and the files it ships with
    Info/    what it is and the capabilities it needs
```

- Each driver and each system service has its own folder, laid out like this. A
  file from the hardware's maker, where one is needed, sits in the driver's
  `Data`. There is no `State` folder here, because what drivers and
  system services keep lives in `/System/State`.
- The system services are:

  ```
  /System/Data/Services/
      Access/        gives out capabilities, decides what a person is
                     asked, and is the one door for starting a program
      Filesystem/    files, snapshots, versions and encryption, in
                     xOS's own format
      FAT Filesystem/
                     reads and writes FAT32: Starter's part of the
                     drive, recovery drives and USB sticks
      exFAT Filesystem/
                     reads and writes exFAT: larger USB drives, cameras
                     and phones
      NTFS Filesystem/
                     reads NTFS, and comes second
      Display/       keeps the windows, the keyboard and the mouse, and
                     draws what is xOS's own
      Resources/     looks after memory and the processor: what each
                     part uses, and parking when memory runs out
      Network/       the network
      Sound/         plays and records sound
      Logging/       collects and saves the records of what xOS and its
                     programs do
      Supervisor/    starts drivers, services and programs, and restarts
                     the drivers and services that crash
      Accounts/      the people: passwords, keys, who is signed in and
                     who is an administrator
      Updates/       installs, updates and removes programs, drivers
                     and xOS itself
      Repair/        starts when xOS cannot, and offers to roll back
      Search/        searches programs, settings and files, and keeps
                     the list of what is inside files
      Taskbar/       the environment that works like Windows
      Dock/          the environment that works like macOS
  ```

### File versions

- Older versions of a file are kept automatically as the file is changed.
- Only a person's own files, in `/Users`, are versioned. What xOS and
  programs keep for themselves is not: saved states, drafts, records and
  settings.
- Settings holds a limit on how many versions of a file are kept. The
  limit can also be set to keep versions forever, or to keep none.
- A new installation keeps three versions of a file.
- A version is made each time the file is saved. Saving is the person's
  own deliberate step, the writing of the file itself. A program's working
  draft is not the file and makes no version.
- Versions of a file are limited by how much they hold as well as by how
  many there are.
- When a program saves a file several times close together, that counts as
  one version, so that a program cannot push out the copies a person made
  by saving many times over.

### Snapshots

- A snapshot and a backup are the same thing: how things were at one
  moment, kept so that it can be gone back to.
- On the drive it was taken from, a snapshot is the old copies that copy
  on write keeps. No data is copied. On another drive, the data is copied
  there: all of it the first time, and after that only what has changed.
- Where snapshots are kept is set in Settings and nowhere else: on the
  system's own drive, or on another drive. It is the same setting as the
  place picked for backups.
- Snapshots follow the same rule as file versions. A new installation keeps
  three. Settings can change the limit, or set it to keep them forever,
  or to keep none.
- The limit counts for each thing: three of xOS, and three of each
  program.
- Backups on another drive have a limit of their own in Settings, which
  is a count. A new installation keeps three there as well.
- The last snapshot sent to a backup drive is kept on the system's drive
  whatever the limit, so that the next one can be sent as changes only.
- The newest snapshot of xOS always stays on the system's own drive as
  well, whatever the limit and wherever snapshots are sent, so that
  Repair has one to start from. Earlier ones are freed there once they
  have been sent.
- Filesystem makes every snapshot, keeps to the limit, deletes them and
  rolls back. Updates asks for one before an update. Backup asks for one
  when a backup is made, and asks for it to be sent to another drive.
  Filesystem does the sending, since it alone holds the keys.
- A snapshot of the system is taken automatically before every update to
  xOS.
- That snapshot covers xOS itself and nothing else: what is in
  `/System/Data`, and the `Data` and `Info` of the built-in programs that
  are updated with it. The settings, the people and the records are never
  rolled back.
- A snapshot taken before an update to xOS holds only what the update
  changes.
- Where snapshots are kept on another drive, the one taken before an
  update is kept on the system's own drive until the update has been seen
  to work. It is then sent to the other drive. The person is notified of
  each step.
- An update to xOS has been seen to work once the whole start has
  finished on it, up to and through the environment, with every one of
  xOS's own parts started. Updates judges that, and tells Backup, which
  has the snapshot sent.
- An update to a program, or to a driver that did not ship with xOS, has
  been seen to work once it has run with no failure on seven different
  days. Settings can change the number.
- Older versions of files stay on the system's own drive, since one is
  made at every save.

### Backups

- xOS has backups built in.
- A backup is a snapshot: see [Snapshots](#snapshots).
- Backing up is done by a program of its own, `/Programs/Backup/`.
- Backup has a background service of its own, which sees to the sending
  while Backup's window is not open: the snapshot from before an update,
  and bringing a backup drive over to a new key. It starts when a person
  signs in:

  ```
  /Programs/Backup/Services/Backup Sender/
  ```

- Backup and its background service ask. Filesystem does the work on
  what is locked: it reads it, sends it as it sits, keeps the backup
  drive to its limit, brings a backup drive over to a new key, and
  brings things back.
- A backup that goes to another drive goes to one in xOS's own format,
  in `/Volumes`.
- The place picked for backups can be a whole drive or a part of one. It
  appears in `/Volumes` and can be read like any drive there.
- xOS touches nothing a person has not told it to. It writes to a drive,
  or a part of one, only where a person has picked it: at install, or as
  the place for backups, or as a recovery drive, or by saving a file
  there. The USB drive the installer is started from is picked by being
  started from, and becomes the recovery drive.
- When nothing is picked, a backup covers everything: xOS, every program,
  and everything that is each person's.
- Files and programs can be backed up one by one, where a person chooses
  that.
- What is copied to another drive stays locked, exactly as it sits on the
  system's drive. Each person's part opens with their password, and the
  recovery key opens all of it.
- A backup drive has a lock of its own on top of that: a long key that
  Filesystem makes and keeps on the system's drive. Without that key or
  the recovery key nothing on the backup drive opens, so a weak password
  does not give it up. On another computer a backup is opened only with
  the recovery key.
- The recovery key is a lock that anyone can close and only the key can
  open. xOS keeps the closing half, so a drive can be locked to a key
  that xOS does not hold.
- After a new recovery key is made, Backup has an older backup drive
  brought over to it the next time that drive is connected. Until then the
  earlier key still opens that drive. Backup says so plainly, naming the
  drive, when the new key is made and until it has been done.
- A send that was cut short picks up where it stopped.
- A backup is made by itself once a day while the backup drive is
  connected. Backup Sender makes it. Settings can change that.

### Encryption

- Everything on the drive is encrypted, so that a stolen computer gives up
  nothing.
- xOS does not start until a person has signed in. The sign-in screen
  appears first, while the drive is still locked. Signing in unlocks the
  drive, and then xOS starts. The password is typed once, not twice.
- Any one person's password opens the drive, apart from what is under
  other people's locks. So that nobody can change xOS while it is not
  running, everything loaded from `/System/Data` is checked against xOS's
  signature at each start, by Starter and then by Supervisor. The list of
  administrators is sealed with an administrator's key.
- xOS's signature is over one list of everything in that version of xOS,
  with the version's number, so that a part from an older xOS cannot be
  put among newer ones.
- The record of what an administrator agreed to when a program was
  installed is sealed, as the list of administrators is.
- Filesystem checks the seal on the list of administrators, and on the
  record of what was agreed at install, each time it hands one over.
- Of xOS's system services, only Filesystem ever holds a key that is open.
  Filesystem makes every key, and seals what is sealed. Accounts keeps keys
  only in their locked form.
- Anything that runs with powers no person gave it is checked each time
  it starts. Supervisor checks a built-in program against xOS's
  signature, as it checks what is in `/System/Data`. It checks a driver
  that did not ship with xOS against its author's signature, which is
  recorded when the driver is installed.

#### Starter's part of the drive

- There is one exception to everything being encrypted. UEFI can only start
  a file from a small part of the drive that is not encrypted and is in a
  format UEFI dictates. Starter, the piece of xOS that shows the sign-in
  screen and unlocks the rest, lives there. Where there is a security
  chip, it checks that Starter has not been tampered with. xOS writes to
  this part of the drive itself when it updates Starter. The format is
  FAT32, and the writing goes through FAT Filesystem.
- The names of the people who use the computer are kept there too, so
  that the sign-in screen can show them. Each person's locked key is
  kept there as well, since Starter needs it before the drive is open.
- Someone who steals the computer can read the names and the layout. A
  locked key is of no use without its password.
- Accounts writes all of these, through FAT Filesystem. Each time it
  writes the new beside the old and then switches, so that a power cut
  never leaves them half written.
- Starter has keyboard layouts of its own, so that a password typed at
  the sign-in screen is the password that was set. Nothing but Starter
  uses them. Which layout is in use is kept there, unencrypted, and the
  sign-in screen shows it.
- Starter's layouts and xOS's own are two copies, made from one list when
  xOS is built, so that they cannot differ.

#### The security chip

- Where the computer has a security chip, the chip takes part in
  unlocking, so the drive opens only in this computer and only when
  nothing has been tampered with. The one other way in is the recovery
  key, which opens the drive in any
  computer: see [Recovery](#recovery).
- In a computer with no security chip, the drive is opened by the
  password alone, and nothing checks that Starter has not been tampered
  with. The installer warns of this.
- What the chip releases depends on Starter being signed with xOS's own
  key, and not on one exact Starter, so that an update to Starter does
  not lock the drive.
- An update to the motherboard's firmware can change what the chip
  measures. The drive then stays locked until it is opened from the
  recovery drive.
- xOS's key is added beside the keys the firmware already holds, and not
  in their place, so that another system on the computer still starts.
- xOS is best run with the firmware's Secure Boot on and given xOS's key,
  so that the firmware starts only a Starter that xOS signed. The
  installer warns where Secure Boot is off.

#### Each person's lock

- Each person's folder in `/Users` has its own lock, on top of the lock on
  the whole drive. It is encrypted with that person's password and stays
  locked until they sign in, even while someone else is using the computer.
- Filesystem locks everything that is a person's when that person signs
  out. When the next person signs in, Accounts checks the password,
  Filesystem opens that person's lock, and Filesystem hands the kernel
  that person's key in place of the earlier one. A restart of Filesystem
  is then always given the key of the person signed in.
- The same lock covers everything else that is that person's: their folder
  inside each program's `State`, which holds their settings, their saves
  and the saved state, their folder inside the `State` of each of a
  program's background services, their folder inside `/System/State`, and
  their folder in `Deleted`.
- Administrators hold a key to every person's folder.
- Each person has a lock that anyone can close and only that person can
  open. When a person is made an administrator, an existing administrator
  closes a copy of each key into the new administrator's lock. It opens
  when the new administrator next signs in.
- When a person stops being an administrator, their copies of the keys
  are deleted, and each person's folder is given a new key the next time
  that person signs in. What they copied while they were an administrator
  stays copied.
- The new key is a new lock on the folder's own key, so it is quick. A
  copy of the drive made before the change still opens to the old one.
- A new password gives that person's folder a new key in the same way, and
  removing a person gives the drive one. An earlier locked key and its old
  password then open nothing as the drive now is.
- Accounts offers a new recovery key, and a new key for the backup drive,
  when a person stops being an administrator, and after a new password.
- A shared item has a key of its own, which the people it is shared with
  hold too. The item stays where it is, in its owner's folder, and can be
  read while its owner is signed out. Filesystem makes that key, and
  Accounts keeps the locked copies.

## Users

- Every account belongs to a real person. There is no account for something
  that is not a person.
- The word a person sees for the people who use the computer is Users, as
  in `/Users` and `All Users`.

### Accounts and administrators

- A person can be marked as an administrator. Changes that affect the whole
  computer are made by administrators, and xOS asks them to confirm.
- Only an administrator can add a person.
- The last administrator cannot be removed, and cannot stop being one.
- Accounts refuses a name that xOS uses for a folder of its own, such as
  `Access`, `Logs` and `Computer`.
- Accounts does everything about people: adding and removing a person,
  making and unmaking an administrator, setting a new password, and
  keeping each person's locked key and the administrators' copies. It
  asks Filesystem to create or remove a person's folders.
- Wherever only an administrator can do something, the system service that does
  the work asks Accounts whether the person is one.
- Accounts keeps what Starter reads in step, on Starter's part of the
  drive: the names of the people, the keyboard layout and each person's
  locked key. Updates writes Starter itself.

### Signing in and passwords

- Each person signs in with their own password, at a sign-in screen. The
  screen shows the names of the people who use the computer.
- Once xOS is running, a password is typed only after the person presses
  the Meta key and P. No program ever receives that key press. A box
  drawn by a program to look like xOS asking for a password is then never
  typed into.
- Wherever xOS asks for a password, it shows on screen that the Meta key
  and P are to be pressed, so nobody has to remember it.
- The Meta key and P always take over the whole screen with xOS's own
  answer: the box for the password where something is asking for one,
  and otherwise a plain statement that nothing is.
- Starter's sign-in screen is the one place a password is typed without
  those keys. A program that fills the screen could draw a copy of that
  screen, and xOS cannot prevent it.
- When a password is set, Accounts refuses a character that needs a key
  the firmware may not pass on to Starter, and says which.
- Accounts owns whether the screen is locked. A Display that has been
  restarted draws nothing until Accounts has told it. An Accounts that
  has been restarted takes the screen to be locked.
- An administrator can confirm something inside another person's session,
  with their own name and password. Nothing of the administrator's is
  opened by it. The confirmation covers the one thing named on the
  screen, once, and the session stays that person's.
- The Terminal, the Debugger, `All Users`, setting a password, making or
  unmaking an administrator, and installing a program or a driver are never
  done this way. The administrator signs in for those.

### Signing out

- Only one person is signed in at a time. For another person to use the
  computer, the first signs out.
- Signing out closes all of the person's programs. They are closed
  completely, after each has had its last write: see
  [How a program is parked](#how-a-program-is-parked). xOS warns of this
  first, and the person confirms.
- Nothing runs for a person who is signed out, since their lock is closed.
  The system services go on. A person who wants a long job to finish locks
  the screen and stays signed in.
- The locked screen offers to sign out the person who locked it, so that
  another person can use the computer. It needs the password of the
  person asking, and is recorded. The person signed out is told at their
  next sign-in. Their programs are parked and not closed, since they
  were not there to be warned.

### Private files and sharing

- A person's files are private by default. Other people on the computer
  cannot see them unless the person shares them.
- Sharing is done in place. A person marks a file or a folder as shared,
  with one person or with everyone. It stays where it is, in its owner's
  folder, and the others can see that item and nothing else there. There is
  no separate shared folder.
- A person sees what others have shared with them as a list in Files, so that
  they never see the names of the folders around a shared item.

### An administrator's reach

- An administrator's reach into what is another person's is always a
  deliberate step, and it is recorded. No power is used without a trace.
  Filesystem does the recording.
- Filesystem records a reach each time it opens anything under another
  person's lock with a key that is not that person's own, an
  administrator's copy or the recovery key, whichever program asked and
  wherever the thing sits: in `/Users`, in a program's `State`, in a
  snapshot, in `Deleted` or on a backup drive.
- Backup brings a person's things back only to that person's own place.
- An administrator can see every person's files. Day to day an
  administrator sees only their own. Seeing another person's is a
  deliberate step, and it is recorded. In search the step is a filter,
  such as `All Users:`. In Files it is a place named
  `All Users`, which only administrators see. Opening it asks the
  administrator to confirm.
- The person reached can read that record in Logs, and a notification
  tells them of it when they next sign in.
- A record that a person is to be told of, a reach above all, is kept until
  that person has seen it, whatever the limit on records, and is closed
  even to the Terminal.
- Setting a new password for a person is recorded and notified in the
  same way.

### Removing a person

- Removing a person removes everything of theirs in one go: their folder in
  `/Users`, their folder in `/System/State`, and their folder inside the
  `State` of every program and of every background service, which holds
  what they had given each one, and their folder in `Deleted`. Nothing is
  left behind.
- What a backup holds of a removed person stays in it. Removing a person
  offers to remove them from the backups too, which is done the next time
  the backup drive is connected. Filesystem does it, when Accounts asks.

### Forgotten passwords

- When a person forgets their password, an administrator sets a new one for
  them. Nothing is lost, because administrators hold a key to every
  person's folder.
- For the case where no administrator can sign in, there is
  [Recovery](#recovery).

## Programs

- Every program on xOS is one of three kinds, and there are no others:
  - one of xOS's own programs;
  - a program built with xOS's SDK, the kit a developer builds a program
    with;
  - a program written for another system, running inside the compatibility
    program.
- A program is fully self-contained. Everything that belongs to a program
  lives in that program's own folder.
- What a program writes for a person that is not one of that person's own
  files, such as a game's saves, is kept in `Saves`, in that person's
  folder in the program's `State`. What it can fetch again is in `Cache`.
- When a program a person is using crashes, a notification says so and
  offers to reopen it. The program is not restarted automatically.
  Reopened, it picks up from what it last saved.
- One copy of a program runs for each person. Tools and background services
  are the exceptions. A file opened for a program that is already running
  is handed to the running copy.

### Windows, closing and parking by hand

- A window has four buttons, in this order: minimise, maximise, Park and
  close.
- Close closes that window. A program with several windows closes when
  its last window is closed.
- A program that a person closes is closed completely. Its background
  services close with it, all but one that was allowed at install to
  stay open.
- A closed program starts fresh the next time. Where the person was is
  thrown away. Work not yet saved is kept as a draft, and no system
  prompt is shown.
- Park closes the program and keeps the person's place, so that it
  reopens exactly where they were. It is parking by hand.

### Background services

- Where something has to go on running with no window, it is a background
  service: a program in its own right, with its own folder and its own
  capabilities, that belongs to the program it came with. While it runs
  it shows in the system tray.
- A click on a background service in the system tray opens its program. The
  other mouse button offers to close it.
- A background service can ask not to show in the system tray. It says so
  in its `Info` folder, and an administrator is asked when the program is
  installed. The answer shows in Settings, where it can be switched off.
  Such a background service still shows in Activity.
- What a person gave a background service is kept for it from one run to
  the next. A folder picked for it in Settings reaches it.
- A program that wants a part of its work to hold less than the program
  itself holds puts that part in a background service. Nothing else in
  xOS runs as a separate part of a program.
- Several copies of one background service can run at once. The program
  asks Access for each. Each copy stays distinct. Activity shows each one
  separately, and Access keeps what each copy was given apart from what the
  other copies were given. A copy starts with what was agreed for the
  background service at install. Anything more a copy is given is that
  copy's alone, and ends with it.
- A background service can ask in its `Info` folder for its program's
  folder for that person, in the program's `State`, all but the `Access`
  and `Logs` folders in it, to read and to change, but never to write the
  `Settings` file. A program that extends another cannot ask for this. An
  administrator is asked when the program is installed.
- A background service does not run all the time. It is started when it
  is needed, does only what it has to, and closes itself when it has
  finished.
- A background service is started in one of three ways: its own program
  asks for it, through Access; it starts when the person signs in, where
  the person has allowed that; or it starts at a time it set itself before
  it closed, which Access keeps and Settings shows. It is never started any
  other way.
- Starting at a set time is listed in the `Info` folder and asked when
  the program is installed, as starting at sign-in is. Each person can
  switch it off. A time that was set is dropped when the person closes
  the background service, and at signing out.
- A background service closes when the program that opened it is
  closed. It stays open only where its `Info` folder asks for that and an
  administrator agreed when the program was installed. The answer shows
  in Settings, where it can be switched off.
- A background service that started at sign-in, or at a time it set, does
  not close with the program. One that starts at sign-in is started again
  after its program is updated.
- Beyond that, xOS itself closes a background service only when its program
  is parked, updated or removed, at signing out, and at shutting down. One
  that is waiting for something has none of the processor, and may have
  good reason to wait. xOS starts it only when it is needed, shows it, and
  lets the person close it.
- A background service never causes a system prompt. One that reaches
  for something it has not been given is refused, and the person is
  asked the next time they use its program.
- A program can ask for a larger thing on behalf of one of its background
  services, as it can a pick.
- A background service does not have to provide saving. When its program
  is parked, or its person signs out, it is ended, and it starts clean
  the next time. Whatever it was halfway through starts again.

### A program that starts another

- A program can ask Access to have another program started, and
  Supervisor starts it. Tools that start one another, as a build tool
  starts a compiler, have their place on xOS this way.
- A program started by another is a tool. A tool has no window and does not
  provide saving. It is handed its job as it starts, and gives its answer
  as it ends. It is connected to its starter while it runs, so that it can
  report as it goes.
- A program names in its `Info` folder the programs it may start. An
  administrator is asked when the program is installed, as one of the
  things in the system prompt at install.
- A program started by another counts with the one that started it: for
  the share of the processor, for memory and for parking. Activity shows
  it under that program.
- A tool is lent, for that one run, the files and folders its starter names
  from among those the starter holds. That is the one case in which what a
  program holds passes to another.
- A tool ends when the program that started it ends. Supervisor ends it.
  Several copies of a tool can run at once.
- A program can close a tool or a background service that it started
  itself, and nothing else. It asks Access, and Supervisor ends it.
- A program says in its own `Info` folder that it may be started as a tool,
  and by which programs, or by any. An administrator can add a tool to a
  program's list in Settings. Wherever one program names another, as a
  tool, a starter, a background service or an extension, what was agreed
  holds for that name and that signer together. A program that is only a
  tool is not listed in the launcher.
- A tool that reaches for a larger thing causes a system prompt at once,
  shown over its starter's window, and the prompt names both. Where the
  starter is a background service or a tool, or its window is not in front,
  the tool is refused, and the person is asked when they next bring that
  program to the front. In Settings a person can switch the asking off for
  a program. Its tools are then refused without a prompt.
- A program by another author cannot name one of xOS's own programs as a
  program to start.

### Installing, updating and removing

- Installing a program is putting its folder in `/Programs`. Removing a
  program is deleting that folder. Nothing is left behind.
- Everything that tells xOS a program is installed is in the program's
  own folder. Without the folder the program is not installed, however
  the folder came to be gone.
- Before a program is removed, the administrator is told which people
  have drafts or saves in it, and is asked to confirm. Filesystem tells
  Updates which people those are.
- Removing a program removes everything in it, saves included. Keeping them
  is the person's own responsibility: the person backs them up before the
  program is removed.
- When a program is removed:
  - a person's choice of default program that points at the program
    removed counts as no choice, and xOS asks the next time such a file
    is opened;
  - files of a subtype the program defined are kept, since they are the
    person's own. They show the subtype's name, and nothing opens them
    until a program that can is installed;
  - the snapshots taken before its updates are deleted. A backup a
    person made of it is kept;
  - its background services are removed with it.
- A program arrives as a single file, in a format of xOS's own. xOS unpacks
  it into `/Programs`. There is no store.
- Program files are expected to come as downloads from wherever each program
  is published. xOS has no repository of programs, and may never have one.
- A program and its background services arrive in one program file. They
  are installed, updated and removed as one.
- A program can have more than one background service. Each is named
  plainly in the system prompt shown at install.
- Only an administrator can install or remove a program.
- Everything asked at install is asked in one system prompt. Each thing
  asked for has a check box of its own, and the administrator gives one
  yes or no to the whole. What is left unchecked is not given.
- Updates does all the work around a program file: checking the
  signature, the checks made at install, comparing what programs offer
  and need, and asking what is asked at install, through Access. It also
  installs drivers, updates xOS, and updates Starter.
- Only Files and the Terminal can delete a folder in `/Programs`. Both do
  it through Updates, which gives the warning, deletes the folder, and
  has Filesystem delete the snapshots taken before the program's updates.
- A folder put into `/Programs` by hand has nothing in its
  `State/Access/` folder, so Access can tell that it was never
  approved. The first attempt to start it runs the same checks and system
  prompts as a program file, for an administrator.
- Only an administrator can put a folder into `/Programs`, and nothing
  but Updates changes the `Data` or `Info` of a program that is there.
  The launcher and search do not list a folder that has never been
  approved.
- Access's record names the folder it was made for, by the folder's ID. A
  copy of a program's folder is a new folder, so the record in it does not
  match, and the copy counts as never approved. A folder that is moved or
  renamed keeps its approval.
- Every program file is signed by its author. The first time a program is
  installed, trusting it is the administrator's judgment. After that, xOS
  refuses an update whose signature does not match the installed program's.
- An administrator can override that refusal, after being told of the
  mismatch. Everything the earlier program had been given is then
  dropped, since it may not be the same author's program any more. Each
  person's folder in the program's `State` stays closed to the new
  program until that person agrees.
- Updates refuses to install a program under the name of one already
  installed, unless it is an update to it. It refuses a program named
  like one of xOS's own parts.
- At a first install, the system prompt shows who signed the program and
  where the file came from.
- Updates reads nothing of a file it has fetched before the signature over
  the whole file has been checked. The fetching and the unpacking are done
  by a helper that holds nothing, started fresh for each file. What is
  fetched is held to a limit, and nothing is freed to make room for it.
- When an update's `Info` folder asks for more than the program asked for
  before, the new things are asked about afresh. An update never widens
  what was agreed without a system prompt.
- A program's `Info` folder says where its updates come from. xOS fetches
  the newer program file and replaces the program's `Data` and `Info`, and
  those of its background services. It never touches `State` or `Content`,
  so a person's settings, their saves and the saved state survive an
  update.
- Before a program is updated, a snapshot of that program is taken. It
  covers the `Data` and `Info` of the program and of its background
  services, and what they keep for each person in `State`: their settings,
  saves and saved state. It never covers drafts, `Content`, `Cache`, or the
  `Access` and `Logs` folders.
- Rolling a program back takes what it kept for each person back with
  it, to how it was before the update. Rolling back is for when something
  has broken.
- A snapshot is taken first of what the rollback is about to take back. It
  is kept until the program has been updated again and each person has been
  offered it back.
- Only an administrator rolls a program back. Updates tells each person at
  their next sign-in what was taken back, and offers it back once the
  program has been updated again. Drafts are never taken back.

### The executable file and the library

- A program's executable file, the file the processor actually runs, is in
  a form of xOS's own. It holds only what xOS uses: a short header, the
  pieces of the program, the places in it that hold an address, and the
  contents of the pieces.
- The kernel does not trust a program's file. It checks all of the file
  before it uses any of it.
- A program reaches the kernel through one library. There is one copy of
  it, in `/System/Data/Library`, shared by every program, and each
  program is joined to it when it starts. The parts of the library that
  never change are the very same memory in every program. Each program has
  a copy of its own of the parts that do.
- The library hands the program a list of what it offers. So far the list
  is: starting and ending threads, ending the program, waiting, taking
  memory and giving it back, a heap, lending memory, the named system services'
  calls, and these for messages:

  ```
  Send Message    sends a message on a connection. If the connection is
                  full the library holds it and sends it when there is
                  room.
  Ask             sends a question, and gives its answer back when it
                  arrives, without stopping
  Answer          answers a question (a system service's side)
  Next News       gives the next thing to arrive: a message, a connection
                  made, or one removed
  ```

- The library gives a program memory in pieces of any size, from a heap
  whose code is written new. Programs use Rust's own growable lists and
  text.
- A program may rely only on what the library offers. Everything beneath
  the library is xOS's own business and can change with any update: the
  kernel's calls, and the messages that pass between programs and
  system services.
- What the library offers does not change while xOS is running. Between
  updates xOS makes its best attempt to keep it, and promises nothing.
- Every program says which version of the SDK it was built with. That
  is kept as a record. Whether a program can run is worked out from what
  it needs and what is offered, as set out next.
- A program's `Info` folder holds two lists. One names what the program
  offers for others to use. The other names what the program needs, and
  from whom: from xOS's library, or from another program.
- Each thing on a list has a name and a whole number. The number goes up
  when the thing changes in a way that breaks what relied on it. A
  program can go on offering an earlier number beside the new one.
- A need is met where the name and the number are both offered.
- The list of what a program needs is written by the SDK when the program
  is built. xOS hands a program only what that list names.
- The list of what a program offers is written by its developer.
- xOS compares the lists when a program is installed, before any update
  to a program or to xOS, and after xOS is rolled back.
- Before an update that would leave some program's needs unmet, xOS tells
  the administrator which programs will stop working, and with what.
- A program whose needs are not met is not started. Updates does the
  comparing and marks the program. Access then refuses to have it started,
  says what is missing, and, to an administrator, offers to roll the
  program back to its own snapshot. Updates sees to that, and Filesystem
  does the rolling back.
- The library's own file is in the same form as a program's.
- When a program's `main` comes back, the whole program ends, its other
  threads with it.

### What xOS requires of a program

Every program is built with the SDK or is one of xOS's own, so xOS can ask
things of a program and refuse one that does not provide them. What is
asked about saving and about the interface is asked of the programs a
person uses. It is not asked of drivers and system services, and saving is
not asked of background services.

- A program provides saving, so that it can be parked: see
  [How a program is parked](#how-a-program-is-parked). Without it the
  program does not build.
- A program can be ended at any moment. Shutting down, signing out and
  updating are then never held up by a program.
- Every button, and every other part of an interface a person can act on,
  has a name. Without one the program does not build. The screen reader
  then works in every program.
- No words that a person sees are written into a program's code. Where
  they are, the program does not build. Another language can then be added
  to any program without changing it.
- A program answers the system promptly. xOS can then tell when a program
  has hung, and offer to close it.
- A program gives back memory it can rebuild when Resources asks for it,
  so that parking is needed less often.
- A program can read what an older version of itself saved, or says that
  it cannot, and is then given only what was open.
- A program says in its `Info` folder which of xOS's features it supports
  beyond those required of every program, such as resuming work that was
  halfway through, or reading what an older version of itself saved. xOS
  holds a program to what it says, and Settings shows it.
- A program has no settings inside it. All settings live in Settings. This
  is a rule for developers, and what xOS's own programs do.
- A setting is something a person chooses once and it stays, such as
  which folder downloads go to. Something a person adjusts as part of
  what they are doing, such as the size of a brush or the zoom of a
  document, is a control, and stays in the program.
- What a control was last set to, such as word wrap or the size of a
  window, is the program's own to remember. It is not a setting. The
  program keeps it in `Saves`.
- Settings can be opened from inside any program. It then opens small, on
  that program's page, over the program. Over a program that fills the
  screen, such as a game, the program shows through. A program can show a
  control that opens Settings at one named setting. A setting is changed in
  Settings and nowhere else.
- A setting that needs the program's own code, such as signing in to a
  mail account or choosing a controller's buttons, is done by the program
  while Settings is open over it. Settings draws it, from a description
  the program hands over. Opened on its own, Settings shows such
  a setting with a button that opens the program with Settings over it.
- A program describes its settings as data in its `Info` folder, as it
  describes its interface. Settings shows them. Each person's choices are
  kept in their folder inside the program's `State`.
- A setting can be a fixed choice, a list the program fills, a folder, a
  text or a number. What needs the program's own code, such as its
  accounts, the program keeps in `Saves`. A folder picked in Settings is
  given to the program, and the 30 days do not run for it.
- A program runs only when it is actually needed, and takes up only the
  resources that what it is doing needs. It gives back what it is not
  using. With nothing to do it is suspended, and has none of the
  processor. Memory it does not need is freed.

How a program is held to these:

- Whether a program builds is checked by its developer's own build.
  Keeping to the requirements is the developer's responsibility. xOS does
  not rely on that alone. It holds a program to them in three ways.
- First, a requirement is enforced by the part of xOS that does the work,
  while the program runs:
  - The library does not draw a part of an interface that has no name.
  - The library draws a program's fixed words only from the program's
    language files. Words that are content, such as a file's name, are
    passed as content.
  - The library does the saving. When a program is reopened, the library
    compares what the program reopened with the list of what was open.
- The library runs inside the program. Its checks on drawing and on
  saving therefore sit where a program built to get round them can reach
  them. They hold an honest program to the rule. The check at install
  does not depend on the program.
- Second, xOS records what a program does. Supervisor records each crash.
  Display records a program that has stopped answering. Resources records
  whether a program gave back memory when asked. Logging keeps this for
  each program, and works out from it whether the program is verified.
  Settings shows it. The library's record of whether a program came back
  from being parked as it was is kept as well, and does not count.
- Third, when a program is installed, xOS checks what the program file
  itself shows, such as that every part of its interface has a name, and
  that what it needs is offered. A program that fails is refused.
- These are about how well a program is made. What keeps a program from
  doing harm is its capabilities, which hold however it was built.
- A program is verified when it has kept to the requirements on this
  computer. That is worked out from the record of what it has done. Until
  then it is unverified.
- Nobody hands the verified mark out and nothing is paid for it, so there
  is no key to steal.
- A place is kept in the program file for a signed mark, in case checks
  run somewhere else are added later.
- Every program starts unverified. It is verified once it has gone a set
  time in use with no failure. On a new installation that time is seven
  different days on which the program was used. Settings can change it.
- The mark is kept for the whole computer and not for each person. The
  days counted are days on which anyone used the program.
- The mark rests only on what xOS sees from outside the program:
  Supervisor's record of crashes, Display's of a program that stopped
  answering, and Resources' of memory given back. A program that fails to
  come back from being parked loses the mark. The library's own record of
  whether a program came back as it was is kept, and does not count.
- Whether a program is verified shows on its page in Settings and in
  Activity. It is not shown in the launcher.
- An unverified program is not held back in any way. When a person starts
  one, a notification tells them that it is unverified. Settings can switch
  that notification off. Access sends it, since Access has the program
  started.
- A failure takes the mark away. An update signed by the same author keeps
  the mark, so the notification is shown only for programs that are new to
  the computer.
- A program that does not answer promptly, or does not give back memory,
  is recorded and loses the verified mark. Nothing more is done to it,
  beyond the offer to close a program that has stopped answering.
- xOS does not judge whether a program runs only when it is needed. It
  shows it and limits it: Activity shows what each program uses while the
  person is not using it, and the kernel holds everything not in use to one
  tenth of the processor while the program in use wants more than is left.

### Software written for other systems

- Running software written for other systems is the job of a compatibility
  program. It is an ordinary program of its own, as Wine is on Linux. It
  is not part of xOS itself.
- The compatibility program for Windows programs is built on Wine itself,
  brought over to xOS, in the same way the browser is built on an existing
  engine.
- The Wine-based compatibility program is a separate project, to be done
  later. It is not part of the core of xOS and does not ship with it.
- Only programs made for xOS get the full set of xOS's features. For a
  program inside the compatibility program, running at all is the whole of
  the promise.
- The compatibility program's own window and controls are an ordinary
  xOS interface, and follow the same requirements as any program's.

### Printing

- Printing is done by a separate program. The person opens it and picks the
  file to print there, with the same window for picking a file as anywhere
  else. Other programs do not print.
- xOS does not ship with a printing program.

## Built-in programs

xOS ships with these programs. They live in `/Programs` like any other:

```
/Programs/
    Files/          the file manager
    Settings/       the settings program
    Terminal/       the terminal
    Converter/      the conversion program
    Text Editor/    a plain text editor
    Browser/        the web browser
    Activity/       what is running, and how much each device is being used
    Backup/         makes backups and brings things back from them
    Logs/           shows the records of what xOS and its programs have done
    Debugger/       records every step of a program, or pauses it to look
                    inside
```

- xOS is also to have an IDE among the built-in programs: one program
  for writing, building and trying programs for xOS. It is named IDE, and
  comes after the stages of the build plan:

  ```
  /Programs/IDE/
  ```

### Activity

- Activity has one tab that shows what is running, and marks which are
  background services and which programs are parked.
- Activity has a tab for the drivers and system services, as the Task
  Manager in Windows has one for services: what each is and whether it
  is running. An administrator can step in there by hand, to start, stop
  or restart one. Activity only asks. Supervisor does it.
- Every driver and system service can be restarted from there. Stop is refused
  for the system services xOS cannot run without: Supervisor, Access,
  Filesystem, Display, Accounts, Resources and Logging.
- Activity has one tab that watches resources. It lists every device:
  the processor, the graphics card, the memory, the drives and so on. It
  draws how much of each is in use as graphs over time, and each drive
  has graphs of its own there like the rest.
- Activity is also where a person can park or close a program by hand.
- Activity and the Terminal ask Resources to park a program and
  Supervisor to close one. A person can do either to their own programs.
  Only an administrator can touch a driver or a system service.

### Web browser

- xOS has a web browser.
- The browser is built on an existing engine, not written new. The engine
  is Blink, the one in Chromium, because it is what nearly all of the web
  is made to work with.
- The browser blocks advertisements. This is a requirement.
- Blink expects a conventional system underneath it. The layer it stands
  on is written for xOS and lives inside the Browser program. xOS itself
  is not bent to fit.
- The engine keeps each web page walled off, so that a page that breaks
  the engine holds almost nothing. On xOS the walled-off parts are
  background services of the Browser. Each holds only what its own
  `Info` folder lists.
- The browser can download videos. A downloaded video is a file that
  arrived over the network, so it goes through Converter, and the setting
  that converts files as they arrive applies to it.

## Interface

### Presentation

- A program's whole interface is represented as data. The program describes
  every part of it, and the library draws all of it.
- The library is xOS's own, one copy shared by every program. Because it
  does the drawing, every program follows the design language without
  effort, and an update to xOS changes how everything looks at once.
- Display does not draw a program's interface. It keeps the windows and
  puts on the screen what each program's library drew. It draws only what
  is xOS's own: system prompts, the window for picking a file,
  privileged controls, notifications and the sign-in screen.
- Display draws every window's frame and its four buttons, with the
  program's real name, and takes the clicks on them. A program that has
  hung can still be moved, parked and closed.
- Display hands the library what it needs in order to draw: the person's
  light or dark and accent colour, larger text and high contrast, the
  language, the time zone, and the rules of the environment the person
  has chosen.
- Search draws its own panel with the library, as Settings draws itself
  over a program. Display puts each on top.
- A program fills the screen only when the person acts to let it: by
  the button on its frame, or by a privileged control.
- Only the person brings a window to the front or moves it. A program
  can ask for attention, and can send a notification.
- xOS's own programs are marked as such wherever a program is named: in
  the launcher, in search and in a system prompt.
- Display holds controllers and whatever else a person steers with, as
  it holds the keyboard and the mouse.
- A program that has to draw for itself, such as a game, a video player or
  an image editor, is given a blank area to draw in.

### The two environments

- xOS has no modes. The desktop is the work of an environment: a system
  service of its own, in `/System`, apart from Display.
- xOS has two environments, each named after the thing that defines it:
  - Taskbar, which works like Windows, with a taskbar along the bottom
    that holds the launcher, and each program's menus inside its own
    window;
  - Dock, which works like macOS, with a single menu bar along the top
    shared by all programs, and a dock along the bottom.

  ```
  /System/Data/Services/Taskbar/
  /System/Data/Services/Dock/
  ```

- An environment provides the taskbar, or the dock and the menu bar, and
  with them the launcher, the system tray, the notification pane and the
  power menu. Display still shows each notification as it arrives.
- Where there is a menu bar, the environment provides the bar, and a
  program's menus are shown in it.
- Supervisor tells the environment which background services are
  running, for the system tray.
- In Taskbar the system tray sits at the right-hand end of the taskbar.
  In Dock it sits at the right-hand end of the menu bar.
- In Taskbar the taskbar is three islands: the launcher on the left, the
  programs in the centre and the system tray on the right.
- In Dock the menu bar is three islands: the name and the menus of the
  program in front on the left, the time and the date in the centre, and
  the system tray on the right.
- In Dock the dock is one island in the centre of the bottom edge, with
  the launcher first and the programs after it.
- Only the environment a person has chosen runs. Accounts holds the
  choice. Supervisor starts that environment when the person signs in,
  and swaps it when the choice is changed.
- Which environment a person uses is their own setting. It can be
  switched without signing out.
- The first person of a new installation starts with Taskbar. A person
  added later starts with the environment of the administrator who added
  them.
- Display keeps the windows, the keyboard and the mouse, the clipboard,
  notifications and system prompts.
- Whether a program's menus sit inside its window or in a bar along the
  top is settled when the library draws that program. Each environment
  states such rules in its `Info` folder, and the library follows the
  environment the person has chosen.
- The two environments differ only where they obviously have to.
  Everything else is the same in both. A window's buttons are on the
  right in both.
- An environment is a system service, so Supervisor restarts one that
  crashes, as it restarts any system service. The windows stay up meanwhile.

### Look

- The design language is xOS's own: dark, modern, sleek and transparent.
- What xOS draws is made of dark glass, which the picture behind it shows
  through.
- The desktop is made of islands: separate pieces of glass with rounded
  corners, which float clear of the edge of the screen, with the wallpaper
  showing between them.
- The accent colour is drawn as a slight gradient, in a deep shade of the
  colour over the dark glass, and not as a flat fill. On the selected item
  in Files it grows stronger towards the right.
- The typeface is Inter: simple, clean, minimal and modern, and free to
  ship.
- The icons are Microsoft's Fluent icon set, which is published as open
  source.
- Each person chooses light or dark, and an accent colour. Because the
  library draws every interface, the change reaches every program at once.

![A mockup of the Taskbar environment](Pictures/Taskbar%20Mockup.png)

![A mockup of the Dock environment](Pictures/Dock%20Mockup.png)

The two pictures are mockups, drawn to settle the look. They are not
pictures of xOS running. Only what this outline says in words is decided.
The wallpaper, the icons, the launcher's mark, the order of its list and
which programs are favourites are stand-ins.

### Launcher

- The launcher lists the installed programs by scanning `/Programs` for
  each program's `Info` folder. There is no separate set of launcher
  entries to keep in step with what is installed.
- The environments and search find out what is installed in the same
  way, by scanning `/Programs`.
- The launcher shows the programs as a list, each with its icon and its
  name. Each person can choose in Settings to have them shown as a grid.
- The launcher is taller than it is wide, and stays one size. A list too
  long for it scrolls.
- A person can make a program a favourite. The favourites are shown
  inside the launcher, to the right of the list and above the power
  button, in a box with a slight gradient of the accent colour, which
  grows stronger towards the bottom. They fill the box from the bottom
  up.
- Along the bottom of the launcher are the person's name, then Files,
  Settings and Activity, and the power button last.

### Search

- xOS has one search that covers the whole system: programs, files and
  settings.
- It opens with the Meta key and Space, and is drawn over whatever is on
  the screen, with the screen showing through it.
- Searching files looks at their names, their metadata and what is inside
  them. Because type is metadata, a search for all pictures is a question
  about type, not about how a name ends.
- What is inside a file is searched where the file's type makes that
  sensible.
- Where a format belongs to one program, that program says in its `Info`
  folder where the words sit in the format, as a table. Search reads the
  file by the table. No code of the program's runs for it, and nothing
  runs in the background. A format too involved for a table is not
  searched inside.
- Search covers every file on the system that the person is allowed to
  see, and nothing they are not.
- With nothing to narrow it, a search looks at names, metadata and what is
  inside files all at once. The results are grouped: programs, settings,
  files found by name, and files found by what is inside them.
- A search can be narrowed with filters: by what is inside files, by type
  and by the rest of the metadata. Filters can be set in Settings, or
  typed into the search itself.
- A filter typed into the search is a word followed by a colon, such as
  `Files:`. The colon is how search knows it is a filter. Capital letters
  do not matter in one.
- The filters are:

  ```
  Programs:    only programs
  Settings:    only settings
  Files:       only files
  Type:        files of one kind, as in  Type: Image  or  Type: PNG
  Inside:      files with these words inside them
  Changed:     files by when they were last changed
  Created:     files by when they were made
  All Users:   for an administrator, every person's files and not only
               their own
  ```

- `Changed:` and `Created:` take plain words or a date:

  ```
  Changed: Today
  Changed: Yesterday
  Changed: This Week
  Changed: This Month
  Changed: This Year
  Changed: 29-11-2026
  Changed: Before 29-11-2026
  Changed: After 29-11-2026
  ```

- `Type:` takes a type or a subtype. `Type: Image` finds every image, and
  `Type: PNG` finds only those in that one format.
- Search does not cover what is on the screen, so a program owes it
  nothing for an area it draws for itself.
- Searching is the work of a system service of its own, Search:

  ```
  /System/Data/Services/Search/
  ```

- Search reads inside files through a helper that holds nothing and is
  given one file at a time. A fresh helper is started for each job.
  Search may hand one helper several files of the same person in a row.
- Search makes its list of programs and settings by a fresh scan each time
  Search starts, and keeps it in memory and not on the drive. Filesystem
  tells Search when `/Programs` changes.
- To search inside files quickly, Search keeps a list of what is in them.
  Each person's part of that list is kept under that person's lock, as
  their files are.

### Power menu

- The power menu has six choices: Lock, Sign Out, Sleep, Hibernate,
  Restart and Shut Down. The environment shows it.
- Sleep keeps everything in memory on low power, and wakes at once.
- Hibernate parks every open program and then powers off.
- Accounts owns the session: signing in and out, Lock, and locking after
  the set time.
- Supervisor carries out Restart, Shut Down and Sleep, and powers off
  after Hibernate. It starts everything, so it stops everything, in
  order, and leaves the mark of a proper shutdown. Before Sleep, Accounts
  locks.
- Supervisor drives Hibernate and Sleep in order. It asks Resources to park
  for Hibernate, and Accounts to lock before Sleep.
- What starts when a person signs in goes through the one door: Accounts
  tells Access who signed in, Access works out what starts, and Access
  asks Supervisor. After Hibernate, Resources has the list of what it
  parked, and asks Access the same way.
- The sign-in screen shown once xOS is running, after a person has signed
  out, is decided by Accounts and drawn by Display, with the Meta key and
  P before the password.
- Resources does the parking for Hibernate, and for a window's Park
  button.

### Locking

- Lock covers the screen and asks for the person's password before
  showing it again. xOS locks by itself after a time the person sets in
  Settings.
- xOS does not lock by itself while a controller is in use or the program
  in front is playing sound or filling the screen. Settings can switch that
  off for a program. Sound from a program that is not in front does not
  hold off the lock, and goes on playing behind the locked screen. Sound
  from the program in front goes on too, once the screen is locked.
- The Meta key and L always lock the screen, at once, whatever is holding
  the lock off.
- While the screen is locked, nothing draws but the locked screen.
  Display tells the environment and every program that they cannot be
  seen, and they stop drawing. Programs go on running.
- While the screen is locked, the only keys that do anything are the Meta
  key and P, and Control, Alt and Delete.
- While the screen is locked no program receives anything from the
  keyboard, the mouse or a controller. A device connected meanwhile is
  given no driver until the screen is unlocked, all but a keyboard and a
  mouse.
- Recording stops when the screen is locked, unless the person has allowed
  that program to go on.
- While the screen is locked, a notification shows that it arrived and
  not what it says. Settings can change that.
- Waking from Sleep asks for the password.

### Clipboard

- Display handles the clipboard. Copying hands the thing to Display, and
  Display hands it to a program only at the moment the person pastes into
  it.
- Pasting is done with Control and V, which Display catches, or with a
  Paste control, which Display draws.
- Display keeps a history of what was copied. It opens with the Meta key
  and V.
- A new installation keeps the last 25 things copied. The history is
  kept in memory and is not written to the drive. How many are kept can
  be changed in Settings, and the history can be set to clear sooner.
- The history is always cleared when the person signs out.
- Display takes a copy only from the program in front, just after the
  person acted there.
- Display shows briefly which program pasted, at every paste. Settings can
  switch that off.
- A program can mark something it copies as not for the history, as a
  program that holds passwords would.

### Keyboard shortcuts

- The first keyboard shortcuts are:

  ```
  Meta              opens the launcher
  Meta + Space      search
  Meta + V          the history of the clipboard
  Meta + P          before a password is typed
  Meta + L          Lock
  Meta + T          the terminal, for an administrator
  Meta + Tab        switches between open programs
  Meta + D          shows the desktop
  Meta + Q          closes the window in front
  Meta + Up         maximise
  Meta + Down       minimise

  Control + Alt + Delete    restarts Display, when it has stopped
                            answering
  ```

- Control, Alt and Delete together are the one combination that does not
  go through Display. The keyboard's driver hands it straight to
  Supervisor.
- Copy, cut, paste, undo and save stay on Control with C, X, V, Z and S.
- Display catches every shortcut, since it holds the keyboard, and passes
  each on to the part it is for.

### Notifications

- A notification dismisses itself into the notification pane after a short
  while.
- No notification has to be dealt with by hand. A notification tells a
  person something and never needs an answer.
- Display puts the real name of the program that sent it on every
  notification.
- A program's notification uses one of xOS's own sounds.
- A click on a notification brings the program that sent it to the front,
  at the thing the notification was about. A click on a background
  service's notification opens its program.
- Notifications are shown by Display. Each is sent by the part that did the
  thing:
  - Supervisor, when a driver or a system service was restarted, or a program
    crashed;
  - Resources, when a program was parked, or memory is full;
  - Updates, when an update is there to install, when an update would
    stop a program working, and when a recovery drive is out of date;
  - Backup, for the steps of a snapshot going to another drive;
  - Access, when a person starts an unverified program;
  - Filesystem, when an administrator has reached into what is a
    person's, at that person's next sign-in.
- Where a person is to be told of something at their next sign-in, the part
  that did it tells them: Accounts for a sign-out from the locked screen
  and for a new password, Access for the Debugger's switch, Filesystem for
  a reach and for the recovery key having opened the drive, and Updates for
  a driver installed or replaced and for a program rolled back.

### System prompts

- Where xOS needs an answer from a person, it shows a system prompt: the
  system prompting the person for input. Wherever these documents say
  that xOS asks a person something, a system prompt is meant.
- Two things are not system prompts, because they come before Display
  is running or without it: Starter's sign-in screen and Repair's
  choices.
- Every confirmation is a system prompt, decided by Access. The part that
  needs one asks Access.
- Inside a system prompt, a program's own words are set apart and marked
  as the program's. A signer's name is shown as a claim that xOS has not
  checked.
- The screen that the Meta key and P bring up names the program and what
  is being approved.
- A system prompt appears only when something the person did needs a
  decision from them, such as the first use of the camera, which program
  opens a file, or an administrator's confirmation.
- Three parts share the work. Access decides what is asked. Display draws
  every system prompt, and catches the Meta key and P, since it holds
  the keyboard. Accounts checks a password: at signing in once xOS is
  running, at Lock, on waking from Sleep, and where an administrator
  confirms.

### Terminal

- xOS has a terminal.
- The Terminal reaches as deep into the system as possible, and gives
  whoever uses it all the power there is.
- Only administrators can use the Terminal. Access refuses to start it for
  anyone else.
- A command is named after what it does, wherever that is possible. Nobody
  should have to look up what a command's name means.
- A command is an action followed by the thing it acts on: `List Files`,
  `List Programs`, `Install Program`, `Park Program`. A person should be
  able to guess a command they have never used.
- Capital letters do not matter in a command. `list files`, `List Files`
  and `LIST FILES` are the same command. Documents write commands in Pascal
  case with the words apart: `List Files`.
- A path that has spaces in it is typed inside quotes.
- A path that ends in `/` names a folder. A path that does not names a
  file. The path itself says which it is, so the command does not have to:

  ```
  Copy Item "/Programs/This Program/" To "/Programs/Over Here/"
  ```

- The first set of commands is as follows. `End Program` here is the
  command. The kernel's call of the same name is a different thing.

  ```
  List Files       Copy Item          Move Item         Delete Item
  Make Folder      Show File          Find Files

  List Programs    Install Program    Remove Program
  Start Program    End Program        Park Program

  List Services    Start Service      Stop Service      Restart Service

  List Users       Add User           Remove User

  Show Records     Show Activity

  Lock             Sign Out           Sleep             Hibernate
  Restart          Shut Down
  ```

- `Copy Item`, `Move Item` and `Delete Item` take a path, and the path says
  whether the item is a file or a folder.
- `Lock`, `Sign Out`, `Sleep`, `Hibernate`, `Restart` and `Shut Down` name
  no thing. They are the one exception to the rule, and use the words on
  the power menu.
- Text pasted into the Terminal is shown, and waits for Enter before it
  runs.
- A script is a text file of the Terminal's commands, and the Terminal runs
  it. It is shown and confirmed before it runs.
- An administrator can set a script or a tool to run at a set time, in
  Settings.
- The Terminal cannot write in a folder that only Access or Logging
  writes, and cannot be given the recovery key.
- The Terminal can start an installed tool as a command. It is a named
  exception, as the Debugger is.
- Nothing moves, renames, copies or deletes a person's folder in `/Users`,
  in `Deleted`, in `/System/State` or in a program's `State`, other than
  Accounts with the person, Updates with the program, and the Terminal,
  which is a named exception here too.
- The Terminal's moving, copying or deleting of a person's folder is
  recorded as a reach. A program is given a person's folder in its `State`
  only where the folder was made for that program.

### Interface language

- xOS is in English first.
- The groundwork for other languages is laid from the start. The words a
  person sees are kept apart from a program's code, so that another
  language can be added later without changing the program.

### Accessibility

- Accessibility is built in at the level of the system. Because programs
  describe their interfaces as data, the system knows every button and
  label in every program.
- A screen reader, larger text and high contrast therefore work wherever
  the library draws the interface. A program has only to name its parts.
  The library draws larger text and high contrast. The screen reader is
  Display's, and the library hands Display the names of what is on the
  screen.
- The screen reader speaks a program's name before anything of that
  program's. It announces xOS's own system prompts and privileged
  controls with a sound no program can make.
- What a program draws for itself, xOS cannot read. Keeping the words
  a person sees there out of the program's code is that program's own
  business, and xOS does not hold it to that.
- A program that draws an area for itself, as a game or the browser does,
  hands Display the names of whatever a person can act on in that area.
  It hands over the text in that area as well, and how the text is laid
  out, as data, so that the screen reader can read it.
  An area with no names is announced by the screen reader as one it
  cannot read, and that goes in the program's record.

## Logging, tracing and debugging

- Logging, tracing and debugging are first class in xOS. They are a native
  part of the system, built in from the start and not added on afterwards.
- The system is aware of everything that goes on in it, or at least has it
  written down somewhere.
- Logging, tracing and debugging are for anyone who uses xOS. They are of
  most use to developers and to the people working on xOS itself.
- The collecting and the saving are the work of a separate program of its
  own, so that the kernel stays small.
- That program is a system service, Logging. It collects the records and saves
  them, and it runs the whole time xOS is on.
- Where the kernel, or the passing of messages, needs a small addition to
  make this possible, the addition is allowed.
- The kernel keeps its own records in a small buffer of fixed size, and
  Logging empties it. The buffer holds what the kernel records before
  Logging has started.
- Until there is a filesystem, Logging holds its records in memory. Until
  there is a desktop, the kernel goes on writing its own lines on the
  screen, and the tests read them there.
- A person reads the records in a program of its own, Logs, which ships
  with xOS:

  ```
  /System/Data/Services/Logging/    collects and saves the records
  /Programs/Logs/                   the window a person opens to read them
  ```

- The notable things are always written down: every start, stop and
  crash, every capability given or refused, every error, and whatever each
  part chooses to record.
- The notable things about a program are written down without the program
  asking, each by the part that does the thing:
  - Supervisor records that a program started, ended or crashed, since
    the kernel tells it;
  - Access records each capability given or refused;
  - Updates records that a program was installed, updated or removed.
- A program can add records of its own, through the library. That is all
  the library records for a program, besides whether it came back from
  being parked as it was.
- The records reach Logging through a capability every program starts
  with, which lets it send records and nothing more.
- A person sees the records of their own programs, and the record of any
  administrator's reach into what is theirs. An administrator sees every
  record, the system's included.
- Records are kept with what they belong to:

  ```
  /Programs/Example Program/State/User1/Logs/    that person's records
                                                 for that program
  /Programs/Example Program/State/Logs/          the program's record
                                                 for the whole computer
  /System/State/User1/Logs/                      the system's records
                                                 about that person
  /System/State/Computer/Logs/                   the records of the
                                                 kernel, the drivers and
                                                 the services
  ```

- A person's records for a program are therefore under that person's
  lock, and go when the program or the person is removed. Nothing is left
  behind.
- A program's own records go with the program when it is removed. The
  system's records keep that the program was installed, each time it
  crashed, and that it was removed. They are in
  `/System/State/Computer/Logs/`, and are not touched by the removal.
- Logs can save a program's records as a file, for a person to send to
  the program's developer.
- Settings holds a limit on how long records are kept. A new
  installation keeps them for 30 days.

### Debugger

- xOS ships with a debugger, a program of its own:

  ```
  /Programs/Debugger/
  ```

- Recording every single step is an option, not the rule. The Debugger
  switches it on, for one program at a time.
- The Debugger can also pause a program and look inside it.
- Both mean one program watching another. The Debugger is one of the three
  cases in which xOS itself connects one program to another.
- Only administrators can use the Debugger. Access refuses to start it
  for anyone else.
- The Debugger is not pointed at a system service unless an
  administrator has set a switch in Settings that allows it. The switch
  covers drivers as well as system services. Every person is told at their next
  sign-in that the switch has been on since they last signed in, even
  where it is off again. It is there for the people working on xOS
  itself.
- An administrator is asked each time the Debugger is pointed at a
  program. The Debugger ships with the capability to be a debugger. The
  reach into one program is given afresh each time.

## Installing xOS

- xOS takes the whole of the drive it is installed on. It does not share a
  drive with another system.
- It takes only the drive that is picked. The installer writes nothing to
  any other drive in the computer, so a system on another drive is left
  exactly as it was.
- The installer starts from a USB drive. It is a program on Recovery's
  desktop, and is found only there:

  ```
  /Programs/Installer/
  ```

- The installer asks for four things: which drive to install on, a name and
  a password for the first person, the keyboard layout, and a passphrase to
  lock the recovery key with, which the administrator can decline. The
  first person is an administrator.
- The installer asks Recovery's own system services to do the work. Filesystem
  lays out the drive and makes the recovery key, Accounts makes the first
  person, and Updates puts xOS on the drive.
- Filesystem writes the recovery key to the USB drive the installer was
  started from: see [Recovery](#recovery).
- In a computer with no security chip, the installer warns of it once,
  before anything is written.

## Updating xOS

- xOS is updated the same way as a program: by a single file, downloaded
  from wherever xOS is published.
- xOS looks for updates by itself, to xOS and to each program, and tells
  an administrator. Nothing is installed until an administrator says so.
- The built-in programs are a core part of xOS. They are always updated
  together with the rest of xOS, and never on their own.
- The Browser is the one exception. Its engine needs fixes far more often
  than xOS does, so it is updated on its own, as a program is. It is
  still signed with xOS's key.
- A snapshot of the system is taken first, as described under
  [Snapshots](#snapshots).
- An update to xOS is all or nothing. The new xOS is put whole beside the
  old one, and the switch is one write at the restart.
- A new update waits until the one before it has been seen to work.
- An update to xOS, and a program file, carry a version number inside
  what is signed. Updates refuses one that is not newer than what is
  installed. Going back to an older version is done by rolling back,
  which only an administrator can do.
- Everything a part of xOS keeps on the drive in a form of its own
  carries a number for that form. An update that changes a form goes on
  writing the earlier one until xOS has run on the update with no failure
  on seven different days, which is the test a program meets to be
  verified. Only then does it convert what is kept. Settings can change
  the number of days. A rollback before then never leaves older code
  reading a newer form.
- A failure of xOS, for those days, is a start that did not reach the
  desktop, the kernel's last-resort screen, or a crash of one of xOS's own
  parts that a restart did not cure. A crash that a restart cured is not
  one, and neither is a power cut. A failure starts the count again.
- Installing the next update before the days are up makes the earlier
  update final, and its forms are converted then. The administrator is
  warned first.
- Converting the forms is the point of no return for an update. The lowest
  version of xOS that may be started rises then, and Updates has Filesystem
  write it. From then on Repair starts from the current `/System`, and
  going back to the earlier xOS is done only from Recovery.
- A driver installed later sits in `/Programs`, outside what xOS signs,
  replaces and snapshots, so that an update to xOS does not drop it. The
  Browser, which is updated on its own, has a list and a lowest version of
  its own.
- Logging counts the days an update has run with no failure, Updates gives
  the word, and each part converts its own forms.
- What is under a person's lock is converted with the rest. An
  administrator's key opens it for that, the next time an administrator is
  signed in once the days are up. It is recorded as a reach, and each
  person is told.
- Rolling back further than the last update is done only from Recovery,
  which warns that what has been kept since may be in a newer form.
- xOS has a second key, kept offline, whose only job is to name the key
  that signs. Where the signing key is lost or copied, the second key
  names a new one, and no computer has to be installed again.
- Each naming of a new signing key carries a number that only goes up, so
  that an older naming cannot be used again.
- Nothing is asked about parked programs before an update, to xOS or to
  one program. What a parked program saved is not disturbed by an update.
- A restart for an update is treated like Hibernate. Everything open is
  parked first and brought back afterwards, so an update never costs a
  person their place. Updates asks Resources to park. Resources keeps
  the list and asks Access to reopen, as after Hibernate.
- A program that is updated while it is open is parked, updated and
  reopened in the same way. A program is never updated while it runs.
- Updates only ever asks Resources to park a program. It asks Supervisor
  to end one only when the program is being removed.

### Replacing Starter

- A new Starter is written beside the current one, under a second name,
  and checked. The switch from one to the other is one small write, to
  the firmware's list of what to start, so a power cut never leaves a
  damaged Starter as the only one. Updates does both.
- The earlier Starter stays as the fallback, so that a rollback has one
  that matches. It is small.
- Updates also keeps a copy of Starter where every UEFI looks when its
  own list of what to start is empty, so that xOS still starts after the
  firmware has forgotten the list:

  ```
  EFI/BOOT/BOOTX64.EFI
  ```

## Repair

- When xOS fails to start twice in a row after a person has signed in at
  Starter, a small system service, Repair, starts in its place. One
  failed start is simply tried again, since a power cut during a start is
  not a fault. Repair checks whether the person signing in is an
  administrator, and then offers a few choices. One of them is to roll
  back the update that broke the system, and restart.
- Settings can change how many failed starts in a row bring Repair up.
- A person who is not an administrator is told that xOS could not start,
  and can try starting again or shut down. Rolling back needs an
  administrator. Starter does not do it, since Starter never writes.
- Repair's choices for an administrator are to roll back and restart, to
  start without the drivers that were installed after xOS was, to try
  starting again, and to shut down.
- The choice to start without the later drivers is carried to Supervisor in
  the kernel's note.
- xOS knows that it could not start by a note the kernel leaves in the
  firmware's small storage as it starts. The note is cleared once the
  desktop is up. Where Starter finds the note still there at the next
  start, the start before failed. The note counts how many starts in a
  row have failed.
- Supervisor tells the kernel that the desktop is up, once the
  environment has started, and the kernel clears the note.
- A key held down at Starter starts Repair as well.
- Starter starts Repair from the snapshot taken before the update, which
  the update cannot have broken. Where there is no snapshot at all, as on a
  new installation, or once an update's forms have been converted, Repair
  starts from the current `/System`.
- Repair is built into xOS and is not Recovery. It is much smaller, and
  does only this. It is a system service, in `/System/Data`, because that
  is what the snapshot from before an update covers:

  ```
  /System/Data/Services/Repair/
  ```

- Repair is crude on purpose, a last resort. It draws its choices
  itself, in the letters the kernel uses as a last resort, and does not
  use Display. Nothing more is kept beside Starter for its sake.
- Repair says plainly which xOS it is running, the earlier one or the
  current one.

## Recovery

- Recovering is done from Recovery, started from a USB drive. Recovery is
  a full copy of xOS with a usable desktop, in the way a Linux USB drive
  can be started into a whole working system.
- Without the recovery key, Recovery is a working desktop with nobody
  signed in. The computer's own drive stays locked and out of reach.
- With nobody signed in, Recovery runs a session that belongs to no person,
  in Taskbar. It counts as an administrator's only once the recovery key
  has opened the drive. When the key is asked for, that session is started
  afresh: Accounts closes every program open in it, and what it set, copied
  or connected is thrown away.
- Recovery runs from memory, and keeps nothing when it is shut down.
- With the key, Recovery opens the drive, and a person can:
  - set new passwords;
  - roll back to a snapshot;
  - install xOS again while keeping their files;
  - restore from a backup.
- Recovery's own Filesystem opens the drive, once a system prompt has
  asked for the passphrase.
- The work is done in the same programs as on an installed xOS. Settings
  sets a new password, rolls back, and ties the drive to a new computer.
  Backup restores. The installer installs xOS again.
- Recovery is checked against xOS's signature when it is started, so an
  altered one does not run.
- Recovery writes a record on the drive when the recovery key opens it.
  Every person is told of it at their next sign-in.
- After the recovery key has opened a drive in a different computer, or in
  this one after its firmware changed, Recovery offers to tie the drive to
  that computer's security chip, where it has one, so that it starts there
  without the recovery drive.
- Recovering cannot be done from inside the installed xOS while it is
  running. The computer is started from the recovery drive.
- Only an administrator makes a recovery key, and recovering the system is
  an administrator's work. The key opens everything an administrator can
  open, every person's folder included.

### The recovery key

- Recovery and the key are kept apart. Recovery is an image that is the
  same for everyone, and anyone can download it. The recovery key is a
  small file, written onto the USB drive beside it. The key is what makes
  a recovery drive belong to one installation.
- The recovery key is tied to the installation of xOS, not to the
  computer. It opens the drive in any computer, so a computer that fails
  does not take what was on its drive with it. Whoever holds both the
  drive and the key can open the drive.
- xOS uses the key only from within Recovery. Nothing else in xOS accepts
  it.
- The recovery key is a file no program can ever be given. Access refuses
  to hand it over, even when a person picks it.
- The recovery key is never shown on the screen, and is never written to
  the drive xOS is installed on. It is made in memory and written
  straight to a USB drive, by xOS itself.
- xOS does not put the key anywhere but a USB drive. What is done with
  that drive afterwards is the administrator's to decide.
- The key is given on the USB drive, and in no other way. It is not typed
  in. This lets the key be as long as it needs to be.
- The key file is locked with a passphrase unless the administrator
  switches that off. The installer asks for it and Recovery asks for it
  again. Someone who finds the drive then has the file and not the key.
- Where the passphrase is switched off, the key passes through FAT
  Filesystem in the open on its way to the drive. That is the one exception
  to only Filesystem holding an open key.
- A recovery key is made only by the installation it opens. Filesystem
  makes the first one, at the installer's asking, and writes it to the
  USB drive the installer was started from. That drive is then the
  installation's recovery drive, and the installer says so plainly before
  it writes.
- Where that drive cannot be written to, the installation goes on, and
  Updates reminds the administrator to make a recovery drive.
- The installer never overwrites a recovery key it did not make.
- Who holds the key, and what they do with it, is the administrator's
  responsibility and not xOS's.

### The recovery drive

- A recovery drive holds:

  ```
  EFI/
      BOOT/
          BOOTX64.EFI    Starter
  xOS/
      Recovery           all of Recovery, as one file
      Recovery Key       the key file, which makes the drive belong to
                         one installation
  ```

- The USB drive is in the format UEFI reads, so that any computer can
  prepare one, from Recovery and a copy of the key file. That is
  copying files onto a USB drive and needs nothing made for it. The key
  file itself can only have come from the installation.
- Every recovery drive holds the installer, since the installer is a
  program on Recovery's desktop.
- A new recovery drive is made later from Settings, by an
  administrator. Updates writes Recovery to a USB drive. Filesystem makes
  the new key and writes it, since the key opens the drive and Filesystem
  is the only system service that holds the drive's keys. The earlier key stops
  working.
- Settings can copy a recovery drive onto a second USB drive, and can
  check that a recovery drive still reads and that its passphrase opens
  the key. How many copies there are is
  the administrator's responsibility.
- Settings only asks, and only for an administrator. Filesystem does the
  work, and the key reaches no program.
- An update to xOS can leave the Recovery on a recovery drive out of
  date. The key does not go out of date. After an update xOS reminds the
  administrator, and offers to bring the drive up to date if it is plugged
  in. The drive is not needed for an update, so that it can be kept away
  from the computer.
- An out-of-date recovery drive can also be put right from any computer,
  by downloading the newer Recovery and keeping the same key file.

## Building xOS

### The repository

- The repository mirrors xOS's own hierarchy. The source of a thing sits
  where the thing will sit in xOS. The repository leaves out the `Data`
  level: a part's `Source` stands where its `Data` would, with its `Info`
  beside it.
- The layout is:

  ```
  xOS/
      Docs/            the documents
      Starter/         the starting piece
      System/
          Kernel/      the kernel
          Library/     the library; in code, `xos`
          Drivers/     one folder per driver
          Services/    one folder per system service
      Programs/        one folder per built-in program
      Tests/           programs made to test xOS
      Workshop/        what builds, starts and tests xOS; never part of xOS
      SDK/             what a developer builds a program with; never part
                       of xOS
      Build/           what building produces; not kept in git
      Local/           what stays on the owner's computer; not kept in git
  ```

- Starter sits at the top, outside `System`, because in xOS it lives
  outside `/System`, on the part of the drive that UEFI reads.
- A folder is created when a stage first uses it. `System/Drivers`,
  `System/Services`, `Programs` and `SDK` do not exist yet.
- A test program has a folder of its own in `Tests`. Four folders are the
  exception, each holding a small program for each part a test needs:
  Trespass, with nineteen, one for each thing a program must not be able
  to do, or to harm the kernel by doing; Connections; and the two
  stand-ins of stage 4.
- The picture of xOS's parts is the text drawing in the architecture
  document.
- Inside `Build`, the Workshop keeps two folders of its own: `Drive`, laid
  out as the drive xOS is started from, and `QEMU`, for QEMU's own files
  and the latest picture of its screen.
- Each part is laid out as:

  ```
  System/Services/Network/
      Cargo.toml       what the part is, for Rust's build tool
      Source/          the part's code
      Info/            the source of the part's `Info` folder, where it
                       has one
  ```

- The code of a part is in `Source`, and what building produces goes in
  `Build`. These take the place of `src` and `target`, the names Rust's
  tools use unless told otherwise.
- A file inside `Source` keeps Rust's lower-case name, such as `main.rs`,
  because a file's name there is a name in the code.
- A part's package name, which Rust's tools and the code use to refer to
  it, follows Rust's convention: lower case with underscores, as in
  `kernel`, `workshop` and `text_editor`.
- These files keep the names that git and Rust's tools dictate:
  `.gitignore`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` and
  `.cargo/config.toml`.

### The SDK

- The SDK is what a developer builds a program for xOS with. xOS's own
  programs are built with it too.
- xOS is purpose built, with an executable form of its own, so the SDK
  holds the tools made for it: what builds a program for xOS, checks it
  and packs it.
- The SDK holds thorough documentation of how to work with xOS and write
  programs for it, written for people and for AI alike.
- There is one set of documentation, plain enough to serve both, with one
  short file on top for an AI assistant to start from. There are not two
  sets to drift apart.
- The list of what the library offers is made from the library itself, so
  that it is never out of date.
- The SDK and the Workshop are kept apart by who they are for. The SDK is
  for anyone writing a program for xOS. The Workshop is for those
  building xOS itself: it starts QEMU and prepares USB drives. The
  Workshop uses the SDK's tools to build xOS's own programs, so there is
  one copy of each tool.
- The SDK is laid out as:

  ```
  SDK/
      Docs/     how to write a program for xOS, for people and for AI
      Tools/    what builds, checks and packs a program
  ```

### The tools

- xOS is built with nightly Rust, the experimental build Rust puts out
  each day, pinned to one exact date. Only nightly can build for a
  description of xOS of its own.
- That description is `System/Library/x86_64-xos.json`. The kernel, the
  library and every program are built for it. Starter alone is built for
  UEFI.
- The library is one package with two halves: the library itself, and the
  small part built into each program that finds it.
- xOS uses no Rust library written by someone else so far, beyond `alloc`.
  The Rust project makes `alloc`, and it comes with the compiler, as the
  core library does. It provides growable lists and text on top of
  whatever hands out memory. Its licence is MIT or Apache 2.0.
- Every part is built in the form meant for finding mistakes.
- Building and testing need Rust, installed with rustup, and QEMU with its
  UEFI firmware, which on Ubuntu are the packages `qemu-system-x86` and
  `ovmf`.
- xOS itself is developed on another system until xOS has tools of its own
  that build it. Those tools work with xOS's file types, and names carry no
  endings there either.
- A program for xOS is written in xOS's formats. xOS makes no exception to
  its file types for the tools of other systems.

### The Workshop

- The Workshop is one program, written in Rust. It is run through four
  commands, each an action followed by the thing, with a hyphen where the
  space would be:

  ```
  cargo build-xos      builds xOS
  cargo start-xos      builds xOS, then starts it in QEMU, in a window
  cargo test-xos       builds xOS, then starts it in QEMU with no window
                       and reads what is reported
  cargo prepare-usb    builds xOS, then puts it on the USB drive that is
                       plugged in, to start a real computer from
  ```

- `cargo build-xos` builds the kernel and Starter, and lays out
  `Build/Drive` with no test and no programs. The library and the test
  programs are built only when programs are wanted, which is by `cargo
  test-xos` and by `cargo prepare-usb` followed by `programs`,
  `connections`, `revoking` or `lending`.
- `cargo start-xos` starts xOS with no programs and no test, so what shows
  is the cores counting.
- QEMU is started as a UEFI computer with four cores, two gigabytes of
  memory and a screen of 1920 by 1080. Its processor is the plainest QEMU
  has, with exactly what x86-64-v3 adds, so that xOS cannot come to lean
  on anything more, and with the protections against leaking memory that
  the computer's own processor offers. One test still runs on the plain
  processor, to prove that the kernel starts where none is offered. QEMU
  runs on the computer's own processor where the computer allows it, and
  in software where it does not. `Build/Drive` is shown to it as a USB
  drive.
- From stage 5, QEMU is started with its own virtual fence for devices,
  since xOS does not start without one.

#### Preparing a USB drive

- `cargo prepare-usb` lays a USB drive out with its list of partitions in
  the form called GPT, holding a partition in the format FAT32. The owner's
  desktop offers to start from a drive laid out this way. It does not offer
  to start from one whose list is in the older form, MBR.
- A drive that is already laid out that way is not erased. xOS's files on
  it are replaced, and anything else on it is left alone.
- Any other drive is erased first. That is done only after the person has
  typed the word `erase` to confirm, and only when exactly one USB drive
  is plugged in.
- Some drives are left alone whatever is typed: the drive Windows starts
  from, a drive Windows cannot write to, and a drive larger than 256
  gigabytes, which is more likely a hard drive than a USB stick.
- On a drive larger than 32 gigabytes the partition is 31 gigabytes, the
  most Windows will make in FAT32, and the rest of the drive is left
  empty.
- `cargo prepare-usb` has Windows do its work, so it runs only where the
  Workshop is inside WSL on Windows.
- `cargo prepare-usb` can be followed by `fault`, `programs`,
  `connections`, `revoking` or `lending`. With `fault`, the USB drive
  holds the test file, and the kernel started from it counts and then
  causes a fault on purpose. With any of the others it holds the First
  Programs file. With none of them, both files are taken off the drive.
- With `programs`, two programs share the processor and one crashes.
- With `connections`, Talker and Listener exchange messages, an Outsider
  cannot reach them, and then the connection is removed.
- With `revoking`, Revoked is sending on nine threads as its connection is
  cut, and goes on running, and Listener reads what it had.
- With `lending`, Lender lends memory to Listener and cannot change it
  until Listener has finished, and Meddler tries to and is stopped.

#### The tests

- An automatic test learns what xOS said by looking at the screen. The
  Workshop takes a picture of QEMU's screen ten times a second and reads
  the letters off it, by matching them against the kernel's own letters.
- A test trusts what it reads off the screen only when two pictures in a
  row, a moment apart, read the same, since a picture can catch the kernel
  part-way through writing a letter or a line.
- `cargo test-xos` makes twenty-six tests, starting QEMU afresh for each:
  1. the kernel starts and four cores count the seconds, in step with the
     clock;
  2. the same with one core;
  3. the same on the plain processor, which offers none of the
     protections;
  4. handed the library and no programs, the cores count as they do with
     no programs at all;
  5. the cores count, and then the kernel causes a fault on purpose and
     says what happened and where;
  6. the cores count, and go on counting while the last of them is sent
     interrupts nobody asked for, which the last line counts;
  7. two programs share the processor equally though one has three times
     the threads, and a third crashes without harm to them;
  8. a program with one thread has one core, and the cores it cannot use
     go to a program that can;
  9. the three levels: a part of xOS first, then nine tenths to the program
     in use and one tenth to the rest;
  10. the program in use, with one thread, keeps a whole core beside a busy
      program;
  11. a program not in use, with one thread, has its tenth beside a busy
      program in use;
  12. a program waits for three seconds, using nothing, and then ends;
  13. a program starts a thread and waits for it to run, two thousand
      times, and has ended within two and a half seconds: each thread is
      picked up by a resting core at once;
  14. a program is given a megabyte more and gives it back, uses the heap,
      and is stopped for writing to memory it gave back;
  15. a program waits to be started, is started, ended and started again,
      at the word of Supervisor's stand-in;
  16. a program just ended is not started again until its last thread has
      gone, and the stand-in is stopped for handing the kernel a name that
      is not in its own memory;
  17. two programs are connected and a third is not, and a cut takes the
      connection from the program at once, on every core;
  18. two programs exchange messages once connected, and a third cannot
      reach either;
  19. a program sending as its connection is cut is refused and goes on,
      and the system service reads what it had;
  20. messages sent to a full connection are held and arrive later;
  21. a program that never reads its answers does not hold the system
      service up for another program;
  22. what a program lent cannot be changed until the system service has
      finished with it, through a cut and after the program has ended;
  23. a program asks for threads until it is told one was not started, and
      then ends;
  24. thirteen programs each try something forbidden and are stopped, and
      eight others beside them are left unharmed;
  25. eight threads each keep a number of their own in the vector
      registers, beside a program that wants every core;
  26. a program starts and ends threads without stopping, beside a program
      that wants every core: it has no more than half of the processor,
      and the two have all of it between them.
- The test programs are:

  ```
  Tests/
      Access Stand In/        marked as Access; has connections made and
                              removed
      Coming And Going/       starts threads without stopping, each ending
                              at once
      Connections/            a small program for each part a test of
                              memory or of connections needs
      Crash/                  waits a second, then reaches for memory that
                              is not there
      Few Threads/            32 threads, each using all the time it is
                              given
      Many Threads/           100 threads, each using all the time it is
                              given
      One Thread/             one thread using all the time it is given
      Relay/                  starts a thread and waits for it to run, two
                              thousand times, and ends
      Supervisor Stand In/    marked as Supervisor; starts and ends programs
      Thread Limit/           starts threads that only wait, until it is
                              told one was not started, then ends
      Trespass/               nineteen programs, one for each thing a
                              program must not be able to do, or to harm
                              the kernel by doing
      Vectors/                eight threads, each checking for ever that
                              its own number is still in the vector
                              registers
      Waiting/                waits three seconds, then ends
  ```

- The programs in `Tests/Connections` are:

  ```
  talker         asks, and checks answers
  listener       answers what it is asked
  outsider       holds no connection
  flooder        sends faster than it is read
  slow_reader    never reads its answers
  revoked        is sending as it is revoked
  lender         hands over memory
  meddler        changes what it handed over
  hoarder        takes memory, gives it back
  ```

- Each of the two stand-ins is one folder holding a small program for each
  test. Supervisor Stand In is the one program the kernel starts at once.
  It starts Access Stand In, has itself joined to it, and then serves it:
  Access Stand In asks it, in a message, to start a program or end one,
  and is answered with the program's number, as the real Access will ask
  the real Supervisor. Access Stand In then has the connections made.
- The three programs in Trespass that called the kernel directly go
  through the library's one asking place with their bad values, so that
  the kernel's own checks stay tested.
