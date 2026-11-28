# xOS architecture

This document shows how the parts of xOS fit together. It adds no
decisions of its own. Every statement here follows from a decision recorded
in [Outline.md](Outline.md). Where those decisions leave a gap, the gap is
listed at the end and nothing is assumed in its place.

## The parts

```
  Programs    Files, Settings, Terminal, Converter, Text Editor,
              and whatever else is installed in /Programs
 ------------------------------------------------------------------
  Services    Access   Filesystem   Display   Parking   Network
  Drivers     one program for each piece of hardware
 ------------------------------------------------------------------
  Kernel      processor time, memory, connections between programs,
              interrupts and timers, freezing, the last-resort screen
 ------------------------------------------------------------------
  Hardware    an x86-64-v3 processor, started by UEFI
```

Only the kernel runs with the full power of the processor. Everything
above it, drivers and services included, is an ordinary program. One of
them failing does not take the others down.

## How the parts talk

Two parts can talk only if the kernel has connected them, and the kernel
connects them only when a capability says it may.

- A connection is a piece of memory that both sides share. One side writes
  a message into it and carries on. The kernel wakes the other side.
- Nothing waits. An answer is another message, coming back the same way.
- The kernel does not look at the messages. Its part is to make the
  connection when a capability is given and to remove it when the
  capability is revoked.

A program begins with four connections and no others:

| Connection                         | Leads to     |
| ---------------------------------- | ------------ |
| Its own `Data` and `Info`, to read | Filesystem   |
| The person's folder in its own `Settings`, to read and write | Filesystem |
| Its interface                      | Display      |
| Asking for anything more           | Access       |

Every other connection a program ever holds was made by Access, because a
person acted.

## What each service does

- **Access** gives out every capability. It shows the window for picking a
  file, asks the person the first time a program reaches for something
  such as the camera, and keeps the record that the Settings program
  shows. Revoking or expiring a capability is done here.
- **Filesystem** keeps the files and their metadata. It is copy on write,
  which is what makes snapshots, file versions and instant copies
  possible. It encrypts everything, with a separate lock on each person's
  folder.
- **Display** draws. A program sends a description of its interface, as
  data, and Display draws it in the design language and in the person's
  mode. A program that draws for itself is given a blank area.
- **Parking** watches memory. When memory runs out it picks the program
  the person has gone longest without using, asks the kernel to freeze it,
  and writes the frozen copy into that program's own folder.
- **Network** is the network. A program reaches it only if it holds the
  capability.

## Walking through it

### Starting the computer

1. UEFI starts the first piece of xOS from the drive.
2. The sign-in screen appears. The drive is still locked.
3. A person signs in. Their password, together with the security chip,
   unlocks the drive.
4. The kernel starts. It starts the services and the drivers from
   `/System/Data`.
5. That person's folder in `/Users` is unlocked.
6. Display shows the desktop, in that person's mode.
7. If the computer was hibernated, every program that was open is brought
   back from its frozen copy.

### Opening a document

1. In Files, the person opens a document.
2. That counts as the person picking the file. Access finds the program
   set as that person's default for the file's type. If there is none, it
   asks which to use.
3. The program is started, with its four connections.
4. Access gives the program a capability for that one file. The kernel
   makes the connection.
5. The program reads the file through Filesystem and sends Display a
   description of its window.
6. The capability stays with the person's settings for that program until
   it is revoked or expires, so the program can list the file as recent.

### Reaching for the camera

1. A program asks Access for the camera.
2. Access checks the program's `Info` folder. If the camera is not listed
   there, the answer is no and the person is never asked.
3. If it is listed and this is the first time, Access asks the person, and
   remembers the answer.
4. If the answer is yes, the kernel connects the program to the camera's
   driver.

### Running out of memory

1. Parking sees that memory has run out.
2. It picks the program the person has gone longest without interacting
   with, leaving out any the person has listed as exceptions.
3. The kernel freezes that program and captures it whole.
4. Parking writes the frozen copy to
   `/Programs/<program>/Settings/<person>/`, and the memory is freed.
5. The program's window closes. A notification says what happened and
   offers to save and close, or to reopen.
6. Reopening reads the frozen copy back, and the program carries on from
   exactly where it was.

### A driver crashing

1. The driver stops. Nothing else stops with it, because it is an ordinary
   program.
2. The driver is started again, and a notification says so.
3. If it fails again, the next restart waits a little longer, and longer
   again each time after.

### Installing a program

1. An administrator opens a program file.
2. xOS unpacks it into a new folder in `/Programs`.
3. The launcher finds it there by its `Info` folder. The file types it
   understands are read from the same place.
4. Removing it is deleting the folder. The launcher entry, the file types,
   every person's settings for it and every capability it was given go
   with the folder.

## Gaps

These are things the walk-throughs need that no decision covers yet.

- **What runs before the drive is unlocked.** UEFI can only start a file
  from a small part of the drive that is not encrypted and is in a format
  UEFI dictates. So one small piece of xOS, the piece that shows the
  sign-in screen and unlocks the rest, has to live outside the encrypted
  drive. The security chip can check that this piece has not been
  tampered with.
- **What starts and restarts things.** Something has to start the services
  and drivers, start a program when it is opened, notice when one crashes
  and restart it with the growing wait. No service in the list does this.
- **What knows the people.** Something has to hold the accounts, check
  passwords, know who is signed in and who is an administrator. No service
  in the list does this.
- **What installs and updates.** Something has to unpack a program file,
  fetch updates, and take the snapshot first. No service in the list does
  this.
- **Where notifications come from.** Presumably Display, since it draws
  everything else, but this has not been said.
- **How a program copes with being woken after a restart**, when every
  connection it had is gone.
