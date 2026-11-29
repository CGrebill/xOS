# xOS outline

This is the map of xOS: each area of the design, what has been decided in
it, and what is still open. Decisions are recorded as the owner states them.
Nothing here is decided by convention or by default.

Areas that have not been discussed at all are listed at the end, under
[Not yet decided](#not-yet-decided), so that nothing is missing silently.

## Contents

- [Purpose](#purpose)
- [Principles](#principles)
- [License](#license)
- [Hardware](#hardware)
- [Language](#language)
- [Kernel](#kernel)
- [Starter](#starter)
- [Drivers and services](#drivers-and-services)
- [Access control and message passing](#access-control-and-message-passing)
- [Memory](#memory)
- [Filesystem](#filesystem)
- [Users](#users)
- [Programs](#programs)
- [Built-in programs](#built-in-programs)
- [Web browser](#web-browser)
- [Backups](#backups)
- [Interface](#interface)
- [Installing xOS](#installing-xos)
- [Updating xOS](#updating-xos)
- [Building xOS](#building-xos)
- [Not yet decided](#not-yet-decided)

## Purpose

xOS is a modern operating system for a modern computer.

- The first goal is general desktop use.
- xOS is built and run in QEMU first. The end goal is daily use on a real
  desktop.
- Beyond that, xOS aims to be secure, reliable, fast and responsive.

## Principles

- xOS starts fresh, so it carries no technical debt.
- xOS has no backwards compatibility. Programs are made to work with xOS;
  xOS is not bent to fit existing programs.
- No cruft and no excess.
- Nothing goes in because it is the convention. Every part has to earn its
  place.
- Names throughout xOS are written in Pascal case, wherever a name is xOS's
  to choose and Pascal case suits it. This covers the whole system,
  including its code.

## License

- xOS is licensed under the GNU General Public License, version 3 only. It
  is not offered under any later version. Whether xOS ever moves to another
  version is for the owner to decide.

## Hardware

- xOS runs on x86-64-v3 processors only.

x86-64-v3 is the third level of the standard x86-64 feature levels. On top
of the baseline it guarantees AVX, AVX2, BMI1, BMI2, FMA, F16C, LZCNT, MOVBE
and OSXSAVE. In practice that means Intel processors from Haswell (2013) and
AMD processors from Excavator (2015) and Zen (2017) onward. Some low-end
chips newer than that lack AVX2 and are not supported.

- xOS starts by UEFI only. It does not support the older BIOS way of
  starting a computer.

### The first real computer

After QEMU, the first real computer xOS is made to run on is the owner's
desktop. The makes and models of its parts are kept in a document that
stays on the owner's computer and is not part of the repository.

xOS is installed on a SATA SSD of its own. The computer has another drive,
which xOS leaves alone.

What that means for xOS:

- The processor is x86-64-v3, and it has a security chip built in. The
  chip may need switching on in the motherboard's settings.
- The processor has no graphics of its own, so the picture always comes
  from the graphics card.
- xOS can show a basic picture on the graphics card with no driver, by
  using what UEFI provides. Anything smooth needs a real driver for the
  card.
- The motherboard also has a wired network port and built-in sound.
- This computer's wired port cannot be tested. On this computer the
  network means Wi-Fi.
- Drivers for this computer are written in this order:
  1. the basic picture, through UEFI;
  2. the SATA drive;
  3. USB keyboard and mouse;
  4. Wi-Fi;
  5. sound;
  6. the graphics card proper;
  7. Bluetooth.
- No driver is written for this computer's wired network port for now,
  because it could not be tested.
- The network service itself is built and tested in QEMU first, on QEMU's
  virtual network card.

- Programs use all of x86-64-v3, including its vector instructions: every
  level of SSE, AVX, AVX2, FMA and F16C.
- The kernel's own code uses them too.

Open:

- What xOS does about processors that can be made to leak memory from one
  side of the wall between programs to the other. As first built it does
  nothing about them.

## Language

- xOS is written in Rust.
- Programs for xOS are written in Rust to begin with. xOS provides one
  library that a program uses to describe its interface, ask for
  capabilities and exchange messages. Other languages can be added later by
  wrapping that same library.
- The code follows Rust's own naming convention: Pascal case for the names
  of types, and lower case with underscores for functions and variables.
- xOS may use Rust libraries written by other people, beyond the core
  library that comes with the Rust compiler, where a library is small, well
  kept and does one job. Each one is put to the owner by name, with what it
  does and its licence, and is approved before it is added.

## Kernel

- xOS is a microkernel.
- The kernel shares out processor time fairly, by priority. There are three
  levels:
  1. the parts of xOS itself, meaning the desktop and the other essentials.
     They always get time, so that the system always responds;
  2. the program the person is using;
  3. everything else, sharing equally.
- The share is counted per program, not per thread. A program that starts a
  hundred threads gets the same share as a program with one.
- Shares matter only when there is not enough to go round. A core that
  would otherwise sit idle goes to whoever can use it.
- When the program the person is using and everything else both want more
  than there is, everything else has one tenth of what the parts of xOS
  itself leave, shared equally, and the program in use has the rest.
- Until there is a desktop to say which program is in use, the First
  Programs file says which level each program is at.
- The kernel may take on more than the bare minimum, but only functions
  that belong at that low a level.
- The kernel does these things and nothing else:
  - hands out processor time;
  - hands out memory;
  - connects programs so that they can pass messages, and wakes whoever a
    message is for;
  - routes hardware interrupts and timers;
  - freezes a program and captures it whole, for parking. The kernel owns
    every program's memory, so only it can do this in one consistent piece;
  - writes to the screen as a last resort, to say what happened when
    everything else has failed.
- Everything else runs outside the kernel as ordinary programs: drivers, the
  filesystem, networking, and the rest of parking, which is choosing what to
  park and writing it to storage.
- The last-resort writer draws white letters on a black screen. It clears
  the screen first, then writes from the top left.
- Its letters are Spleen, at 16 dots by 32: letters drawn as dots, every
  one the same width, made by Frederic Cambus. Spleen is not xOS's own
  work. It is used under its own licence, the BSD 2-Clause licence, and its
  copyright notice is kept with the letters.
- The kernel reports by writing on the screen and in no other way. It does
  not write to a serial port.
- When the kernel has started, it writes this line: "The xOS kernel has
  started."
- When the screen is full, the last-resort writer clears it and starts again
  from the top.
- xOS calls each thing that can run code at one moment a core. A processor
  whose cores each run two things at once has, as xOS counts them, twice as
  many cores as its maker says.
- Cores are numbered from 1.
- The kernel's definitions of the firmware's tables, called ACPI, are
  written new, from the ACPI specification. They are not taken from a
  library.
- The kernel starts the first programs, the ones it is handed as it
  starts, and no others. From there on, starting programs is Supervisor's.
- A program can make four calls to the kernel:

  ```
  Start Thread    starts another thread of the program
  End Thread      ends the thread that asks
  End Program     ends the whole program that asks
  Wait            rests the thread that asks for a length of time
  ```

- Programs have no call for writing on the screen. The kernel itself
  reports what each program is given.
- While the kernel has programs to run, it writes a line for each under its
  first line, rewritten every second: how much of the whole processor the
  program had over the last second and how many threads it has, or that it
  has ended, or that the kernel stopped it and why:

  ```
  The xOS kernel has started.
  Few Threads: 50% of the processor, 32 threads
  Waiting: ended.
  Crash: stopped. It reached for memory that is not there (page fault).
  ```

- A fault in a program stops that program and nothing else.
- Until the kernel has programs to run, every core counts the seconds on
  the screen, one line for each core under the kernel's first line:

  ```
  The xOS kernel has started.
  Core 1: 5 seconds
  Core 2: 5 seconds
  ```

- A core whose line the screen has no room for is not shown. The last line
  then says how many are not.
- When the kernel fails, every core stops, the screen is cleared so that the
  message stands alone, and the last-resort writer says what happened and
  where. What happened is said in plain words, with the processor's own
  name for a fault in brackets. Where is the place in the kernel, and the
  core:

  ```
  The xOS kernel has stopped.

  What happened: The kernel reached for memory that is not there (page
  fault).
  Where: the instruction at FFFFFFFF80003E40, reaching for
  0000000000000008, on core 3.
  ```

  A failure the kernel notices for itself is reported the same way, with
  the file and the line of the kernel's code as the place.
- The kernel can be told, as it starts, to make a test of itself. The one
  test so far is named Fault: the cores count for five seconds, and then
  the kernel causes a fault on purpose.

Open:

- The wording of what the kernel says for each kind of fault other than the
  one shown above, and for each failure it notices for itself.
- The wording of the line that says how many cores are not shown. As first
  built it is "And 9 more cores."
- Whether the kernel uses again the memory that UEFI's own services used.
  As first built it leaves that memory alone.
- What the kernel does when one of the processor's cores does not start.
  As first built it stops and says so.
- Which clocks the kernel can tell the time by. As first built it reads one
  kind, the one called HPET, and stops with a message on a computer that
  has none.
- How many cores the kernel can start. As first built it is 255, and it
  stops with a message on a computer whose firmware has set the interrupt
  controller up for more.
- Where the notices of other people's work, such as Spleen's, are shown in
  xOS itself.
- The wording of what the kernel says of a program it stopped, for each
  kind of fault other than the one shown above.
- How many programs the kernel can run and how many threads one program can
  have. As first built they are 64 and 1024.
- Where the tenth kept for everything else can be changed.
- What a program shows when it notices for itself that it cannot go on. As
  first built it ends, and its line says "ended".
- Whether a program built against one version of the library has to work
  with every later one. As first built, nothing in the list of what the
  library offers is moved or taken away, and new things are added at the
  end, which would allow it. xOS has no backwards compatibility, so this
  is not assumed.

## Starter

- The starting piece of xOS is named Starter. UEFI starts it. It finds the
  screen, puts the kernel in memory, makes the kernel's first map of
  memory, and hands the computer to the kernel.
- Starter's definitions of UEFI's tables are written new, from the UEFI
  specification. They are not taken from a library.
- Until xOS has its own filesystem, the kernel is a file of its own on the
  drive xOS is started from, and Starter reads it through UEFI's file
  services. That drive is laid out as:

  ```
  EFI/
      BOOT/
          BOOTX64.EFI    Starter; UEFI dictates this name and place
  xOS/
      Kernel             the kernel
      First Programs     need not be there; the first programs, packed
                         together
      Test               need not be there; names a test for the kernel to
                         make of itself
  ```

- Starter hands the kernel what the test file says, and the First Programs
  file whole.
- Until xOS has its own filesystem, the first programs and the library
  come packed together in the First Programs file.

Open:

- What Starter does on a computer whose processor is not x86-64-v3. As
  first built it does not check, and on such a computer it stops without a
  word where it switches on the vector registers.
- The wording of what Starter says when it cannot start xOS.

## Drivers and services

- A driver is an ordinary program that runs outside the kernel, and so is a
  service. One that crashes does not take the computer down.
- When a driver or a service crashes, xOS restarts it automatically and
  carries on.
- A notification is shown every time one fails and is restarted.
- When one keeps failing, each restart waits a little longer than the one
  before.
- This behaviour can be changed in the settings, for drivers and for
  services.
- A driver that does not ship with xOS comes as a single signed file, as a
  program does. Only an administrator can install one, because it goes into
  `/System`.
- A driver installed this way is like any other driver: an ordinary program
  outside the kernel, holding only the capabilities its `Info` folder
  lists. Nothing installed is ever added to the kernel.
- Some hardware does not work until a file from its maker is loaded onto
  it. xOS ships those files where a device needs one. They are not open
  source, and they are not part of xOS's code.

## Access control and message passing

- What a program may do is controlled by capabilities.
- What a person may do with a file is controlled by the permissions in the
  file's metadata.

### Capabilities

- A capability is a key. A program can use only the things it holds a
  capability for. A program does not get to do something merely because the
  person running it could.
- A program starts with four capabilities and nothing else:
  - to read its own `Data` and `Info`;
  - to read and write the current person's folder inside its own
    `Settings`;
  - to show its interface;
  - to talk to the one service that gives out capabilities.
- Only xOS gives a program a capability, and only when a person acts.
  Programs never pass capabilities to each other. If a program holds
  something, a person gave it.
- The built-in programs need more than the four to do their jobs: the file
  manager has to see a person's files, the settings application has to
  change settings, the conversion program has to read drives in other
  formats, and the terminal has to reach everything. They ship with those
  capabilities already given. Each lists them in its `Info` folder, like
  any other program.
- A driver or a service lists the capabilities it needs in its `Info`
  folder. Supervisor gives it exactly those when starting it. No person
  acts. Because drivers and services live in `/System`, only an
  administrator or an update to xOS can change what they are given.
- One service gives out every capability. A program asks it for what it
  wants, such as the window for picking a file, or the camera. That service
  decides, asks the person where that is called for, and keeps the record
  that the settings show.
- A program gets one of a person's files by the person picking it. The
  program asks xOS to show the window for opening or saving. xOS shows that
  window itself, and the person's pick hands the program a capability for
  that one file. No question is asked.
- Opening a file from the file manager counts as the person picking it, and
  so does dragging a file onto a program's window. In both cases xOS hands
  the program the capability.
- A program lists the larger things it may want, such as the network, the
  camera and the microphone, in its `Info` folder. It can never use one it
  has not listed.
- The first time a program reaches for one of those, xOS asks the person,
  and remembers the answer.
- Running with no window open, and starting when a person signs in, are
  treated the same way. The program lists them in its `Info` folder, xOS
  asks the person the first time, and the settings show them, where they
  can be switched off. What matters is that they are always visible
  somewhere.
- Access to the network can be narrower than all or nothing. A program can
  list in its `Info` folder the sites it talks to, and is then able to
  reach those and no others.
- The settings show each capability a program has been given. There the
  person can keep it or revoke it, and choose whether it expires on its own
  and when.
- A capability for a file lasts until the person revokes it or it expires.
  The program keeps it with that person's settings, so a list of recent
  files works. It shows in the settings like any other capability.
- A capability is also what lets a program talk to something at all. A
  program cannot send a message to a service unless it holds the capability
  for that service. Having access to the network and being able to message
  the network service are the same fact. The kernel enforces it, in one
  place, so a service cannot forget to.

### Between programs

- There is no direct line between two programs. They cannot talk to each
  other.
- What a person needs to move between programs goes through xOS. Copying
  hands the thing to xOS. A program receives it only at the moment the
  person pastes into it, so no program can quietly read what was copied.
  Dragging from one window to another works the same way.

### Message passing

- Every message is asynchronous. A program sends a message and carries on.
  It does not stop and wait. An answer is simply another message that
  arrives later.
- Messages travel through memory that the two sides share. They are not
  copied from one side to the other by the kernel.
- The kernel sets up that shared memory when a capability is given, and
  takes it away when the capability is revoked. That is how a capability is
  enforced: where there is no capability, there is nothing to send through.

## Memory

- There is no swap.
- When memory runs out, the application the person has gone longest without
  interacting with is parked: it is frozen whole and written to storage.
- What an application is doing on its own does not count, because most
  programs are always doing something.
- Exceptions can be set in the system's settings.
- Parking exists so that the computer stays usable and no data is lost.
- A parked application looks as though it has closed. A notification tells
  the person it was parked and offers two choices: save and close the
  application, or reopen it.
- Save and close keeps the frozen copy on storage, so the application can be
  reopened later exactly where it was. The application is not woken to save.
- The person can close other programs to free memory before reopening it.
- The frozen copy is kept in the program's own folder, with that person's
  settings for the program.
- A frozen copy survives a restart of the computer.
- Beside shutting down there is a separate choice, Hibernate, that parks
  every open program first, so that starting up brings everything back as
  it was. Shutting down itself does not do this.
- When a program is woken after a restart, everything it was talking to
  has gone. Its capabilities have not, because they are kept with its
  settings. xOS rebuilds all of the program's connections before waking it,
  then sends it a notice that the computer restarted while it was parked.
  Anything that was halfway through comes back as a failure, which the
  program handles like any other error.

## Filesystem

- The filesystem is copy on write, for everything it makes convenient on a
  desktop a person relies on every day:
  - snapshots of the system that can be rolled back to;
  - older versions of a file that can be got back;
  - instant copies of large files.
- Hardware is not shown as files.

### Encryption

- Everything on the drive is encrypted, so that a stolen computer gives up
  nothing.
- xOS does not start until a person has signed in. The sign-in screen
  appears first, while the drive is still locked. Signing in unlocks the
  drive, and then xOS starts. There is one prompt, not two.
- The computer's security chip takes part in unlocking, so the drive opens
  only in this computer and only when nothing has been tampered with.
- Each person's folder in `/Users` has its own lock on top of that. It is
  encrypted with that person's password and stays locked until they sign
  in, even while someone else is using the computer.
- The same lock covers everything else that is that person's: their folder
  inside each program's `Settings`, which holds their settings, saves and
  frozen copies, and their folder inside `/System/Settings`.
- Administrators hold a key to every person's folder.
- There is one exception to everything being encrypted. UEFI can only start
  a file from a small part of the drive that is not encrypted and is in a
  format UEFI dictates. The piece of xOS that shows the sign-in screen and
  unlocks the rest lives there. The security chip checks that this piece
  has not been tampered with. xOS writes to this part of the drive itself
  when it updates that piece, although the format is not its own.

### Snapshots

- A snapshot of the system is taken automatically before every update to
  xOS.
- At startup there is a choice to roll back to a snapshot, for when an
  update has gone badly.
- Snapshots follow the same rule as file versions. A new installation keeps
  three. The settings can change the limit, or set it to keep them forever,
  or to keep none.

### File versions

- Older versions of a file are kept automatically as the file is changed.
- The settings hold a limit on how many versions of a file are kept. The
  limit can also be set to keep versions forever, or to keep none.
- A new installation keeps three versions of a file.

### Directory hierarchy

- The hierarchy is custom, chosen by the owner. It does not follow an
  existing layout. Every part of it is approved by the owner before it is
  recorded here.
- A path stays unsplit for as long as possible.
- Everything is placed with what it belongs to.
- The top level is:

  ```
  /System      xOS itself
  /Programs    one folder per program
  /Users       one folder per person
  /Volumes     other storage: extra drives and removable storage
  ```

- `/Volumes` holds only drives in xOS's own format. A drive in another
  system's format does not appear there.

- A program's folder is laid out as:

  ```
  /Programs/Example Program/
      Data/        the program itself: the executable and the files it ships with
      Settings/    one folder per person: their settings and whatever else
                   the program keeps for them
      Info/        information about the program, including the file
                   types it understands
  ```

- A program's settings are kept apart for each person, inside the program's
  own folder. For example:
  `/Programs/Example Program/Settings/User1/`
- A person's folder in `/Users` starts with a set of standard folders. They
  are created automatically and are ordinary folders in every way. The
  person can delete them. They are:

  ```
  /Users/User1/
      Desktop/
      Documents/
      Downloads/
      Music/
      Pictures/
      Videos/
  ```

- Inside `/System`, the system's own files are grouped by function in a
  data folder. The set is kept minimal. There are no catch-all folders kept
  out of convention. The layout is:

  ```
  /System/
      Data/
          Kernel/      the kernel
          Library/     the library every program is joined to when it
                       starts
          Drivers/     the programs that run the hardware
          Services/    the programs that provide the rest of xOS
      Settings/        settings for the whole computer, and one folder
                       per person for that person's system settings
      Info/            information about this installation
  ```

- A person's system settings, such as their mode and their default
  programs, are kept in their own folder inside the system's settings. For
  example: `/System/Settings/User1/`
- Each driver and each service has its own folder, laid out as:

  ```
  /System/Data/Services/Network/
      Data/    the service itself and the files it ships with
      Info/    what it is and the capabilities it needs
  ```

  A driver's folder is the same. A file from the hardware's maker, where
  one is needed, sits in the driver's `Data`. There is no `Settings` folder
  here, because the settings of drivers and services live in
  `/System/Settings`.
- The services are:

  ```
  /System/Data/Services/
      Access/        gives out capabilities
      Filesystem/    files, snapshots, versions and encryption
      Display/       draws every program's interface and the desktop
      Parking/       chooses what to park and writes it to storage
      Network/       the network
      Sound/         plays and records sound
      Supervisor/    starts drivers, services and programs, and restarts
                     the ones that crash
      Accounts/      the people: passwords, who is signed in and who is an
                     administrator
      Updates/       unpacks program files, fetches updates and takes the
                     snapshot first
  ```

- `/System` is closed to anyone who is not an administrator. They cannot
  open it, see inside it or change it. xOS enforces this itself; it is not
  done by encryption, because xOS has to read `/System` to run.
- `/System` holds only what the computer cannot run without. The built-in
  applications a person sees, such as the file manager and the settings
  application, live in `/Programs` like every other program.

### File names

- Capital letters do not make two names different. `Report` and `report`
  are the same file. xOS keeps the name the way it was typed.
- A name may contain spaces.

### File metadata

- A file name does not carry the file's type as an extension.
- A file's type, its permissions and everything else about it are stored as
  metadata.
- A file's permissions say which people can see it, change it and so on.
  They are about people. What a program may do is a separate matter, decided
  by capabilities.
- Files that cross between xOS and other systems are handled by a conversion
  program, which turns an extension into a type and back. It converts only
  the files the user chooses. It may be possible to set it to convert
  automatically.
- A drive in another system's format is touched only by the conversion
  program. The rest of xOS does not read or write it.
- Each program declares the file types it understands in its `Info` folder.
  Installing a program teaches the system its types. Deleting the program's
  folder removes them.
- When several programs understand a type, the person picks which one opens
  it by default. The choice is kept in their settings. Where there is no
  default, xOS asks which program to use.
- xOS ships one list of names for the common file types. Every program uses
  those names, so that two programs that understand the same kind of file
  mean the same type. A program names a new type only for a format of its
  own.

## Users

- Every account belongs to a real person. There is no account for something
  that is not a person, and no all-powerful account.
- Each person signs in with their own password, at a sign-in screen.
- A person can be marked as an administrator. Changes that affect the whole
  computer are made by administrators, and xOS asks them to confirm.
- Only an administrator can add a person.
- A person's files are private by default. Other people on the computer
  cannot see them unless the person shares them.
- Sharing is done in place. A person marks a file or a folder as shared,
  with one person or with everyone. It stays where it is, in its owner's
  folder, and the others can see that item and nothing else there. There is
  no separate shared folder.
- An administrator can see every person's files.
- Removing a person removes everything of theirs in one go: their folder in
  `/Users`, their folder in `/System/Settings`, and their folder inside
  every program's `Settings`. Nothing is left behind.

### Forgotten passwords

- When a person forgets their password, an administrator sets a new one for
  them. Nothing is lost, because administrators hold a key to every
  person's folder.
- For the case where no administrator can sign in, there is a recovery key.
- The recovery key is never shown on the screen. xOS keeps it securely on
  the system until an administrator moves it somewhere safe, such as a USB
  drive or cloud storage.
- The sign-in screen offers a choice to recover from the key. Recovering
  blanks every password.
- Recovery is possible only from the piece of xOS that runs before the
  drive is unlocked. It cannot be done from inside a running xOS.
- A recovery key works only on the computer it was made for. If that
  computer fails, the key cannot open its drive in another one. This cost
  is accepted. Backups are the answer to a failed computer.
- Once an administrator has moved the key, xOS deletes its own copy.
- At the sign-in screen the key is given on a USB drive, and in no other
  way. It is not typed in. This lets the key be as long as it needs to be.
- The USB drive that carries the key is in the format UEFI reads, so that
  any computer can prepare one from a copy of the key.

## Programs

- A program's executable file, the file the processor actually runs, is in
  a form of xOS's own. It holds only what xOS uses: a short header, the
  pieces of the program, the places in it that hold an address, and the
  contents of the pieces.
- A program reaches the kernel through one library. There is one copy of
  it, in `/System/Data/Library/`, shared by every program, and each
  program is joined to it when it starts. The library hands the program a
  list of what it offers.
- A program is fully self-contained. Everything that belongs to a program
  lives in that program's own folder.
- Installing a program is putting its folder in `/Programs`. Removing a
  program is deleting that folder. Nothing is left behind.
- Only an administrator can install or remove a program.
- A program arrives as a single file, in a format of xOS's own. xOS unpacks
  it into `/Programs`. There is no store.
- Every program file is signed by its author. The first time a program is
  installed, trusting it is the administrator's judgment. After that, xOS
  refuses an update whose signature does not match the installed program's.
- An administrator can override that refusal, after being told of the
  mismatch.
- A program's `Info` folder says where its updates come from. xOS fetches
  the newer program file and replaces the program's `Data` and `Info`. It
  never touches `Settings`, so a person's settings, saves and frozen copy
  survive an update.
- Before a program is updated, a snapshot of that program is taken.
- When a program a person is using crashes, a notification says so and
  offers to reopen it. The program is not restarted automatically.
- Program files are expected to come as downloads from wherever each program
  is published. xOS has no repository of programs, and may never have one.
- What a program writes for a person that is not one of that person's own
  files, such as a browser's cache or a game's saves, is kept with that
  person's settings for the program.
- Running software written for other systems is the job of a compatibility
  layer. The compatibility layer is an ordinary program, as Wine is on
  Linux. It is not part of xOS itself.
- The compatibility layer for Windows programs is built on Wine itself,
  brought over to xOS, in the same way the browser is built on an existing
  engine.
- The Wine-based layer is a separate project, to be done later. It is not
  part of the core of xOS and does not ship with it.

### Printing

- Printing is done by a separate program. The person opens it and picks the
  file to print there, with the same window for picking a file as anywhere
  else. Other programs do not print.
- xOS does not ship with a printing program.

## Built-in programs

xOS ships with these programs. They live in `/Programs` like any other:

```
/Programs/
    Files/          the file manager
    Settings/       the settings application
    Terminal/       the terminal
    Converter/      the conversion program
    Text Editor/    a plain text editor
    Browser/        the web browser
    Activity/       what is running, and how much each device is being used
    Backup/         backs up to another drive
```

Activity has one tab that shows what is running, and marks which programs
are in the background and which are parked. Its other tabs show how much
each device is being used: the processor, the graphics card, the memory,
the drives and so on.

## Web browser

- xOS has a web browser.
- The browser is built on an existing engine, not written new. The engine
  is Blink, the one in Chromium, because it is what nearly all of the web
  is made to work with.
- The browser blocks advertisements. This is a requirement.
- The browser should also be able to download videos.

## Backups

- xOS has backups built in.
- Backing up is done by a program of its own, `/Programs/Backup/`.
- A backup goes to a drive in xOS's own format, in `/Volumes`.

## Interface

### Presentation

- A program's whole interface is represented as data. The program describes
  every part of it, and the system draws all of it.
- Because the system draws it, every program follows the design language
  without effort, and the system can change how everything looks at once.
- A program that has to draw for itself, such as a game, a video player or
  an image editor, is given a blank area to draw in.
- xOS has two modes:
  - one that works like Windows, with a taskbar along the bottom that holds
    the launcher, and each program's menus inside its own window;
  - one that works like macOS, with a single menu bar along the top shared
    by all programs, and a dock along the bottom.
- The two modes differ only where they obviously have to. Everything else
  is the same in both. A window's buttons are on the right in both.
- The mode is each person's own setting. It can be switched without logging
  out.
- The design language is that of WinUI 3.
- The typeface is Inter: simple, clean, minimal and modern, and free to
  ship. The typeface WinUI 3 itself uses belongs to Microsoft and cannot be
  shipped with xOS.
- The icons are Microsoft's Fluent icon set, which is published as open
  source.
- Each person chooses light or dark, and an accent colour. Because the
  system draws every interface, the change reaches every program at once.

### Launcher

- The launcher lists the installed programs by scanning `/Programs` for
  each program's `Info` folder. There is no separate set of shortcuts or
  launcher entries to keep in step with what is installed.

### Search

- xOS has one search that covers the whole system: programs, files and
  settings.
- It opens with the Meta key and Space, and is drawn over whatever is on
  the screen, with the screen showing through it.
- Searching files looks at their names, their metadata and what is inside
  them. Because type is metadata, a search for all pictures is a question
  about type, not about how a name ends.
- A person finds only what they are allowed to see.

Open:

- Which service does the searching.
- How search reads inside a file whose format belongs to one program.

### Power menu

- The power menu has four choices: Sleep, Hibernate, Restart and Shut Down.
- Sleep keeps everything in memory on low power, and wakes at once.
- Hibernate parks every open program and then powers off.

### Notifications

- A notification dismisses itself into the notification pane after a short
  while.
- No notification has to be dealt with by hand.
- Notifications are shown by the Display service.

### Terminal

- xOS has a terminal.
- The terminal reaches as deep into the system as possible, and gives
  whoever uses it all the power there is.
- Only administrators can use the terminal.
- A command is named after what it does, wherever that is possible. Nobody
  should have to look up what a command's name means.
- A command is an action followed by the thing it acts on: `list files`,
  `list programs`, `install program`, `park program`. A person should be
  able to guess a command they have never used.
- Capital letters do not matter in a command. `list files`, `List Files`
  and `LIST FILES` are the same command. Documentation writes commands in
  Pascal case with the words apart: `List Files`.
- A path that has spaces in it is typed inside quotes.
- A path that ends in `/` names a folder. A path that does not names a
  file. The path itself says which it is, so the command does not have to:

  ```
  Copy "/Programs/This Program/" To "/Programs/Over Here/"
  ```

### Interface language

- xOS is in English first.
- The groundwork for other languages is laid from the start. The words a
  person sees are kept apart from a program's code, so that another
  language can be added later without changing the program.

### Accessibility

- Accessibility is built in at the level of the system. Because programs
  describe their interfaces as data, the system knows every button and
  label in every program.
- A screen reader, larger text and high contrast therefore work across all
  programs, without each program having to do anything.

## Installing xOS

- xOS takes the whole of the drive it is installed on. It does not share a
  drive with another system.
- It takes only the drive that is picked. The installer writes nothing to
  any other drive in the computer, so a system on another drive is left
  exactly as it was.
- The installer starts from a USB drive.
- The installer asks for two things and nothing else: which drive to
  install on, and a name and a password for the first person. That first
  person is an administrator.

## Updating xOS

- xOS is updated the same way as a program: by a single file, downloaded
  from wherever xOS is published.
- A snapshot of the system is taken first, as described under Snapshots.

## Building xOS

- The repository mirrors xOS's own hierarchy. The source of a thing sits
  where the thing will sit in xOS. The repository leaves out the `Data`
  level, because it has no `Settings` or `Info` beside it to tell apart.
- The layout is:

  ```
  xOS/
      Docs/            the documents
      Starter/         the starting piece
      System/
          Kernel/      the kernel
          Library/     the library; in code, `xos`
          Drivers/     one folder per driver
          Services/    one folder per service
      Programs/        one folder per built-in program
      Tests/           programs made to test xOS, one folder each
      Workshop/        what builds, starts and tests xOS; never part of xOS
      Build/           what building produces; not kept in git
      Local/           what stays on the owner's computer; not kept in git
  ```

- Starter sits at the top, outside `System`, because in xOS it lives
  outside `/System`, on the part of the drive that UEFI reads.
- A folder is created when a stage first uses it.
- Each part is laid out as:

  ```
  System/Kernel/
      Cargo.toml       what the part is, for Rust's build tool
      Source/          the part's code
  ```

- The code of a part is in `Source`, and what building produces goes in
  `Build`. These take the place of `src` and `target`, the names Rust's
  tools use unless told otherwise.
- A file inside `Source` keeps Rust's lower-case name, such as `main.rs`,
  because a file's name there is a name in the code.
- A part's package name, which Rust's tools and the code use to refer to
  it, follows Rust's convention: lower case with underscores, as in
  `kernel`, `workshop` and `text_editor`.
- These files keep the names that git and Rust's tools dictate:
  `.gitignore`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` and
  `.cargo/config.toml`.
- xOS is built with nightly Rust, the experimental build Rust puts out
  each day, pinned to one exact date. Only nightly can build for a
  description of xOS of its own.
- That description is `System/Library/x86_64-xos.json`. The kernel, the
  library and every program are built for it. Starter alone is built for
  UEFI.
- The library is one package with two halves: the library itself, and the
  small part built into each program that finds it.
- The Workshop is one program, written in Rust. It is run through four
  commands, each an action followed by the thing, with a hyphen where the
  space would be:

  ```
  cargo build-xos      builds xOS
  cargo start-xos      builds xOS, then starts it in QEMU, in a window
  cargo test-xos       builds xOS, then starts it in QEMU with no window
                       and reads what is reported
  cargo prepare-usb    builds xOS, then puts it on the USB drive that is
                       plugged in, to start a real computer from
  ```

- `cargo prepare-usb` lays a USB drive out with its list of partitions in
  the form called GPT, holding one partition in the format FAT32. The
  owner's desktop offers to start from a drive laid out this way. It did
  not offer to start from one whose list was in the older form, MBR.
- `cargo prepare-usb` erases the USB drive when it is not already laid out
  that way. It does so only after the person has typed a word to confirm,
  and only when exactly one USB drive is plugged in.
- `cargo prepare-usb` has Windows do its work, so it runs only where the
  Workshop is inside WSL on Windows.
- `cargo prepare-usb` can be followed by `fault` or `programs`. With
  `fault`, the USB drive holds the test file, and the kernel started from
  it counts and then causes a fault on purpose. With `programs`, it holds
  the First Programs file, with two programs that share the processor and
  one that crashes. With neither, both files are taken off the drive.

- An automatic test learns what xOS said by looking at the screen. The
  Workshop takes pictures of QEMU's screen and reads the letters off them.

## Not yet decided

These areas have not been discussed. Nothing is assumed about any of them.

Formats:

- The format of a program file.
- What a program's `Info` folder contains and how it is written.
- How a program describes its interface as data.
- How the filesystem is laid out on the drive.
- The list of names for the common file types.

Hardware:

- Graphics cards other than the one in the first real computer.
- Battery and the rest of power management.
- More than one screen.

System:

- The date and time, and the region.

Interface:

- The detailed look and layout of the desktop, the launcher, the
  notification pane and the sign-in screen.
- Keyboard shortcuts, other than the one for search.

Network:

- Wired and wireless connections, and how they are set up.
