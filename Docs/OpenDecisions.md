# xOS open decisions

This is everything about xOS that the owner has not yet decided. The
decisions themselves are in [Outline.md](Outline.md), and each area here
has the same name as the area of the outline it belongs to.

An item moves out of this document and into the outline when the owner
decides it. Nothing here is to be filled in with whatever is usual.

Where an item says "as first built", it describes what the code does
today, which the owner has not yet confirmed or changed.

## Contents

- [Found in review](#found-in-review)
- [Hardware](#hardware)
- [Starter](#starter)
- [Kernel](#kernel)
- [Memory](#memory)
- [Filesystem](#filesystem)
- [Users](#users)
- [Programs](#programs)
- [Interface](#interface)
- [Logging, tracing and debugging](#logging-tracing-and-debugging)
- [Updating xOS](#updating-xos)
- [Building xOS](#building-xos)
- [Areas not yet discussed](#areas-not-yet-discussed)

## Found in review

All five documents were read end to end for decisions that clash with each
other, and for things the design quietly relies on without saying so. What
was found is here, grouped by the stage of the build plan that cannot be
built until it is settled. Each item says what pulls against what.

### Before stage 4, connections

- **What the kernel checks, and what a service checks.** The outline says
  a capability is enforced by the kernel, in one place, so that a service
  cannot forget to. The kernel can only decide whether two parts are
  connected at all, and it does not look at the messages. Which file,
  which site, which person, and playing against recording all have to be
  checked by Filesystem, Network and Sound. Either the services enforce
  the fine detail, and the outline says so, or every single file is a
  connection of its own.
- **Which programs the kernel takes orders from.** A program has four
  calls. Nothing says how Supervisor starts and ends programs, how Access
  has a connection made or removed, how Display says which program is in
  use, how a driver reaches its device, or how Parking learns that memory
  is short. Nor how the kernel knows that it is Supervisor asking and not
  some other program.
- **What the kernel's five jobs leave out.** The list is closed, yet the
  design needs the kernel to tell Supervisor when a program stops, to give
  Activity its figures, to hand records to Logging and to help the
  Debugger. Each is small. Together they are a sixth job that is not on
  the list.
- **Who restarts Supervisor.** Supervisor restarts every driver and
  service that crashes. The kernel starts the first programs and no
  others. Nothing restarts Supervisor itself.
- **A program runs for a person.** Capabilities say what a program may do,
  and permissions say what a person may do. Nothing says that a program is
  also held to the permissions of the person it is running for. Without
  that, Files or Search, which can see files, would show one person
  another's.
- **More than one person signed in.** This was already open. It is here
  because a dozen decided things assume the answer: "the program the
  person is using", "the current person's folder", one clipboard, one
  sign-in before xOS starts. It shapes what a message has to carry.

### Before stage 5, Supervisor and the first drivers

- **Fencing in a driver.** A driver is to hold only what its `Info` lists,
  and nothing installed is ever added to the kernel. A device that can
  write to memory directly can reach all of it, unless the processor is
  set to fence it in. That needs hardware the outline does not require,
  and work from the kernel that is not on its list.
- **The date and the time.** They are listed as something nothing waits
  on. Logging's records, the dates on files, the 30 days records are kept,
  and the `Changed:` filter all need them, from stage 5 on.
- **Time used on a program's behalf.** Shares are counted by program, and
  the parts of xOS always get time. All drawing, file work and networking
  is done by those parts for programs. A program at the lowest level that
  floods Display with work spends unlimited time at the highest. And a
  music player in the background shares one tenth with everything else.

### Before stage 6, the filesystem

- **The keys.** Each person's folder stays locked until they sign in.
  Against that: a file shared in place sits inside its owner's locked
  folder; an administrator can see and search everyone's files; and
  nothing says whether an administrator's key is always in use or only on
  a deliberate act. Making someone an administrator, and unmaking one, are
  not covered either. This has to be settled before the layout on the
  drive is.
- **What Starter has to be able to do.** The kernel lives in `/System`, on
  the encrypted drive, and Starter shows the sign-in screen. So Starter
  needs to read xOS's own filesystem and unlock it, with no Filesystem
  service running. It also has to hand the kernel enough programs to
  reach the drive at all: Supervisor, the drive's driver and Filesystem.
  The list of people has to be readable before the drive is unlocked,
  which is a second thing left unencrypted. The keyboard's layout at that
  screen is not decided.
- **Who holds the keys when Filesystem restarts.** A service that crashes
  is restarted and carries on. Filesystem holds every key in its memory,
  and the password is gone by then.
- **What a snapshot of the system covers.** `/System` holds xOS itself,
  and also the settings, the people, the records and any driver installed
  since. Rolling all of that back brings back old passwords and removed
  people. Rolling back only xOS itself needs saying. Starter is outside
  any snapshot. A program updated since may need a newer xOS than the one
  rolled back to. Nothing says who may choose to roll back, or what shows
  the choice.
- **What counts as a change, for file versions.** Three older versions
  are kept. The library writes saved states and drafts every five seconds,
  and records are written all the time. If each write is a version, three
  versions last fifteen seconds. Nothing says which files are versioned,
  or whether saving a document is all or nothing.
- **A program's reach inside its own folder.** A program can read and
  write its person's folder. Its records are kept there, though it is
  meant only to send them and never to read them back. Its capabilities
  are "kept with its settings", where it could copy one and put it back
  after the person revoked it.
- **No driver for USB storage.** The order of drivers has none. The
  recovery drive, Converter, Backup and `/Volumes` on the owner's desktop
  all need one. From stage 6 xOS starts from its own drive, and it is not
  installed on the desktop until stage 12, so for six stages there is no
  way to try it on the real computer, which rule 6 asks for.

### Before stage 8, people and the desktop

- **What a capability for a file names.** The path, or the file itself. By
  path, a different file put there becomes readable unpicked. By the file,
  a capability and a draft can outlive what they belong to. Also not
  said: reading against changing, older versions, a whole folder, and
  whether un-sharing is checked each time.
- **What makes a built-in program xOS's own.** Terminal ships with the
  power to reach everything, and lives in `/Programs` like any program.
  Nothing stops an installed program from listing the same in its `Info`,
  or from replacing Terminal through the administrator's override.
- **An update can widen what was agreed.** An update replaces `Info`,
  which holds the list of what a program may ask for and the sites it may
  reach. A yes to one site can become a yes to more, unasked. The
  administrator's override of a signature hands every stored yes to a
  different author.
- **Connected programs pass on what they hold.** Capabilities cannot be
  passed, but contents can. A program can hand a picked file to its
  extension, and an extension with the network can send it on. One
  administrator's answer at install covers every other person's files.
  Nothing says whether a built-in program with wide powers can be
  extended.
- **Background services.** xOS does not close one itself. Yet parking ends
  whichever program was touched least, which is always the one with no
  window, and signing out closes every program. Nothing says what starts
  one, whether one has to provide saving, or how the question asked at
  install fits with the question asked "the first time". The word
  "service" also now means two different things.
- **Closing, and windows.** A program is closed by a button on a window.
  Nothing says what happens when a program has several windows, and the
  three buttons beside Park were never decided. Signing out is to save
  first, and a program can also be ended at any moment.
- **Work kept as a draft is seen by one program only.** The document on
  the drive stays as it was. Backup, search, sharing and every other
  program see the old one. Nothing says how a person throws a draft away.
- **No lock.** There is no locked screen, no question on waking from
  Sleep, and no way to sign out in the power menu. Sleep keeps every key
  in memory. A program can also draw a convincing copy of a password
  question, since every interface looks alike.
- **After the power is cut.** Saved states are still on the drive. Nothing
  says whether a program then comes back as if it had crashed, been
  closed, or been parked.
- **Everyday needs outside the five capabilities.** Playing a sound,
  opening a link in the browser, showing a notification and reading the
  date are none of the five, and none is a "larger thing" to ask a person
  about.
- **Each person's settings inside `/System`.** `/System` is closed to
  anyone who is not an administrator, and each person's own system
  settings are kept inside it.
- **What the requirements rest on.** A program that does not provide
  saving, or names for its parts, "does not build". The build is the
  developer's own. Nothing at install can tell. "No data is lost" and "the
  screen reader works in every program" rest on that.

### Before stage 9, programs

- **Removing a program removes other people's work.** Drafts and saves are
  in the program's folder so that nothing is left behind. An administrator
  who removes a program destroys them for everyone, unasked. Some things
  are left behind all the same: each person's choice of default program,
  files of a subtype the program defined, its snapshot, and its
  background service.
- **Files that arrive over the network.** Only Converter turns an
  extension into a type, for files a person chooses. A download, an
  attachment and the contents of an archive all arrive inside other
  programs.
- **The licence, and programs by other people.** xOS is under the GPL,
  version 3 only. Every program is joined to xOS's library, and a small
  part of the library is built into each. With no exception stated, that
  may oblige every program to be under compatible terms. This needs
  checking by someone who knows the law.
- **Who starts an update.** Nothing says whether updates are fetched
  without being asked, or whether the built-in programs are updated with
  xOS or apart from it.

### Before stage 10, parking

- **Memory for the work of parking.** Parking, Display's notification and
  a last write all need memory at the moment there is none. Programs are
  chosen by how long they went untouched, not by size, so one growing
  program in use pushes out all the rest. Things that are never parked
  can fill memory too.

### Before stage 12, locks and the installer

- **Moving the recovery key.** No program can be given the key. It is to
  be moved to a USB drive in UEFI's format, or to cloud storage, and
  either means a program holds it. Only Converter touches a drive in
  another format.
- **Deleting the recovery key.** xOS deletes its copy once the key is
  moved. Older versions of files and snapshots are kept automatically, so
  the copy may live on in them.
- **The key that is never moved.** The installer asks two things only,
  and nothing makes an administrator take the key. The drive opens only
  with the security chip. A motherboard that fails, a chip that is
  cleared or a firmware that is changed then leaves the only key on a
  drive that will not open.
- **Whether a security chip is required.** The design leans on one
  throughout. The hardware it requires is x86-64-v3 and UEFI.
- **Backups.** Nothing says whether a backup drive is encrypted or what
  opens it. Backups are the answer to a failed computer, and are in a
  format only xOS reads.
- **A drive in a new computer.** The recovery key opens the drive
  anywhere. Nothing ties the drive to the new computer's chip afterwards.

### Before stage 16, the browser

- **What Blink needs that xOS forbids.** A browser engine keeps each web
  page in a walled-off part of itself with fewer rights, and makes
  runnable code while it runs. A program on xOS cannot give a part of
  itself less than it holds, and its runnable code is fixed when it
  starts. Either xOS gains those two abilities, or a web page that breaks
  out holds everything the browser holds.

### Principles that pull against decisions

These may each have been chosen knowingly. They are listed so that the
choice is a deliberate one.

- "No all-powerful account", against an administrator who holds every
  key, sees every file, and has a terminal with all the power there is.
  The first person, the daily one, is an administrator.
- "Nothing is left behind", against "no data is lost", when a program is
  removed.
- "No notification has to be dealt with by hand", against the questions
  xOS asks: the first use of the camera, which program opens a file, an
  administrator's confirmation.
- "No cruft and no excess", against two whole modes for the desktop.
- "Have it written down somewhere", against a program's records going
  when the program is removed.

## Hardware

- What xOS does about processors that can be made to leak memory from one
  side of the wall between programs to the other. As first built it does
  nothing about them.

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

### Programs that talk

- The shape of a message.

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
  one the outline shows, and for each failure it notices for itself. The words as
  first built are in `System/Kernel/Source/failure.rs`, and beside each
  check the kernel makes of itself.

## Memory

- What is done when memory runs out and nothing can be parked.

## Filesystem

- Which other systems' formats the conversion program reads first.
- Whether the conversion program can be set to convert without being
  asked each time.

## Users

### Recovery

- Whether an earlier recovery key stops working when an administrator
  makes a new one.

## Programs

- How a program and its background service are installed, updated and
  removed together, when each is a program of its own.

### The executable file and the library

- Which versions of the SDK a version of xOS will run, and what a person
  is shown for a program built with one it will not. As first built,
  nothing in the list of what the library offers is moved or taken away,
  and new things are added at the end.
- Where a program says which version of the SDK it was built with. As
  first built it does not say.
- What the SDK holds besides the library, and where it sits in the
  repository.

### What xOS requires of a program

- What xOS does with a program that does not keep to the three that can
  only be seen while it runs: answering promptly, giving back memory, and
  reading what an older version saved.
- How xOS holds a program to running only when needed, and to giving back
  what it is not using.

## Interface

### Search

- Which service does the searching.
- How search reads inside a file whose format belongs to one program.
- What can follow `Changed:`.

### Accessibility

- What a program that draws for itself owes the screen reader and search.
  Neither can see inside the blank area, and a web page is drawn in one.

### The two modes

- Where the system tray sits in each of the two modes.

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

## Updating xOS

- What a restart for an update brings back of what was open.

## Building xOS

### The tools

- Whether xOS is built in the form meant for speed. As first built every
  part is built in the form meant for finding mistakes.

## Areas not yet discussed

These areas have not been discussed at all. Nothing is assumed about any
of them.

Formats:

- The format of a program file.
- What a program's `Info` folder contains and how it is written.
- How a program describes its interface as data.
- How the filesystem is laid out on the drive.
- Which subtypes each of the seven types holds.

Hardware:

- Graphics cards other than the one in the first real computer.
- Battery and the rest of power management.
- More than one screen.

System:

- The date and time, and the region.

Interface:

- The detailed look and layout of the desktop, the launcher, the
  notification pane and the sign-in screen, and of windows and the parts
  interfaces are made of.
- Keyboard shortcuts, other than those for search and for the history of
  the clipboard.

Network:

- Wired and wireless connections, and how they are set up.
