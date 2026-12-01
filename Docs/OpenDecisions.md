# xOS open decisions

This is everything about xOS that the owner has not yet decided. The
decisions themselves are in [Outline.md](Outline.md), and each area here
that the outline also has carries the same name.

An item moves out of this document and into the outline when the owner
decides it. Nothing here is to be filled in with whatever is usual.

Where an item says "as first built", it describes what the code does
today, which the owner has not yet confirmed or changed.

## Contents

- [Known not to fit yet](#known-not-to-fit-yet)
- [License](#license)
- [Hardware](#hardware)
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
- [Network](#network)
- [Logging, tracing and debugging](#logging-tracing-and-debugging)
- [Repair](#repair)
- [Building xOS](#building-xos)

## Known not to fit yet

The design as a whole is settled. These five places are known not to fit
together yet as written. Each is asked in the stage named, and has to be
settled before that stage begins.

- A full drive: who can fill it, what is freed to make room, and what
  the reserve is for. Stage 6, and stage 9a.
- Other drives: how a copy of Filesystem that holds none of the system's
  keys serves a drive that is encrypted, and which kind a backup drive
  is. Stage 6, and stage 11.
- Converting stored forms safely, and what Recovery does with them.
  Stage 9d, and stage 12c.
- What a driver installed later may ask for. Stage 9b.
- What Repair runs on. Stage 9d.

## License

- The wording of the exception for xOS's library. A program may use the
  library whatever its own licence. The words are to be taken from an
  exception already in use elsewhere, and need checking by someone who
  knows the law.

## Hardware

- Graphics cards other than the one in the first real computer.
- Battery and the rest of power management. It is settled in stage 17.
- More than one screen.
- Whether every program's library draws through the graphics card. It
  is settled in stage 15.

## Starter

- The place and names of the two Starters on Starter's part of the
  drive. A new Starter is written beside the current one under a second
  name. It is settled in stage 12b.
- What stops an older Starter that xOS once signed from being put back,
  and what tells a person that the sign-in screen is Starter's own. The
  owner has put these off until stage 12b.

## Kernel

### Sharing out processor time

- Whether the parts of xOS itself can be held to a limit. As first built
  they have all the time they ask for, so that one of them wanting every
  core would leave nothing for anything else. It is asked in stage 5.

### Programs and the kernel

- How many programs the kernel can run, how many threads one program can
  have, and how large a program can be. As first built they are 64
  programs, 1024 threads, and a gigabyte of memory laid out by the
  program's file. How many programs is asked in stage 5.
- What a program's number is. As first built it is the program's place in
  the First Programs file, counted from 1, which is also its line on the
  screen. In a named system service's call, a number of 0 stands for the
  program that asks.
- How soon a program ended at Supervisor's word is gone. As first built
  its threads that are on no core end at once, and each that is on a core
  ends when that core next comes to the kernel, a hundredth of a second
  later at most. Until the last has gone, asking for the program to be
  started again is answered no.
- What becomes of a program that gives back memory it does not have, or
  memory it has lent. As first built it is told no.
- What the kernel does when the processor will not switch on a protection
  it offers. As first built each core reads its settings back, and the
  kernel stops if one did not take.
- What becomes of a program that asks the kernel about a connection it
  does not hold. As first built it is stopped.

### What the kernel writes on the screen

- The wording of the lines and refusals added in stage 4, which the owner
  saw only as examples. As first built they are:

  ```
  Talker: 2% of the processor, 1 thread, 1 connection, 224 KB
  Late Starter: not started.
  Listener: ended by Supervisor.
  Outsider: stopped. It asked about a connection it does not hold.
  It asked the kernel for something without going through the library.
  It asked the kernel for something only a part of xOS may ask.
  It handed the kernel memory that is not its own.
  ```

- How a program's memory is written on its line. As first built it is in
  KB up to 9999, then in MB, then in GB.
- Where the notices of other people's work, such as Spleen's, are shown in
  xOS itself. It is asked in stage 9a.

### When the kernel fails

- The wording of what the kernel says when the processor will not switch
  on a protection it offers. As first built it is "The processor would not
  switch on a protection it offers."

## Drivers and system services

- Whether one USB driver serves both the keyboard and storage.
- The names and places of the helpers of Updates and of Search.

## Access control and message passing

- How long a privileged control has to be still before it counts.

### Message passing

- How much memory is kept for each program for the dead copy. The owner
  was told one page. As first built it is two, kept from the first time a
  connection of the program's is cut: one that says the connection has
  gone, and one for all the rest, so that nothing the program writes can
  wipe out the word that says it has gone.
- How many pieces can be lent through one connection at a time, and how
  large a piece can be. As first built they are 16 pieces, of 16 megabytes
  each at most.
- How a piece is numbered, and how the system service finds it. As first
  built a piece's number is from 1 to 16, and is not used again until the
  program has been told the piece was released. The system service's
  library notes each piece as the kernel tells of it, and the system
  service asks its library where the piece a message names is. How long a
  piece is comes from the kernel and never from the message. Only the
  thread that takes a program's news may ask.
- What becomes of what is lent when a connection is cut or a side goes. As
  first built a cut releases nothing. A system service that leaves a connection
  that was cut, or ends, releases every piece of it. A program's side that
  has pieces lent keeps its place in a connection that was cut until it
  has been told every piece was released.
- How many of a program's threads may wait for answers. As first built
  only one does. Other threads of the program may send, and do not wait.
- How a message is marked as an answer. As first built the top bit of its
  kind says so.
- What is done with a connection whose bookkeeping makes no sense. As
  first built the library treats it as broken, and nothing more is sent
  on it or taken from it.
- What the library offers for messages beyond the four things the owner was
  shown. As first built there are four more: a system service's side can
  leave a connection that was cut, a program can lend memory, and a system
  service's side can find a piece it was lent and release it. In the code
  they are `leave`, `lend`, `lent` and `release`, and the news of a piece
  released is `Released`.
- Whether Make Connection can name the program that asks. As first built a
  number of 0 stands for it.

## Date and time

- The region, and how a person changes the way dates and times are
  shown.
- By what route the time that Network fetches reaches the kernel.
- How the running clock is carried across a restart.
- How large a jump in the time is put to an administrator.

## Memory

- How much memory xOS keeps reserved. The number is measured as stage 10
  is built.

## Filesystem

- How the filesystem is laid out on the drive.
- How much the versions of one file may hold.
- What is done with a backup that is restored in an older form than
  xOS now reads.
- What type xOS's other files have: a system service's settings, Access's
  records, Logging's records, the Recovery file and the recovery key.
- The name of the file of settings that Settings writes in a system service's
  folder.
- Which subtypes each of the seven ordinary types holds.
- How much of the drive xOS reserves for itself, and what limit a
  program's `State` folder, its drafts, its `Cache` and its records
  start with.
- How close together saves have to be to count as one version.
- Exactly what the security chip measures. It is settled in stage 12b.
- Whether the browser comes to give arriving files their type itself, in
  place of Converter.

## Users

- What limits and records wrong guesses at a password, at Starter and
  once xOS is running, and at the passphrase of a recovery key. The owner
  has put this off until stage 12b.

## Programs

- Showing the screen to a program. It has no way yet.
- The format of a program file.
- What an `Info` folder contains and how it is written, for a program,
  for a driver and for a system service.

### The executable file and the library

- The form of the two lists in a program's `Info` folder, of what it
  offers and what it needs. As first built, nothing in the list of what
  the library offers is moved or taken away, and new things are added at
  the end.
- What the heap keeps. As first built it has eight sizes of piece, from 16
  bytes to 2048, and what it takes for those is kept for the life of the
  program. Anything larger is whole pages, given back when it is freed.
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
- Printing, pictures of the screen, and extensions for the Browser.
  None has a way yet.
- How the IDE works with a compiler from another author, since xOS's own
  programs cannot be extended. It waits until the IDE is built.

## Interface

- How a program describes its interface as data.
- How a program's menus reach the bar an environment provides. The
  library draws inside a program's own window.
- Magnifiers and on-screen keyboards, which can only be xOS's own, since
  no program sees the screen or types into another.
- Typing in a script that needs more than a keyboard layout.
- The detailed look and layout of the notification pane and the sign-in
  screen, and of windows and the parts interfaces are made of.
- How the look is drawn for a person who chooses light. It was decided in
  dark.
- Whether every selected item the library draws is marked as the selected
  item in Files is.
- Keyboard shortcuts beyond the first set.

### The two environments

- How an environment and Display talk: how an environment learns which
  windows are open, and has its bars kept in front.
- The launcher's own mark on the taskbar.
- The order of the launcher's list. The mockup shows it by name.
- How a person makes a program a favourite, where the favourites are
  kept, and what becomes of a favourite whose program is removed.

## Network

- Wired and wireless connections, and how they are set up.

## Logging, tracing and debugging

### Debugger

- How the Debugger pauses a program and looks inside it, and what small
  addition to the kernel that needs.
- The name of the switch in Settings that lets the Debugger be pointed
  at a system service or a driver.

## Repair

- What Repair runs on. Repair draws for itself and does not use Display.
  Nothing says which parts start with it, where its keys come from, which
  key held at Starter starts it, or how it knows the person is an
  administrator without Accounts.

## Building xOS

### The Workshop

- Which protections QEMU's processor is given in the tests. As first built
  it is given each one that the computer's own processor has, read from
  what Linux says of that processor. On a computer whose processor lacks
  the one that keeps a program from asking where the kernel's tables are,
  the test of the wall fails.
