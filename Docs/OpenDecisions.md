# xOS open decisions

This is everything about xOS that the owner has not yet decided. The
decisions themselves are in [Outline.md](Outline.md), and each area here
has the same name as the area of the outline it belongs to.

An item moves out of this document and into the outline when the owner
decides it. Nothing here is to be filled in with whatever is usual.

Where an item says "as first built", it describes what the code does
today, which the owner has not yet confirmed or changed.

## Contents

- [Who does what](#who-does-what)
- [License](#license)
- [Hardware](#hardware)
- [Starter](#starter)
- [Kernel](#kernel)
- [Access control and message passing](#access-control-and-message-passing)
- [Memory](#memory)
- [Filesystem](#filesystem)
- [Users](#users)
- [Programs](#programs)
- [Interface](#interface)
- [Logging, tracing and debugging](#logging-tracing-and-debugging)
- [Installing xOS](#installing-xos)
- [Updating xOS](#updating-xos)
- [Building xOS](#building-xos)
- [Areas not yet discussed](#areas-not-yet-discussed)

## Who does what

The outline gives each of these jobs to "xOS", or describes it without
saying which part does it. Each needs a part named, so that no two parts
share a job without a stated reason. Until the owner decides,
[Architecture.md](Architecture.md) puts none of them under any part.

### System prompts and passwords

- Which part puts a system prompt on the screen. Access decides and asks.
  Display keeps system prompts.
- Which part asks what is asked when a program is installed, and where
  the answers are kept. Access's list is kept for each person, and these
  answers are for the whole computer.
- Which part catches the Meta key and P, draws the locked screen, and
  checks a password while xOS is running: at Lock, on waking from Sleep,
  and where an administrator confirms.
- Which part asks which program opens a file where there is no default,
  and keeps the table of which programs understand which types.
- Which part has a link or a file opened in another program.
- Whether a system prompt can appear when the person has done nothing, as
  when a background service started at sign-in reaches for something for
  the first time.

### Starting and ending programs

- Who may ask Supervisor to start a program, and by what route: the
  launcher, Files, search, a notification's offer to reopen, the start at
  sign-in, and Hibernate bringing programs back.
- Which part gives an ordinary program its five capabilities, and gives a
  built-in program the ones it ships with, after checking xOS's
  signature.
- Which part makes the connections that are needed before Access is
  running.
- Which part has a program ended in each case: its last window closes, a
  person closes a background service from the system tray, the Park
  button, Hibernate, signing out, an update, and a program that has
  stopped answering.
- Which part notices that a program has stopped answering.
- Which part remembers how a program last ended, whether closed, parked
  or crashed, and tells the library, since that settles which part of the
  saved state is used.
- How the library's last write, before a program is closed or parked,
  fits with parking never waiting on a program.
- Whether a background service that crashes is restarted.

### The session and power

- Which part carries out Lock, Sign Out, Sleep, Hibernate, Restart and
  Shut Down, and which shows the power menu.
- Which part locks the screen after the set time.
- Which part leaves the mark of a proper shutdown.

### People and keys

- How who signed in at Starter, and what opens that person's own lock,
  reach Accounts and Filesystem. Starter hands the kernel the keys to the
  drive, and the kernel gives them to nothing but Filesystem.
- Which part shows the sign-in screen once xOS is running, after a person
  signs out.
- Which part adds and removes a person, creates and removes their
  folders, makes and unmakes an administrator, and sets a new password.
- Which part keeps each person's key and the administrators' copies.
- Which part keeps what Starter reads in step: the names of the people,
  and the keyboard layout in use. Starter never writes.
- Which part keeps `/System` closed to anyone who is not an
  administrator, and keeps the Terminal and the Debugger to
  administrators.
- Which part records an administrator's reach into what is another
  person's.

### Installing, updating and removing

- Which part does each of these: checking a program file's signature,
  the checks made at install, comparing what programs offer and need,
  the warning before a program is removed, clearing a default program,
  and deleting a removed program's snapshot. The outline names Updates
  only for unpacking, fetching and taking the snapshot.
- What happens when an administrator puts a folder into `/Programs`, or
  deletes one, by hand in Files or the Terminal: whether that is an
  install or a removal, and what makes the rest of it happen.
- How Access drops what a removed program had been given to people who
  are not signed in, when its list is under each person's lock.
- Which part installs a driver into `/System`, updates xOS itself, and
  updates Starter on its part of the drive.
- Which part refuses to start a program whose needs are not met, and
  offers to roll it back.
- Which part writes a recovery drive, since no program can be given the
  key, and which reminds an administrator that one is out of date.

### Snapshots and backups

- Which part makes a snapshot, keeps to the limit, deletes one and rolls
  back to one. The outline lists snapshots under Filesystem, has Updates
  take one before an update, and has Backup do the backing up.
- What Backup does that Settings and Updates do not, now that a snapshot
  and a backup are the same thing, and whether "where snapshots are kept"
  and "the place picked for backups" are one setting or two.
- Which part sends the snapshot from before an update to the other drive
  once the update has worked.
- Which part offers the roll back at startup, and which does it. Starter
  never writes. Only an administrator can roll back, and only the names
  of the people are kept where Starter can read them.
- What shows that an update has worked. The outline says it is a person
  signing in after it, and signing in happens in Starter, before the
  updated xOS has started.
- Whether keeping three applies to the snapshots of one program, and to
  snapshots kept on another drive.
- Whether a new recovery key opens backups that were made before it, on
  drives that were not plugged in when it was made.

### Records

- Which part records that a program started, ended or crashed. The
  outline gives it to the library, which is inside the program and cannot
  see its own crash. The kernel tells Supervisor.
- Which part records each capability given or refused: the library, or
  Access, which does the giving.
- Which part writes the system's own records that a program was
  installed, crashed and was removed.
- Which part sees whether a program answers promptly, gives back memory
  and comes back from being parked, and which works out from the record
  whether it is verified.
- How Activity, which is a program, is given what the kernel tells only
  xOS's own services.

### The desktop

- Which part draws a program's menus in the menu bar. An environment
  provides the bar, and Display settles where a program's menus go.
- Which part provides the notification pane, the power menu and the
  window search is drawn in.
- How the system tray learns what is running, and has a background
  service closed.
- Whether both environments run or only the one a person has chosen, and
  which part switches between them.
- Which part provides the screen reader, larger text and high contrast.
- How a program that is playing sound comes to count as in use. Only
  Display tells the kernel which program is in use, and it is Sound that
  knows who is playing.
- Which part sends each notification. Display shows them all. No sender
  is named for: a driver or a service restarted, a program parked or
  crashed, memory full, a program's state changed, the steps of a
  snapshot, and what an administrator is told about updates.

### Parking and memory

- Which part asks programs to give back memory they can rebuild, and
  when.
- Which part keeps the memory xOS reserves for itself.
- How Supervisor learns that a driver or a service has gone over its
  limit on memory.

## License

- The wording of the exception for xOS's library. A program may use the
  library whatever its own licence. The words are to be taken from an
  exception already in use elsewhere, and need checking by someone who
  knows the law.

## Hardware

- What xOS does about processors that can be made to leak memory from one
  side of the wall between programs to the other. As first built it does
  nothing about them.
- When a driver for a camera is written. The camera is the outline's
  standing example of a capability, and no driver for one is in the order
  of drivers or in any stage.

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
- What says which level a program is at once the First Programs file is
  gone, in stage 6, and before there is a desktop to say which program is
  in use, in stage 8.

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

## Access control and message passing

### Capabilities

- Whether an administrator is asked each time the Debugger is pointed at
  a program. The outline says the Debugger is given its power by Access
  after an administrator has agreed, and also that it ships with its
  capabilities already given.

### Message passing

- The shape of a message, and how a service says whose work it is doing.

## Memory

- How much memory xOS keeps reserved. The number waits until stage 10 is
  built and it can be measured.
- Whether an exception from parking is set for the whole computer or by
  each person for themselves.

## Filesystem

- Which other systems' formats the conversion program reads first.
- Whether the conversion program can be set to convert without being
  asked each time.

## Users

- Which environment a new person starts with.

## Programs

### The executable file and the library

- The form of the two lists in a program's `Info` folder, of what it
  offers and what it needs. As first built, nothing in the list of what
  the library offers is moved or taken away, and new things are added at
  the end.
- Where a program says which version of the SDK it was built with. As
  first built it does not say.
- What the SDK holds besides the library, and where it sits in the
  repository.

### What xOS requires of a program

- What xOS does with a program that does not answer promptly, give back
  memory or read what an older version saved, beyond recording it,
  showing it in the settings and taking away the verified mark.
- Whether an unverified program is held back in any way.
- Whether the compatibility program itself has to provide saving and name
  the parts of its interface, being an ordinary program.
- How xOS holds a program to running only when needed, and to giving back
  what it is not using.

## Interface

### Search

- Which service does the searching.
- How search reads inside a file whose format belongs to one program.
- What can follow `Changed:`.

### Accessibility

- What a program that draws for itself owes search, which cannot see
  inside the blank area. A web page is drawn in one.

### The two environments

- What the two environments are called, and so the names of their folders
  in `/System/Data/Services/`.
- Where the system tray sits in each of the two environments.
- How an environment and Display talk: how an environment learns which
  windows are open, and has its bars kept in front.
- The word "environment" now means two things: the recovery environment,
  and the two environments of the desktop. One of them needs another
  word.

### Terminal

- The first set of commands.

## Logging, tracing and debugging

- How the kernel hands over its records, and what small addition to the
  kernel that needs.
- How the records are read before there is a desktop to show them on, and
  before there is a filesystem to keep them in.

### Debugger

- How the Debugger pauses a program and looks inside it, and what small
  addition to the kernel that needs.

## Installing xOS

- How the keyboard layout that Starter uses is chosen. The installer asks
  for two things and nothing else.

## Updating xOS

- What a restart for an update brings back of what was open.

## Building xOS

### The repository

- Where the source of an `Info` folder sits. The repository leaves out
  the `Data` level because nothing sat beside it, and every driver,
  service and program has an `Info` folder that someone writes.

### The tools

- Whether xOS is built in the form meant for speed. As first built every
  part is built in the form meant for finding mistakes.

## Areas not yet discussed

These areas have not been discussed at all. Nothing is assumed about any
of them.

Formats:

- The format of a program file.
- What an `Info` folder contains and how it is written, for a program,
  for a driver and for a service.
- How a program describes its interface as data.
- How the filesystem is laid out on the drive.
- Which subtypes each of the seven types holds.

Hardware:

- Graphics cards other than the one in the first real computer.
- Battery and the rest of power management.
- More than one screen.

System:

- How the date and the time are shown, and the region.

Interface:

- The detailed look and layout of the desktop, the launcher, the
  notification pane and the sign-in screen, and of windows and the parts
  interfaces are made of.
- Keyboard shortcuts, other than those for search, for the history of
  the clipboard, and the one pressed before a password.

Network:

- Wired and wireless connections, and how they are set up.
