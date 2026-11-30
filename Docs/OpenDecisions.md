# xOS open decisions

This is everything about xOS that the owner has not yet decided. The
decisions themselves are in [Outline.md](Outline.md), and each area here
that the outline also has carries the same name.

An item moves out of this document and into the outline when the owner
decides it. Nothing here is to be filled in with whatever is usual.

Where an item says "as first built", it describes what the code does
today, which the owner has not yet confirmed or changed.

## Contents

- [Found in review](#found-in-review)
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

## Found in review

Readers went through all the documents twice before the work went on.
What needed no decision was put right, and most of what needed the owner
has been decided and is in the outline. What follows is what is left.

- **What Repair runs on.** Repair draws for itself and does not use
  Display. Nothing says which parts start with it, where its keys come
  from, which key held at Starter starts it, or how it knows the person
  is an administrator without Accounts.
- **The second Starter.** A new Starter is written beside the current
  one under a second name. The name is not chosen. It is settled in
  stage 12.
- **A program's menus and the menu bar.** The library draws inside a
  program's own window. Nothing says how a program's menus reach the bar
  an environment provides.
- **Blink under xOS's rules.** A browser engine's parts pass connections
  to each other, which xOS forbids. Its walled-off parts start with the
  six capabilities, where on other systems they hold nothing. It is
  written in C++ and expects a system xOS does not provide. It is settled
  when the browser is built, in stage 16.
- **The Debugger's switch.** The name of the switch in Settings that
  lets the Debugger be pointed at one of xOS's own services.
- **Running what was just built.** How a program that has just been
  built is run and debugged. It waits until the IDE is built.
- **The graphics card.** Whether every program's library draws through
  it. It is settled in stage 15.
- **The USB driver.** Whether one driver serves both the keyboard and
  storage.
- **Small jobs with no part.** Which part removes a person from the
  backups, tells which people have anything in a program that is being
  removed, and says that an older backup still opens to an earlier key.
- **Search's list of programs.** The layout gives Search a kept list of
  programs and settings, and the launcher's section says programs are
  found by scanning `/Programs`.
- **The helpers.** The helpers of Updates and of Search have no names or
  places.
- **Numbers not yet chosen.** How long a privileged control has to be
  still, how much the versions of one file may hold, and how large a
  jump in the time is put to an administrator.

### Found in the last review before publishing

Keys and starting:

- What is checked at each start besides `/System/Data`: a driver signed
  by its own author, the built-in programs in `/Programs`, and Access's
  record of what an administrator agreed.
- Which part writes which snapshot to start from and the lowest version
  allowed, and where an administrator rolls xOS back from while it runs.
- Whether a new password, or removing a person, makes new keys. As
  written, an old locked key and its old password still open the drive.
- What limits and records wrong guesses at a password, at Starter and
  once xOS is running, and at the passphrase of a recovery key. The owner
  has put this off for now.
- What stops an older Starter that xOS once signed from being put back,
  and what tells a person that the sign-in screen is Starter's own.
- Whether an update's forms are converted as soon as it has been seen to
  work, or only when the next update arrives. As decided, one start that
  reaches the desktop converts them, and a fault that shows later meets
  a rollback with newer forms.
- When an update to a program, or to a driver that did not ship with xOS,
  has been seen to work.
- Whether the passphrase of a recovery key is ever tested before the day
  it is needed, and whether the last administrator can be removed.
- What happens when the firmware forgets its list of what to start, and
  whether xOS's key is added beside the firmware's own keys or in their
  place.
- In Recovery, which part opens the drive and asks for the passphrase,
  and which programs set passwords, roll back and restore.

Files:

- Where `Deleted` sits, and what its being isolated covers. Whether
  `Delete` in the Terminal stays final, and whether what a program
  deletes inside its own folder goes to `Deleted`.
- The whole order in which space is freed, with `Deleted` and the last
  snapshot sent in it, and whether drafts have a limit.
- Whether what a program can fetch again, such as a cache, is kept apart
  from what it cannot, with a limit of its own and left out of backups.
- How many backups are kept when one is made every day. Three is three
  days.
- What the 30 days are counted on while the computer is switched off.
- Whether a removable drive in xOS's own format is read by Filesystem
  itself, which holds every key, and whether a drive connected while the
  screen is locked is read at all.
- Who may write a program's `Content`, whether it can be picked, and who
  changes its limit.

Programs:

- By what route a program asks to close a tool or a background service
  that it started.
- What a background service keeps of what a person gave it, from one run
  to the next, and whether a folder picked in Settings reaches it.
- Whether a program that extends another is a tool in everything, or
  keeps its connection while it runs.
- Whether a program has to say in its own `Info` that it may be started
  as a tool, and by whom, and whether a tool is listed in the launcher.
- How a tool or an extension is asked about a larger thing it reaches
  for, having no window.
- Whether the answer about a kind of link is remembered, whether there
  is a default program for a kind, and whether xOS's own kinds can be
  listed.
- Which files the control for a set of files can name.
- Which part draws a setting that needs the program's own code.
- What a click on a background service in the system tray does.
- Whether two programs that add a subtype of the same name share it, and
  whether a program can open a picked file of a type it does not
  declare.
- What each helper holds, and for how long.
- Which part tells which: Supervisor telling Access that a program
  ended, Accounts telling the services who signed in and out, Display
  telling Accounts that the person is idle, Filesystem telling Access
  when a file was last used and telling Search what changed, the library
  telling Access which files have a draft, and which part answers
  whether a program is verified.
- Whether Settings writes a service's folder in `/System/Settings` or
  asks the service.
- Whether a file opened from search, or from the desktop, counts as the
  person picking it.
- Whether a program can bring its own window to the front or move it,
  and what the act is that lets it fill the screen.
- How a signer's name and a program's own words are shown inside xOS's
  prompts, and whether a program can take the name of one of xOS's
  parts.
- Whether sound from a program that is not in front keeps the screen
  from locking.
- Whether signing a person out from the locked screen needs another
  person's password, is recorded, and parks their programs or closes
  them.
- Whether Updates asks Supervisor to end a program, or only ever asks
  Resources to park one.
- Whether xOS backs a program's saves up before removing it, or leaves
  that to the person.
- What Activity's tabs are: one for all the devices, or one for each.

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
