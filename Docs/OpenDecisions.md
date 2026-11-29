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
- [Found in the second review](#found-in-the-second-review)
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

Readers went through all the documents before they were published. What
needed no decision was put right, and most of what needed the owner has
since been decided and is in the outline. What follows is what is left.

- **What Repair runs on.** Repair draws for itself and does not use
  Display. Nothing says which parts start with it, where its keys come
  from, or how it knows the person is an administrator without Accounts.
  It is settled in stage 12.
- **The second Starter.** A new Starter is written beside the current
  one under a second name. The name is not chosen. It is settled in
  stage 12.
- **A program's menus and the menu bar.** The library draws inside a
  program's own window. Nothing says how a program's menus reach the bar
  an environment provides.
- **Blink under xOS's rules.** A browser engine's parts pass connections
  to each other, which xOS forbids. Its walled-off parts start with the
  five capabilities, where on other systems they hold nothing. It is
  written in C++ and expects a system xOS does not provide. It is settled
  when the browser is built, in stage 16.

## Found in the second review

Seven readers went through all the documents again. What needed no
decision was put right. What follows needs the owner. Each item says what
is not settled, and not how to settle it.

### What Display draws

- Which part draws a window's frame and its four buttons, and takes the
  clicks on them.
- Which part draws search over the screen, and Settings over a program.
- How the library learns what it needs in order to draw and to save: the
  person's look, language and time zone, the environment's rules, how the
  program last ended, that it is about to be ended, and that memory is
  wanted back. A program starts connected to none of the parts that know.
- Whether a privileged control counts when it has only just appeared,
  moved, or been made as large as the window, and whether a drop counts
  on a window moved under the file.
- How a link inside flowing text, such as a mail with forty links, is
  shown and clicked.
- Whether a copy needs the person's act as a paste does, and whether a
  person is told when a program pastes.
- What on the screen is reserved for xOS: a program's real name on its
  window and its notifications, filling the screen, and a program named
  and drawn like one of xOS's own.
- What the screen reader says to tell xOS's own prompts from a program's.
- What a program hands over for an area it draws for itself: its text,
  and its own part of where the person was.
- How Settings and the program it is open over talk, and how a running
  program learns that one of its settings changed.
- Whether the Debugger can be pointed at one of xOS's own services.

### Files

- Whether a person can pick `/System`, or a program's `Data`, `Info`,
  `Access` or `Logs`, or a folder of another person's, for a program.
- What the 30 days do to a folder picked as a standing place, to a file in
  a saved state or with a draft, and to a background service's folder.
- How one file refers to another, as a project refers to its clips, and
  how a program is given those files.
- How a background service is given one of a person's files, and whether
  it shares a folder with its program.
- What brings a background service back after it crashes or its program
  is parked, and whether it can ask to be started at a set time.
- How long a file opened in another program stays with that program.
- Which types a program may put on a file it writes, which part marks an
  arriving file as `Data`, and how a program learns the ending for a
  type when it sends a file out.
- Whether the saved state, drafts, Access's record and xOS's records
  count toward a program's limit on the drive, and whether the limit is
  for each person.
- Where a program keeps what is for the whole computer.
- What shows that a file has work in a draft that is not yet in it.
- How a file written over hours is kept if the power goes, how versions
  of very large files are limited, and what is freed first when space
  runs low.
- What deleting a file does, and whether it can be undone.
- How damage to what is on a drive is noticed, in a file and in a backup.
- Whether a file or folder keeps its identity when it is restored, and
  whether an identity on a removable drive is believed.
- Which part tells what format a drive is in, and which lays out a new
  drive.

### Programs

- What a program started by another is handed, what it gives back, when
  it is ended, and whether it has a window or provides saving.
- Which part starts a program that extends another, and whether it counts
  with the program it extends.
- Whether a program can run twice for one person, and what happens when a
  file is opened for a program that is already running.
- What a copy of a background service starts with, and what becomes of
  what a copy is given.
- What the verified mark rests on, for a program that is never parked,
  and given that the library's own record is the program's word.
- Whether the Browser is updated only with xOS, when its engine needs a
  fix every week or two.
- What a program's notification can carry, and what a click on it does.
- What kinds of setting a program can describe beyond fixed choices, and
  whether a control's remembered value is a setting.
- Whether a program can say which kinds of link it opens, so that
  something can come back to it from the Browser.
- What a program with very large documents hands the library.
- Which part holds controllers and other input, and what keeps the
  screen from locking.
- Whether two programs on one computer can reach each other through
  Network.
- Whether Logs can save a program's records as a file.
- What becomes of each person's `Settings` when an administrator
  overrides a signature that does not match.
- How a program that has just been built is run and debugged. It waits
  until the IDE is built.

### People, keys and starting

- Whether a second copy of the recovery key can be made, and what the
  installer does on a stick that already holds another installation's
  key.
- What sits on Starter's unencrypted part of the drive, which part writes
  it, and how it is written safely.
- What keeps `/System` as it was while xOS is not running, given that any
  one person's password opens the drive.
- What tells a person that the sign-in screen is the real Starter's.
- What stops an older Starter or an older xOS from being started, and
  what orders the namings of a new signing key.
- Whether the time from the network is trusted for expiry and for how
  long records are kept.
- What keeps the record of an administrator's reach until the person has
  seen it, and what the Terminal is refused.
- Which part checks that a person is an administrator, for each thing
  only an administrator can do, and whether every confirmation is
  decided by Access.
- How a second person uses a computer that the first has locked, and
  whether an administrator can confirm inside another person's session.
- What works while the screen is locked, and whether signing out always
  clears the history of the clipboard.
- How the work of a backup is split between Backup, Backup Sender and
  Filesystem, whether a send picks up where it stopped, and when a
  backup is made without being asked.
- How the installer's work is split among the services, whether one copy
  of FAT Filesystem serves both Starter's part and a removable drive,
  and whether the recovery key is locked with a passphrase unless that
  is switched off.
- What Recovery runs as with nobody signed in.
- Whether an update to xOS is all or nothing.
- How far back a rollback can go once stored forms have been converted,
  and whether a restart counts as the power cycle.
- Whether Repair can be asked for, and what it offers when the fault is
  a driver or a setting.
- What is added to the kernel: powering off and restarting, writing the
  firmware's storage for another part, watching Supervisor, and learning
  the exceptions and the reserve from Resources.
- Whether Updates and Search read what they are given through a helper
  that holds nothing.
- Which driver wins when two claim one device, what an administrator is
  told a device means, and whether one USB driver serves both the
  keyboard and storage.
- Which part does each of these: working out what starts at sign-in,
  holding the list of what to reopen after an update, notifying when the
  kernel ends a program itself, reminding of a recovery drive, removing
  a person from backups, and telling which people have anything in a
  program that is being removed.
- What giving a folder a new key means when an administrator steps down,
  and whether the recovery key and the backup's key are made new too.
- Whether a service copies a small message before it checks it.
- What happens to a program that is sending as its capability is
  revoked, and whether a window's picture is frozen like a file.
- Whether every program's library draws through the graphics card. It is
  settled in stage 15.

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

- How much memory xOS keeps reserved. The number is measured as stage 10
  is built.

## Filesystem

- How the filesystem is laid out on the drive.
- Which subtypes each of the seven types holds.
- How much of the drive xOS reserves for itself, and what limit a
  program's `Settings` folder and its records start with.
- How close together saves have to be to count as one version.
- Exactly what the security chip measures. It is settled in stage 12.
- Whether the browser comes to give arriving files their type itself, in
  place of Converter.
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
- How the IDE works with a compiler from another author, since xOS's own
  programs cannot be extended. It waits until the IDE is built.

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
