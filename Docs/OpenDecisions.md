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
- [Repair](#repair)
- [Building xOS](#building-xos)
- [Put to the owner, and waiting for an answer](#put-to-the-owner-and-waiting-for-an-answer)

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
  built it is not, beyond one second's worth.
- How long a thread runs before the kernel looks again at who should have
  the core. As first built it is a hundredth of a second.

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
- How the running clock is carried across a restart.
- How large a jump in the time is put to an administrator.

## Memory

- How much memory xOS keeps reserved. The number is measured as stage 10
  is built.

## Filesystem

- How the filesystem is laid out on the drive.
- How much the versions of one file may hold.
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
- Files from another system that refer to each other by name, such as a
  website's source. Converted, they lose the endings they rely on. Left
  as they came, each is `Data` and opens in Converter.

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
- How the IDE works with a compiler from another author, since xOS's own
  programs cannot be extended. It waits until the IDE is built.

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

## Repair

- What Repair runs on. Repair draws for itself and does not use Display.
  Nothing says which parts start with it, where its keys come from, which
  key held at Starter starts it, or how it knows the person is an
  administrator without Accounts.

## Building xOS

### The tools

- Whether xOS is built in the form meant for speed. As first built every
  part is built in the form meant for finding mistakes.

## Put to the owner, and waiting for an answer

These came out of the last review of the documents. They keep the numbers
they were asked under, so that an answer can name one. Each moves to the
outline, or to its own area above, once it is answered. One marked
"changes" would alter something already decided.

From the seven readers:

1. Converting under a closed lock: each part writes the new form from
   then on, and converts older things when they are next opened.
2. Days of use counted for each person, for what is theirs (changes).
3. After a rollback, Updates tells each person and offers back what was
   taken once the program is updated again.
4. A share of the drive for each person, set by an administrator.
5. The reserve only for xOS's own writing and the next update, with room
   held for each saved state.
6. A program told which limit it hit, and able to ask how much room is
   left.
7. Only `Cache` freed without asking, and the person asked before older
   versions go (changes).
8. A `Cache` file that its running program has open is not freed.
9. The library asks before closing a document whose draft was not kept
   (changes).
10. New forms written beside the old, and the lowest version raised only
    after the first good start on them.
11. Recovery reads the form numbers first, never goes below the lowest
    version, and writes only the form it finds.
12. The two numbers read before the drive opens kept beside the lowest
    version, each between a least and a most, and Repair able to start
    with xOS's settings as shipped.
13. The kind of a drive chosen by an administrator when it is laid out,
    and written on it.
14. A backup drive as a sealed store that only Backup shows (changes).
15. Supervisor tells the kernel which copy of Filesystem is the system
    drive's.
16. A later driver lists only its devices and the one service its kind
    serves.
17. A later driver is a driver in every way, with its own `State`.
18. The snapshot before a driver is installed is of the driver's folder.
19. While locked: a hub counts with the keyboard and mouse, a device in
    use at Lock is served on return, a keyboard and mouse run only by
    xOS's own drivers, and a second keyboard needs a yes.
20. Park by hand leaves a sign-in background service running, and a park
    for memory ends it and starts it again (changes).
21. Network fetches for Updates and the helper only unpacks; a helper is
    a kind of its own (changes).
22. Access takes the microphone and camera at Lock, and the person is
    asked the first time a lock would cut a recording.
23. The control that opens Settings is a privileged control, and Settings
    opened over a program changes only that program's settings.
24. A tool's answer holds only under that starter, a tool can lend on
    what it was lent, and a starter can lend a folder in its own `Cache`.
25. A notice that a folder changed says which item changed and how.
26. A notification may stay while its sender keeps it up (changes).
27. The mouse held inside a program that fills the screen, and which of
    the frame's buttons lets a program fill it.
28. xOS's records about a program limited for that program, with a
    repeated thing kept as one record and a count.
29. A rollback, a restore and installing again keep every record a
    person has yet to be told of.
30. Everyone told when a recovery key is made or copied, or a person is
    made an administrator.
31. The Terminal unable to read the keys Accounts and Filesystem keep
    (changes).
32. xOS runs on the time it last knew until an administrator answers
    about a jump.
33. An ending that xOS's table or another signer's program holds cannot
    be claimed.
34. Accounts passes a typed password and the locked key to Filesystem,
    and the lock opening is the check.
35. Work for no program runs at the third level, and a service's queue
    is served by the level of whose work it is (changes).
36. Starter's sign-in moves into stage 12a.
37. The items marked "as first built" confirmed in one sitting before
    stage 4.
38. Two more known issues, both stage 5's: xOS starts where there is no
    fence, and the kernel leaves no last message in the firmware's
    storage.
39. One rule that Settings can change every number, with its exceptions.
40. Two edits to `CLAUDE.md`: the Logs program in stage 9a, and the
    power commands named as the exception.

From the reader in a user's chair:

1. xOS says what only the recovery key can open, at install, when a
   backup place or second drive is picked, and before a key is replaced.
2. xOS says that a new key ends the spare recovery drives, and keeps the
   earlier key until every drive is brought over.
3. xOS says that a removable drive is not encrypted, when it is written.
4. Settings says that nothing protects against a failed drive until a
   backup drive exists.
5. xOS says that the weakest password guards the computer, whenever a
   person is added.
6. What "verified" tells a person, or another word for it.
7. The power menu names what Hibernate and a restart do not bring back.
8. Settings says beside the lock timer what holds it off.
9. A reminder when a backup is missing or overdue, and a second place
   for backups. Thinning backups by age (changes).
10. A warning before the program in use is parked (changes).
11. A terminal for every person, within their own reach (changes).
12. Files browsing a drive in another system's format, through Converter.
13. A setting that installs updates from the same signer by itself
    (changes).
14. Sign Out able to park, by choice (changes).
15. Limits by person for a child's account.
16. Printing, pictures of the screen and extensions for the Browser.
17. Magnifiers and on-screen keyboards as xOS's own.
18. Deleting for good outside Settings (changes).
19. Installing by confirmation in another person's session (changes).
20. An off switch for each notice that is shown often.
21. Converting arriving files by default.

From the reader on the role of an operating system:

1. Whether what xOS requires of a program is an offer a program may
   decline, or the terms on which a program may exist.
2. An administrator connecting any two programs, in Settings (changes).
3. An administrator giving another program what one of xOS's own
   programs ships with (changes).
4. A program also changing its own settings, having declared them
   (changes).
5. A window that is all blank area with no penalty, and a look that can
   be replaced.
6. xOS giving an arriving file its type by itself wherever it knows the
   type, with Converter for the rest.
7. The notice that a program is unverified dropped, with the record kept
   in Settings and Activity (changes).
8. Asking only where a yes gives away something of the person's.
9. Whether blocking advertisements and downloading videos can be
   switched off, and whether a built-in program can be removed.
10. A limit on memory for each program, so that one that leaks is parked
    before the program in use (changes).
11. A promise that what the library offers a program stays offered.
12. What a program is told when something is refused, and whether the
    person said no.
13. Sharing out the network's capacity as the processor is shared.
14. Work with nobody signed in, scripts, and work at a set time for the
    whole computer, or a plain statement that xOS does none of these.
15. The network's edge: whether a program may accept a connection from
    outside, what filters what comes in, a person's own limit on where
    a program connects, and seeing a program's connections.
16. Resting idle cores, the processor's speed and its temperature.
17. What a person is told about a device that has no driver.
18. Typing in a script that needs more than a keyboard layout.
19. A check from time to time of what is never read, a second copy
    across drives, and a drive's own warnings.
20. A statement in the outline of what xOS takes an operating system to
    be for.
