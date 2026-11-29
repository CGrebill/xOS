# xOS architecture

This document shows how the parts of xOS fit together. It adds no
decisions of its own. Every statement here follows from a decision recorded
in [Outline.md](Outline.md). Where those decisions leave a gap, the gap is
listed in [OpenDecisions.md](OpenDecisions.md) and nothing is assumed in
its place.

It describes xOS as it is designed, not as far as it has been built. How
much has been built is recorded in [BuildPlan.md](BuildPlan.md).

## Contents

- [The parts](#the-parts)
- [How a program reaches the kernel](#how-a-program-reaches-the-kernel)
- [How the parts talk](#how-the-parts-talk)
- [What each service does](#what-each-service-does)
- [Walking through it](#walking-through-it)
- [Gaps](#gaps)

## The parts

```
  Programs    Files, Settings, Terminal, Converter, Text Editor,
              Browser, Activity, Backup, Logs, Debugger, and whatever
              else is installed in /Programs
 ------------------------------------------------------------------
  Services    Access   Filesystem   Display   Parking   Network
              Sound   Logging   Supervisor   Accounts   Updates
  Drivers     one program for each piece of hardware
 ------------------------------------------------------------------
  Library     one copy, joined to every program above this line when it
              starts; it is how a program asks the kernel for anything
 ------------------------------------------------------------------
  Kernel      processor time, memory, connections between programs,
              interrupts and timers, telling xOS's own services what only
              it can know, the last-resort screen
 ------------------------------------------------------------------
  Hardware    an x86-64-v3 processor with a fence for its devices,
              started by UEFI
```

Only the kernel runs with the full power of the processor. Everything
above it, drivers and services included, is an ordinary program. One of
them failing does not take the others down.

One part is not in the picture because it is gone by the time the rest
runs. Starter is what UEFI starts. It puts the kernel in memory and hands
the computer to it.

## How a program reaches the kernel

A program reaches the kernel through the library, and the kernel refuses a
call that comes any other way. A program is joined, when it starts, to the
one copy of the library in `/System/Data/Library/`, and the library hands
it a list of what it offers. The parts of the library that never change
are the very same memory in every program. Each program has a copy of its
own of the parts that do.

That list is the only thing a program may rely on. Everything beneath it
is xOS's own business and can change with any update: the kernel's calls,
and the messages that pass between programs and services. This holds
because every program is one of xOS's own, or built with xOS's SDK, or
running inside the compatibility program.

So far a program can ask the kernel, through the library, for four
things: to start another thread, to end the thread that asks, to end the
whole program, and to rest for a length of time. The rest of what a
program does, it does by talking to a service.

The library also does three things for every program, without the
program asking:

- It keeps the saved state of the program, so that a program that is
  parked or has crashed can pick up from it. The developer tells the
  library what is open and what has changed; the library does the saving.
- It connects the program again to a driver or a service that crashed and
  has been restarted.
- It writes the notable things about the program to Logging: that it
  started, ended or crashed, and each capability it was given or refused.

## How the parts talk

Two parts can talk only if the kernel has connected them, and the kernel
connects them only when a capability says it may.

- A connection is a piece of memory that both sides share. One side writes
  a message into it and carries on. The kernel wakes the other side.
- Nothing waits. An answer is another message, coming back the same way.
- The kernel does not look at the messages. Its part is to make the
  connection when a capability is given and to remove it when the
  capability is revoked.
- So capabilities are enforced in two layers. The kernel decides who may
  talk to whom. The service at the other end checks the detail, against
  the list Access gave it: Filesystem checks which file, Network which
  site, Sound whether a program may record.
- The kernel makes and removes connections, starts and ends programs, and
  is told which program is in use, only at the word of a short named set
  of xOS's own services in `/System`. Any other program that asks is
  refused.
- Two programs are never connected to each other of their own accord.
  xOS itself connects two programs in two cases. The Debugger can be
  pointed at a program by an administrator, to watch it. And two programs
  that are meant to work together can be connected by Access: a program
  and its own background service, or a program that extends what another
  does. Access makes that connection as it makes any other, and then
  steps out.

A program begins with five connections and no others:

| Connection                                                   | Leads to   |
| ------------------------------------------------------------ | ---------- |
| Its own `Data` and `Info`, to read                           | Filesystem |
| The person's folder in its own `Settings`, to read and write | Filesystem |
| Its interface                                                | Display    |
| Asking for anything more                                     | Access     |
| Its records, to send only                                    | Logging    |

Every other connection a program ever holds was made by Access, because a
person acted. There are two exceptions, and both are fixed by what is in
`/System` or ships with xOS, not by anything a program can ask for:

- The built-in programs ship with the extra capabilities their jobs need.
  Files can see the person's files, Settings can change settings,
  Converter can read drives in other formats, and Terminal can reach
  everything.
- A driver or a service is given what its `Info` folder lists, by
  Supervisor, when it is started.

## What each service does

- **Access** gives out every capability that is asked for. What a program,
  a driver or a service starts with is given by Supervisor. Access shows
  the window for picking a file, asks the person the first time a program
  reaches for something such as the camera, and keeps the record that the
  Settings program shows. Revoking or expiring a capability is done here.
- **Filesystem** keeps the files and their metadata. Before handing a
  file to any program it checks two things: that Access has given the
  program that file, and that the person signed in is allowed it by the
  file's permissions. Filesystem is copy on write,
  which is what makes snapshots, file versions and instant copies
  possible. It encrypts everything, with a separate lock on everything
  that is one person's: their folder in `/Users`, their folder inside each
  program's `Settings`, and their folder inside `/System/Settings`.
- **Display** draws. A program sends a description of its interface, as
  data, and Display draws it in the design language and in the person's
  mode. A program that draws for itself is given a blank area. Display
  also shows notifications, and handles the clipboard and its history: a
  program is handed what was copied only at the moment the person pastes
  into it. Display does not draw a part of an interface that has no name,
  and draws only words that come from a program's language files.
- **Parking** watches memory. When memory runs out it picks the program
  the person has gone longest without using, and has it ended. What that
  program saved of where it was is already in its own folder, put there
  by the program through the library.
- **Network** is the network. A program reaches it only if it holds the
  capability, and where the program has listed the sites it talks to, it
  reaches only those.
- **Sound** plays and records sound. Recording needs the capability for
  the microphone.
- **Logging** collects the records of what xOS and its programs do, and
  saves them. The notable things are always recorded: every start, stop
  and crash, every capability given or refused, every error, and whatever
  each part chooses to write down. A program's records are kept in that
  person's folder inside the program's `Settings`, and the system's in
  `/System/Info/Logs/`. The Logs program shows a person the records of
  their own programs, and shows an administrator all of them.
- **Supervisor** starts the drivers, the services and the programs. If
  Supervisor itself stops, the kernel starts it again, waiting a little
  longer each time. Supervisor is told by the kernel when anything
  else stops or crashes. A driver or a service it restarts, waiting a
  little longer each time. A program it does not restart.
- **Accounts** knows the people: their passwords, who is signed in and who
  is an administrator.
- **Updates** unpacks program files into `/Programs`, checking first what
  each file shows. It looks for updates to programs and to xOS, installs
  one when an administrator says so, and takes the snapshot before each.

## Walking through it

### Starting the computer

1. UEFI starts Starter. Starter lives in the one small part of the drive
   that is not encrypted, because UEFI can start nothing else. Where
   the computer has a security chip, the chip checks that Starter has
   not been tampered with.
2. Starter shows the sign-in screen, with the names of the people who use
   the computer. The rest of the drive is still locked.
3. A person signs in. Their password, together with the security chip
   where there is one,
   unlocks the drive.
4. Starter reads xOS's own filesystem. From `/System` it loads the
   kernel, the library, Supervisor, the driver for the drive, and
   Filesystem. It puts the kernel in memory, makes its first map of
   memory, and hands the computer to it, along with the keys to the
   drive.
5. The kernel starts those first programs and gives Filesystem the keys.
   xOS can now reach its own drive. From there on, starting things is
   Supervisor's work: it starts every other service and driver from
   `/System/Data`. Everything that runs came from `/System`.
6. That person's folder in `/Users` is unlocked.
7. Display shows the desktop, in that person's mode.
8. If the computer was hibernated, every program that was open is started
   again, and picks up from what it saved.

### Opening a document

1. In Files, the person opens a document.
2. That counts as the person picking the file. xOS finds the program set
   as that person's default for the file's type. If there is none, it asks
   which to use.
3. Supervisor starts the program, with its five connections.
4. Access adds that one file to what the program has been given, and
   tells Filesystem. No new connection is needed: the program has been
   connected to Filesystem since it started.
5. The program asks Filesystem for the file. Filesystem finds it on the
   list Access gave it, and hands it over. It would refuse any other.
   The program sends Display a description of its window.
6. The file stays on Access's list until it is revoked or expires, so the
   program can list the file as recent.

### Reaching for the camera

1. A program asks Access for the camera.
2. Access checks the program's `Info` folder. If the camera is not listed
   there, the answer is no and the person is never asked.
3. If it is listed and this is the first time, Access asks the person, and
   remembers the answer.
4. If the answer is yes, the kernel connects the program to the camera's
   driver.

### Running out of memory

1. Parking sees that memory has run out. It first asks programs to give
   back memory they can rebuild.
2. If that is not enough, it picks the program the person has gone longest
   without interacting with. It leaves out drivers, services and any
   program the person has listed as an exception, and it leaves until last
   any program that says it is busy.
3. That program's saved state is already on the drive. The library wrote
   it five seconds after each change, and at once when the person
   switched away. It is in
   `/Programs/<program>/Settings/<person>/Saved/`, inside the one folder a
   program can always write to.
4. The program is ended, and its memory is freed. The kernel does nothing
   it would not do for any program that ends.
5. The program's window closes. Display shows a notification that says
   what happened and offers to reopen it.
6. Reopening starts the program, and it picks up from what it saved.

### A driver crashing

1. The driver stops. Nothing else stops with it, because it is an ordinary
   program.
2. Supervisor notices, and starts the driver again. Display shows a
   notification saying so.
3. Each program that was talking to the driver is connected to it again
   by the library. The program does not have to notice. Anything that was
   halfway through comes back to it as an ordinary error.
4. If the driver fails again, Supervisor waits a little longer before the
   next restart, and longer again each time after.

### Installing a program

1. An administrator opens a program file. If the program has a background
   service it wants to be connected to, the administrator is asked about
   that now, and not again later.
2. Trusting the file, this first time, is the administrator's judgment.
   Updates checks what the file itself shows, and unpacks it into a new
   folder in `/Programs`.
3. The launcher finds it there by its `Info` folder. The file types it
   understands are read from the same place.
4. Removing it is deleting the folder. The administrator is first told
   which people have drafts or saves in it, and is asked to confirm. The
   launcher entry, the file types and every person's settings for it go
   with the folder, and Access drops everything the program had been
   given.

### Reopening a parked program

1. The person reopens a program that was parked. It may have been parked
   a moment ago, or before the computer was last restarted, or before xOS
   was last updated. It makes no difference.
2. Supervisor starts the program, with its five connections, as it starts
   any program.
3. The program's capabilities are still there. Access has kept them, so
   the files it had open are files it may open again.
4. The library hands the program its saved state. The program opens what
   it lists, drafts of unsaved work included, and the library puts the
   interface back exactly as it was.
5. If the program was updated in between and cannot read the exact part,
   it is given only what was open. The same happens when a program that
   crashed crashes again on being reopened.
6. Anything that was halfway through, such as a download, starts again,
   unless the program's author made it able to resume.

## Gaps

What the design still lacks is listed in
[OpenDecisions.md](OpenDecisions.md). Two of its items are why something
is missing from the walk-throughs above:

- No walk-through shows the kernel's own records reaching Logging. A
  program's records go through the library, down the connection every
  program starts with. The kernel is not a program and has no such
  connection.
- No walk-through shows the Debugger at work. Only the kernel can stop a
  program or see its memory, so the Debugger needs something from the
  kernel, and what that is has not been decided.
