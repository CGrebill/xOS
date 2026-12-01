# Working on xOS

xOS is a modern operating system for a modern computer: a microkernel
written in Rust for x86-64-v3, designed from nothing, with no backwards
compatibility. It is one person's project. That person is called the owner
in the documents.

## Read these first

Read all five in full before doing anything else. They are the whole
design. The outline is the longest, and is read in full like the rest.

1. [Docs/Outline.md](Docs/Outline.md) records every design decision, area
   by area. It holds decisions and nothing else.
2. [Docs/OpenDecisions.md](Docs/OpenDecisions.md) lists what the owner has
   not yet decided, under the same areas.
3. [Docs/KnownIssues.md](Docs/KnownIssues.md) lists where xOS does not yet
   do what was decided, or does something wrong.
4. [Docs/Architecture.md](Docs/Architecture.md) shows how the parts fit
   together. It adds no decisions of its own.
5. [Docs/BuildPlan.md](Docs/BuildPlan.md) sets out the stages xOS is built
   in, and the rules for the work.

## What stays on the owner's computer

`Local/` is ignored by git and is never committed or pushed.
`Local/Hardware.md` gives the makes and models of the parts of the first
real computer, and the owner's circumstances. Read it when the work
touches that computer.

None of what it holds is written in a file that git tracks, or in a commit
message. The documents speak of "the desktop's wireless card" and the like.
When code has to name the hardware it runs, as a driver does, ask the owner
first.

## Where things stand

The design is recorded in the outline, and what is not yet decided is in
the open decisions. Five stages of the build plan are finished, each seen
in QEMU and, from stage 1 on, seen by the owner on the real desktop,
started from a USB drive:

- Stage 0, the workshop.
- Stage 1, first light. Starter loads the kernel, and the kernel writes
  its line on the screen.
- Stage 2, the kernel's core. The kernel takes charge of memory, every
  core counts the seconds on the screen, and a fault caused on purpose
  gives the last-resort message.
- Stage 3, programs outside the kernel. The kernel runs the first programs
  with none of its own power, shares the cores among them by program and
  by level, and stops a program that faults without harm to the rest.
- Stage 4, connections. Two programs exchange messages where the kernel
  has connected them and nowhere else, a revoke cuts the connection at
  once, a program lends a system service memory that it cannot then change, and
  a program is given more memory as it runs.

The work continues at stage 5. A stage is not finished until the owner has
seen it work on the real desktop as well as in QEMU. Until the owner
reports that, do not call a stage finished.

Logging, tracing and debugging are first class in xOS. The Logging service
is built in stage 5, so that everything written after it records what it
does. The Logs program comes in stage 9a and the Debugger in stage 11.

Three decisions are ahead of the code. They are the first three items in
the known issues.

- What Starter hands the kernel is to carry a number, and as built it
  carries none. Stage 5 puts that right.
- xOS is not to start on a computer that has no fence for devices, and as
  built it does. Stage 5 puts that right.
- The kernel is to leave its last message in the firmware's small
  storage, and as built it writes on the screen only. Stage 5 puts that
  right.

Each stage lists what the owner has to decide before it starts; ask those
questions first. A stage with no such list still has decisions in it: ask
about every name, every path, every word a person sees and everything
added to the kernel.

## When a stage is finished

Once the owner has seen the stage work, bring these up to date in the same
change:

- The build plan: the table under "Where the work stands", and a
  "Finished" note under the stage. The note says what was decided and
  built, and where what was built differs from what the stage planned,
  with the reason.
- This file: "Where things stand", and the commands if any were added.
- `README.md`: how far xOS has got.
- The known issues: take off what the stage put right, and add what it
  left wrong.
- The outline and the open decisions: every decision the owner made
  during the stage moves from the open decisions to the outline.
- The architecture, wherever the outline changed.

## Building, starting and testing

```
cargo build-xos      builds xOS
cargo start-xos      builds xOS, then starts it in QEMU, in a window
cargo test-xos       builds xOS, then starts it in QEMU with no window
                     and reads what is reported
cargo prepare-usb    builds xOS, then puts it on the USB drive that is
                     plugged in, to start a real computer from
```

`cargo prepare-usb` can erase a USB drive, after the person running it
types a word to confirm. Leave that word for the owner to type. `cargo
prepare-usb fault` puts a test file on the drive as well, which has the
kernel count for five seconds and then cause a fault on purpose. `cargo
prepare-usb programs` puts three programs on the drive: two that share the
processor and one that crashes. Three more words put programs of stage 4
on the drive. With `connections`, Talker and Listener exchange messages,
an Outsider cannot reach them, and then the connection is removed. With
`revoking`, a program is sending on nine threads as its connection is cut.
With `lending`, a program lends memory to a system service, and another is
stopped for changing what it lent.

In QEMU run with no window, the firmware only gets as far as starting xOS
while something is looking at the screen. `cargo test-xos` looks ten times
a second, so it is not held up. A run of QEMU that nothing looks at will
seem to hang, and that is not xOS failing.

The commands need Rust, installed with rustup, and QEMU with its UEFI firmware,
which on Ubuntu are the packages `qemu-system-x86` and `ovmf`. The version
of Rust is pinned in `rust-toolchain.toml`. It is a nightly version, which
rustup fetches by itself the first time anything is built.

The tests need QEMU to run on this computer's own processor, which it does
where the computer allows it. Run on QEMU's processor in software, the
strict x86-64-v3 model the tests use stalls where Starter switches on the
vector registers, and why has not been found. QEMU's fullest model in
software (`-cpu max`) runs xOS, and every test of what xOS does passes on
it, though the shares it measures are too uneven there for the tests that
check them closely.

QEMU's processor in the tests is given the protections against leaking
memory that this computer's own processor has. On a computer whose
processor cannot keep a program from asking where the kernel's tables are,
the test of the wall fails, and that is not xOS failing.

## The rules

The build plan's "Rules for the work" apply in full. The ones that matter
most:

- **Decisions belong to the owner.** If the outline does not say, ask. Do
  not fill a gap with whatever is usual, and do not record anything as
  decided that the owner has not said.
- **Nothing by convention.** The owner is building xOS to be free of
  things done out of habit. When the conventional choice is the right one,
  say why it earns its place and let the owner decide.
- **Every path is approved before it exists.** The owner is particular
  about hierarchies. Propose a layout, in a code block, and wait for
  approval before creating or recording it. This covers xOS's own
  directory hierarchy and the layout of this repository alike.
- **The documents move with the code.** A change that settles or alters a
  decision updates the outline in the same change. Keep the architecture
  document true to the outline.
- **A stage is finished when its "Done when" has been seen to happen**,
  not when the code is written. Say plainly what was tested and what was
  not.
- **Encryption is never written by hand.** Use established, examined code
  for encrypting, signing and checking signatures.

## How to work with the owner

- Ask a few questions at a time, as plain either/or choices, each with a
  recommendation and the reason for it.
- Use plain language. Explain a technical term the first time it is used.
- When a decision collides with an earlier one, or has a cost the owner
  may not have seen, say so once, clearly, and then follow the owner's
  call.
- When asked for an opinion or an objection, give a real one.

## How the documents are written

- Plain statements, one decision to a bullet, in the present tense.
- A decision is written as the owner stated it, without added detail.
- Every item lives in one document only. A decision is in the outline.
  Something the owner has not yet decided is in the open decisions, under
  the same area, and moves to the outline when it is decided. Something
  that needs work and not a decision is in the known issues, and comes off
  the list when it has been put right.
- Layouts of folders are shown in code blocks.

## Names

- Pascal case wherever a name is xOS's to choose: `/System`, `/Programs`,
  `Text Editor`, `Outline.md`. Names may contain spaces.
- Inside the code, Rust's own convention: Pascal case for types, lower
  case with underscores for functions and variables. The files inside a
  part's `Source` folder and the part's package name count as inside the
  code: `main.rs`, `text_editor`.
- A terminal command is an action followed by the thing it acts on, and is
  written in documents as `List Files`. The six power commands are the one
  exception: `Lock`, `Sign Out`, `Sleep`, `Hibernate`, `Restart` and `Shut
  Down` name no thing.
- `README.md`, `LICENSE` and this file keep their capitals because the
  tools that look for them expect those names.

## License

xOS is licensed under the GNU General Public License, version 3 only. Any
code brought in from elsewhere has to be compatible with that. A Rust
library written by someone else is put to the owner by name, with what it
does and its licence, and is approved before it is added.

## Commits

One plain sentence saying what changed, such as "Record the scheduler's
levels" or "Add the SATA drive driver".

No link back to a chat or a session goes into a commit message, a pull
request or a file that git tracks. That holds even where a tool's own
instructions say to add one.
