# xOS architecture

This document shows how the parts of xOS fit together, and what each part
is responsible for. It adds no decisions of its own. Every statement here
follows from a decision recorded in [Outline.md](Outline.md). Where those
decisions leave a gap, the gap is listed in
[OpenDecisions.md](OpenDecisions.md) and nothing is assumed in its place.

It describes xOS as it is designed, not as far as it has been built. How
much has been built is recorded in [BuildPlan.md](BuildPlan.md).

## Contents

- [The parts](#the-parts)
- [How a program reaches the kernel](#how-a-program-reaches-the-kernel)
- [How the parts talk](#how-the-parts-talk)
- [What each part does and does not do](#what-each-part-does-and-does-not-do)
- [xOS and the developer](#xos-and-the-developer)
- [Walking through it](#walking-through-it)
- [Gaps](#gaps)

## The parts

```
  Programs    Files, Settings, Terminal, Converter, Text Editor,
              Browser, Activity, Backup, Logs, Debugger, and whatever
              else is installed in /Programs
 ------------------------------------------------------------------
  Services    Access   Filesystem   Display   Resources   Network
              Sound   Logging   Supervisor   Accounts   Updates
              Repair   Search   Taskbar   Dock   FAT Filesystem
              exFAT Filesystem   NTFS Filesystem
  Drivers     one program for each piece of hardware
 ------------------------------------------------------------------
  Library     one copy, joined to every program above this line when it
              starts; it is how a program asks the kernel for anything,
              and it draws the program's interface
 ------------------------------------------------------------------
  Kernel      processor time, memory, connections between programs,
              interrupts, timers and the time, starting and ending
              programs, telling the system services what only it can
              know, the keys to the drive, the last-resort screen
 ------------------------------------------------------------------
  Hardware    an x86-64-v3 processor with a fence for its devices,
              started by UEFI
```

Only the kernel runs with the full power of the processor. Everything
above it, drivers and system services included, is an ordinary program. One of
them failing does not take the others down.

One part is not in the picture because it is gone by the time the rest
runs. Starter is what UEFI starts. It puts the kernel in memory and hands
the computer to it.

In this document, as in the outline, a system service is one of xOS's
own, in `/System`. A background service is a different thing: a program
with no window that belongs to another program, in `/Programs`.

## How a program reaches the kernel

A program reaches the kernel through the library, and the kernel refuses a
call that comes any other way. A program is joined, when it starts, to the
one copy of the library in `/System/Data/Library`, and the library hands
it a list of what it offers. The parts of the library that never change
are the very same memory in every program. Each program has a copy of its
own of the parts that do.

That list is the only thing a program may rely on. Everything beneath it
is xOS's own business and can change with any update: the kernel's calls,
and the messages that pass between programs and system services. This holds
because every program is one of xOS's own, or built with xOS's SDK, or
running inside the compatibility program.

A program asks the kernel, through the library, for very little: to start
and end threads, to end itself, to rest for a length of time, to be given
more memory and to give it back, to rest until there is news of a
connection, to have the other side of a connection look, and to lend a
system service memory. The rest of what a program does, it does by talking to a
system service.

The library has exactly one instruction that asks the kernel, and the
kernel answers only a call made from that exact place. A program that
calls from anywhere else is stopped.

## How the parts talk

Two parts can talk only if the kernel has connected them, and the kernel
connects them only when a capability says it may.

- A connection is a piece of memory that both sides share. One side writes
  a message into it and carries on. The kernel wakes the other side.
- One side of a connection is the program's and the other the system service's,
  fixed when the connection is made.
- Nothing waits. An answer is another message, coming back the same way.
- The kernel does not look at the messages. Its part is to make the
  connection when a capability is given and to remove it when the
  capability is revoked.
- A revoke takes the shared memory from the program at once, on every core,
  and puts memory that leads nowhere in its place. The system service keeps
  its view until it lets go.
- Something large is not copied. The program lends the system service whole
  pages of its memory, which the kernel freezes until the system service has
  finished with them.
- So capabilities are enforced in two layers. The kernel decides who may
  talk to whom. The system service at the other end checks the detail, against
  the list Access gave it: Filesystem checks which file, Network which
  site, Sound whether a program may play or record.
- The kernel makes and removes connections, starts and ends programs, and
  is told which program is in use, only at the word of a short named set
  of system services: Supervisor, Access, Display,
  Resources and Filesystem. Logging is on the list for one thing only, to
  empty the kernel's buffer of its own records. Any other program that
  asks is refused.
- Two programs are never connected to each other of their own accord. xOS
  itself connects two programs in three cases. While Settings is open over
  a program, Access connects the two, until Settings closes. The Debugger
  can be pointed at a program by an administrator, to watch it. And two
  programs that are meant to work together can be connected by Access: a
  program and one of its own background services, a program that extends
  what another does, or a tool and its starter for as long as the tool
  runs. Access makes that connection as it makes any other, and then steps
  out.

A program begins with six capabilities and no others:

| Capability                                                    | Checked by |
| ------------------------------------------------------------- | ---------- |
| To read its own `Data` and `Info`                             | Filesystem |
| To read the person's folder in its own `State`, all but `Logs` and `Access`, and to write there all but the `Settings` file | Filesystem |
| To show its interface                                         | Display    |
| To ask for anything more                                      | Access     |
| To send its records, and only send                            | Logging    |
| To hear from xOS, and only receive                            | Supervisor and Resources |

Every other capability a program ever holds was given by Access, because
a person acted. There are two exceptions, and both are fixed by what is
in `/System` or ships with xOS, not by anything a program can ask for:

- The built-in programs ship with the extra capabilities their jobs need.
  Files can see the person's files, Settings can change settings,
  Converter can read drives in other formats, and Terminal can reach
  everything. The same goes for Activity, Backup, Logs and the Debugger.
  What marks a program as one of xOS's own is its signature.
- A driver or a system service is given what its `Info` folder lists, by
  Supervisor, when it is started.

## What each part does and does not do

Each entry is taken from the outline. Where two parts share a job, the
entry says how the work is split. A few jobs have not yet been given to a
part, and those are listed in the open decisions.

### Starter

Does:

- Is started by UEFI, and is gone once the kernel is running.
- Shows the sign-in screen, with the names of the people who use the
  computer, in its own keyboard layout.
- Unlocks the drive, reads xOS's own filesystem, and loads from `/System`
  the kernel, the library, Supervisor, the driver for the drive, and
  Filesystem.
- Makes the kernel's first map of memory, and hands the kernel the
  computer, the keys to the drive, who signed in, the time it got from
  UEFI, and what the kernel last said if it failed the time before.
- Hands all of that over in a fixed, numbered form, so that any Starter
  can start a kernel from before it or after it.
- Treats everything it reads from its own part of the drive as untrusted.
- Starts from the snapshot named inside the locked drive, and refuses an
  xOS older than the lowest version kept there.
- Checks what it loads from `/System/Data` against xOS's signature.
- Loads Repair, from the snapshot taken before the last update, where two
  starts in a row have failed, or a key is held down. Where there is no
  snapshot at all, or the update's forms have been converted, it loads
  Repair from the current `/System`.
- On a recovery drive, checks Recovery against xOS's signature and
  starts it.

Does not:

- Write to the drive.
- Stay in memory. It is the only part of xOS that runs from outside
  `/System`.

### Kernel

Does:

- Hands out processor time, by three levels and a share for each program,
  and keeps track of whose work each system service is doing.
- Is told by Supervisor which programs are parts of xOS, and which
  program a background service, or a program started by another, counts
  with.
- Hands out memory, and fences each device to the memory its driver has
  been given.
- Holds each program to its limit on memory, and refuses a program that
  asks for more.
- Is told the exceptions by Resources.
- Ends the program holding the most memory itself, as a last line of
  defence, when memory has run out completely and Resources has not
  acted. It never ends a driver or a system service, and ends an exception
  only when nothing else is left.
- Makes and removes connections, wakes whoever a message is for, and
  freezes what a program hands over until the system service has finished with
  it.
- Freezes only what a system service checks, and not the picture of a window.
- Starts the first programs, starts and ends programs at Supervisor's word,
  and checks a program's file before using any of it.
- Keeps the files of the first programs in memory, so that the driver for
  the drive and Filesystem can be restarted when the drive cannot be
  read.
- Asks Supervisor for a sign of life, and restarts it when it stays
  silent as well as when it stops.
- Refuses a call that does not come through the library, and stops the
  program that made it. Stops a program that asks for what it does not
  offer, or makes a named system service's call and is not that system service.
- Gives a program more memory by the page, and takes it back.
- Keeps news for each program of its connections, and rests a thread
  until there is some.
- Keeps a program's runnable code fixed, keeps memory from being writable
  and runnable at once, and switches on the processor's own protections
  against leaking memory from one program to another.
- Routes hardware interrupts and timers, and answers what the time is.
- Powers the computer off and restarts it, at Supervisor's word, and
  writes to the firmware's small storage for Updates when Supervisor
  asks.
- Tells the system services what only it can know: when a program stops or
  crashes, how much of the processor and of memory each has used, and
  when memory is running short.
- Keeps its own records in a small buffer, which Logging empties.
- Keeps the keys to the drive, and the key of the person signed in, and
  gives them to Filesystem and nothing else.
- Writes on the screen as a last resort, and leaves what it said in the
  firmware's small storage. It leaves a note there as it starts, which
  counts the starts that failed in a row and is cleared once the desktop
  is up.

Does not:

- Hold Supervisor or Access. It enforces, and they decide.
- Hold drivers, the filesystem, the network or parking. Nothing that is
  installed is ever added to it.
- Look at messages, or copy them from one side to the other.
- Freeze a program or copy its memory. It takes no part in parking.
- Show notifications.
- Obey a powerful request from anything but the named set of system
  services.

### Library

Does:

- Is the one way a program reaches the kernel and the system services.
- Lets a program describe its interface, ask for capabilities and
  exchange messages.
- Draws the program's whole interface from that description, in the
  design language, following the rules of the environment the person has
  chosen, with larger text or high contrast where the person has set
  them. It hands Display the finished picture of each window, and the
  names of what is on it for the screen reader.
- Holds a program to two requirements: it does not draw a part of an
  interface that has no name, and it draws a program's fixed words only
  from the program's language files.
- Turns the one universal time into the person's own time zone, and
  writes a date.
- Does all the saving: it writes the saved state five seconds after a
  change, at once when the person switches away, and once more before a
  program is closed, parked or ended by signing out. It hands the saved
  state back when the program is reopened, and compares what the program
  reopened with what was open.
- Keeps drafts apart from the saved state, and tells the person how old
  the copy on the drive is where a draft is too large to write often.
- Is told when the program is about to be ended, and writes once more
  within a short time.
- Tells the person when a program is refused more room on the drive.
- Tells a program the ending other systems use for a type.
- Holds a message when a connection is full, and sends it once there is
  room.
- Gives a program memory in pieces of any size, from a heap.
- Lets a program wait for an answer without stopping, with a small
  scheduler inside each program.
- Connects the program again to a driver or a system service that crashed and
  has been restarted.
- For a system service, copies each small message out of the shared memory
  before the system service checks it, names the connection each piece of work
  came from, and counts what the system service holds for each program.
- Sends Logging what the program chooses to record, and whether the
  program came back from being parked as it was.

Does not:

- Decide what a program's saved state means. That is the developer's.
- Stop a program built to draw round it. It runs inside the program, so
  its two checks hold an honest program and not a dishonest one.
- Draw a privileged control. Display does.
- Depend, for the saved state, on anything beneath itself.

### SDK

Does:

- Is the kit a developer builds a program with.
- Refuses to build a program that provides no saving, that has a part a
  person can act on with no name, or that has words a person sees written
  into its code.
- Writes the list of what the program needs.

### Supervisor

Does:

- Starts every driver, every system service and every program after the first
  few that the kernel starts, and has programs ended.
- Checks what it loads from `/System/Data` against xOS's signature, as
  Starter does for the first parts. It checks a built-in program the same
  way each time it starts one, and a driver that did not ship with xOS
  against its author's signature, recorded at install.
- Gives every program the six capabilities it starts with, a built-in
  program the ones it ships with, and a driver or a system service exactly the
  capabilities its `Info` folder lists.
- Makes the connections the first parts need, before Access is running.
- Matches each device to its driver, by the list of devices in the
  driver's `Info` folder.
- Tells the kernel, each time it has something started, whether it is a
  part of xOS, and which program a background service, or a program
  started by another, counts with.
- Tells the kernel that the desktop is up, once the environment has
  started.
- Takes every request to end a program: from Display, from an
  environment through Access, from Updates, from Resources when it
  parks one, from Activity and the Terminal when a person closes one by
  hand, from Accounts when a person signs out, and from a program
  through Access, for a tool or a background service it started.
- Ends a tool and a program that extends another when the program they
  belong to ends, and a background service when the program that opened it
  closes, all but one allowed at install to stay open.
- Tells each program, on the connection it only receives on, how it last
  ended and that it is about to be ended.
- Is told by the kernel when anything stops or crashes.
- Asks each driver and system service for a sign of life, and treats one that
  stays silent as one that crashed.
- Restarts a driver or a system service that crashes, an environment included,
  waiting a little longer each time.
- Restarts a driver or a system service that Resources finds over the limit on
  memory its `Info` folder states.
- Restarts Display when the one key combination that comes straight from
  the keyboard's driver is pressed.
- Starts again a background service that starts at sign-in, when it has
  crashed.
- Starts, stops or restarts a driver or a system service when an administrator
  asks in Activity or in the Terminal. It refuses to stop the system services
  xOS cannot run without.
- Is told when the kernel has ended a program itself, notifies the
  person, and remembers the program as parked.
- Remembers how each program last ended, and tells the library when the
  program next starts.
- Tells Resources what is running.
- Finds the drivers installed later by scanning `/Programs`, and gives each
  what an administrator agreed to at install, each time it starts it.
- Asks the kernel to write to the firmware's small storage for Updates.
- Starts without the drivers installed later when the kernel's note carries
  that choice from Repair.
- Gives a device connected while the screen is locked no driver until it is
  unlocked, all but a keyboard and a mouse.
- Puts to an administrator, through Access, a start that finds the clock
  before the time last known, or far after it.
- Counts the days on which the computer was used, and the days on which
  each person was signed in, and keeps the time last known.
- Starts a separate copy of Filesystem for every drive but the system's,
  and not while the screen is locked. When the copy says a drive is in
  another format, starts the system service for that format and gives it the
  drive.
- Starts a helper when the system service it belongs to asks, for one job.
- Sends the notification when a driver or a system service was restarted,
  itself included, and when a program crashed.
- Records that a program started, ended or crashed.
- Carries out Restart, Shut Down and Sleep, and powers off after Hibernate,
  asking Resources to park and Accounts to lock in order: it stops
  everything, in order, and leaves the mark of a proper shutdown.

Does not:

- Take a request to start a program from anything but Access.
- Restart a program a person was using, or a background service that its
  own program started. A notification offers to reopen the program.
- Restart itself. The kernel does that.

### Access

Does:

- Decides every permission, and gives out every capability that is asked
  for.
- Decides what a person is asked, and remembers the answer. Display draws
  the system prompt.
- Decides every confirmation. The part that needs one asks Access.
- Asks everything Updates needs asked at install in one system prompt,
  with a check box for each thing.
- Asks before a link is handed to a program that lists its kind, and the
  first time a program is to open a type of file. It remembers the
  answer about a kind of link, and works out which program opens a kind
  by the default in Settings.
- Gives a power of the kernel's to a driver installed later or to the
  Debugger, and only after an administrator has agreed.
- Refuses to hand the recovery key to any program.
- Owns the window for picking a file, which Display draws, and gives the
  capability for a file that is picked there, opened from Files, from
  search or from the desktop, dragged onto a window, or reopened from a
  program's list of recent files.
- Shows the window for picking a file on behalf of a program's
  background service, saying which one will receive what is picked.
- Never gives a program a pick of anything in `/System` or in `Deleted`, or
  of the `Data`, `Content`, `Info`, `Access` or `Logs` of any program. A
  pick of a folder that holds one of these is given without it. An
  administrator's pick inside another person's folder lasts until the
  program closes. A program's `State` is never picked for another program
  as a folder.
- Has Display draw a privileged control when a program asks for one, so
  that the click on it is known to be the person's.
- Keeps the record of who has been given what, inside each program's
  folder, in folders closed to the program, and tells the system service
  concerned. What an administrator agreed to at install is sealed.
- Records each capability given or refused, and keeps what each copy of
  a background service was given apart from the others.
- Revokes a capability, lets one expire, and drops everything a removed
  program had been given. A capability for a file expires 30 days after
  its last use, unless Settings says otherwise.
- Stops the 30 days for a folder picked as a standing place, and for a
  file in a saved state or with a draft.
- Is the one door for having a program started. The launcher, Files, search
  and a notification's offer to reopen ask Access, and Access asks
  Supervisor. A program can ask too, for a program its `Info` folder names
  and an administrator agreed to at install. So do Accounts at signing in,
  Resources after Hibernate and after an update, the Terminal and Settings.
- Works out what starts when a person signs in, once Accounts has said
  who it is.
- Works out which program opens a file, asks where there is no default,
  and has a link or a file opened in another program.
- Lends a tool, for one run, the files its starter names, and starts a
  program that extends another when that program asks. It starts a tool
  only for a program the tool's own `Info` folder names, or for any program
  where it says any. The Terminal is the named exception.
- Asks at once, over the starter's window and naming both, when a tool
  reaches for a larger thing, unless the person has switched that off for
  the program. It refuses where the starter is not a program in front, and
  asks when it next is.
- Is told by Supervisor when a program has ended, and by the library
  which files have a draft.
- Keeps the time a background service set for itself before closing, has it
  started then, and drops the time when the person closes the background
  service or signs out.
- Refuses to start the Terminal or the Debugger for anyone who is not an
  administrator.
- Refuses to have a program started whose needs are not met, says what is
  missing, and offers an administrator the rollback, which Updates carries
  out.
- Can tell a folder put into `/Programs` by hand, since nothing was
  agreed for it, and has it checked and asked about before it first
  starts. Its record names the folder it was made for, so a copy of a
  program's folder counts as never approved.
- Sends the notification when a person starts an unverified program.
- Has connections made: between a program and a system service, between a
  program and its background services, between a tool and its starter for
  the run, and between a program and one that extends it.
- Connects Settings to the program it is open over, and tells a running
  program when one of its settings is changed.
- Tells a system service when Settings has changed its file of settings.
- Tells every person at their next sign-in that the Debugger's switch has
  been on.
- Keeps in its own sealed record a tool that an administrator adds to a
  program's list in Settings.

Does not:

- Carry messages between programs it has connected. It makes the connection
  and steps out. What it hands a program is what a person's act gave: the
  address of a link, once the person has agreed, and the file opened for a
  program already running. A tool's job and its answer pass on the tool's
  own connection.
- Keep its list where a program could change it.
- Check the detail within a connection. The system service at the other end
  does.

### Filesystem

Does:

- Keeps the files and their metadata: type, permissions and the rest.
- Is copy on write, which is what makes snapshots, file versions and
  instant copies possible, and makes a save all or nothing. It stores
  only what differs between the versions of a thing.
- Checks everything it reads against what it wrote, and reports damage.
- Checks the whole drive from time to time while the computer is idle,
  keeps two copies of its own records, and serves its queue by the same
  levels and shares as the processor.
- Lets a program put on a file only a type its `Info` folder declares.
  Anything else a program writes is `Data`. It lets nothing but xOS write
  a file of type `System`.
- Counts it as one version when a program saves a file several times close
  together.
- Keeps a person's deleted file for a time in `Deleted`, at the top of its
  drive, whichever program deleted it. It lets no program reach in, removes
  what has been there longer than the time set, and clears a person's
  `Deleted` when Settings asks. What programs had been given for a file
  comes back with it.
- Puts a deleted file in its owner's folder in `Deleted`, whoever deleted
  it, and brings it back to where it came from.
- Lays out a new drive in xOS's format.
- Checks two things before handing a file to any program, each time:
  that Access has given the program that file, and that the person signed
  in is allowed it by the file's permissions.
- Keeps `/System` closed to anyone who is not an administrator, and records
  a reach into what is another person's with an administrator's key or the
  recovery key, wherever it sits and whichever program asked. It sends that
  person a notification at their next sign-in.
- Creates and removes a person's folders, when Accounts asks, and
  removes a person from the backups the same way.
- Tells Updates which people have drafts or saves in a program that is
  about to be removed.
- Keeps a reserve of the drive's space for xOS, and holds each program to
  the limit on its `State` folder, on its drafts, on its saved state and on
  its records.
- Holds a program's `Content` folder to a limit of its own.
- Frees space in a set order when it runs low: `Cache` folders, the oldest
  versions, then old snapshots. It frees a person's own things only for
  that person's own saving. It never frees what is in `Deleted`, a draft, a
  saved state or the newest snapshot of xOS, and frees the last snapshot
  sent to a backup drive last of all.
- Holds a program's `Cache` to a limit of its own, and leaves it out of
  backups.
- Reads every drive in xOS's format but the system's in a separate copy of
  itself, which Supervisor starts and which holds none of the system
  drive's keys. The copy tells what format a drive is in, and hands a drive
  in another format to the system service for it. A removable drive carries no
  people. A drive that stays in the computer has a key of its own, which
  the first Filesystem keeps and hands to that drive's copy.
- Writes which snapshot Starter starts from, and the lowest version of
  xOS allowed, at Updates' word.
- Tells Access when a file was last used, and tells Search what has
  changed.
- Tells a program or a background service that holds a folder when
  something in it changes.
- Encrypts everything, with a separate lock on everything that is one
  person's: their folder in `/Users`, their folder inside the `State` of
  each program and of each background service, their folder in `Deleted`,
  and their folder inside `/System/State`.
- Is given the keys to the drive by the kernel each time it starts, and is
  the only system service that holds them.
- Locks everything that is a person's when they sign out, opens the next
  person's lock once Accounts has checked the password, and hands the
  kernel the key of the person signed in.
- Makes the first recovery key, when the installer asks. When Settings
  asks, it makes a new one, copies a key to a second drive, tests a
  passphrase, and in Recovery ties the drive to a computer's security chip.
- Makes and keeps the key that is a backup drive's own lock.
- Makes the key of a shared item. Accounts keeps the locked copies.
- Checks the seal on the list of administrators and on the record of what
  was agreed at install, each time it hands one over.
- Opens each person's things with an administrator's key when stored forms
  are converted, and records that as a reach.
- Gives a person's folder a new key at a new password, and at that person's
  next sign-in after someone has stopped being an administrator, and the
  drive a new key when a person is removed. Closes a copy of each person's
  key into a new administrator's lock. Seals the list of administrators for
  Accounts, and the record of what was agreed at install for Access.
- Makes every snapshot, keeps to the limit, deletes them and rolls back.
  It always keeps the newest snapshot of xOS on the system's drive.
- Does the work of a backup on what is locked: reads it, sends it as it
  sits, checks it once it is sent, keeps the backup drive to its limit,
  brings a backup drive over to a new key, and brings things back.

Does not:

- Show hardware as files, or hide any file.
- Read or write another system's format itself. It writes the key onto
  a recovery drive through FAT Filesystem.
- Decide what a program may do. That is Access's.

### Display

Does:

- Keeps the windows, the keyboard and the mouse, and puts on the screen
  what each program's library drew.
- Draws every window's frame and its four buttons, with the program's
  real name, and takes the clicks on them.
- Brings a window to the front, or moves it, only when the person does.
- Hands the library what it needs in order to draw: the person's look,
  larger text and high contrast, the language, the time zone, and the
  rules of the environment.
- Asks Supervisor to end a program when its last window closes, and
  Resources to park one when its Park button is clicked. Records a program
  that has stopped answering, and offers to close it.
- Tells the kernel which program is in use. Sound tells it which programs
  are playing.
- Sets a program's own words apart inside a system prompt, and shows a
  signer's name as a claim xOS has not checked.
- Draws what is xOS's own: every system prompt, the window for picking
  a file, which is Access's, notifications, the sign-in screen shown
  after a person has signed out, the locked screen, the screen the Meta
  key and P bring up, the history of the clipboard, and the offer to
  close a program that has stopped answering.
- Draws nothing after a restart until Accounts has told it whether the
  screen is locked.
- Tells the environment and every program, while the screen is locked,
  that they cannot be seen, so that nothing draws but the locked screen.
- Puts a program's real name on each of its notifications.
- Has Sound play a notification's sound.
- Draws the privileged controls inside a program's window, at Access's
  word, and takes their clicks itself: Paste, the list of recent files, a
  file to be opened in another program, a set of files a document refers
  to, and a control that lets a program fill the screen.
- Counts a privileged control only once it has been wholly visible,
  still and of ordinary size for a moment.
- Shows its own small box, with the whole address, when a person clicks
  a link, and counts the click on that box.
- Catches every keyboard shortcut, and passes each on to the part it is
  for. The Meta key and P reach no program, and always bring xOS's own
  answer over the whole screen.
- Passes nothing from the keyboard, the mouse or a controller to any
  program while the screen is locked. The Meta key and L always lock the
  screen.
- Holds controllers and whatever else a person steers with.
- Handles the clipboard and its history. A program is handed what was
  copied only at the moment the person pastes into it.
- Takes a copy only from the program in front, and shows briefly which
  program pasted.
- Tells Access what was dropped where when a file is dragged onto a
  window.
- Provides the screen reader, from the names each program's library hands
  it.

Does not:

- Provide the taskbar, the dock, the menu bar, the launcher or the system
  tray. Those are the environment's.
- Draw a program's interface. The library does, inside the program.
- Read what a program draws for itself in a blank area.
- Receive the one key combination that restarts it. That goes from the
  keyboard's driver straight to Supervisor.

### The two environments, Taskbar and Dock

Does:

- Provides the desktop: the taskbar, or the dock and the menu bar, and
  with them the launcher, the system tray, the notification pane and the
  power menu.
- Is told by Supervisor which background services are running, for the
  system tray.
- States in its `Info` folder the rules the library follows when it draws a
  program, such as where a program's menus go.
- Finds the installed programs by scanning `/Programs`, as search does.

Does not:

- Keep windows, draw programs, or handle the keyboard, the mouse, the
  clipboard, notifications or system prompts. Those are Display's.

Each person chooses one of the two, and only the one chosen runs.
Accounts holds the choice, and Supervisor starts it at sign-in and swaps
it when the choice changes. Each is a system service, so Supervisor
restarts one that crashes, and the windows stay up meanwhile.

### Resources

Does:

- Looks after memory and the processor. The kernel tells it how much each
  part uses and when memory is running short.
- Is told by each driver how much its device is being used, and by
  Supervisor what is running.
- Counts memory a system service holds for a program as that program's, as each
  system service reports it.
- Keeps the memory xOS reserves for itself.
- Sets each program's limit on memory, and has the person asked once
  whether to raise it when a program meets it.
- Asks programs to give back memory they can rebuild, and records whether
  each did.
- Tells each program, on the connection it only receives on, that memory
  is wanted back.
- Chooses the program holding the most memory, counting a program, its
  background services and its tools as one, and has it ended. That is
  parking.
- Leaves out drivers, system services and any program listed as an exception.
- Tells the kernel the exceptions.
- Does the parking for Hibernate, for a window's Park button, for Activity
  and the Terminal, and for Updates before a restart. After Hibernate, and
  after an update, it asks Access to have what it parked started again.
- Keeps the list of what to reopen after an update, as after Hibernate.
- Notices a driver or a system service that goes over its limit on memory, and
  asks Supervisor to restart it.
- Sends the notification when a program was parked, or memory is full.
- Gives Activity its figures. Activity is the window onto Resources, as
  Logs is onto Logging.

Does not:

- Save anything. What a program saved is already on the drive, put there
  by the library.
- Wait on a program.
- Start, end or restart anything itself. It asks Supervisor.

### Network

Does:

- Is the network. A program reaches it only with the capability.
- Checks which sites a program may reach, where the program has listed
  them.
- Fetches the time from the network, by which the clock is set. A large
  jump is put to an administrator first.
- Refuses a connection from one program to another on the same computer,
  unless the person has allowed the program that receives it to serve other
  programs here.
- Lets nothing in from the network unless a program holds the capability to
  accept it, and serves its queue by the same levels and shares as the
  processor.

### Sound

Does:

- Plays and records sound.
- Checks whether a program may play, and whether it may record.
- Plays a notification's sound when Display asks.
- Tells Display which programs are playing, since a program that can be
  heard counts as in use. Silence does not count.

### Logging

Does:

- Collects the records of what xOS and its programs do, and saves them.
  It runs the whole time xOS is on.
- Is the only thing that writes to a `Logs` folder.
- Removes records older than the limit in Settings, all but the record of a
  reach that the person reached has not yet seen.
- Keeps a person's records for a program in that person's folder inside the
  program's `State`, the program's record for the whole computer in the
  program's `State/Logs`, the system's records about a person in that
  person's folder inside `/System/State`, and the rest of the system's
  in `/System/State/Computer/Logs`.
- Records, at startup, when xOS did not shut down properly the time
  before, and what the kernel last said.
- Empties the kernel's buffer of its own records. It is on the kernel's
  short list for that and nothing else.
- Counts the days an update has run with no failure, as it does for a
  program's verified mark.
- Keeps, for each program, the record of whether it kept to the
  requirements, and works out from it whether the program is verified.
  The mark is for the whole computer. It answers whether a program is
  verified.

Does not:

- Give anything back to the program that sent it. A program can only
  send.
- Show the records. The Logs program does.

### Accounts

Does:

- Knows the people: their passwords, who is signed in and who is an
  administrator. Filesystem tells it whose lock was opened at sign-in.
- Does everything about people: adds and removes a person, makes and
  unmakes an administrator, and sets a new password. It asks Filesystem
  to create or remove a person's folders.
- Refuses a name that xOS uses for a folder of its own, and a character
  in a password that the firmware may not pass on to Starter.
- Answers whether a person is an administrator, for any system service that has
  work only an administrator can ask for.
- Holds each person's choice of environment, and tells Supervisor which to
  start at sign-in and when the choice changes.
- Keeps each person's locked key, the administrators' copies, and the
  locked copies of a shared item's key. It never holds a key that is
  open.
- Writes each person's locked key on Starter's part of the drive, with
  the names and the layout, the new beside the old before switching.
- Keeps the names of the people and the keyboard layout in step on
  Starter's part of the drive.
- Owns the session: signing in and out, Lock, and locking after the set
  time. It decides the sign-in screen shown after a person signs out,
  and Display draws it.
- Checks a password while xOS is running: at signing in, at Lock, on
  waking from Sleep, and where an administrator confirms.
- Tells Access who signed in. Access works out what starts.
- Warns before a person is signed out, since every program is closed.
- Owns whether the screen is locked. Restarted, it takes the screen to
  be locked.
- Offers, on the locked screen, to sign out the person who locked it.
  It checks the password of the person asking, has it recorded, and has
  the programs parked.
- Tells a person at their next sign-in that they were signed out from the
  locked screen, or given a new password. Offers a new recovery key, and a
  new key for the backup drive, when a person stops being an administrator
  and after a new password.
- Refuses to remove the last administrator.
- Tells the system services who has signed in and out, and is told by Display
  when the person is idle.
- Locks before Sleep.
- Does not lock by itself while a controller is in use, or while the
  program in front is playing sound or filling the screen, unless Settings
  has switched that off for the program.
- In Recovery, starts the session afresh when the recovery key is asked
  for, and has every program open in it ended.

### Updates

Does:

- Does all the work around a program file: checks the signature and what
  the file shows, compares what programs offer and need, asks what is
  asked at install, through Access, and unpacks it into `/Programs`.
- Reads nothing of a fetched file before its signature has been checked,
  and leaves the fetching and the unpacking to a helper that holds
  nothing.
- Refuses a program file or an update that is not newer than what is
  installed.
- Removes a program, for Files and the Terminal: it gives the warning,
  deletes the folder, and has Filesystem delete the program's snapshots.
- Marks a program whose needs are not met, and sees to rolling one back,
  with what it kept for each person. It asks for a snapshot first of what
  the rollback takes back, tells each person at their next sign-in, and
  offers it back once the program is updated again.
- Records that a program was installed, updated or removed.
- Fetches updates, and asks Filesystem for a snapshot before each one.
- Rolls xOS back when an administrator asks in Settings: it has Filesystem
  roll back, and write which snapshot Starter starts from and the lowest
  version allowed.
- Installs drivers, and updates xOS and the built-in programs together.
- Is the only part that changes the `Data` or `Info` of a program in
  `/Programs`.
- Puts a new xOS whole beside the old one, and switches with one write
  at the restart. It holds a new update until the last has been seen to
  work.
- Asks Resources to park what is open before a restart for an update,
  and a program before its own update. Resources has it reopened
  afterwards. It asks Supervisor to end a program only to remove it.
- Judges when an update to xOS has been seen to work, which is when the
  whole start has finished on it, and tells Backup.
- Gives the word for the stored forms to be converted, once Logging has
  counted seven different days with no failure, or when the next update is
  installed. From then on the earlier xOS is no longer started.
- Refuses a program named like one of xOS's own parts.
- Updates the Browser on its own, the one built-in program that is.
- Updates Starter: it writes the new one beside the current one, checks
  it, and switches with one small write. It keeps a copy where UEFI
  looks when its own list is empty.
- Accepts a new signing key for xOS only where xOS's second key, kept
  offline, names it.
- Writes Recovery onto a recovery drive. Filesystem makes the key and
  writes it.
- Reminds an administrator to make a recovery drive where there is none.
- Sends the notification when an update is there to install, when an
  update would stop a program working, and when a recovery drive is out
  of date.

Does not:

- Touch `State` or `Content` when it updates a program.
- Install anything until an administrator says so.

### FAT Filesystem, exFAT Filesystem and NTFS Filesystem

Does:

- Each reads and writes one format of another system, and nothing else.
  NTFS Filesystem only reads, and comes second.
- FAT Filesystem also serves Starter's part of the system's drive and a
  recovery drive, since the format UEFI reads is FAT32.

Does not:

- Serve any program but Converter. Of xOS's own parts, Updates, Accounts
  and Filesystem use FAT Filesystem.
- Hold a key, or appear in `/Volumes`.

### Search

Does:

- Searches programs, settings and files, by name, by metadata and by what
  is inside.
- Keeps the list of what is inside files, each person's part under that
  person's lock.
- Finds what is installed by a fresh scan of `/Programs` each time it
  starts, keeps that list in memory only, and is told by Filesystem when
  `/Programs` changes.
- Lists what is in `Deleted` by name and metadata only, marked as
  deleted.
- Reads inside files through a helper that holds nothing and is given
  one file at a time, started fresh for each job.
- Draws its own panel with the library. Display puts it on top.
- Reads inside a format that belongs to one program by the table that
  program gives in its `Info` folder. No code of the program's runs.

Does not:

- Show a person anything they are not allowed to see.

### Every driver and system service

Does:

- States in its `Info` folder a limit on its memory, and that it is
  never parked.
- Answers when Supervisor asks for a sign of life.
- Limits how much it will hold for any one program.
- Carries a number on every form it keeps on the drive.
- Converts its own stored forms when Updates gives the word.
- Checks each setting it reads from the file Settings writes, and falls
  back to its default for one that makes no sense.
- Records its own actions with Logging.

### Drivers

Does:

- Runs one piece of hardware each, as an ordinary program outside the
  kernel, holding only the capabilities its `Info` folder lists.
- Lists in its `Info` folder the devices it runs, and is given no other.
- Sits in `/Programs`, where it did not ship with xOS, and is installed and
  removed as a program is.
- Reports to Resources how much its device is being used.

Does not:

- Reach memory outside what the kernel has fenced off for its device. A
  write anywhere else is blocked, and the driver is restarted.
- Get parked.

### The built-in programs

Each is an ordinary program in `/Programs`, signed with xOS's own key, and
ships with the capabilities its job needs. They are updated together with
the rest of xOS, all but the Browser, which is updated on its own.

- **Files** shows a person their files, and only what they may see. Opening
  a file there counts as the person picking it. It shows what others have
  shared, the older versions of a file, and, to an administrator, the
  place named `All Users`. It shows `Deleted`, and brings a file back.
- **Settings** shows and changes settings. It writes a system service's
  settings itself, in one file in that system service's folder, and the
  system service checks what it reads. An action, such as a new password,
  goes through the system service that owns it. It shows each capability a
  program has been given, where the person can keep it, revoke it or set it
  to expire. An administrator makes a new recovery drive from it, or a
  second copy of one. It can be opened over any program, on that program's
  page, and a program can show a control that opens it at one named
  setting. A person clears their `Deleted` from it, which is the only way
  to delete for good. An administrator rolls xOS back from it, and tests
  the passphrase of a recovery key.
- **Terminal** reaches everything but the folders only Access or Logging
  writes and the recovery key, and only administrators can use it. Its
  `Delete Item` sends a file to `Deleted`. It can start an installed tool
  as a command, runs a script of its own commands after showing it, and is
  the one program that can move or delete a person's folder.
- **Converter** turns an ending into a type and back, for files the person
  chooses and for files that arrive over the network. It is the only
  program that reaches a drive in another system's format, through the
  system service for that format.
- **Text Editor** edits plain text.
- **Browser** is built on Blink. It blocks advertisements, and keeps each
  web page in a background service that holds almost nothing. It
  downloads videos, which go through Converter like any file that
  arrives.
- **Activity** is the window onto Resources. It shows what is running,
  each copy of a background service separately, what each program really
  costs, how much each device is being used, and whether a program is
  verified. One tab lists every device and draws how much of each is in
  use as graphs over time, each drive included. It lists the drivers and
  system services, where an administrator can ask for one to be started, stopped
  or restarted. It asks Resources to park a program and Supervisor to
  close one.
- **Backup** asks Filesystem for a snapshot when a backup is made, and
  asks for it to be sent to another drive and for things to be brought
  back. Filesystem does that work, since it holds the keys. A background
  service of Backup's own, Backup Sender, sees to the sending while its
  window is not open, and to one backup a day while the drive is
  connected. Backup sends the notification for each step of a snapshot
  going to another drive, and says when an older backup drive still
  opens to an earlier key.
- **Logs** shows a person the records of their own programs and of any
  administrator's reach into what is theirs, and shows an administrator all
  of them. It can save a program's records as a file.
- **Debugger** records every step of one program, or pauses it to look
  inside. Only administrators can use it. It is pointed at a system
  service or a driver only while an administrator's switch allows
  it. Every person is told at their next sign-in that it has been on.
- **IDE** comes after the stages of the build plan: one program for
  writing, building and trying programs for xOS.

### A background service

Does:

- Runs with no window, as a program in its own right, from a folder
  inside the folder of the program it belongs to.
- Holds its own capabilities and none of its program's.
- Counts as one with its program for the share of the processor and for
  memory.
- Shows in the system tray while it runs, unless an administrator agreed
  at install that it need not. It always shows in Activity.
- Starts when its program asks Access for it, or when the person signs
  in, where that was allowed, or at a time it set itself before closing,
  where that was allowed, and in no other way. It closes itself when it
  has finished.
- Closes when the program that opened it is closed, unless an
  administrator agreed at install that it may stay open.
- Is closed by its own program, where that program started it and asks.
- Keeps what a person gave it from one run to the next.
- Holds its program's folder for that person, to read and change, where its
  `Info` asks and an administrator agreed. It never writes the `Settings`
  file. A program that extends another cannot ask for this.
- Has a pick or a larger thing asked for on its behalf by its program.
- Opens its program when its notification is clicked.
- Does not close with its program where it started at sign-in or at a time
  it set.
- Opens its program when it is clicked in the system tray.
- Is also how a program that extends another runs. Such a program is in
  its own folder in `/Programs`, and ends when the program it extends
  ends.

Does not:

- Cause a system prompt. One that reaches for something it has not been
  given is refused, and the person is asked when they next use its
  program.
- Have to provide saving. When its program is parked, or its person signs
  out, it is ended, and it starts clean the next time.

### A tool

Does:

- Is a program started by another program, through Access, where the
  starter's `Info` folder names it and an administrator agreed at install.
  Its own `Info` folder says that it may be started as a tool, and by which
  programs, or by any.
- Is handed its job as it starts, reports to its starter as it goes, and
  gives its answer as it ends.
- Is lent, for that one run, the files and folders its starter names.
- Counts with its starter for the processor, memory and parking, and
  ends when its starter ends. Several copies can run at once.
- Is closed by its starter, where the starter asks.

Does not:

- Have a window, or provide saving.
- Keep anything it was lent after the run.

### A helper

Does:

- Reads what a stranger made, for one of xOS's system services: a fetched
  program file for Updates, or the inside of a file for Search.
- Is started by Supervisor when that system service asks, for one job, and ends
  when the job is done.

Does not:

- Hold anything at all, the six capabilities of a program included.
- Get made by a developer. It is xOS's own.

### The four kinds, side by side

| Kind | What it is for | Who has it started | How long it lives | What it holds |
| --- | --- | --- | --- | --- |
| Program | Something a person uses, with a window | The person | While it is open | Its own capabilities |
| Background service | Work that goes on with no window | Its program, sign-in, or a time it set | As long as the work lasts, and no longer than the program that opened it unless allowed at install | Its own, kept between runs |
| Tool | One job done for another program | That program | One job | Its own capabilities, and what it is lent for the run |
| Helper | Reading what a stranger made, for xOS | One of xOS's system services | One job | Nothing |

A program that extends another runs as a background service of the
program it extends. That program has it started, it ends with that
program, and it holds its own capabilities and never that program's
folder.

### Recovery, Repair and the installer

- Recovery is a full copy of xOS, with a usable desktop, started from a
  USB drive. Without the recovery key nobody is signed in, and the
  computer's own drive stays locked. With the key an administrator sets
  new passwords, rolls back to a snapshot, installs xOS again while
  keeping files, restores from a backup, and ties a drive to a new
  computer. It is the only place the recovery key is accepted. It is
  checked against xOS's signature when it is started. The work is done
  in the same programs as on an installed xOS: Settings, Backup and the
  installer.
- Repair is a small system service built into xOS, and much smaller than
  Recovery. It starts, from the snapshot taken before the last update or,
  once its forms are converted, from the current `/System`, when xOS has
  failed to start twice in a row, or when a key is held at Starter. It is
  crude on purpose: it draws its choices itself and does not use Display.
  Anyone can try starting again or shut down. An administrator can roll
  back and restart, or start without the drivers installed after xOS was.
- The installer is a program on Recovery's desktop, so it starts from a
  USB drive. Recovery runs from memory and keeps nothing. The installer
  asks which drive to install on, for the first person's name and
  password, for the keyboard layout, and for a passphrase to lock the
  recovery key with. Recovery's own system services do the work: Filesystem
  lays out the drive and makes the key, Accounts makes the first person,
  and Updates puts xOS on the drive. Only the drive that is picked is
  written to, and the key goes on the USB drive the installer was started
  from. The installer says plainly that that drive becomes the recovery
  drive, and warns once where the computer has no security chip.

## xOS and the developer

What xOS does for every program, with nothing asked of the developer:

- Draws the whole interface, so that the design language, light and dark,
  the accent colour and the environment's rules reach every program.
- Makes the screen reader, larger text and high contrast work wherever it
  draws the interface.
- Does the mechanics of saving: when to write, writing safely, where the
  windows were, and handing the saved state back.
- Connects a program again after a driver or a system service has crashed.
- Records that a program started, ended or crashed, each capability it
  was given or refused, and that it was installed, updated or removed.
- Shows the window for picking a file, asks the first time a program
  reaches for something, and keeps what was given.
- Handles the clipboard and dragging between windows.
- Keeps a folder for each person, under that person's lock, for their
  settings and whatever else the program keeps for them.
- Makes every save all or nothing, and keeps older versions of a person's
  files.
- Shares the processor fairly, and keeps one program's fault from harming
  another.
- Installs, updates and removes the program, with a snapshot before each
  update.
- Lists the program in the launcher and learns its file types from its
  `Info` folder.

What the developer must do, and how the program is held to it:

Saving:

| The developer                                   | How it is held                                              |
| ----------------------------------------------- | ----------------------------------------------------------- |
| Tells the library what is opened, closed and changed, and opens what a saved state lists | The build fails without it. The library compares what was reopened. |
| Reads what an older version saved, or says it cannot | It is then given only what was open.                   |
| Lets the program be ended at any moment         | xOS ends it, after a short time for a last write.     |
| Provides a way to reopen and remove a draft     | It is a rule for developers.                                |
| Hands over its changes, in a numbered form, where its documents are too large to write whole | The library keeps them between whole writes. Only that program reads such a draft. |
| Hands over its own state for an area it draws for itself | The library keeps it with where the person was. |
| Says so where the program opens nothing of its own | The library keeps only where the person was. |

The interface:

| The developer                                   | How it is held                                              |
| ----------------------------------------------- | ----------------------------------------------------------- |
| Names every part of the interface a person can act on | The build fails without them. The library does not draw a part with no name. It is checked at install. |
| Keeps the words a person sees out of the code   | The build fails where they are. The library draws fixed words only from language files. |
| Hands Display the names in an area the program draws for itself | An area with no names is announced as unreadable, and that is recorded. |
| Keeps no settings inside the program, and describes them as data in `Info` | It is a rule for developers. All settings live in Settings. |
| Keeps in `Saves` what a setting done by its own code holds, such as accounts, and what a control was last set to | Settings draws such a setting from a description the program hands over. |
| Shows only a control that opens Settings at one named setting | A setting is changed in Settings and nowhere else. |
| Marks what must not be kept, such as a typed password, as left out | The library leaves it out of the saved state. |
| Asks Access for a privileged control wherever a click is to give the program something | Display draws it and takes the click. A copy drawn by the program gives it nothing. |

Behaving well:

| The developer                                   | How it is held                                              |
| ----------------------------------------------- | ----------------------------------------------------------- |
| Answers the system promptly                     | It is recorded, and counts toward being verified.           |
| Gives back memory it can rebuild when asked     | It is recorded, and counts toward being verified.           |
| Runs only when needed                           | Activity shows what it uses, and the kernel holds what is not in use to one tenth while the program in use wants more than is left. |
| Puts work with no window, or work that should hold less, in a background service | It is a separate program with its own capabilities. |

What it keeps, and where:

| The developer                                   | How it is held                                              |
| ----------------------------------------------- | ----------------------------------------------------------- |
| Keeps what it can fetch or make again in `Cache` | `Cache` has its own limit, is freed first and is not backed up. |
| Keeps what is a person's and not a file of theirs in `Saves` | It cannot write the `Settings` file, which only the Settings program writes. |
| Lists in `Info` that it keeps things for the whole computer, in `Content` | An administrator is asked at install. It is written only in an administrator's use, or once an administrator has confirmed that fetch. Updates and rollbacks leave it alone. |
| Keeps a reference to a file as its ID and the name it last had | A capability follows the ID, through a rename or a move. |

What `Info` declares:

| The developer                                   | How it is held                                              |
| ----------------------------------------------- | ----------------------------------------------------------- |
| Lists in `Info` the larger things the program may want, playing sound among them | It can never use one it has not listed. |
| Declares its file types in `Info`, by xOS's names | Installing the program teaches xOS its types.             |
| Declares in `Info` every type it writes         | Anything else it creates is `Data`. A file that already exists keeps its type. |
| States in `Info` the ending other systems use for a subtype it adds | The ending joins Converter's table. |
| Gives a table in `Info` for searching inside a format of its own | A format with no table is not searched inside.    |
| Lists in `Info` the kinds of link it opens      | Access asks the person before a link is handed over. |
| Names in `Info` the programs it may start        | An administrator is asked at install. What it starts counts with it. |
| Says in a tool's own `Info` that it may be started as a tool, and by which programs | Access starts it for no other program. |
| Names each background service in `Info`, as each names its program, with what each asks for | An administrator is asked once, at install. A background service never causes a system prompt. |
| Says in `Info` that the program can be extended, or names the program it extends | Access connects the two only where both say so. |
| Says in `Info` which of xOS's features it supports beyond those required | xOS holds it to what it says, and Settings shows it. |
| Says in `Info` where its updates come from      | Updates looks there.                                        |

Building and signing:

| The developer                                   | How it is held                                              |
| ----------------------------------------------- | ----------------------------------------------------------- |
| Uses only what the library offers               | The kernel refuses a call that does not come through the library. |
| Writes the list of what the program offers      | The lists are compared at install, before an update and after a rollback. |
| Signs the program file                          | An update with another signature is refused, unless an administrator overrides it. |

A driver installed later:

| The developer                                   | How it is held                                              |
| ----------------------------------------------- | ----------------------------------------------------------- |
| Lists its devices and capabilities in `Info`    | It is given no other device. An administrator is shown the list, and every person is told. |
| Signs its file                                  | It is checked at every start.                               |
| States a limit on its memory, and answers a sign of life | It is restarted otherwise.                         |

How well a program saves is the developer's own. xOS makes sure that
saving is provided. It cannot make sure that it is done well. What keeps
a program from doing harm is not any of this. It is the program's
capabilities, which hold however the program was built.

## Walking through it

### Starting the computer

1. UEFI starts Starter. Starter lives in the one small part of the drive
   that is not encrypted, because UEFI can start nothing else. Where the
   computer has a security chip, the chip checks that Starter has not
   been tampered with.
2. Starter shows the sign-in screen, with the names of the people who use
   the computer. The rest of the drive is still locked.
3. A person signs in. Their password, together with the security chip
   where there is one, unlocks the drive.
4. Starter reads xOS's own filesystem. From `/System` it loads the
   kernel, the library, Supervisor, the driver for the drive, and
   Filesystem. It puts the kernel in memory, makes its first map of
   memory, and hands the computer to it, along with the keys to the
   drive.
5. The kernel starts those first programs and gives Filesystem the keys.
   xOS can now reach its own drive. From there on, starting things is
   Supervisor's work: it starts every other system service and driver from
   `/System/Data`. Drivers installed later it starts from `/Programs`.
   Everything else that runs at this point came from `/System`.
6. That person's folder in `/Users` is unlocked.
7. The environment that person has chosen shows the desktop.
8. If the computer was hibernated, every program that was open is started
   again, and picks up from what it saved.

### Opening a document

1. In Files, the person opens a document.
2. That counts as the person picking the file. Access finds the program
   set as that person's default for the file's type. If there is none,
   it asks which to use.
3. Access asks Supervisor, and Supervisor starts the program, with its
   six capabilities.
4. Access adds that one file to what the program has been given, and
   tells Filesystem. No new connection is needed: the program has been
   connected to Filesystem since it started.
5. The program asks Filesystem for the file. Filesystem finds it on the
   list Access gave it, and hands it over. It would refuse any other.
   The library draws the program's window and hands the picture to
   Display.
6. The file stays on Access's list until it is revoked or expires, so the
   program can list the file as recent.

### Reaching for the camera

1. A program asks Access for the camera.
2. Access checks the program's `Info` folder. If the camera is not listed
   there, the answer is no and the person is never asked.
3. If it is listed and this is the first time, Access asks the person,
   and remembers the answer.
4. If the answer is yes, the kernel connects the program to the camera's
   driver.

### Running out of memory

1. Resources learns that memory has run out.
2. It chooses the program holding the most memory, even where that is the
   program in use. A program, its background services and any program it
   has started count as one. It leaves out drivers, system services and any
   program the person has listed as an exception.
3. That program's saved state is already on the drive. The library wrote it
   five seconds after each change, and at once when the person switched
   away. It is in `/Programs/Example Program/State/User1/Saved State`,
   inside the one folder a program can always write to.
4. The program is ended, and its background services with it. Its memory is
   freed. The kernel does nothing it would not do for any program that
   ends.
5. The program's window closes. Display shows a notification that says what
   happened and offers to reopen it.
6. Reopening starts the program, and it picks up from what it saved.
7. If every program left is an exception, nothing is parked. The program
   asking for more memory is refused, and a notification says that memory
   is full and names the exceptions holding it.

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

1. An administrator opens a program file. Updates checks its signature
   and what the file itself shows, and compares what it needs with what
   is offered. If the program has background services, or other things
   that are asked about at install, Updates has Access ask the
   administrator now, in one system prompt with a check box for each
   thing, and not again later.
2. Trusting the file, this first time, is the administrator's judgment.
   Updates unpacks it into a new folder in `/Programs`.
3. The launcher finds it there by its `Info` folder. The file types it
   understands are read from the same place.
4. Removing it is deleting the folder, which Files and the Terminal do
   through Updates. The administrator is first told which people have
   drafts or saves in it, and is asked to confirm. The program's place in
   the launcher, its file types, every person's settings for it and
   everything Access had recorded for it go with the folder.

### Reopening a parked program

1. The person reopens a program that was parked. It may have been parked
   a moment ago, or before the computer was last restarted, or before xOS
   was last updated. It makes no difference.
2. Access asks Supervisor, and Supervisor starts the program, with its
   six capabilities, as it starts any program.
3. The program's other capabilities are still there. Access has kept
   them, so the files it had open are files it may open again.
4. The library hands the program its saved state. The program opens what
   it lists, and the library puts the interface back exactly as it was.
   A draft of unsaved work comes back with the document it belongs to.
5. If the program was updated in between and cannot read the exact part,
   it is given only what was open. The same happens when a program that
   crashed crashes again on being reopened.
6. Anything that was halfway through, such as a download, starts again,
   unless the program's author made it able to resume.

## Gaps

What the design still lacks is listed in
[OpenDecisions.md](OpenDecisions.md). Two of its items shape this
document:

- Nothing here shows how an environment and Display talk: how an
  environment learns which windows are open, and has its bars kept in
  front.
- No walk-through shows the Debugger at work. Only the kernel can stop a
  program or see its memory, so the Debugger needs something from the
  kernel, and what that is has not been decided.
