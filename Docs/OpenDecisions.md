# xOS open decisions

This is everything about xOS that the owner has not yet decided. The
decisions themselves are in [Outline.md](Outline.md), and each area here
that the outline also has carries the same name.

An item moves out of this document and into the outline when the owner
decides it. Nothing here is to be filled in with whatever is usual.

Where an item says "as first built", it describes what the code does
today, which the owner has not yet confirmed or changed.

## Contents

- [License](#license)
- [Hardware](#hardware)
- [Starter](#starter)
- [Kernel](#kernel)
- [Drivers and services](#drivers-and-services)
- [Access control and message passing](#access-control-and-message-passing)
- [Date and time](#date-and-time)
- [Memory](#memory)
- [Filesystem](#filesystem)
- [Users](#users)
- [Programs](#programs)
- [Built-in programs](#built-in-programs)
- [Interface](#interface)
- [Network](#network)
- [Logging, tracing and debugging](#logging-tracing-and-debugging)
- [Updating xOS](#updating-xos)
- [Building xOS](#building-xos)

## License

- The wording of the exception for xOS's library. A program may use the
  library whatever its own licence. The words are to be taken from an
  exception already in use elsewhere, and need checking by someone who
  knows the law.

## Hardware

- Graphics cards other than the one in the first real computer.
- Battery and the rest of power management.
- More than one screen.
- Whether every program's library draws through the graphics card. It
  is settled in stage 15.

## Starter

- The place and names of the two Starters on Starter's part of the
  drive. A new Starter is written beside the current one under a second
  name. It is settled in stage 12.
- What stops an older Starter that xOS once signed from being put back,
  and what tells a person that the sign-in screen is Starter's own. The
  owner has put these off until stage 12.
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

## Drivers and services

- Whether one USB driver serves both the keyboard and storage.
- The names and places of the helpers of Updates and of Search.

## Access control and message passing

- How long a privileged control has to be still before it counts.

## Date and time

- The region, and how a person changes the way dates and times are
  shown.
- By what route the time that Network fetches reaches the kernel.
- Whether the seven days before an update's forms are converted start
  again at a crash that a restart cured.
- Which part counts the days on which the computer was used, what makes
  a day one of them, and where the count is kept across a restart.
- How the running clock is carried across a restart.
- How large a jump in the time is put to an administrator.

## Memory

- How much memory xOS keeps reserved. The number is measured as stage 10
  is built.

## Filesystem

- How the filesystem is laid out on the drive.
- How much the versions of one file may hold.
- Whether a program's own `Saved State` is the one file of type `System`
  that a program writes, or has an ordinary type. The library writes it
  from inside the program, so Filesystem cannot tell the two apart.
- Whether the subtype `Program` is the executable or the program file,
  and what type xOS's other files have: a service's settings, Access's
  records, Logging's records, the Recovery file and the recovery key.
- Whether a layout that is the same everywhere stands where it holds one
  thing, as a service's `Data` or a person's folder for one service does.
- Whether the system's records move from `/System/Info/Logs/` to sit in
  `/System/State/`, as a program's records sit in its `State`.
- Whose `Deleted` a file goes to when someone other than its owner
  deletes it, where it comes back to, and what is done when its name or
  its folder is taken.
- Whether a removable drive carries people at all: permissions, a lock,
  and a folder for each person in its `Deleted`. Which part starts the
  separate copy of Filesystem, and which tells the drive's format.
- Whether space is freed across people, or each person's `Cache`,
  `Deleted` and versions are freed only for that person's own saving.
- What frees the last snapshot sent to a backup drive when that drive
  never comes back.
- Whether the saved state has a limit.
- Whether clearing `Deleted` can remove one file, and whether the times
  and limits for `Deleted`, versions and records are each person's own.
- The name of the file of settings that Settings writes in a service's
  folder.
- Which subtypes each of the seven ordinary types holds.
- How much of the drive xOS reserves for itself, and what limit a
  program's `State` folder, its drafts, its `Cache` and its records
  start with.
- How close together saves have to be to count as one version.
- Exactly what the security chip measures. It is settled in stage 12.
- Whether the browser comes to give arriving files their type itself, in
  place of Converter.
- Files from another system that refer to each other by name, such as a
  website's source. Converted, they lose the endings they rely on. Left
  as they came, each is `Data` and opens in Converter.

## Users

- What limits and records wrong guesses at a password, at Starter and
  once xOS is running, and at the passphrase of a recovery key. The owner
  has put this off until stage 12.

## Programs

- Whether a rollback of a program takes drafts back, who may roll one
  back, and how each person is told and offered back what was taken.
- How a setting is changed from inside a program, and whether a setting
  can be a text or a number.
- Whether a tool can send messages while it runs, be lent a folder, and
  be started by any program. By what route its messages travel.
- Whether a program or a background service is told when a folder it
  holds changes.
- Whether a program that changes a picked file keeps the file's type.
- Whether a part of the saved state can be marked as left out.
- Filling a password into another program, showing the screen to a
  program, and running an installed tool from the Terminal. None has a
  way yet.
- The format of a program file.
- What an `Info` folder contains and how it is written, for a program,
  for a driver and for a service.
- How the IDE works with a compiler from another author, since xOS's own
  programs cannot be extended. It waits until the IDE is built.

### The executable file and the library

- The form of the two lists in a program's `Info` folder, of what it
  offers and what it needs. As first built, nothing in the list of what
  the library offers is moved or taken away, and new things are added at
  the end.
- Where a program says which version of the SDK it was built with. As
  first built it does not say.

## Built-in programs

- Blink under xOS's rules. A browser engine's parts pass connections to
  each other, which xOS forbids. Its walled-off parts start with the six
  capabilities, where on other systems they hold nothing. It is written
  in C++ and expects a system xOS does not provide. It is settled when
  the browser is built, in stage 16.
- How a program that has just been built is run and debugged. It waits
  until the IDE is built.

## Interface

- How a program describes its interface as data.
- How a program's menus reach the bar an environment provides. The
  library draws inside a program's own window.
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
- The name of the switch in Settings that lets the Debugger be pointed
  at one of xOS's own services or drivers.

## Updating xOS

- What Repair runs on. Repair draws for itself and does not use Display.
  Nothing says which parts start with it, where its keys come from, which
  key held at Starter starts it, or how it knows the person is an
  administrator without Accounts.
- Whether converting an update's forms is the moment the earlier xOS can
  no longer be started: the lowest version rises, Repair starts from the
  current `/System`, and going back is done only from Recovery.
- Where a driver installed later sits, since xOS's signature is over one
  list and an update replaces xOS whole. Whether the Browser, updated on
  its own, has a list and a lowest version of its own.

## Building xOS

### The tools

- Whether xOS is built in the form meant for speed. As first built every
  part is built in the form meant for finding mistakes.
