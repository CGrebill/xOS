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
- [Repair](#repair)
- [Building xOS](#building-xos)
- [To settle before stage 4](#to-settle-before-stage-4)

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
- What Starter does when the firmware will not hand the computer over. As
  first built it says so through the firmware's own services, which by
  then may no longer be there to say it.
- What Starter says when its own code fails. As first built it says
  nothing, and stops.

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

### Cores

- How many cores the kernel can use. As first built it is 255. Cores past
  that number are left unused, without a word. On a computer whose firmware
  has set the interrupt controller up in the way that more cores need, the
  kernel stops with a message.
- What the kernel does when one of the processor's cores does not start.
  As first built it stops and says so.

### Sharing out processor time

- Where the tenth kept for everything else can be changed. As first built
  it is fixed in the kernel's code.
- How programs at the same level share. As first built they share equally
  at every level, and any number of programs can be at any level.
- Whether the parts of xOS itself can be held to a limit. As first built
  they have all the time they ask for, so that one of them wanting every
  core would leave nothing for anything else.
- Whether a program that did not use its share is owed it later. As first
  built it is not, beyond one second's worth. The same holds between the
  program in use and everything else, counted in the program in use's
  time, so that everything else is owed a ninth of a second's worth at
  most.
- How long a thread runs before the kernel looks again at who should have
  the core. As first built it is a hundredth of a second.
- Whose time the kernel's own work is, when it moves a core from one
  thread to the next. As first built it is counted to the program that
  runs next. That is most often the program that kept the kernel busy, as
  one that starts and ends threads without stopping does, and not always.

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
  first built it is told: the kernel answers, and the library passes the
  answer on.
- What a program shows when it notices for itself that it cannot go on. As
  first built it ends, and its line says "ended."
- What the kernel does when the First Programs file, the library in it or
  a program in it is damaged, or when the file holds more programs than
  the kernel can run. As first built it stops, with a message that says
  which. A file that holds two libraries counts as damaged.
- What the kernel does with a second fault during a first (double fault)
  that arrives while a program is running. As first built it stops that
  program, as the outline says of any fault in a program. It always means
  that the kernel's own handling of the first fault failed.

### What the kernel writes on the screen

- The wording of the line that says how many cores are not shown. As first
  built it is "And 9 more cores."
- The wording of the line that says how many interrupts nobody asked for
  have arrived. As first built it is "Interrupts nobody asked for: 3",
  which the owner was shown as an example.
- What gives way when the last line of the screen is wanted twice over: by
  the count of interrupts nobody asked for, and by a program's line or the
  line that says how many cores are not shown. As first built, whichever
  was written last stays.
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
- What type xOS's other files have: a service's settings, Access's
  records, Logging's records, the Recovery file and the recovery key.
- The name of the file of settings that Settings writes in a service's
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
  for a driver and for a service.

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

## Repair

- What Repair runs on. Repair draws for itself and does not use Display.
  Nothing says which parts start with it, where its keys come from, which
  key held at Starter starts it, or how it knows the person is an
  administrator without Accounts.

## Building xOS

### The tools

- Whether xOS is built in the form meant for speed. As first built every
  part is built in the form meant for finding mistakes.

### The Workshop

- How a test deals with a picture that catches the kernel part-way through
  writing a letter or a line. As first built it trusts what it reads only
  when two pictures in a row, a moment apart, read the same.

## To settle before stage 4

- The items marked "as first built" in this document describe what the
  code does today. They are to be confirmed, or changed, in one sitting.
- Whether two more things join the known issues, both stage 5's: that
  xOS starts where there is no fence, and that the kernel leaves no last
  message in the firmware's storage.
- Whether the outline says once, under Principles, that Settings can
  change every number, with the exceptions listed.
- Two edits to `CLAUDE.md`: the Logs program in stage 9a, and the power
  commands named as the exception to how a command is written.
- Where the picture of xOS's parts is kept, and where it is shown.
