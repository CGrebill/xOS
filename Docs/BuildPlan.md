# xOS build plan

This is the order in which xOS is built. It turns the decisions in
[Outline.md](Outline.md) and the structure in
[Architecture.md](Architecture.md) into stages, each small enough to finish
and each ending in something that can be seen working.

It is a plan, not a set of decisions. Where a stage needs something the
outline has not settled, the stage says so under "Decide first", and the
owner decides it before that stage begins. What the outline leaves open
is gathered in [OpenDecisions.md](OpenDecisions.md). Questions that arise
only in building a stage are listed in that stage. What is known to be
wrong in what has been built is in [KnownIssues.md](KnownIssues.md).

## Contents

- [Rules for the work](#rules-for-the-work)
- [How big this is](#how-big-this-is)
- [Where the work stands](#where-the-work-stands)
- [Milestones](#milestones)
- [The stages](#the-stages)
- [What comes after](#what-comes-after)

## Rules for the work

These hold in every stage.

1. **Decisions belong to the owner.** If the outline does not say, ask. Do
   not fill a gap with whatever is usual.
2. **Nothing by convention.** When something conventional is the right
   choice, say why it earns its place, and let the owner decide.
3. **Every path is approved before it exists.** This covers the directory
   hierarchy of xOS and the layout of this repository alike. The owner is
   particular about both.
4. **The documents move with the code.** A change that settles or alters a
   decision updates the outline in the same change. The architecture
   document is kept true to the outline.
5. **Every stage ends with a test that runs by itself.** The tests of
   earlier stages keep passing. A stage is not finished until its "Done
   when" has been seen to happen.
6. **Try the real computer early and often.** From stage 1 on, each
   finished stage is also started on the owner's desktop from a USB drive.
   Starting from a USB drive touches none of the computer's own drives.
   From stage 5 on, xOS can write to a drive. Of the desktop's own
   drives, it writes only to the SATA SSD set aside for xOS, and to no
   other unless the owner has picked it.
7. **Encryption is never written by hand.** Where xOS encrypts, signs or
   checks a signature, it uses established, examined code. Everything
   around it is xOS's own.
8. **Names follow the outline.** Pascal case where a name is xOS's to
   choose, Rust's own convention inside the code, commands as an action
   followed by a thing.

## How big this is

xOS is a very large project for one person, and this plan does not pretend
otherwise. The stages are sized against each other, not in weeks:

| Size   | Meaning                                                  |
| ------ | -------------------------------------------------------- |
| Small  | One sitting to a few.                                    |
| Medium | A solid piece of work with a clear end.                  |
| Large  | Many pieces that have to be designed together.           |
| Huge   | On the scale of everything that came before it combined. |

Five stages are huge. Stages 8, 9 and 12 are each built in parts, and
each part is large. Supervisor and the first drivers come early,
because nothing else can be reached without them. Wi-Fi, the graphics
card and the browser are put late on purpose, so that xOS is a working
system on the owner's desktop before any of them begins. Several of the
stages marked large are more than one large piece of work, and say so.

## Where the work stands

Stages 0 to 4 are finished. Each was seen to work in QEMU and, from stage
1 on, on the owner's desktop started from a USB drive. The work continues
at stage 5.

Three decisions are not yet in the code. Stage 5 puts all three right.
They are the first three items in [KnownIssues.md](KnownIssues.md).

| Stage | What it is                         | Where it stands |
| ----- | ---------------------------------- | --------------- |
| 0     | The workshop                       | Finished        |
| 1     | First light                        | Finished        |
| 2     | The kernel's core                  | Finished        |
| 3     | Programs outside the kernel        | Finished        |
| 4     | Connections                        | Finished        |
| 5     | Supervisor and the first drivers   | Next            |
| 6     | Filesystem                         | Not begun       |
| 7     | Display and the interface          | Not begun       |
| 8     | People, Access and the desktop     | Not begun       |
| 9     | Programs                           | Not begun       |
| 10    | Parking                            | Not begun       |
| 11    | Search, Converter, Backup and Debugger | Not begun   |
| 12    | Locks and the installer            | Not begun       |
| 13    | The network and Wi-Fi              | Not begun       |
| 14    | Sound                              | Not begun       |
| 15    | The graphics card                  | Not begun       |
| 16    | The browser                        | Not begun       |
| 17    | Power                              | Not begun       |

A finished stage is kept below as it was planned, with a note of what was
decided and built, and of where what was built differs from the plan, with
the reason. The outline holds the decisions themselves.

## Milestones

| After stage | What exists                                                   |
| ----------- | ------------------------------------------------------------- |
| 1           | xOS starts in QEMU and on the real desktop and writes a line. |
| 5           | Programs, drivers and messages work. Keys typed on the real desktop reach xOS. |
| 9           | A desktop in QEMU: sign in, open programs, edit a file, install and remove a program. |
| 12          | xOS is installed on the SATA SSD of the real desktop, encrypted. |
| 13          | The real desktop is on the network.                           |
| 16          | xOS has a browser. Daily use becomes possible.                |

The first of these has been reached.

## The stages

### Stage 0: the workshop

**Goal.** One command builds xOS, and one command starts it in QEMU.

**Builds.**

- The layout of this repository.
- The Rust toolchain, set to build for x86-64-v3 with no operating system
  underneath.
- The means to start QEMU as a UEFI computer with an x86-64-v3 processor.
- The means to run tests in QEMU without a window, reading what xOS
  reports.

**Decide first.**

- The layout of the repository.
- Whether xOS may use code written by others, in the form of Rust
  libraries, and for what. The recommendation is yes for narrow, well-kept
  libraries, and always for encryption, as rule 7 says.

**Done when.** A fresh copy of the repository builds with one command, and
QEMU starts with another.

**Size.** Small.

**Finished.** What builds, starts and tests xOS is one program written in
Rust, the Workshop, run through `cargo build-xos`, `cargo start-xos`,
`cargo test-xos` and `cargo prepare-usb`. Tests read what xOS reports off
pictures of QEMU's screen. Rust libraries written by other people are
allowed, each approved by name; none is used so far. The decisions are in
the outline, under [Building xOS](Outline.md#building-xos) and
[Language](Outline.md#language).

### Stage 1: first light

**Goal.** xOS starts and writes one line on the screen.

**Builds.**

- The starting piece, Starter: a small UEFI program that loads the kernel
  into memory and hands over to it.
- The beginning of the kernel.
- The last-resort screen writer, drawing text onto the basic picture that
  UEFI provides. It needs no driver, so it works on any graphics card.

**Done when.** The line appears in QEMU, and again on the real desktop
started from a USB drive.

**Size.** Small.

**Finished.** The kernel writes "The xOS kernel has started." in white
letters on a black screen. The decisions are in the outline, under
[Starter](Outline.md#starter) and
[What the kernel writes on the screen](Outline.md#what-the-kernel-writes-on-the-screen).

### Stage 2: the kernel's core

**Goal.** The kernel controls memory, time and every core of the processor.

**Builds.**

- Handing out memory: which memory is free, and which memory each part
  sees.
- Interrupts and timers.
- Starting all of the processor's cores.
- Failing well: when the kernel itself fails, the last-resort writer says
  what happened and where.

**Done when.** A timer counts on the screen on every core, and a fault
caused on purpose produces a readable last-resort message.

**Size.** Medium.

**Finished.** Every core counts the seconds on a line of its own. The
kernel can be told to make a test of itself, named Fault, which causes the
fault. The decisions are in the outline, under [Kernel](Outline.md#kernel).

### Stage 3: programs outside the kernel

**Goal.** Programs run outside the kernel, each walled off from the others.

**Builds.**

- Running a program with none of the kernel's power.
- Loading a program into memory of its own.
- The scheduler, as decided: three levels, with the share counted for each
  program and not for each thread.
- The calls a program can make to the kernel. The set is kept as small as
  the kernel's jobs.

**Decide first.**

- The form of a program's executable file.
- Where the first programs come from before there is a filesystem. The
  recommendation is a bundle that the starting piece loads into memory
  beside the kernel.

**Done when.** Two programs take turns, one that starts a hundred threads
gets no more than its share, and one that crashes leaves the other
running.

**Size.** Medium.

**Finished.** A program's executable file is in a form of xOS's own. The
first programs and the library come packed together in the First Programs
file, which Starter loads beside the kernel. A program can make four calls
to the kernel, through the library. Seven tests check the sharing, the
levels, waiting, the wall between a program and the kernel, the vector
registers, and threads coming and going. The decisions are in the outline,
under [Kernel](Outline.md#kernel) and
[The executable file and the library](Outline.md#the-executable-file-and-the-library).

### Stage 4: connections

**Goal.** Programs talk, and only where a capability says they may.

**Builds.**

- Capabilities in the kernel.
- A program being given more memory as it runs, and giving it back.
- The processor's own protections against leaking memory from one
  program to another, switched on by the kernel.
- The calls that only xOS's own named system services may make, refused from
  any other program.
- The kernel refusing a call that does not come through the library, with
  the tests in Trespass changed to match.
- Connections: memory shared by two sides, made when a capability is given
  and removed when it is revoked. A revoke takes it from the program at
  once, and the system service keeps its view until it lets go.
- The kernel freezing what a program hands over, until the system service has
  finished with it.
- Waking whoever a message is for.
- A program that is sending as its capability is revoked given an
  ordinary error, and not stopped.
- A system service copying a small message before it checks it.
- The library's part in it: sending, receiving, and waiting for an answer
  without stopping. Holding a message when a connection is full, and
  sending it once there is room.

**Decide first.**

- Which of the processor's own protections against leaking memory the
  kernel switches on.
- How a program is given more memory as it runs, and what the kernel does
  when there is none left to hand out, until parking is built.
- What stands in for Supervisor and Access, which do not exist yet, so
  that a test can give and revoke a capability: its name, its place
  under `Tests/`, and how the First Programs file marks it.
- The names of the new calls, and of what the library offers for messages.
- The size of a connection, and how many a program may hold.
- What a connection sets aside so that, in stage 5, the library can name
  the connection a system service's work came from and the kernel can tell
  who is waiting on whom, without a call for every message.
- What the screen shows, so that a message arriving or being refused
  can be seen in a test and on the real desktop.
- What becomes of the three programs in Trespass that call the kernel
  directly, and of the counts recorded for the tests.
- The names and places of the stage's other test programs under `Tests/`,
  the tests added to `cargo test-xos`, and the word after `cargo
  prepare-usb` that puts them on a USB drive.
- What the kernel does with a call that does not come through the library,
  and with a named system service's call made by another program: stop the
  program or answer with a refusal, and the words for each.
- What happens to a program that writes to what it handed over while it is
  frozen.
- Whether QEMU's processor in the tests is given the protections, since the
  plainest model offers none.
- How something large goes from a system service to a program, as a file
  that is read does: whose memory it is, and who frees it.
- What happens to a program that never reads its answers.
- What the kernel keeps for a capability beyond the connection it makes, if
  anything.
- What counts as coming through the library: that the instruction that asks
  sits in the library's own memory, or more than that.
- Which of the named system services' calls are built here, and which wait
  for the stage that builds their system service.
- How a program hands over something large: which of its memory it may hand
  over, and how the system service says it has finished with it.
- Whether a program is told when a thread it asked for was not started.
- Whether the two ends of a connection differ: which end is the system
  service's, what only that end may do, and how the kernel knows it while
  the system service is a test program.
- How a program names a connection it holds, and how it learns that one was
  made or removed.
- Whether the library offers a program a heap here or only whole pages, and
  how much memory one program may be given.
- Which named system service may make each of the new calls.

**Done when.** Two programs exchange messages once given a capability, a
third without one cannot reach either, and revoking the capability cuts the
connection at once. A call that does not come through the library is
refused. A program that is not one of the named system services is refused
their calls. What a program handed over cannot be changed until the system
service has finished with it. A message sent to a full connection is held
and arrives later. A program is given more memory and gives it back. A
program sending as its capability is revoked is given an error and goes on
running, and the system service still reads what it was reading.

**Size.** Large.

**Finished.** A connection is 64 kilobytes that a program and a system
service both see, made and removed by the kernel at the word of Access or
of Supervisor. A revoke puts memory that leads nowhere in the program's
place at once, on every core, and the system service keeps its view until
it leaves. A program lends a system service whole pages of its memory,
frozen until the system service has finished with them. A program is given
more memory by the page, and the library has a heap. The kernel answers
only a call made from the library's one asking place, stops any other
program that makes a named system service's call, and switches on every
protection the processor offers. A program can make eleven calls to the
kernel, and the named system services four more. The library sends, holds
and receives messages, and a program waits for an answer in Rust's own way
of waiting. Twenty-six tests run. The decisions are in the outline, under
[Kernel](Outline.md#kernel), [Message passing](Outline.md#message-passing)
and
[The executable file and the library](Outline.md#the-executable-file-and-the-library).

What was built differs from the plan in these ways:

- Starting and ending programs at Supervisor's word were built here, and
  not in stage 5. The owner chose that, so that a stand-in asks for a
  program as the real Access will.
- Two stand-ins take the places of Supervisor and Access, where the plan
  spoke of one, and they are connected to each other. Messages therefore
  had to work before a connection could be tested.
- One core can nudge another. The plan did not name it. Without it, news
  of a connection waited for a resting core to look again by itself.
- The dead copy is two pages for each program, where one was decided, so
  that nothing the program writes can wipe out the word that says the
  connection has gone. It is in the open decisions.
- Starter gained two messages, and a second fault during a first now
  stops the kernel. Both came out of the sitting that confirmed what was
  marked "as first built".
- A system service giving something large to a program was decided here and is
  built in stage 6. Handing over what is not frozen, as the picture of a
  window is not, is left to stage 7.
- What was built without asking is in the open decisions, marked "as
  first built".

### Stage 5: Supervisor and the first drivers

**Goal.** xOS looks after its own parts, and reaches a drive and a
keyboard.

**Builds.**

- Supervisor: starts drivers and system services, gives each the
  capabilities its `Info` lists, is told by the kernel of a crash, and
  restarts with a growing wait.
- Supervisor asking each driver and system service for a sign of life, and
  treating silence as a crash.
- Supervisor telling the kernel which programs are parts of xOS.
- A driver's `Info` listing the devices it runs, and Supervisor matching
  each device to its driver.
- The library connecting a program again to a driver or a system service that
  crashed and has been restarted.
- The kernel telling the system services what only it can know, and
  restarting Supervisor when it stops or stays silent, waiting longer each
  time and giving up after ten tries.
- The kernel keeping the files of the first programs in memory, so that
  the driver for the drive and Filesystem can be restarted when the drive
  cannot be read.
- The fixed, numbered form in which Starter hands the computer to the
  kernel.
- The date and the time: one universal time, handed over by Starter and
  answered by the kernel.
- Routing hardware interrupts from the kernel to a driver.
- The kernel setting the fence for each device, so that a device can
  write only to the memory its driver has been given. xOS does not start
  without the fence. The Workshop starts QEMU with its own virtual fence.
- A program that waits on a system service lending its level to what is in its
  way there.
- Charging the work a system service does to the program it is done for.
- Logging: the system service that collects and saves the records of what xOS
  does. It is built here, as early as it can be, so that every driver and
  system service written afterwards records what it does from its first day.
- The kernel's small buffer for its own records, which Logging empties.
- The kernel writing its last message to the firmware's small storage,
  and Starter handing it on at the next start, so that it reaches
  Logging.
- Supervisor recording that a program started, ended or crashed, without
  the program asking. Access and Updates record their own part once they
  are built.
- The SATA drive driver.
- The USB driver, with keyboard and mouse, and then USB storage.

QEMU can stand in for a SATA drive and for USB of the same kind the real
desktop has, so these drivers are written once and serve both.

**Decide first.**

- What a driver's or a system service's `Info` contains and how it is written,
  and where an `Info` comes from before there is a filesystem.
- Which of the first programs the kernel starts, and which Supervisor
  starts.
- The names and places of the drivers, and whether USB is one driver or
  several.
- How often a sign of life is asked for, and how long silence lasts
  before it counts as a crash.
- Which drive of the real desktop xOS may write to, before the installer
  exists to pick one. It is recorded only in `Local/`.
- Whether QEMU's virtual fence is of the same kind as the desktop's.
- How a result is seen before the Logs program exists.
- Which part finds the computer's devices, for Supervisor to match to their
  drivers.
- How many programs the kernel can run, now that drivers and system
  services count among them.
- What the kernel's lines show for a program that Supervisor starts.
- The names of the calls added to the kernel here, and which named system
  service may make each.
- What the numbered form Starter hands over holds, and its first number.
- What a record holds, how large the kernel's buffer is, and how many
  records Logging holds in memory.
- How long the first wait before a restart is, and how it grows.
- The name of what the kernel leaves in the firmware's small storage.
- The form of the time: what it counts, and from when.
- The name and place under `Build/` of the file that stands for QEMU's SATA
  drive.
- Which block of the real drive the test writes, and whether what it held
  is put back.
- Whether the parts of xOS itself can be held to a limit, now that drivers
  run at the first level.
- The names and places of the stage's test programs under `Tests/`, the
  tests added to `cargo test-xos`, and the word after `cargo prepare-usb`.
- Whether a driver installed later and a helper use this same form of
  `Info`, and how a driver's `Info` names a device so that it can be shown
  in plain words.
- What a person is told about a device that has no driver.

**Done when.** Keys typed reach a test program, a block of the drive can be
read and written, and a driver stopped on purpose comes back by itself,
with its stopping and its restart found in Logging's records. All of it is
repeated on the real desktop, where the drive written to is the SATA SSD
set aside for xOS and no other. Supervisor stopped on purpose is restarted
by the kernel. A system service's work for a program shows on that
program's line. A driver that points its device at memory it was not given
is blocked and restarted. A silent driver is restarted. The kernel's last
message is found in Logging's records after a restart.

**Size.** Huge. USB alone is larger than everything built before it.

### Stage 6: Filesystem

**Goal.** xOS keeps files, in its own hierarchy, on its own filesystem.

**Builds.**

- The Filesystem service, copy on write.
- Metadata: type, permissions and the rest. No endings on names. The type
  `System` for xOS's own files, which only xOS writes.
- Names in which capital letters do not matter but are kept.
- The hierarchy: `/System`, `/Programs`, `/Users`, `/Volumes` and
  `/Deleted`.
- Snapshots, file versions kept to a limit, and instant copies.
- Display Stand In, the small test program that tells the kernel which
  program is in use until there is a Display.
- A system service giving something large to a program, as decided in stage 4:
  pages of the system service's own become the program's.
- Starting xOS from its own drive, in place of the First Programs file
  from stage 3. Starter reads xOS's own filesystem and loads the kernel
  and the first programs from `/System` itself. The code that reads the
  filesystem is written once and built into both Starter and Filesystem,
  so that there are not two copies to keep in step.
- Trying each stage on the real desktop from here on by starting from a
  USB drive that holds xOS's own filesystem.
- A number on every form a part of xOS keeps on the drive, from the
  first one.
- An ID on every file and folder, never used again, counting only on the
  drive it was made on.
- Logging moving its records onto the drive, in `/System/State/Computer/Logs/`.
- Filesystem checking everything it reads, and laying out a new drive.
- Writing by adding to a file, and freeing the oldest versions when space
  runs low.
- Only what differs stored between the versions of a file and between
  snapshots.
- The kernel and the library each as one file in `/System/Data`.
- Filesystem's half of `Deleted`: a deleted file kept in its owner's folder
  there, and brought back to where it came from.
- Filesystem's queue served by the same levels and shares as the processor.
- Two copies of Filesystem's own records, and a check of the whole drive
  from time to time while the computer is idle.

**Decide first.**

- How the filesystem is laid out on the drive. The layout has to leave room
  from the first day for encryption, a lock on each person's folders in
  `/Users`, `/Programs`, `/System/State` and `/Deleted`, a key for a shared
  item, a limit counted for each folder, a snapshot of xOS alone or of one
  program, a new xOS put beside the old and switched to with one write, and
  the place that says which snapshot Starter starts from. Encryption itself
  is switched on in stage 12a.
- Which subtypes each of the seven ordinary types holds.
- How close together a program's saves of one file have to be to count as
  one version.
- How much the versions of one file may hold.
- How Filesystem finds what differs when a program writes a whole file
  out again, so that only the difference is stored.
- Where test programs live on xOS's own drive, and the layout of Starter's
  part of the system's drive.
- How the Workshop puts xOS's own filesystem on QEMU's drive and on a USB
  drive.
- Whether the code that does the encrypting, and the keys the layout has to
  leave room for, are chosen here and not in stage 12a.
- Who the person is, for permissions and for `/Users`, before people arrive
  in stage 8a.
- What a snapshot is taken of in this stage, before there are programs.
- What the executable file inside a part's `Data` is named.
- What type the files in an `Info`, a `Logs` and an `Access` folder have,
  since `System` has no subtype for them.
- The names of the files inside `/System/State/Computer/Logs/`.
- What a test program may reach in the filesystem before Access exists.
- How Starter knows which driver runs the drive it was started from.
- Whether the kernel's own file stays in the form Rust's tools produce.
- The names and places of the stage's test programs under `Tests/`, the
  tests added to `cargo test-xos`, and the word after `cargo prepare-usb`.
- What else the layout leaves room for: a key for a second drive and for a
  backup drive, kept on the system's drive; the closing half of the
  recovery key; the mark that says whether a drive carries people; a count
  of what each person holds in `Cache`, `Deleted` and versions; the lowest
  version of xOS that may be started; and a snapshot that takes some
  folders of a person's `State` and leaves others.
- Whether each person has a share of the drive, set by an administrator, so
  that one person cannot fill it for everyone.
- Whether the reserve is only for xOS's own writing and the next update,
  and whether room is held for each saved state.
- Whether the kind of a drive, removable or one that stays, is chosen by an
  administrator when the drive is laid out and written on it.

**Done when.** xOS starts from its own drive, a snapshot can be taken and
rolled back to, a changed file keeps three older versions, and a large file
copies instantly. A file damaged on purpose is reported. `Report` and
`report` are one file. A program is refused a file of type `System`.
Logging's records are found on the drive after a restart. QEMU stopped
halfway through a save leaves the whole old file.

**Size.** Huge. It is a checked, copy-on-write filesystem. Everything a
person keeps will sit on it.

### Stage 7: Display and the interface

**Goal.** A program describes its interface as data and the library
draws it.

**Builds.**

- The Display service, keeping the windows and putting what each
  program's library drew onto the basic picture. No graphics driver is
  needed yet; the processor does the drawing.
- The way a program describes an interface as data, and the library
  drawing it.
- Supervisor remembering how each program last ended, and telling the
  library when the program next starts, on the connection every program
  only receives on.
- Display drawing every window's frame and its four buttons, and handing
  the library the person's look and the rules it draws by.
- Saving and picking up, in the library, as the outline sets out: the saved
  state in two parts, drafts kept apart from both, the three things every
  developer provides, the fourth from a program whose documents are too
  large to write whole, the state of an area a program draws for itself,
  and the library doing the rest. A program that does not provide them does
  not build. It is built here, with the interface, so that every program
  written afterwards has it from its first day. Parking itself comes in
  stage 10.
- The SDK's checks at building: refusing to build a program that has a
  part a person can act on with no name, or that has words a person sees
  written into its code. The library holding to the same two: not
  drawing a part with no name, and drawing fixed words only from a
  program's language files.
- The parts interfaces are made of, in xOS's own design language, with
  Inter and the Fluent icons.
- Windows, and passing the mouse and keyboard to the right one.
- Light and dark, and the accent colour.
- The blank area for a program that draws for itself.
- A program filling the screen only when the person acts to let it.
- Display telling the kernel which program is in use, in Display Stand
  In's place.
- Control, Alt and Delete going from the keyboard's driver straight to
  Supervisor, which restarts Display.
- The Park button drawn on every frame. It does nothing until stage 10.

**Decide first.**

- How a program describes its interface as data.
- The detailed look of windows and of the parts interfaces are made of.
- That the licences of Inter and of the Fluent icons allow them to be
  shipped with xOS.
- How a program's menus reach the menu bar of an environment.
- Which established code draws the letters of Inter and the Fluent
  icons. Each library is put to the owner by name.
- The form of a program's language files, and where they are kept.
- Which parts interfaces are made of.
- How the tests read the screen once it is no longer the kernel's own
  letters.
- The list that xOS's keyboard layouts and Starter's are made from.
- How light is switched to dark, and a test program started and stopped,
  before Settings and the launcher exist.
- The name of the file of settings in a system service's folder.
- The short time for the last write, as a new installation has it.
- The names and places of the stage's test programs under `Tests/`, the
  tests added to `cargo test-xos`, and the word after `cargo prepare-usb`.
- The names of the SDK's tools.
- Whether the mouse is held inside a program that fills the screen, and
  which of the frame's buttons lets a program fill it.

**Done when.** A test program describes a window with text, a button and a
list. The window appears, responds, and changes with everything else when
light is switched to dark. Stopped as a crash would stop it and started
again, the program comes back as it was. A program that provides no
saving does not build, nor does one with a part that has no name, or
with words a person sees written into its code.

**Size.** Large, and more than one large piece of work. It is a whole
kit for drawing interfaces, with text.

### Stage 8: people, Access and the desktop

**Goal.** A person signs in to a desktop and starts programs from it.

This stage is built in two parts, each with a test of its own.

#### Stage 8a: people and Access

**Goal.** People sign in, and a program is given only what a person picks
for it.

**Builds.**

- Accounts: people, passwords, administrators. Signing in happens after xOS
  has started for now. It moves in front of startup in stage 12b.
- An administrator setting a new password for someone who has forgotten
  theirs.
- Permissions for people on files, private by default, with sharing in
  place.
- The locked screen, asking for the person's password, and locking after a
  set time, but not while the program in front fills the screen. Nothing
  drawing but the locked screen while it is up.
- An administrator confirming inside another person's session.
- The Meta key and P before any password is typed, a key press no program
  receives, with the reminder on screen.
- The last administrator kept from being removed, and Accounts refusing a
  name xOS uses for a folder of its own.
- `/System` closed to anyone who is not an administrator.
- Accounts owning whether the screen is locked, across a restart of Display
  or of itself.
- No program receiving the keyboard, the mouse or a controller while the
  screen is locked, and the Meta key and L always locking it.
- A person told at their next sign-in of what was done to what is theirs,
  by the part that did it.
- Access: giving out capabilities, the window for picking a file, asking
  the first time, and the record of what was given.
- Supervisor giving every program the six capabilities it starts with, and
  Access as the one door for having a program started.
- The places that can never be picked for a program, left out of a picked
  folder that holds one.
- The privileged controls, which Display draws at Access's word: Paste, the
  list of recent files, a file to be opened in another program, and a set
  of files a document refers to, and a control that lets a program fill the
  screen.
- What is kept from a program on the screen: its real name on its frame
  and its notifications, a copy taken only from the program in front, and
  the notice of which program pasted.
- Dragging a file from one window to another.
- Supervisor telling Access when a program has ended, Accounts telling the
  system services who has signed in and out, and Display telling Accounts
  when the person is idle.
- Closing a program completely, and signing out, which closes all of the
  person's programs after their unfinished work has been saved.
- The warning before signing out.
- The clipboard and its history, in Display.
- Display showing a notification as it arrives. The pane comes in stage 8b.
- A device connected while the screen is locked given no driver until it is
  unlocked.

**Decide first.**

- What a program's `Info` folder adds to the form decided in stage 5.
- Which established, examined code handles passwords. Each library is
  put to the owner by name.
- Who the first person is, and where their password comes from, before
  the installer exists.
- How a second person, a changed environment and a new password are made
  before Settings exists.
- How long a privileged control has to be still, and how long a system
  prompt takes no input.
- The time before the screen locks.
- How a person signs out, and a test program is started through Access,
  before the power menu and the launcher exist.
- While the screen is locked: whether a hub counts with the keyboard and
  mouse, whether a device in use at Lock is served when it returns, whether
  a keyboard and mouse are run only by drivers that ship with xOS, and
  whether a second keyboard needs a yes.
- Whether xOS says, whenever a person is added, that the weakest password
  guards the computer.
- Whether Settings says beside the lock timer what holds it off.
- Whether a person who is not an administrator can be given limits on time,
  programs and space.

**Done when.** A person signs in. A test program can open a file only after
it has been picked. A second person cannot see the first one's files.

**Size.** Large.

#### Stage 8b: the desktop

**Goal.** A person starts programs from a desktop.

**Builds.**

- The two environments, Taskbar and Dock, each a system service apart from
  Display, switchable without signing out.
- The first person starting with Taskbar, and a later one with the
  environment of the administrator who added them.
- The launcher, finding programs by scanning `/Programs`, with each
  person's favourites.
- The system tray. Background services show in it from stage 9c.
- Notifications that dismiss themselves into the notification pane.
- The notification each time a driver or a system service is restarted, which
  has had nowhere to show until now.
- A notification on the locked screen showing only that it arrived.
- The power menu, with Lock, Sign Out, Restart and Shut Down. Hibernate
  comes in stage 10.
- The kernel powering the computer off and restarting it, at Supervisor's
  word.
- The mark a proper shutdown leaves, and Logging recording at the next
  startup when it is missing.
- The first keyboard shortcuts.
- Dates and times shown the way the outline sets out.
- Windows brought to the front or moved only by the person.
- A file opened from the desktop counting as picked.
- Telling when a program has stopped answering, and offering to close it.

**Decide first.**

- The detailed look and layout of the notification pane and the sign-in
  screen, and what the outline leaves open of the desktop and the
  launcher.
- How an environment and Display talk.
- How long a notification stays, and how long a program is silent before it
  has stopped answering.
- Where a person's time zone is kept, before the region is built.
- How the kernel powers off on a real computer, where the value it needs
  sits in the firmware's own program code.
- Whether a notification may stay while its sender keeps it up, as for an
  incoming call. This would change an earlier decision.

**Done when.** A person starts a program from the launcher, and switches
environment without signing out.

**Size.** Large.

### Stage 9: programs

**Goal.** Programs can be installed, used, updated and removed.

This stage is built in four parts, each with a test of its own.

#### Stage 9a: the first built-in programs

**Goal.** xOS has its first built-in programs, and a person does real work
in them.

**Builds.**

- The first built-in programs: Files, Settings, Text Editor, Terminal
  and Logs. Logs is the window onto the records Logging has been
  keeping since stage 5.
- xOS's own programs marked as such in the launcher and in a system prompt.
- The Terminal's commands, each an action followed by a thing, all but the
  six that use the words on the power menu.
- Pasted text in the Terminal waiting for Enter, and the folders the
  Terminal cannot write in.
- Logs saving a program's records as a file.
- Records kept for 30 days.
- Files showing the older versions of a file, the list of what others have
  shared, and the mark on a file with a draft not yet saved into it.
- What is deleted kept for 30 days in `Deleted`, whichever program
  deleted it. `Deleted` closed to every program, shown by Files, and
  cleared from Settings.
- What programs had been given for a file stopping while it is in
  `Deleted`, and coming back with it.
- Every program's settings shown in the Settings program, with none
  inside the program. Settings opened over a program, on that program's
  page.
- Settings connected to the program it is open over.
- A control in a program that opens Settings at one named setting.
- A setting that is a text or a number, and a part of the saved state
  marked as left out.
- Showing, revoking and expiring capabilities in the Settings program.
- Every number and switch the outline says Settings can change, shown in
  Settings.
- Settings writing a system service's settings in one file in the system
  service's folder, and the system service checking what it reads.
- Default programs for each file type, and asking where there is none.
- A type put on a file only where the program's `Info` declares it, and
  asking the first time a program is to open a type.
- One copy of a program running for each person, and a file opened for a
  program that is already running handed to that copy.
- The notification when a program crashes, with its offer to reopen it.
- A capability for a file expiring 30 days after its last use, counted
  in days on which the computer was used.
- The 30 days not running for a standing folder, or for a file in a saved
  state or with a draft.
- Counting the days on which the computer was used, on which each person
  was signed in, and on which each program was used, for everything that
  expires or is kept for a time.
- Filesystem telling Access when a file was last used, and the library
  telling Access which files have a draft.
- Filesystem telling whoever holds a folder when something in it changes.
- The limit on how much a program's `State`, drafts and records can hold,
  and the drive space xOS reserves for itself.
- A limit on the saved state and on what an update fetches. A program's
  `State` never picked for another program. A picked file keeping its type
  when a program changes it.
- A program's `Cache` folder for each person, with its own limit, freed
  first and left out of backups. The order in which space is freed.
- A person's folder in a program's `State`: the `Settings` file that only
  the Settings program writes, the `Saved State` file and the `Saves`
  folder.
- Space freed for a person only from that person's own `Cache` and
  versions, never from `Deleted`, and a write that would need anyone else's
  freed, refused.
- One file cleared from `Deleted`, and the time in `Deleted` and the limits
  on versions and on records kept for each person.
- A script of the Terminal's commands, shown and confirmed before it runs,
  and a script or a tool run at a set time from Settings.
- A file or a folder made an exception, so that it is not converted, from
  the menu on the file.
- No question about which program opens a type where only one can, and the
  switch for the notice at each paste.

**Decide first.**

- How a command is typed in the Terminal, and what it prints.
- How much of the drive xOS reserves, and the limit a program's `State`,
  drafts, `Cache` and records start with.
- How the running clock is carried across a restart.
- Where Supervisor keeps the count of days, how many hours make a day one
  on which the computer was used, and what makes a day one on which a
  program was used.
- How a test moves the count of days forward.
- Where the notices of other people's work are shown.
- How a built-in program is known as xOS's own, and given what it ships
  with, before signatures are checked in stage 9b.
- How a number Settings changes reaches the kernel, and Starter before the
  drive is open: the tries before the kernel gives up on Supervisor, and
  the failed starts that bring Repair up.
- The layout and words of each of the five programs.
- Where a person marks a file as shared.
- Whether a program is told which limit it hit when a write is refused, and
  can ask how much room is left.
- Whether only `Cache` is freed without asking, with the person asked
  before older versions go. This would change an earlier decision.
- Whether a `Cache` file that its running program has open can be freed.
- Whether the library asks before closing a document whose draft was not
  kept. This would change an earlier decision.
- Whether the control that opens Settings is a privileged control, and
  whether Settings opened over a program changes only that program's
  settings.
- Whether a notice that a folder changed says which item changed and how.
- Whether xOS's records about a program have a limit for that program, with
  a repeated thing kept as one record and a count.
- Whether every person has a terminal, within their own reach. This would
  change an earlier decision.
- Which of the notices that are shown often can be switched off.

**Done when.** A text file is written, saved and reopened. A deleted file
is brought back from `Deleted`, and clearing it from Settings removes it
for good. A capability is revoked in Settings. A second deleted file,
cleared from Settings by itself, is gone for good. A capability expires
once the count of days is moved past 30.

**Size.** Large.

#### Stage 9b: installing programs

**Goal.** A program is installed from a program file, updated, rolled back
and removed.

**Builds.**

- The format of a program file, with its author's signature.
- The SDK's tool that packs a program into a program file, and the first
  of the SDK's documentation.
- Updates: unpacking a program file into `/Programs`, checking the
  signature, asking Filesystem for a snapshot first, and replacing `Data`
  and `Info` while leaving `State` and `Content` alone.
- The helper that fetches and unpacks for Updates, started fresh for
  each file.
- The version number inside what is signed, and refusing a program file
  or an update that is not newer.
- Overriding a signature that does not match.
- One system prompt at install, with a check box for each thing asked.
- The checks made when a program is installed, the record of whether a
  program keeps to the requirements, and the place in a program file for
  a signed mark.
- The lists of what a program offers and what it needs, compared at
  install, before an update and after a rollback.
- A program saying in `Info` which of xOS's features it supports beyond
  those required, held to what it says, and shown in Settings.
- A program named like one of xOS's own parts refused, and a program's
  own words set apart inside a system prompt.
- A folder put into `/Programs` by hand, checked and asked about when it
  is first started.
- Only an administrator putting a folder into `/Programs`, and a folder
  never approved left out of the launcher.
- The warning before a program is removed, naming the people who have
  drafts or saves in it.
- A program's snapshot covering what it keeps for each person, and a
  rollback taking that back with the program, after a snapshot of what it
  takes back, which is offered back when the program is updated again.
- Only an administrator rolling a program back, drafts never taken back,
  and each person told and offered back what was taken.
- A program reading what an older version of itself saved, or being given
  only what was open.
- An update to a program, or to a driver that did not ship with xOS, seen
  to work after seven days with no failure.
- Installing a driver that does not ship with xOS, with a snapshot taken
  first, the administrator shown its devices in plain words, and a driver
  that ships with xOS keeping its device unless replaced by name.
- A driver installed later kept in `/Programs`, outside what xOS signs and
  replaces.
- A program's `Content` folder, for what it fetches for the whole computer,
  written only while an administrator is using the program, or in another
  person's use once an administrator has confirmed that fetch.
- Supervisor finding a later driver in `/Programs` and matching devices to
  it, and every person told at their next sign-in that one was installed.
- The Terminal's `Install Program` and `Remove Program`.

Updates are taken from a file in this stage. Fetching them comes with the
network, in stage 13.

**Decide first.**

- The format of a program file.
- The form of the version number, and the form of an update to xOS.
- Where a program says which version of the SDK it was built with, and
  the form of the lists of what a program offers and what it needs.
- Which established, examined code makes and checks signatures. Each
  library is put to the owner by name.
- Where xOS's signing key is kept while the Workshop builds.
- What the signed form sets aside for xOS's second key, which is built in
  stage 12b.
- The wording of the exception for xOS's library.
- The name and place of the helper of Updates.
- The limit `Content` starts with.
- Where an administrator rolls a program back, and how the snapshot taken
  before a rollback is offered back.
- What a driver installed later may list: only its devices and the one
  system service its kind serves, or more.
- Whether a driver installed later is a driver in every way, never parked
  and at the first level, with its own `State`.
- What the snapshot taken before a driver is installed is of.
- Whether Network fetches for Updates, so that the helper only unpacks.
  This would change an earlier decision.

**Done when.** A program is installed from a program file, updated, and
removed by deleting its folder, leaving nothing behind. An update with the
wrong signature is refused. A program rolled back has its saves as they
were, and is offered the later ones back. A driver installed from a file is
given its device.

**Size.** Large.

#### Stage 9c: background services, tools and links

**Goal.** A program has work done with no window, by a background service
or a tool.

**Builds.**

- Connecting a program to its background services, or to a program that
  extends it, with the system prompt shown at install.
- Background services that start when a person signs in, and showing in
  the system tray.
- A background service started at a time it set, where that was agreed
  at install, and one that starts at sign-in started again after a
  crash. A background service closing with the program that opened it,
  unless it was allowed at install to stay open.
- A background service allowed not to show in the system tray.
- What a background service was given kept from one run to the next, and
  a click on it in the system tray opening its program.
- A pick made on behalf of a background service, and a background service
  given its program's folder.
- Counting a program and its background services as one, for the share
  of the processor and for memory. Several copies of one background
  service running at once.
- A program having another started, through Access, and the one started
  counting with the one that started it.
- Tools: a program started by another, connected to it for one run and lent
  files and folders for that run. A program that extends another, run as
  one of its background services. A program closing a tool or a background
  service that it started, through Access.
- What a tool's own `Info` says, and the system prompt for a tool, shown
  over its starter's window.
- The Terminal starting an installed tool as a command.
- The kinds of link a program lists in `Info`, with Access asking before it
  hands the program the address, the answer remembered, and a default
  program for each kind in Settings.
- The kinds of link a program lists shown at install, and the ending a
  program states for a subtype it adds.
- The box Display shows for a link.
- An administrator adding a tool to a program's list, and a tool that any
  program may start.
- A click on a background service's notification opening its program, and a
  larger thing asked for on behalf of a background service.

**Decide first.**

- How `Info` names a background service, a tool, the programs that may
  start it, an extension and a kind of link.
- How a tool is handed its job, reports as it goes and gives its answer.
- How the Terminal makes a command of a tool's name.
- Which kinds of link xOS uses itself.
- Where in Settings an administrator adds a tool to a program's list.
- The wording of the system prompts for a connection, a tool and a link.
- Whether the answer to a tool's prompt holds only under that starter,
  whether a tool can lend on what it was lent, and whether a starter can
  lend a folder in its own `Cache`.

**Done when.** A program starts its background service and a tool, and each
does its work. A link of a kind a program lists is handed to it once the
person has agreed. A tool reads the file it was lent and no other, and
nothing after the run.

**Size.** Large.

#### Stage 9d: updating xOS, and Repair

**Goal.** xOS updates itself, and comes back from an update that failed.

**Builds.**

- Updating xOS itself the same way as a program, the built-in programs with
  it, with Repair, the small system service that starts from the snapshot
  when xOS has failed to start twice in a row, and the note in the
  firmware's storage that counts failed starts. Repair's check that the
  person is an administrator comes with stage 12b, when signing in moves in
  front of startup.
- An update to xOS put whole beside the old one and switched to with one
  write, and the next update waiting on the last.
- A number on every form a part of xOS keeps on the drive, and an update
  converting what is kept only once xOS has run on it with no failure on
  seven different days, or when the next update is installed, after a
  warning. A failure starts the count again.
- Converting the forms as the point of no return: the lowest version
  rising, and Repair starting from the current xOS afterwards.
- The newest snapshot of xOS always kept on the system's drive.
- A key held down at Starter starting Repair, Repair saying that it is
  running the earlier xOS, and its offer to start without the drivers
  installed after xOS was.
- Filesystem writing which snapshot to start from and the lowest version
  allowed, and an administrator rolling xOS back from Settings.

**Decide first.**

- Which parts start with Repair.
- Which key held at Starter starts Repair.
- Where the new xOS is put beside the old one, and what the one write is.
- The words of Repair's choices.
- The name of the note that counts failed starts, and what it holds.
- Whether new forms are written beside the old, with the lowest version
  raised only after the first good start on them.
- Where the two numbers read before the drive opens are kept, what holds
  each between a least and a most, and whether Repair can start with xOS's
  settings as shipped.

**Done when.** After a bad update to xOS has failed to start twice, Repair
starts and rolls it back.

**Size.** Large.

### Stage 10: parking

**Goal.** Running out of memory costs nothing but a notification.

**Builds.**

- The Resources service: choosing the program holding the most memory, and
  having it ended. The program has already saved where it is, through
  the library, since stage 7. Nothing is added to the kernel for parking
  itself.
- The exceptions a person lists, which are never parked, and refusing
  more memory when every program left is an exception.
- The kernel ending the program holding the most memory itself, when
  memory has run out completely and Resources has not acted.
- Resources asking programs to give back memory they can rebuild, and
  keeping the memory xOS reserves for itself.
- Never parking a driver or a system service. Resources noticing one that
  goes over the limit on memory its `Info` folder states, and Supervisor
  restarting it.
- A window's Park button, which closes a program and keeps the person's
  place.
- Activity, the window onto Resources, with its tabs for what is running,
  for resources drawn as graphs, and for drivers and system services. The
  resources tab lists every device, each drive with graphs of its own.
- The notification, which says a program was parked and offers to reopen
  it.
- Reopening a parked program, which is starting it and letting it pick up
  from what it saved. It is the same after a restart.
- Hibernate. Sleep depends on the hardware and comes with the rest of power
  management, in stage 17.
- Each driver reporting to Resources how much its device is being used,
  and each system service counting what it holds for each program.
- Activity showing how much of the drive is held, and whether a program
  is verified.
- Working out whether a program is verified, and the notification when
  an unverified program is started.
- Parking for an update, and reopening after it.
- The Terminal's `Park Program`, `Hibernate` and `Show Activity`.
- Stop refused for the system services xOS cannot run without.
- The locked screen's offer to sign out the person who locked it, with the
  password of the person asking, their programs parked.
- A limit on memory for each program: a program refused at its limit, and
  the person asked once whether to raise it.

**Decide first.**

- How much memory xOS keeps reserved. It is measured as the stage is
  built.
- How Resources tells the kernel which programs are exceptions.
- What a new installation sets a program's limit on memory to.
- Whether Park by hand leaves a background service that started at sign-in
  running, and whether a park for memory starts it again. This would change
  an earlier decision.
- What "verified" tells a person, or another word for it.
- Whether the power menu names what Hibernate and a restart do not bring
  back.
- Whether a warning comes before the program in use is parked. This would
  change an earlier decision.
- Whether Sign Out can park, by choice. This would change an earlier
  decision.

**Done when.** With QEMU given little memory, opening one program too many
parks the one holding the most memory, and it reopens where it was. A
program parked before a restart reopens the same way after it. Hibernate
brings back everything that was open.

**Size.** Large.

### Stage 11: Search, Converter, Backup and Debugger

**Goal.** Search, and three more of the built-in programs.

**Builds.**

- Search, a system service: opened with the Meta key and Space, drawn over
  the screen, covering programs, settings, and files by name, metadata
  and content. Reading inside a program's own format by the table the
  program gives in its `Info` folder.
- The helper that reads inside files for Search.
- Backups made once a day while the drive is connected, and a send that
  picks up where it stopped.
- FAT Filesystem and exFAT Filesystem, the system services that read and write
  those formats, and NTFS Filesystem second, for reading only.
- Converter: reaching drives in those formats through their system
  services, and giving files their type on the way in and an ending on the
  way out.
- Backup: making a backup, which is a snapshot, of everything or of what
  is picked, and bringing things back from one. To another drive, all of
  it is copied the first time and after that only what has changed. Its
  background service, which does the sending while its window is not
  open, Backup Sender.
- Updates telling Backup when an update has been seen to work, and the
  snapshot from before it being sent then.
- Removing a person from the backups.
- A removable drive in xOS's own format read by a separate copy of
  Filesystem, and not while the screen is locked.
- The switch in Settings that lets the Debugger be pointed at a system
  service or a driver, with every person told at their next sign-in
  that it has been on.
- Debugger: recording every step of one program, and pausing a program to
  look inside it. Only administrators can use it.
- Search making its list of programs and settings by a fresh scan each time
  it starts, kept in memory, and told by Filesystem when `/Programs`
  changes.
- A file opened from search counting as picked, a folder never approved
  left out of search, and what is in `Deleted` listed by name and metadata
  only, marked as deleted.
- The library telling a program the ending other systems use for a type.
- Filesystem checking a backup after it is sent, the count of backups kept
  on another drive, and a part of a drive picked as the place for backups.
- `Deleted` on every drive in xOS's own format.
- Supervisor starting the separate copy of Filesystem for every drive but
  the system's, and the copy telling the drive's format. A removable drive
  carrying no people.
- The last snapshot sent to a backup drive kept on the system's drive, and
  freed last of all, with a notification.
- Files converted as they arrive, in a new installation, through Converter.
- A drive's own warning that it is failing, shown as a notification.

**Decide first.**

- How the Debugger pauses a program and looks inside it, and what small
  addition to the kernel that needs.
- What is done with files from another system that refer to each other
  by name.
- That exFAT can be read and written without a licence from its maker.
- Which types of file are searched inside.
- The name of the Debugger's switch.
- The name and place of the helper of Search.
- Whether a backup drive is a sealed store that only Backup shows. This
  would change an earlier decision.
- How Supervisor tells the kernel which copy of Filesystem is the system
  drive's, and how a copy that holds none of the system's keys serves a
  drive that is encrypted.
- Whether an ending that xOS's table or another signer's program holds can
  be claimed.
- Whether work for no program, such as Search listing files, runs at the
  third level. This would change an earlier decision.
- Whether xOS says that a removable drive is not encrypted when one is
  written to, and that nothing protects against a failed drive until a
  backup drive exists.
- Whether there is a reminder when a backup is missing or overdue, a second
  place for backups, and thinning of backups by age. The last would change
  an earlier decision.
- Whether Files browses a drive in another system's format, through
  Converter.

**Done when.** A file is found by a word inside it. A picture is brought
in from a drive in another system's format and arrives with the right
type. A backup is made, changed files are added to it, and a file is
brought back from it. A program is paused from the Debugger and looked
into, and a person who is not an administrator cannot open the Debugger.
A file is written to a drive in FAT32 and read back on another system.

**Size.** Large.

### Stage 12: locks and the installer

**Goal.** xOS is installed on a real drive, and everything on it is
encrypted.

This stage is built in three parts, each with a test of its own.

#### Stage 12a: locks and keys

**Goal.** Everything on the drive is encrypted, and each person has a lock
of their own.

**Builds.**

- Encryption of the whole drive.
- The kernel keeping the keys to the drive, which Starter hands it, and
  giving them to Filesystem each time Filesystem starts.
- A separate lock for everything that is one person's, with administrators
  holding a key to each. Handing the keys to a new administrator, and
  giving each folder a new key when a person stops being one. A new key
  for a person's folder at a new password, and for the drive when a
  person is removed.
- Filesystem locking a person's things at signing out, and handing the
  kernel the key of the person signed in.
- A shared item's key.
- The `All Users` place in Files, seen only by administrators.
- The record of an administrator's reach shown to the person reached, in
  Logs, with a notification at their next sign-in. A reach recorded
  wherever the thing sits, and Backup bringing a person's things back
  only to their own place.
- An administrator's pick inside another person's folder lasting until the
  program closes.
- A backup drive's own lock, and the recovery key as a lock that xOS can
  close and cannot open.
- A drive that stays in the computer, encrypted with a key of its own that
  Filesystem keeps on the system's drive, each person's things on it under
  that person's lock.
- The `All Users:` filter in search.
- What is under each person's lock converted with an administrator's key
  when an update's forms are converted, and recorded as a reach.

**Decide first.**

- Which established, examined code does the encrypting, and whether the
  code chosen in stage 9b checks signatures in Starter too. Each library is
  put to the owner by name.
- Which established code turns a password into a key.
- Whether Starter's sign-in is built in this part, so that this part can
  show its own test.
- Whether the Terminal can read the keys that Accounts and Filesystem keep.
  This would change an earlier decision.
- How a password typed while xOS runs becomes an opened lock: whether
  Accounts passes it, with the locked key, to Filesystem.

**Done when.** Everything on the drive is encrypted. A second person's
folder stays locked while the first is signed in.

**Size.** Large.

#### Stage 12b: starting from a locked drive

**Goal.** A person signs in before xOS starts, and nothing altered is
started.

**Builds.**

- Signing in before xOS starts: Starter shows the sign-in screen and
  unlocks the drive, with the security chip taking part where there is
  one. Starter's own keyboard layouts, with the one in use shown on the
  sign-in screen.
- Accounts keeping what Starter reads in step on Starter's part of the
  drive.
- Everything loaded from `/System/Data` checked against xOS's signature
  at each start, and the list of administrators sealed. A built-in
  program checked the same way each time it starts, a driver that did
  not ship with xOS checked against its author's signature, and the
  record of what was agreed at install sealed.
- xOS's signature over one list of everything in a version.
- Starter refusing an xOS older than the lowest version allowed.
- Replacing Starter safely: the new one written beside the current one,
  checked, and switched to with one small write. A copy kept where UEFI
  looks when its own list is empty, and xOS's key added beside the
  firmware's own.
- xOS's second key, kept offline, which names the key that signs.
- The computer's clock at a start held to the rule for a large jump.
- Filesystem checking the seals each time it hands over what is sealed, and
  installing done only by an administrator who is signed in.
- Starter treating what it reads from its own part of the drive, and the
  kernel's note, as untrusted.
- Repair checking that the person is an administrator.

QEMU can stand in for the security chip, so all of this is built and tested
there first.

**Decide first.**

- Which characters a password may not hold, because the firmware may not
  pass their keys on to Starter.
- What the security chip measures, and how its release is tied to xOS's
  signing key.
- How Repair knows that a person is an administrator.
- Where Repair gets its keys from.
- The look of Starter's sign-in screen.
- What limits and records wrong guesses at a password and at the
  passphrase of a recovery key, what stops an older Starter that xOS once
  signed from being put back, and what tells a person that the sign-in
  screen is Starter's own. The owner has put these off until here.
- How large a jump in the time is put to an administrator.
- The place and names of the two Starters on Starter's part of the drive,
  which of them is copied to the fallback place, and the name of xOS's
  entry in the firmware's list.
- What xOS runs on until an administrator answers about a jump in the time.

**Done when.** The drive cannot be read without signing in. Moving the
drive to a different virtual computer does not open it. A file changed in
`/System/Data` while xOS is off stops the start.

**Size.** Large.

#### Stage 12c: Recovery and the installer

**Goal.** xOS is installed from a USB drive, and recovered from one.

**Builds.**

- Recovery: a full copy of xOS with a usable desktop, started from a
  USB drive in the format UEFI reads, and the recovery key beside it,
  which is tied to the installation and not to the computer. From it:
  setting new passwords, rolling back to a snapshot, installing xOS
  again while keeping files, and restoring from a backup.
- Recovery's session that belongs to no person, running from memory, and
  its record on the drive when the key opens it.
- Filesystem writing the first recovery key to the USB drive the installer
  was started from, a new recovery drive made from Settings, and Access
  refusing to hand the key to any program. The passphrase that locks the
  key file unless the administrator switches it off, and Recovery checked
  against xOS's signature when it starts.
- A second copy of a recovery drive, made from Settings, and Settings
  testing a recovery key's passphrase.
- The use of the recovery key recorded as a reach, and every person told of
  it.
- Tying a drive to a new computer's security chip, from Recovery.
- Backup bringing an older backup drive over to a new recovery key, and new
  keys offered at a new password.
- After an update, the reminder that the recovery drive is out of date.
- The installer: a program on Recovery's desktop, asking for the drive, the
  first person and the keyboard layout, and warning once where the
  computer has no security chip.
- The installer's warning where Secure Boot is off.

**Decide first.**

- The form of the Recovery file, and how xOS runs from memory.
- The look and words of the installer.
- Whether Recovery reads the numbers of the stored forms first, never goes
  below the lowest version, and writes only the form it finds.
- Whether a rollback, a restore and installing again keep every record a
  person has yet to be told of.
- Whether everyone is told when a recovery key is made or copied, or a
  person is made an administrator.
- When xOS says what only the recovery key can open, and that a new key
  ends the spare recovery drives. Whether the earlier key is kept until
  every drive is brought over.

**Done when.** xOS is installed from a USB drive onto an empty drive in
QEMU. A drive moved to a different virtual computer opens once that
computer is started from the recovery drive. Recovery sets a new password.
Then the same installation is done on the SATA SSD of the real desktop, and
the computer's other drives are found exactly as they were.

**Size.** Large.

### Stage 13: the network and Wi-Fi

**Goal.** The real desktop is on the network.

**Builds.**

- The Network service, built and tested in QEMU on its virtual network
  card.
- Network access as a capability, with the list of sites a program may
  reach.
- Wi-Fi on the desktop's wireless card, with the file from its maker that
  the card needs.
- Joining a protected wireless network.
- Fetching updates, for programs and for xOS, from where each is
  published.
- Setting the clock from the network, and the driver for the
  computer's clock.
- Network refusing a connection from one program to another on the same
  computer.
- A file that arrives over the network going through Converter, and the
  setting that converts files as they arrive.
- A program allowed to serve other programs on the same computer, through
  Network.
- Nothing let in from the network without the capability to accept it, a
  person removing sites a program may reach, and Activity showing each
  program's connections.
- Network's queue served by the same levels and shares as the processor.

**Decide first.**

- How wired and wireless connections are set up by the person.
- That the licence of each piece of driver code brought in can be
  combined with xOS's.
- By what route the time Network fetches reaches the kernel.
- Which established code does the encryption a connection needs, and
  which certificates are trusted.
- Where xOS is published, how often it looks for updates, and where the
  time is fetched from.
- That the file the wireless card needs from its maker can be shipped.
- Whether a setting installs updates from the same signer by itself. This
  would change an earlier decision.

**Done when.** In QEMU, a program with the capability fetches a page and a
program without it cannot. On the real desktop, xOS joins the owner's
wireless network and does the same.

**Size.** Huge. The network system service is large. The Wi-Fi driver is the
huge part, and it is the first driver that cannot be tried in QEMU.

### Stage 14: sound

**Goal.** xOS plays and records sound.

**Builds.**

- The Sound service.
- The driver for the motherboard's built-in sound. QEMU can stand in for
  sound hardware of the same kind.
- The microphone as a capability, and playing sound asked about the
  first time.
- A notification's sound, played by Sound when Display asks.
- Sound telling Display which programs are playing, so that a program
  that can be heard counts as in use.
- Not locking by itself while the program in front is playing sound.
- Recording stopped at Lock unless the person allowed the program.

**Decide first.**

- The volume, and where it is set.
- The sound of a notification, and that it can be shipped.
- Whether Access takes the microphone and the camera at Lock, and whether
  the person is asked the first time a lock would cut a recording.

**Done when.** A program plays a sound in QEMU and on the real desktop,
and a program without the capability cannot record.

**Size.** Large. It is a system service, a driver and two capabilities.

### Stage 15: the graphics card

**Goal.** The desktop's graphics card draws, in place of the processor.

**Builds.**

- The driver for the card, with the file from its maker that the card
  needs.
- Display moved onto it: smooth movement, the screen's full resolution and
  refresh rate.
- The library's drawing moved onto it, and the means for a program that
  draws for itself to use the card.
- More than one screen.

**Decide first.**

- How more than one screen behaves.
- That the licence of each piece of driver code brought in can be
  combined with xOS's.
- Whether every program's library draws through the card, or only
  Display and a program that draws for itself.

**Done when.** The desktop on the real computer is drawn by the card, and
a program that draws for itself does so through the card.

**Size.** Huge. The maker's driver for Linux is open source and shows how
the card works, which makes this possible. It does not make it small.

### Stage 16: the browser

**Goal.** xOS has a web browser.

**Builds.**

- Blink, brought over to xOS. Blink expects a conventional system
  underneath it, so the layer it stands on is written for xOS and lives
  inside the Browser program. xOS itself is not bent to fit.
- The browser's own window, tabs and address bar, as a proper xOS
  interface, with pages drawn in the blank area.
- The capability for making runnable code while a program runs, with
  memory never writable and runnable at once.
- The engine's walled-off parts, as background services of the Browser.
- Blocking advertisements.
- Downloading videos.
- The Browser updated on its own, still signed with xOS's key.
- The Browser's own list and lowest version.

**Decide first.**

- What the layer under Blink has to provide, since Blink is written in
  C++ and expects a conventional system beneath it.
- That Blink's own licence can be combined with xOS's.
- Whether a program's background services can be connected to each other,
  as the parts of a browser engine expect.

**Done when.** The browser opens ordinary sites on the real desktop, with
advertisements blocked. A video is downloaded. A page that breaks its
walled-off part takes nothing else down.

**Size.** Huge.

### Stage 17: power

**Goal.** xOS uses no more power than the work in hand needs.

**Builds.**

- Sleep, and waking from it with the password asked for.
- Idle cores rested, and the processor's speed set to the work.
- The temperature read, and the computer kept from overheating.
- Battery, on a computer that has one: how much is left, and what is
  done as it runs out.
- Activity showing power and temperature with the other resources.

**Decide first.**

- What xOS does as a battery runs out.
- What is done when the computer grows too hot.
- Whether a person chooses between saving power and speed, and where.
- Which part reads the temperature and sets the processor's speed.

**Done when.** The real desktop sleeps and wakes. With nothing running
it draws less power than with every core busy, and Activity shows the
difference.

**Size.** Large.

## What comes after

These are decided, or wanted, but nothing above waits on them:

- Bluetooth, the last driver in the order for the real desktop.
- A driver for a USB camera.
- The screen reader, larger text and high contrast.
- Languages other than English.
- The region, and changing the way dates and times are shown.
- Graphics cards other than the one in the real desktop.
- The compatibility program built on Wine. It is a separate project.
- xOS's own tools for building, which work with xOS's file types, so that
  xOS can be developed on xOS.
- The IDE, one of the built-in programs.
- Controllers, which Display holds.
