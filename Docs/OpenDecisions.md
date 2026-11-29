# xOS open decisions

This is everything about xOS that the owner has not yet decided. The
decisions themselves are in [Outline.md](Outline.md), and each area here
has the same name as the area of the outline it belongs to.

An item moves out of this document and into the outline when the owner
decides it. Nothing here is to be filled in with whatever is usual.

Where an item says "as first built", it describes what the code does
today, which the owner has not yet confirmed or changed.

## Contents

- [Found in the final review](#found-in-the-final-review)
- [License](#license)
- [Hardware](#hardware)
- [Starter](#starter)
- [Kernel](#kernel)
- [Date and time](#date-and-time)
- [Memory](#memory)
- [Filesystem](#filesystem)
- [Programs](#programs)
- [Interface](#interface)
- [Network](#network)
- [Logging, tracing and debugging](#logging-tracing-and-debugging)
- [Building xOS](#building-xos)

## Found in the final review

Three readers went through all the documents before they were published.
One looked for clashing and stale text, one for jobs that no part or two
parts had been given, and one for whether the design would work at all.
What needed no decision was put right, and most of what needed the owner
has since been decided and is in the outline. What follows is what is
left.

Each item says what happens, in a real situation, and not how to cure it.

### Starting, updating and rolling back

- **xOS's one key.** It signs every update and marks the built-in
  programs. Nothing says what is done if it is lost or copied.
- **What Repair runs on.** Repair draws for itself and does not use
  Display. Nothing says which parts start with it, where its keys come
  from, or how it knows the person is an administrator without Accounts.
  It is settled in stage 12.
- **What the installer is.** Nothing says whether it is a program inside
  Recovery or a thing of its own, or where it lives. Nothing sets out
  what a recovery drive holds, or what Recovery runs as with nobody
  signed in.

### Keys and locks

- **A service restarted while the screen is locked.** If Accounts or
  Display is restarted then, it has to come back locked. Nothing says
  what each service keeps across a restart.
- **A new recovery key and an older backup.** Bringing a backup drive
  over to a new key needs something of that key kept on the system, where
  the key is never written. Until the drive is next connected, the
  earlier key still opens it, whatever xOS says.
- **Starter's keyboard.** Starter gets its keys from the firmware, which
  may not report every key. Nothing checks, when a password is set, that
  it can be typed at Starter.

### What a program can reach

- **A copied program folder.** Access tells an unapproved folder by its
  empty `Settings/Access/` folder. A folder copied whole brings that
  record with it, and the outline's own example of `Copy` copies a
  program's folder.

### Messages

- **Logging and the kernel's buffer.** Logging empties it, and Logging is
  not among the services the kernel obeys.

### The desktop and daily use

- **Settings that depend on the running program.** A mail program's
  accounts or a game's controller buttons cannot be drawn from `Info`
  alone, with the program not running.
- **How much Display is asked to be.** It draws every control of every
  program, holds the keyboard and sees every password, and is one service
  that must never fall over. Words made while a program runs, such as a
  file's name, cannot come from language files.
- **Writing the format UEFI reads.** Updates, Accounts and Filesystem all
  write to Starter's part of the drive or to a recovery drive. No part is
  given the knowing how.
- **Places with no path.** The mark of a proper shutdown, Search's list,
  Resources' list for Hibernate, Supervisor's memory of how programs
  ended, what Accounts keeps, xOS's list of file types, where the
  verified mark is kept, the record of an administrator's reach that the
  person reached can read, and the inside of `/System/Settings`.
- **Names not yet chosen.** Backup's background service, the key
  combination that restarts Display, and the second Starter on Starter's
  part of the drive.

### What may be larger than it looks

- **Blink under xOS's rules.** A browser engine's parts pass connections
  to each other, which xOS forbids. Its walled-off parts start with the
  five capabilities, where on other systems they hold nothing. It is
  written in C++ and expects a system xOS does not provide. It is settled
  when the browser is built, in stage 16.

## License

- The wording of the exception for xOS's library. A program may use the
  library whatever its own licence. The words are to be taken from an
  exception already in use elsewhere, and need checking by someone who
  knows the law.

## Hardware

- Graphics cards other than the one in the first real computer.
- Battery and the rest of power management.
- More than one screen.

## Starter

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
- What the kernel does when there is no memory left to hand out, until
  parking is built. As first built it stops, with a message.

### Sharing out processor time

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

- How many cores the kernel can use. As first built it is 255. Cores past
  that number are left unused, without a word. On a computer whose firmware
  has set the interrupt controller up in the way that more cores need, the
  kernel stops with a message.
- What the kernel does when one of the processor's cores does not start.
  As first built it stops and says so.

### Programs and the kernel

- Which of the processor's own protections against leaking memory the
  kernel switches on. The list is settled in stage 4. As first built it
  switches on none.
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
- What a program shows when it notices for itself that it cannot go on. As
  first built it ends, and its line says "ended."
- What the kernel does when the First Programs file, the library in it or
  a program in it is damaged, or when the file holds more programs than
  the kernel can run. As first built it stops, with a message that says
  which.

### What the kernel writes on the screen

- The wording of the line that says how many cores are not shown. As first
  built it is "And 9 more cores."
- The wording of what the kernel says of a program it stopped, for each
  kind of fault other than the one the outline shows, and for each thing a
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

- The wording of what the kernel says for each kind of fault other than the
  one the outline shows, and for each failure it notices for itself. The
  words as first built are in `System/Kernel/Source/failure.rs`, and
  beside each
  check the kernel makes of itself.

## Date and time

- The region, and how a person changes the way dates and times are
  shown.
- By what route the time that Network fetches reaches the kernel.

## Memory

- How much memory xOS keeps reserved. The number waits until stage 10 is
  built and it can be measured.

## Filesystem

- How the filesystem is laid out on the drive.
- Which subtypes each of the seven types holds.
- How much of the drive xOS reserves for itself, and what limit a
  program's `Settings` folder and its records start with.
- How close together saves have to be to count as one version.
- Exactly what the security chip measures. It is settled in stage 12.
- Files from another system that refer to each other by name, such as a
  website's source. Converted, they lose the endings they rely on. Left
  as they came, each is `Data` and opens in Converter.

## Programs

- The format of a program file.
- What an `Info` folder contains and how it is written, for a program,
  for a driver and for a service.
- A program rolled back onto saves that its newer version wrote. The
  number on a stored form is decided for xOS's own parts and not for
  programs.
- How tools that start one another are given a place on xOS. It waits
  until after the stages of the build plan.

### The executable file and the library

- The form of the two lists in a program's `Info` folder, of what it
  offers and what it needs. As first built, nothing in the list of what
  the library offers is moved or taken away, and new things are added at
  the end.
- Where a program says which version of the SDK it was built with. As
  first built it does not say.

## Interface

- How a program describes its interface as data.
- The detailed look and layout of the desktop, the launcher, the
  notification pane and the sign-in screen, and of windows and the parts
  interfaces are made of.
- Keyboard shortcuts beyond the first set.

### The two environments

- How an environment and Display talk: how an environment learns which
  windows are open, and has its bars kept in front.

## Network

- Wired and wireless connections, and how they are set up.

## Logging, tracing and debugging

### Debugger

- How the Debugger pauses a program and looks inside it, and what small
  addition to the kernel that needs.

## Building xOS

### The tools

- Whether xOS is built in the form meant for speed. As first built every
  part is built in the form meant for finding mistakes.
