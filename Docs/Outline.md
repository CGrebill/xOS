# xOS outline

This is the map of xOS: each area of the design, what has been decided in
it, and what is still open. Decisions are recorded as the owner states them.
Nothing here is decided by convention or by default.

Within an area, things still to be settled are listed under "Open". Where
an open item says "as first built", it describes what the code does today,
which the owner has not yet confirmed or changed. Areas that have not been
discussed at all are listed at the end, under
[Not yet decided](#not-yet-decided), so that nothing is missing silently.

## Contents

- [Purpose](#purpose)
- [Principles](#principles)
- [License](#license)
- [Hardware](#hardware)
- [Language](#language)
- [Starter](#starter)
- [Kernel](#kernel)
- [Drivers and services](#drivers-and-services)
- [Access control and message passing](#access-control-and-message-passing)
- [Memory](#memory)
- [Filesystem](#filesystem)
- [Users](#users)
- [Programs](#programs)
- [Built-in programs](#built-in-programs)
- [Web browser](#web-browser)
- [Backups](#backups)
- [Interface](#interface)
- [Logging, tracing and debugging](#logging-tracing-and-debugging)
- [Installing xOS](#installing-xos)
- [Updating xOS](#updating-xos)
- [Building xOS](#building-xos)
- [Not yet decided](#not-yet-decided)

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
- Names throughout xOS are written in Pascal case, wherever a name is xOS's
  to choose and Pascal case suits it. This covers the whole system,
  including its code.

## License

- xOS is licensed under the GNU General Public License, version 3 only. It
  is not offered under any later version. Whether xOS ever moves to another
  version is for the owner to decide.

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

Open:

- What xOS does about processors that can be made to leak memory from one
  side of the wall between programs to the other. As first built it does
  nothing about them.

### The first real computer

After QEMU, the first real computer xOS is made to run on is the owner's
desktop. The makes and models of its parts are kept in a document that
stays on the owner's computer and is not part of the repository.

What is known of that computer here:

- Its processor is x86-64-v3, and has a security chip built in. The chip
  may need switching on in the motherboard's settings.
- Its processor has no graphics of its own, so the picture always comes
  from the graphics card.
- Its motherboard has a wired network port and built-in sound.
- Its wired network port cannot be tested. On this computer the network
  means Wi-Fi.
- It has two drives. xOS is installed on a SATA SSD of its own, and leaves
  the other drive alone.

What follows from it:

- xOS can show a basic picture on the graphics card with no driver, by
  using what UEFI provides. Anything smooth needs a real driver for the
  card.
- Drivers for this computer are written in this order:
  1. the basic picture, through UEFI;
  2. the SATA drive;
  3. USB keyboard and mouse;
  4. Wi-Fi;
  5. sound;
  6. the graphics card proper;
  7. Bluetooth.
- No driver is written for this computer's wired network port for now,
  because it could not be tested.
- The network service itself is built and tested in QEMU first, on QEMU's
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
- Starter hands the kernel the name in the test file, and the First
  Programs file whole.
- Starter also hands the kernel the screen, the list of memory that is
  free, and where the firmware's tables are.

Open:

- What Starter does on a computer whose processor is not x86-64-v3. As
  first built it does not check, and on such a computer it stops without a
  word where it switches on the vector registers.
- The wording of what Starter says when it cannot start xOS. As first
  built it writes "xOS cannot start." and a reason, in the firmware's own
  letters, leaves it up for ten seconds, and then gives the computer back
  to the firmware. The reasons as first built are in
  `Starter/Source/main.rs`.
- The form of the kernel's own file. As first built it is the form Rust's
  tools produce, called ELF, which Starter reads. Only programs and the
  library are in xOS's own form.
- How long the name of a test can be. As first built Starter hands on its
  first 32 characters and drops the rest without a word.
- What Starter does with a file that is there but cannot be read. As first
  built, an unreadable kernel or First Programs file stops it with a
  message, and an unreadable test file is taken as no test.

## Kernel

- xOS is a microkernel.
- The kernel may take on more than the bare minimum, but only functions
  that belong at that low a level.
- The kernel does these things and nothing else:
  - hands out processor time;
  - hands out memory;
  - connects programs so that they can pass messages, and wakes whoever a
    message is for;
  - routes hardware interrupts and timers;
  - writes to the screen as a last resort, to say what happened when
    everything else has failed.
- Everything else runs outside the kernel as ordinary programs: drivers, the
  filesystem, networking and parking.
- The kernel's definitions of the firmware's tables, called ACPI, are
  written new, from the ACPI specification. They are not taken from a
  library.

Open:

- Whether the kernel uses again the memory that UEFI's own services used.
  As first built it leaves that memory alone, but for one page: the page
  low in memory that the other cores are started in may be one of them.
- Which clocks the kernel can tell the time by. As first built it reads one
  kind, the one called HPET, and stops with a message on a computer that
  has none.
- Which firmware tables the kernel can read. As first built it reads only
  the newer form of ACPI's tables, the one that has existed for as long as
  x86-64-v3 processors have, and stops with a message on a computer that
  offers only the older form.
- What the kernel does when there is no memory left to hand out. As first
  built it stops, with a message. Parking is the answer decided for this,
  and parking is not built yet.

### Sharing out processor time

- The kernel shares out processor time fairly, by priority. There are three
  levels:
  1. the parts of xOS itself, meaning the desktop and the other essentials.
     They always get time, so that the system always responds;
  2. the program the person is using;
  3. everything else, sharing equally.
- The share is counted per program, not per thread. A program that starts a
  hundred threads gets the same share as a program with one.
- Shares matter only when there is not enough to go round. A core that
  would otherwise sit idle goes to whoever can use it.
- When the program the person is using and everything else both want more
  than there is, everything else has one tenth of what the parts of xOS
  itself leave, shared equally, and the program in use has the rest.
- Until there is a desktop to say which program is in use, the First
  Programs file says which level each program is at.

Open:

- Where the tenth kept for everything else can be changed. As first built
  it is fixed in the kernel's code.
- How programs at the same level share. As first built they share equally
  at every level, and any number of programs can be at any level.
- Whether the parts of xOS itself can be held to a limit. As first built
  they have all the time they ask for, so that one of them wanting every
  core would leave nothing for anything else.
- Whether a program that did not use its share is owed it later. As first
  built it is not, beyond one second's worth.
- How long a thread runs before the kernel looks again at who should have
  the core. As first built it is a hundredth of a second.

### Cores

- xOS calls each thing that can run code at one moment a core. A processor
  whose cores each run two things at once has, as xOS counts them, twice as
  many cores as its maker says.
- Cores are numbered from 1.

Open:

- How many cores the kernel can use. As first built it is 255. Cores past
  that number are left unused, without a word. On a computer whose firmware
  has set the interrupt controller up in the way that more cores need, the
  kernel stops with a message.
- What the kernel does when one of the processor's cores does not start.
  As first built it stops and says so.

### Programs and the kernel

- The kernel starts the first programs, the ones it is handed as it
  starts, and no others. From there on, starting programs is Supervisor's.
- A program can make four calls to the kernel:

  ```
  Start Thread    starts another thread of the program
  End Thread      ends the thread that asks
  End Program     ends the whole program that asks
  Wait            rests the thread that asks for a length of time
  ```

- Programs have no call for writing on the screen. The kernel itself
  reports what each program is given.
- Nothing a program hands the kernel is trusted. A program that asks for
  something the kernel does not offer is stopped.
- The kernel refuses a call that does not come through the library.
- A fault in a program stops that program and nothing else. The one
  exception is trouble that the hardware itself reports: that stops the
  kernel, whatever was running.

Open:

- How many programs the kernel can run, how many threads one program can
  have, and how large a program can be. As first built they are 64
  programs, 1024 threads, and a gigabyte of memory laid out by the
  program's file.
- How a program is given more memory as it runs. As first built it cannot
  be. It has what its file lays out, and a stack of 64 kilobytes for each
  thread, all of it handed over when the program or the thread starts.
- Whether a program is told when a thread it asked for was not started. As
  first built the kernel answers, and the library does not pass the answer
  on, so a program that has as many threads as it may is not told.
- Refusing a call that does not come through the library is decided and
  not yet built. As first built the kernel answers a call made from
  anywhere in the program's own memory, and some of the tests in Trespass
  rely on that.
- What a program shows when it notices for itself that it cannot go on. As
  first built it ends, and its line says "ended."
- What the kernel does when the First Programs file, the library in it or
  a program in it is damaged, or when the file holds more programs than
  the kernel can run. As first built it stops, with a message that says
  which.

### What the kernel writes on the screen

- The kernel reports by writing on the screen and in no other way. It does
  not write to a serial port.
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
  then says how many are not.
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

- A program's line is the one that matches its place in the First Programs
  file, and the name on it is the name the file gives. A program that has
  ended or been stopped keeps its line.

Open:

- The wording of the line that says how many cores are not shown. As first
  built it is "And 9 more cores."
- The wording of what the kernel says of a program it stopped, for each
  kind of fault other than the one shown above, and for each thing a
  program can wrongly ask of the kernel. The words as first built are in
  `System/Kernel/Source/failure.rs` and `System/Kernel/Source/calls.rs`.
- What is shown of a program whose line the screen has no room for. As
  first built nothing is, and no line says how many are not shown, as one
  does for cores.
- What the last-resort writer can draw. As first built it has letters for
  the 95 plain characters of English and draws any other as a question
  mark. It keeps a word whole, moving it to the next line when it does not
  fit.
- Where the notices of other people's work, such as Spleen's, are shown in
  xOS itself.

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
- Only the first failure is reported. After its message the kernel rests
  for good. Nothing restarts.

Open:

- The wording of what the kernel says for each kind of fault other than the
  one shown above, and for each failure it notices for itself. The words as
  first built are in `System/Kernel/Source/failure.rs`, and beside each
  check the kernel makes of itself.

### Testing itself

- The kernel can be told, as it starts, to make a test of itself. The one
  test so far is named Fault: the cores count for five seconds, and then
  the kernel causes a fault on purpose.
- The Fault test is made only when the kernel is handed no programs to
  run.
- A test file that names a test the kernel does not know stops the kernel,
  with a message.

## Drivers and services

- A driver is an ordinary program that runs outside the kernel, and so is a
  service. One that crashes does not take the computer down.
- When a driver or a service crashes, xOS restarts it automatically and
  carries on.
- A notification is shown every time one fails and is restarted.
- When one keeps failing, each restart waits a little longer than the one
  before.
- A program that was talking to a driver or a service that crashed is
  connected to it again by the library, once it has been restarted. The
  program does not have to notice. Anything that was halfway through comes
  back to the program as an ordinary error.
- This behaviour can be changed in the settings, for drivers and for
  services.
- A driver that does not ship with xOS comes as a single signed file, as a
  program does. Only an administrator can install one, because it goes into
  `/System`.
- A driver installed this way is like any other driver: an ordinary program
  outside the kernel, holding only the capabilities its `Info` folder
  lists. Nothing installed is ever added to the kernel.
- Some hardware does not work until a file from its maker is loaded onto
  it. xOS ships those files where a device needs one. They are not open
  source, and they are not part of xOS's code.

The services are listed under
[The folders of drivers and services](#the-folders-of-drivers-and-services).

## Access control and message passing

- What a program may do is controlled by capabilities.
- What a person may do with a file is controlled by the permissions in the
  file's metadata.

### Capabilities

- A capability is a key. A program can use only the things it holds a
  capability for. A program does not get to do something merely because the
  person running it could.
- A capability is also what lets a program talk to something at all. A
  program cannot send a message to a service unless it holds the capability
  for that service. Having access to the network and being able to message
  the network service are the same fact. The kernel enforces it, in one
  place, so a service cannot forget to.

What a program starts with:

- A program starts with five capabilities and nothing else:
  - to read its own `Data` and `Info`;
  - to read and write the current person's folder inside its own
    `Settings`;
  - to show its interface;
  - to talk to the one service that gives out capabilities;
  - to send records to Logging. It can only send. It cannot read anything
    back.

How a program is given more:

- Only xOS gives a program a capability, and only when a person acts.
  Programs never pass capabilities to each other. If a program holds
  something, a person gave it.
- One service gives out every capability. A program asks it for what it
  wants, such as the window for picking a file, or the camera. That service
  decides, asks the person where that is called for, and keeps the record
  that the settings show.
- A program gets one of a person's files by the person picking it. The
  program asks xOS to show the window for opening or saving. xOS shows that
  window itself, and the person's pick hands the program a capability for
  that one file. No question is asked.
- Opening a file from the file manager counts as the person picking it, and
  so does dragging a file onto a program's window. In both cases xOS hands
  the program the capability.
- A capability for a file lasts until the person revokes it or it expires.
  The program keeps it with that person's settings, so a list of recent
  files works. It shows in the settings like any other capability.
- A program lists the larger things it may want, such as the network, the
  camera and the microphone, in its `Info` folder. It can never use one it
  has not listed.
- The first time a program reaches for one of those, xOS asks the person,
  and remembers the answer.
- Running with no window open, and starting when a person signs in, are
  treated the same way. The program lists them in its `Info` folder, xOS
  asks the person the first time, and the settings show them, where they
  can be switched off. What matters is that they are always visible
  somewhere.
- Access to the network can be narrower than all or nothing. A program can
  list in its `Info` folder the sites it talks to, and is then able to
  reach those and no others.
- The settings show each capability a program has been given. There the
  person can keep it or revoke it, and choose whether it expires on its own
  and when.

What is given without a person acting:

- The built-in programs need more than the five to do their jobs: the file
  manager has to see a person's files, the settings program has to change
  settings, the conversion program has to read drives in other formats, and
  the terminal has to reach everything. They ship with those capabilities
  already given. Each lists them in its `Info` folder, like any other
  program.
- A driver or a service lists the capabilities it needs in its `Info`
  folder. Supervisor gives it exactly those when starting it. No person
  acts. Because drivers and services live in `/System`, only an
  administrator or an update to xOS can change what they are given.

### Between programs

- There is no direct line between two programs. They cannot talk to each
  other.
- There is one named exception. The Debugger, which only an administrator
  can use, watches the program it is pointed at. See
  [Debugger](#debugger).
- What a person needs to move between programs goes through xOS. Copying
  hands the thing to xOS. A program receives it only at the moment the
  person pastes into it, so no program can quietly read what was copied.
  Dragging from one window to another works the same way.

### Message passing

- Every message is asynchronous. A program sends a message and carries on.
  It does not stop and wait. An answer is simply another message that
  arrives later.
- Messages travel through memory that the two sides share. They are not
  copied from one side to the other by the kernel.
- The kernel sets up that shared memory when a capability is given, and
  takes it away when the capability is revoked. That is how a capability is
  enforced: where there is no capability, there is nothing to send through.

## Memory

- There is no swap.
- When memory runs out, the program the person has gone longest without
  interacting with is parked.
- What a program is doing on its own does not count, because most programs
  are always doing something.
- Exceptions can be set in the system's settings.
- Parking exists so that the computer stays usable and no data is lost.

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
  - what was open: the list of open documents and tabs, and a draft of
    anything with changes not yet saved. A draft is an ordinary file of
    the document's own kind, so any version of the program can read it;
  - exactly where the person was: the positions of windows, the scrolling,
    the cursor and everything else. The library collects most of this by
    itself, because xOS already knows every part of the interface.
- Work not yet saved is in the first part, so that falling back to it
  never loses any.
- A program that opens nothing of its own, such as a calculator, says so.
  The library then keeps only the exact part for it, and the first part is
  not used.
- The saved state is kept in the program's own folder, with that person's
  settings for the program:

  ```
  /Programs/Example Program/Settings/User1/Saved/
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

What the library does:

- The library does everything else. It writes the saved state five
  seconds after any change, and at once when the person switches away
  from the program. A crash at the worst moment therefore loses five
  seconds of work at most.
- It writes safely, so that a saved state is never left half written.
- The saved state is therefore already on the drive when a program has to
  be parked. Parking never waits on a busy program.
- On reopening, the library hands the saved state back, with the exact
  part first.

Which part is used:

- A program parked because memory ran out, or by Hibernate, is reopened
  from the exact part, exactly where it was.
- A program that crashed is reopened from the exact part once. If it
  crashes again on reopening, it is given only what was open, so that a
  bad state cannot trap it in a loop.
- A program that has been updated is reopened from the exact part if the
  new version can read it, and otherwise from what was open.

What it cannot do:

- A program that is reopened is given its connections as any program is
  when it starts, and has its capabilities, which are kept with its
  settings. This is the same whether or not the computer was restarted in
  between.
- How well a program picks up is as good as its own saving. xOS makes sure
  that saving is provided. It cannot make sure that it is done well.
- Work that was halfway through when a program was parked starts again,
  unless the program's author made it able to resume.

- None of this reaches a program running inside the compatibility
  program. xOS does nothing to save one. When it is parked it is ended,
  and what it had is lost.

### What the person sees

- A parked program looks as though it has closed. A notification tells the
  person it was parked and offers two choices: save and close the program,
  or reopen it.
- Save and close leaves the program closed and keeps what it saved, so
  that it can be reopened later where it was.
- The person can close other programs to free memory before reopening it.
- Beside shutting down there is a separate choice, Hibernate, that parks
  every open program first, so that starting up brings everything back as
  it was. Shutting down itself does not do this.

## Filesystem

- The filesystem is copy on write, for everything it makes convenient on a
  desktop a person relies on every day:
  - snapshots of the system that can be rolled back to;
  - older versions of a file that can be got back;
  - instant copies of large files.
- Hardware is not shown as files.

### Encryption

- Everything on the drive is encrypted, so that a stolen computer gives up
  nothing.
- xOS does not start until a person has signed in. The sign-in screen
  appears first, while the drive is still locked. Signing in unlocks the
  drive, and then xOS starts. There is one prompt, not two.
- The computer's security chip takes part in unlocking, so the drive opens
  only in this computer and only when nothing has been tampered with. The
  one other way in is the recovery key, which opens the drive in any
  computer: see [Recovery](#recovery).
- Each person's folder in `/Users` has its own lock on top of that. It is
  encrypted with that person's password and stays locked until they sign
  in, even while someone else is using the computer.
- The same lock covers everything else that is that person's: their folder
  inside each program's `Settings`, which holds their settings, their
  saves and what each program saved of where it was, and their folder
  inside `/System/Settings`.
- Administrators hold a key to every person's folder.
- There is one exception to everything being encrypted. UEFI can only start
  a file from a small part of the drive that is not encrypted and is in a
  format UEFI dictates. Starter, the piece of xOS that shows the sign-in
  screen and unlocks the rest, lives there. The security chip checks that
  Starter has not been tampered with. xOS writes to this part of the drive
  itself when it updates Starter, although the format is not its own.

### Snapshots

- A snapshot of the system is taken automatically before every update to
  xOS.
- At startup there is a choice to roll back to a snapshot, for when an
  update has gone badly.
- Snapshots follow the same rule as file versions. A new installation keeps
  three. The settings can change the limit, or set it to keep them forever,
  or to keep none.

### File versions

- Older versions of a file are kept automatically as the file is changed.
- The settings hold a limit on how many versions of a file are kept. The
  limit can also be set to keep versions forever, or to keep none.
- A new installation keeps three versions of a file.

### Directory hierarchy

- The hierarchy is custom, chosen by the owner. It does not follow an
  existing layout. Every part of it is approved by the owner before it is
  recorded here.
- A path stays unsplit for as long as possible.
- Everything is placed with what it belongs to.

#### The top level

```
/System      xOS itself
/Programs    one folder per program
/Users       one folder per person
/Volumes     other storage: extra drives and removable storage
```

- `/Volumes` holds only drives in xOS's own format. A drive in another
  system's format does not appear there.

#### A program's folder

```
/Programs/Example Program/
    Data/        the program itself: the executable and the files it ships with
    Settings/    one folder per person: their settings and whatever else
                 the program keeps for them
    Info/        information about the program, including the file
                 types it understands
```

- A program's settings are kept apart for each person, inside the program's
  own folder. For example:
  `/Programs/Example Program/Settings/User1/`
- Two folders inside a person's folder there are xOS's own:

  ```
  /Programs/Example Program/Settings/User1/
      Saved/    what the library saved of where the program was
      Logs/     that person's records for the program
  ```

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
        Kernel/      the kernel
        Library/     the library every program is joined to when it
                     starts
        Drivers/     the programs that run the hardware
        Services/    the programs that provide the rest of xOS
    Settings/        settings for the whole computer, and one folder
                     per person for that person's system settings
    Info/            information about this installation, and the
                     records of what the system has done
```

- Inside `/System`, the system's own files are grouped by function in a
  data folder. The set is kept minimal. There are no catch-all folders kept
  out of convention.
- `/System` holds only what the computer cannot run without. The built-in
  programs a person sees, such as the file manager and the settings
  program, live in `/Programs` like every other program.
- `/System` is closed to anyone who is not an administrator. They cannot
  open it, see inside it or change it. xOS enforces this itself; it is not
  done by encryption, because xOS has to read `/System` to run.
- A person's system settings, such as their mode and their default
  programs, are kept in their own folder inside the system's settings. For
  example: `/System/Settings/User1/`

#### The folders of drivers and services

```
/System/Data/Services/Network/
    Data/    the service itself and the files it ships with
    Info/    what it is and the capabilities it needs
```

- Each driver and each service has its own folder, laid out like this. A
  file from the hardware's maker, where one is needed, sits in the driver's
  `Data`. There is no `Settings` folder here, because the settings of
  drivers and services live in `/System/Settings`.
- The services are:

  ```
  /System/Data/Services/
      Access/        gives out capabilities
      Filesystem/    files, snapshots, versions and encryption
      Display/       draws every program's interface and the desktop
      Parking/       chooses what to park and writes it to storage
      Network/       the network
      Sound/         plays and records sound
      Logging/       collects and saves the records of what xOS and its
                     programs do
      Supervisor/    starts drivers, services and programs, and restarts
                     the ones that crash
      Accounts/      the people: passwords, who is signed in and who is an
                     administrator
      Updates/       unpacks program files, fetches updates and takes the
                     snapshot first
  ```

### File names

- Capital letters do not make two names different. `Report` and `report`
  are the same file. xOS keeps the name the way it was typed.
- A name may contain spaces.

### File metadata

- A file name does not carry the file's type as an extension.
- A file's type, its permissions and everything else about it are stored as
  metadata.
- A file's permissions say which people can see it, change it and so on.
  They are about people. What a program may do is a separate matter, decided
  by capabilities.

### File types

- Each program declares the file types it understands in its `Info` folder.
  Installing a program teaches the system its types. Deleting the program's
  folder removes them.
- xOS ships one list of names for the common file types. Every program uses
  those names, so that two programs that understand the same kind of file
  mean the same type. A program names a new type only for a format of its
  own.
- When several programs understand a type, the person picks which one opens
  it by default. The choice is kept in their settings. Where there is no
  default, xOS asks which program to use.

### Files from other systems

- Files that cross between xOS and other systems are handled by a conversion
  program, which turns an extension into a type and back. It converts only
  the files the person chooses. It may be possible to set it to convert
  automatically.
- A drive in another system's format is touched only by the conversion
  program. The rest of xOS does not read or write it.

## Users

- Every account belongs to a real person. There is no account for something
  that is not a person, and no all-powerful account.
- Each person signs in with their own password, at a sign-in screen.
- A person can be marked as an administrator. Changes that affect the whole
  computer are made by administrators, and xOS asks them to confirm.
- Only an administrator can add a person.
- A person's files are private by default. Other people on the computer
  cannot see them unless the person shares them.
- Sharing is done in place. A person marks a file or a folder as shared,
  with one person or with everyone. It stays where it is, in its owner's
  folder, and the others can see that item and nothing else there. There is
  no separate shared folder.
- An administrator can see every person's files.
- Removing a person removes everything of theirs in one go: their folder in
  `/Users`, their folder in `/System/Settings`, and their folder inside
  every program's `Settings`. Nothing is left behind.

### Forgotten passwords

- When a person forgets their password, an administrator sets a new one for
  them. Nothing is lost, because administrators hold a key to every
  person's folder.
- For the case where no administrator can sign in, there is recovery,
  below.

### Recovery

- Recovery is done from a recovery environment: a small xOS of its own,
  started from a USB drive.
- From the recovery environment a person can:
  - set new passwords;
  - roll back to a snapshot;
  - install xOS again while keeping their files;
  - restore from a backup.
- The environment and the key are kept apart. The environment is an image
  that is the same for everyone, and anyone can download it. The recovery
  key is a small file, moved onto the USB drive beside it. The key is what
  makes a recovery drive belong to one installation.
- xOS uses the key only from within the recovery environment. Nothing else
  in xOS accepts it.
- The recovery key is a file no program can ever be given. Access refuses
  to hand it over, even when a person picks it.
- The recovery key is tied to the installation of xOS, not to the
  computer. It opens the drive in any computer, so a computer that fails
  does not take what was on its drive with it. Whoever holds both the
  drive and the key can open the drive.
- The recovery key is never shown on the screen. xOS keeps it securely on
  the system until an administrator moves it somewhere safe, such as a USB
  drive or cloud storage.
- Once an administrator has moved the key, xOS deletes its own copy.
- The key is given on the USB drive, and in no other way. It is not typed
  in. This lets the key be as long as it needs to be.
- The USB drive is in the format UEFI reads, so that any computer can
  prepare one, from the environment and a copy of the key.
- The same USB drive can serve as the installer.
- Recovery cannot be done from inside the installed xOS while it is
  running. The computer is started from the recovery drive.

- An update to xOS can leave the environment on a recovery drive out of
  date. The key does not go out of date. After an update xOS reminds the
  administrator, and offers to bring the drive up to date if it is plugged
  in. The drive is not needed for an update, so that it can be kept away
  from the computer.
- An out-of-date recovery drive can also be put right from any computer,
  by downloading the newer environment and keeping the same key file.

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
  files, such as a browser's cache or a game's saves, is kept with that
  person's settings for the program.
- When a program a person is using crashes, a notification says so and
  offers to reopen it. The program is not restarted automatically.
  Reopened, it picks up from what it last saved.

### Installing, updating and removing

- Installing a program is putting its folder in `/Programs`. Removing a
  program is deleting that folder. Nothing is left behind.
- Only an administrator can install or remove a program.
- A program arrives as a single file, in a format of xOS's own. xOS unpacks
  it into `/Programs`. There is no store.
- Program files are expected to come as downloads from wherever each program
  is published. xOS has no repository of programs, and may never have one.
- Every program file is signed by its author. The first time a program is
  installed, trusting it is the administrator's judgment. After that, xOS
  refuses an update whose signature does not match the installed program's.
- An administrator can override that refusal, after being told of the
  mismatch.
- A program's `Info` folder says where its updates come from. xOS fetches
  the newer program file and replaces the program's `Data` and `Info`. It
  never touches `Settings`, so a person's settings, their saves and what
  the program saved of where it was survive an update.
- Before a program is updated, a snapshot of that program is taken.

### The executable file and the library

- A program's executable file, the file the processor actually runs, is in
  a form of xOS's own. It holds only what xOS uses: a short header, the
  pieces of the program, the places in it that hold an address, and the
  contents of the pieces.
- The kernel does not trust a program's file. It checks all of the file
  before it uses any of it.
- A program reaches the kernel through one library. There is one copy of
  it, in `/System/Data/Library/`, shared by every program, and each
  program is joined to it when it starts. The parts of the library that
  never change are the very same memory in every program. Each program has
  a copy of its own of the parts that do.
- The library hands the program a list of what it offers. So far the list
  is the four calls.
- A program may rely only on what the library offers. Everything beneath
  the library is xOS's own business and can change with any update: the
  kernel's calls, and the messages that pass between programs and
  services.
- Every program says which version of the SDK it was built with. xOS can
  then say that a program needs rebuilding, in place of promising that an
  old program works for ever.
- The library's own file is in the same form as a program's.
- When a program's `main` comes back, the whole program ends, its other
  threads with it.

Open:

- Which versions of the SDK a version of xOS will run, and what a person
  is shown for a program built with one it will not. As first built,
  nothing in the list of what the library offers is moved or taken away,
  and new things are added at the end.
- Where a program says which version of the SDK it was built with. As
  first built it does not say.
- What the SDK holds besides the library, and where it sits in the
  repository.

### What xOS requires of a program

Every program is built with the SDK or is one of xOS's own, so xOS can ask
things of a program and refuse one that does not provide them.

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
- A program gives back memory it can rebuild when xOS asks for it, so that
  parking is needed less often.
- A program can read what an older version of itself saved, or says that
  it cannot, and is then given only what was open.

Open:

- What xOS does with a program that does not keep to the three that can
  only be seen while it runs: answering promptly, giving back memory, and
  reading what an older version saved.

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
    Backup/         backs up to another drive
    Logs/           shows the records of what xOS and its programs have done
    Debugger/       records every step of a program, or pauses it to look
                    inside
```

- Activity has one tab that shows what is running, and marks which programs
  are in the background and which are parked. Its other tabs show how much
  each device is being used: the processor, the graphics card, the memory,
  the drives and so on.

## Web browser

- xOS has a web browser.
- The browser is built on an existing engine, not written new. The engine
  is Blink, the one in Chromium, because it is what nearly all of the web
  is made to work with.
- The browser blocks advertisements. This is a requirement.
- The browser should also be able to download videos.

## Backups

- xOS has backups built in.
- Backing up is done by a program of its own, `/Programs/Backup/`.
- A backup goes to a drive in xOS's own format, in `/Volumes`.

## Interface

### Presentation

- A program's whole interface is represented as data. The program describes
  every part of it, and the system draws all of it.
- Because the system draws it, every program follows the design language
  without effort, and the system can change how everything looks at once.
- A program that has to draw for itself, such as a game, a video player or
  an image editor, is given a blank area to draw in.

### The two modes

- xOS has two modes:
  - one that works like Windows, with a taskbar along the bottom that holds
    the launcher, and each program's menus inside its own window;
  - one that works like macOS, with a single menu bar along the top shared
    by all programs, and a dock along the bottom.
- The two modes differ only where they obviously have to. Everything else
  is the same in both. A window's buttons are on the right in both.
- The mode is each person's own setting. It can be switched without signing
  out.

### Look

- The design language is that of WinUI 3.
- The typeface is Inter: simple, clean, minimal and modern, and free to
  ship. The typeface WinUI 3 itself uses belongs to Microsoft and cannot be
  shipped with xOS.
- The icons are Microsoft's Fluent icon set, which is published as open
  source.
- Each person chooses light or dark, and an accent colour. Because the
  system draws every interface, the change reaches every program at once.

### Launcher

- The launcher lists the installed programs by scanning `/Programs` for
  each program's `Info` folder. There is no separate set of shortcuts or
  launcher entries to keep in step with what is installed.

### Search

- xOS has one search that covers the whole system: programs, files and
  settings.
- It opens with the Meta key and Space, and is drawn over whatever is on
  the screen, with the screen showing through it.
- Searching files looks at their names, their metadata and what is inside
  them. Because type is metadata, a search for all pictures is a question
  about type, not about how a name ends.
- A person finds only what they are allowed to see.

Open:

- Which service does the searching.
- How search reads inside a file whose format belongs to one program.

### Power menu

- The power menu has four choices: Sleep, Hibernate, Restart and Shut Down.
- Sleep keeps everything in memory on low power, and wakes at once.
- Hibernate parks every open program and then powers off.

### Notifications

- A notification dismisses itself into the notification pane after a short
  while.
- No notification has to be dealt with by hand.
- Notifications are shown by the Display service.

### Terminal

- xOS has a terminal.
- The terminal reaches as deep into the system as possible, and gives
  whoever uses it all the power there is.
- Only administrators can use the terminal.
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
  Copy "/Programs/This Program/" To "/Programs/Over Here/"
  ```

### Interface language

- xOS is in English first.
- The groundwork for other languages is laid from the start. The words a
  person sees are kept apart from a program's code, so that another
  language can be added later without changing the program.

### Accessibility

- Accessibility is built in at the level of the system. Because programs
  describe their interfaces as data, the system knows every button and
  label in every program.
- A screen reader, larger text and high contrast therefore work across all
  programs, without each program having to do anything.

## Logging, tracing and debugging

- Logging, tracing and debugging are first class in xOS. They are a native
  part of the system, built in from the start and not added on afterwards.
- The system is to be aware of everything that goes on in it, or at least
  to have it written down somewhere.
- They are for anyone who uses xOS. They are of most use to developers and
  to the people working on xOS itself.
- All of the code for them is in a separate program of its own: the
  collecting, the saving and everything else. The kernel stays small.
- Where the kernel, or the passing of messages, needs a small addition to
  make this possible, the addition is allowed.
- That program is a service, Logging. It collects the records and saves
  them, and it runs the whole time xOS is on.
- A person reads the records in a program of its own, Logs, which ships
  with xOS:

  ```
  /System/Data/Services/Logging/    collects and saves the records
  /Programs/Logs/                   the window a person opens to read them
  ```

- The notable things are always written down: every start, stop and
  crash, every capability given or refused, every error, and whatever each
  part chooses to record.
- The library writes the notable things down for every program, without
  the program asking: that it started, ended or crashed, and each
  capability it was given or refused. A program can add records of its
  own.
- The records reach Logging through a capability every program starts
  with, which lets it send records and nothing more.
- A person sees the records of their own programs. An administrator sees
  every record, the system's included.
- Records are kept with what they belong to:

  ```
  /Programs/Example Program/Settings/User1/Logs/    that person's records
                                                    for that program
  /System/Info/Logs/                                the records of the
                                                    kernel, the drivers and
                                                    the services
  ```

- A program's records are therefore under that person's lock, and go when
  the program or the person is removed. Nothing is left behind.
- The settings hold a limit on how long records are kept. A new
  installation keeps them for 30 days.

Open:

- How the kernel hands over its records, and what small addition to the
  kernel that needs.

### Debugger

- xOS ships with a debugger, a program of its own:

  ```
  /Programs/Debugger/
  ```

- Recording every single step is an option, not the rule. The Debugger
  switches it on, for one program at a time.
- The Debugger can also pause a program and look inside it.
- Both mean one program watching another. The Debugger is the one named
  exception to the rule that no program has a line to another.
- Only administrators can use the Debugger.
- Logs and the Debugger ship with the capabilities their jobs need, like
  the other built-in programs.

Open:

- How the Debugger pauses a program and looks inside it, and what small
  addition to the kernel that needs.

## Installing xOS

- xOS takes the whole of the drive it is installed on. It does not share a
  drive with another system.
- It takes only the drive that is picked. The installer writes nothing to
  any other drive in the computer, so a system on another drive is left
  exactly as it was.
- The installer starts from a USB drive.
- The installer asks for two things and nothing else: which drive to
  install on, and a name and a password for the first person. That first
  person is an administrator.

## Updating xOS

- xOS is updated the same way as a program: by a single file, downloaded
  from wherever xOS is published.
- A snapshot of the system is taken first, as described under
  [Snapshots](#snapshots).
- Nothing is asked about parked programs before an update, to xOS or to
  one program. What a parked program saved is not disturbed by an update.

## Building xOS

### The repository

- The repository mirrors xOS's own hierarchy. The source of a thing sits
  where the thing will sit in xOS. The repository leaves out the `Data`
  level, because it has no `Settings` or `Info` beside it to tell apart.
- The layout is:

  ```
  xOS/
      Docs/            the documents
      Starter/         the starting piece
      System/
          Kernel/      the kernel
          Library/     the library; in code, `xos`
          Drivers/     one folder per driver
          Services/    one folder per service
      Programs/        one folder per built-in program
      Tests/           programs made to test xOS
      Workshop/        what builds, starts and tests xOS; never part of xOS
      Build/           what building produces; not kept in git
      Local/           what stays on the owner's computer; not kept in git
  ```

- Starter sits at the top, outside `System`, because in xOS it lives
  outside `/System`, on the part of the drive that UEFI reads.
- A folder is created when a stage first uses it. `System/Drivers`,
  `System/Services` and `Programs` do not exist yet.
- A test program has a folder of its own in `Tests`. Trespass is the one
  exception: it is one folder holding fifteen small programs, one for each
  thing a program must not be able to do.
- Inside `Build`, the Workshop keeps two folders of its own: `Drive`, laid
  out as the drive xOS is started from, and `QEMU`, for QEMU's own files
  and the latest picture of its screen.
- Each part is laid out as:

  ```
  System/Kernel/
      Cargo.toml       what the part is, for Rust's build tool
      Source/          the part's code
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

### The tools

- xOS is built with nightly Rust, the experimental build Rust puts out
  each day, pinned to one exact date. Only nightly can build for a
  description of xOS of its own.
- That description is `System/Library/x86_64-xos.json`. The kernel, the
  library and every program are built for it. Starter alone is built for
  UEFI.
- The library is one package with two halves: the library itself, and the
  small part built into each program that finds it.
- xOS uses no Rust library written by someone else so far.
- Building and testing need Rust, installed with rustup, and QEMU with its
  UEFI firmware, which on Ubuntu are the packages `qemu-system-x86` and
  `ovmf`.

Open:

- Whether xOS is built in the form meant for speed. As first built every
  part is built in the form meant for finding mistakes.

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
  test-xos` and `cargo prepare-usb programs`.
- `cargo start-xos` starts xOS with no programs and no test, so what shows
  is the cores counting.
- QEMU is started as a UEFI computer with four cores, two gigabytes of
  memory and a screen of 1920 by 1080. Its processor is the plainest QEMU
  has, with exactly what x86-64-v3 adds and nothing newer, so that xOS
  cannot come to lean on anything more. QEMU runs on the computer's own
  processor where the computer allows it, and in software where it does
  not. `Build/Drive` is shown to it as a USB drive.

#### Preparing a USB drive

- `cargo prepare-usb` lays a USB drive out with its list of partitions in
  the form called GPT, holding a partition in the format FAT32. The
  owner's desktop offers to start from a drive laid out this way. It did
  not offer to start from one whose list was in the older form, MBR.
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
- `cargo prepare-usb` can be followed by `fault` or `programs`. With
  `fault`, the USB drive holds the test file, and the kernel started from
  it counts and then causes a fault on purpose. With `programs`, it holds
  the First Programs file, with two programs that share the processor and
  one that crashes. With neither, both files are taken off the drive.

#### The tests

- An automatic test learns what xOS said by looking at the screen. The
  Workshop takes a picture of QEMU's screen ten times a second and reads
  the letters off it, by matching them against the kernel's own letters.
- `cargo test-xos` makes ten tests, starting QEMU afresh for each:
  1. the kernel starts and four cores count the seconds, in step with the
     clock;
  2. the same with one core;
  3. the cores count, and then the kernel causes a fault on purpose and
     says what happened and where;
  4. two programs share the processor equally though one has three times
     the threads, and a third crashes without harm to them;
  5. a program with one thread has one core, and the cores it cannot use
     go to a program that can;
  6. the three levels: a part of xOS first, then nine tenths to the program
     in use and one tenth to the rest;
  7. a program waits, using nothing, and then ends;
  8. ten programs each try something forbidden and are stopped, and seven
     others beside them are left unharmed;
  9. eight threads each keep a number of their own in the vector registers,
     beside a program that wants every core;
  10. a program starts and ends threads without stopping.
- The test programs are:

  ```
  Tests/
      Coming And Going/    starts threads without stopping, each ending at once
      Crash/               waits a second, then reaches for memory that is
                           not there
      Few Threads/         32 threads, each using all the time it is given
      Many Threads/        100 threads, each using all the time it is given
      One Thread/          one thread using all the time it is given
      Trespass/            fifteen programs, one for each thing a program
                           must not be able to do, or to harm the kernel by
                           doing
      Vectors/             eight threads, each checking for ever that its
                           own number is still in the vector registers
      Waiting/             waits three seconds, then ends
  ```

## Not yet decided

These areas have not been discussed. Nothing is assumed about any of them.

Formats:

- The format of a program file.
- What a program's `Info` folder contains and how it is written.
- How a program describes its interface as data.
- How the filesystem is laid out on the drive.
- The list of names for the common file types.

Hardware:

- Graphics cards other than the one in the first real computer.
- Battery and the rest of power management.
- More than one screen.

System:

- The date and time, and the region.

Interface:

- The detailed look and layout of the desktop, the launcher, the
  notification pane and the sign-in screen.
- Keyboard shortcuts, other than the one for search.

Network:

- Wired and wireless connections, and how they are set up.
