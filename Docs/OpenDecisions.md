# xOS open decisions

This is everything about xOS that the owner has not yet decided. The
decisions themselves are in [Outline.md](Outline.md), and each area here
has the same name as the area of the outline it belongs to.

An item moves out of this document and into the outline when the owner
decides it. Nothing here is to be filled in with whatever is usual.

Where an item says "as first built", it describes what the code does
today, which the owner has not yet confirmed or changed.

## Contents

- [Found in the final review](#found-in-the-final-review)
- [License](#license)
- [Hardware](#hardware)
- [Starter](#starter)
- [Kernel](#kernel)
- [Date and time](#date-and-time)
- [Memory](#memory)
- [Filesystem](#filesystem)
- [Programs](#programs)
- [Interface](#interface)
- [Network](#network)
- [Logging, tracing and debugging](#logging-tracing-and-debugging)
- [Building xOS](#building-xos)

## Found in the final review

Three readers went through all the documents before they were published.
One looked for clashing and stale text, one for jobs that no part or two
parts had been given, and one for whether the design would work at all.
What needed no decision was put right. What follows needs the owner.

Each item says what happens, in a real situation, and not how to cure it.

### Starting, updating and rolling back

- **Repair with no snapshot to start from.** Repair is started from the
  snapshot taken before the last update. A new installation has none. The
  limit can be set to keep none. A snapshot kept on another drive is sent
  there and freed once the update has worked.
- **A start that was only interrupted.** The kernel's note is still there
  after a power cut during an ordinary start, so the next start goes to
  Repair though nothing is wrong. A person who is not an administrator
  can then only shut down. A start can also fail for a reason that
  rolling back cannot cure, such as a setting or a driver installed from
  a file.
- **Old code meeting new data after a roll back.** A roll back puts back
  `/System/Data` and nothing else. If the update changed how Filesystem,
  Access or Accounts write what they keep, the older code then reads what
  the newer code wrote. The same holds for a program rolled back onto
  saves its newer version rewrote. The lists of what is offered and
  needed guard what parts ask of each other, and not the forms things are
  stored in.
- **Replacing Starter.** Starter is on a part of the drive that is not
  copy on write, so writing it is not all or nothing. A power cut then
  leaves a damaged Starter, or a new Starter beside an old kernel. The
  earlier Starter is kept beside the current one, and nothing says what
  chooses it or puts it back.
- **A new Starter starting an old xOS.** Repair runs from the older xOS
  in the snapshot and is loaded by the current Starter. What Starter
  hands the kernel then has to stay the same from one version to the
  next, which nothing promises.
- **What Repair runs on.** It has to show choices and take a password,
  which needs a screen and a keyboard. Nothing says which parts start
  with it, which draws it, or how it knows the person is an administrator
  without Accounts. Starter loads the first programs and the kernel
  starts them, and the outline says Starter starts Repair.
- **Built-in programs updated on their own.** An update to xOS that
  raises the number of something Settings needs leaves the old Settings
  not started, and the new Settings cannot be installed first.
- **An older version offered as an update.** A properly signed older xOS
  or program passes the check of its signature. Nothing says a version
  has to be newer.
- **xOS's one key.** It signs every update and marks the built-in
  programs. Nothing says what is done if it is lost or copied.
- **Work Backup has with no window open.** Sending on the snapshot from
  before an update, bringing a backup drive over to a new key, and its
  notifications all happen when Backup may not be running. Nothing says
  which part judges that an update has been through its power cycle.

### Keys and locks

- **The second person of the day.** Starter hands the kernel what opens
  the first person's lock, and the kernel never restarts. After that
  person signs out and another signs in, a restart of Filesystem is given
  the first person's key and not the second's. Nothing says who locks a
  person's folder at signing out, or opens and re-keys one while xOS is
  running.
- **What the security chip's check covers.** The chip can vouch for
  Starter. Starter also acts on things kept beside it that the chip does
  not vouch for: the names, the layout, the kernel's note, which snapshot
  to start from, and each person's locked key, which has to be there too.
  An update to the motherboard's firmware changes what the chip measures,
  and so does an update to Starter. Nothing mentions Secure Boot.
- **A shared item's key.** Nothing says which part makes it or keeps it.
- **A service restarted while the screen is locked.** If Accounts or
  Display is restarted then, it has to come back locked. Nothing says
  what each service keeps across a restart.

### Recovery and backups

- **A backup drive is guarded by passwords alone.** It stays locked as it
  sits, and each person's part opens with their password, with no chip.
  Someone who takes the backup drive can guess at leisure, and the
  weakest password decides.
- **A new recovery key and an older backup.** Bringing a backup drive
  over to a new key needs something of that key kept on the system, where
  the key is never written. Until the drive is next connected, the
  earlier key still opens it, whatever xOS says.
- **The stick xOS was installed from.** It becomes the recovery drive
  without the administrator deciding so. The key on it is a plain file.
  Nothing checks Recovery when it is started, so an altered one would
  run. Nothing says what happens when the installer cannot write to what
  it was started from.
- **What the installer is.** Nothing says whether it is a program inside
  Recovery or a thing of its own, or where it lives. Nothing sets out
  what a recovery drive holds, or what Recovery runs as with nobody
  signed in.
- **Removing, and what backups keep.** A removed person's folders stay in
  every backup. Removing a program deletes every person's saves in it, so
  installing it again to cure a fault costs them. A backup drive that is
  away keeps the last snapshot sent to it from being freed. Nothing says
  how a backup of everything counts toward keeping three.

### What a program can reach

- **Opening a link.** A program with no network can have a link opened in
  the Browser on the person's next click, and the address can carry
  anything the program holds.
- **A file once opened.** The capability lasts until it is revoked or
  expires, and a picked folder covers what is added later. A program that
  is taken over years later holds every file it was ever given, and can
  push every good copy out of the three versions kept by saving four
  times.
- **The Meta key and P with nothing asking.** Nothing says what Display
  does then. If nothing happens, a person told to press it by a program's
  own box types into that box. Starter's sign-in screen is the one place
  a password is typed without it, and a program that fills the screen can
  draw a copy of that.
- **Playing a sound.** Any program may, without asking. A program starts
  with five capabilities and nothing else, and Sound is not among them.
  A program playing silence also counts as in use.
- **A copied program folder.** Access tells an unapproved folder by its
  empty `Settings/Access/` folder. A folder copied whole brings that
  record with it, and the outline's own example of `Copy` copies a
  program's folder.
- **A person named as one of xOS's folders.** `Access` sits beside each
  person's folder inside a program's `Settings`, and capital letters do
  not make names different.
- **The record of an administrator's reach.** Only administrators can
  read it, and the person reached is never told.
- **A driver and its device.** Nothing says how a piece of hardware is
  matched to its driver, or which driver may claim which device.

### Resources

- **Memory a service holds for a program.** Processor work a service does
  is charged to the program, and memory is not. A program that fills the
  clipboard's history or describes thousands of windows stays small
  itself, has some other program parked, and can push Display over its
  own limit, which restarts Display for everyone.
- **Filling the drive.** Any program can write without limit into its own
  `Settings` or send records without limit. A full drive stops saving,
  recording and the snapshot before an update. There is a reserve of
  memory and none of drive space.
- **A draft too large to write in five seconds.** A large picture or a
  video project cannot be written whole every five seconds, and the last
  write before closing is cut off after a short fixed time.
- **Whose work a service is doing.** Messages are asynchronous, so a
  service takes a second program's message while still at work for the
  first, and is then counted as working for the second. A driver's work
  for Filesystem is counted to Filesystem, at the top level.
- **The kernel's last line of defence.** Nothing says whether it spares
  drivers, services and a person's exceptions, as Resources does.
- **Where "verified" is kept.** It is worked out for this computer, and a
  program's records are kept for each person.

### Messages

- **Shared memory that changes or goes.** Revoking a capability takes the
  shared memory away at once, perhaps while a service is reading it.
  Nothing large is copied, so a program can change what a service has
  checked before the service uses it. Nothing says what happens when the
  memory a message travels through is full.
- **Logging and the kernel's buffer.** Logging empties it, and Logging is
  not among the services the kernel obeys.
- **The parts of xOS, and what counts as one program.** Nothing says
  which part tells the kernel which programs are at the first level, once
  the First Programs file is gone, or which background services count
  with which program.
- **A service that stops answering without crashing.** Supervisor
  restarts what crashes. Display holds the keyboard, so if Display hangs
  no key reaches anything else.

### The desktop and daily use

- **The window for picking a file.** It is not a system prompt, and no
  part is named as owning it. The same goes for the capability given when
  a file is dragged onto a window.
- **Hibernate's powering off, and parking for an update.** Supervisor
  carries out Restart, Shut Down and Sleep. Nothing gives it Hibernate's
  power-off, or says which part parks and reopens programs around an
  update.
- **Parking or closing from Activity and the Terminal.** Nothing says by
  what route, or whether closing another person's program there takes an
  administrator.
- **The keyboard shortcuts.** Only the Meta key and P is given to a part.
- **Activity's other figures.** Resources has memory and the processor.
  Nothing supplies the graphics card or the drives, or tells Activity
  which drivers and services are running.
- **One system prompt at install, or several.** The outline says both.
- **People or users.** The Terminal has `List People`, and search and
  Files have `All Users`. A person sees two words for one thing.
- **Signing out loses a person's place.** Every program is closed and
  starts fresh, where Hibernate would have kept it. A household may share
  one account to avoid that, and lose the locks.
- **No type in a name, and everything outside xOS.** Files that refer to
  each other by name, such as a project's source or a website's, lose the
  endings they rely on when converted, and are all `Data` when not.
- **How many notifications there are.** A program is unverified for seven
  days of use and again after every update, with a notification at each
  start. A browser updated every week or two never earns the mark.
- **Settings that depend on the running program.** A mail program's
  accounts or a game's controller buttons cannot be drawn from `Info`
  alone, with the program not running.
- **How much Display is asked to be.** It draws every control of every
  program, holds the keyboard and sees every password, and is one service
  that must never fall over. Words made while a program runs, such as a
  file's name, cannot come from language files.
- **Writing the format UEFI reads.** Updates, Accounts and Filesystem all
  write to Starter's part of the drive or to a recovery drive. No part is
  given the knowing how.
- **Places with no path.** The mark of a proper shutdown, Search's list,
  Resources' list for Hibernate, Supervisor's memory of how programs
  ended, what Accounts keeps, xOS's list of file types, and the inside of
  `/System/Settings`.
- **Starter's keyboard.** Starter gets its keys from the firmware, which
  may not report every key. Nothing checks, when a password is set, that
  it can be typed at Starter.
- **Setting the clock.** No part sets it from the network.

### What may be larger than it looks

- **Tools that work together.** No program can start or talk to another
  of its own accord, and the Terminal's commands are a fixed list. A
  build tool that starts a compiler has nowhere to exist, so xOS could
  not be developed on xOS.
- **Blink under xOS's rules.** A browser engine's parts pass connections
  to each other, which xOS forbids. Its walled-off parts start with the
  five capabilities, where on other systems they hold nothing. It is
  written in C++ and expects a system xOS does not provide.
- **Drivers and the licence.** Most driver code that exists is under
  version 2 of the GPL only, which cannot be combined with version 3
  only. The licences of Inter, the Fluent icons, Blink and Wine are not
  recorded as checked.
- **The fence for devices in QEMU.** xOS does not start without it from
  stage 5, and the way QEMU is started gives it none.
- **Whether the browser downloads videos.** The outline says it should,
  which is not a decision.

## License

- The wording of the exception for xOS's library. A program may use the
  library whatever its own licence. The words are to be taken from an
  exception already in use elsewhere, and need checking by someone who
  knows the law.

## Hardware

- Graphics cards other than the one in the first real computer.
- Battery and the rest of power management.
- More than one screen.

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

## Date and time

- The region, and how a person changes the way dates and times are
  shown.

## Memory

- How much memory xOS keeps reserved. The number waits until stage 10 is
  built and it can be measured.

## Filesystem

- How the filesystem is laid out on the drive.
- Which subtypes each of the seven types holds.

## Programs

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

## Interface

- How a program describes its interface as data.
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

## Building xOS

### The tools

- Whether xOS is built in the form meant for speed. As first built every
  part is built in the form meant for finding mistakes.
