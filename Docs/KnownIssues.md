# xOS known issues

This lists where xOS does not yet do what was decided, or does something
wrong. These are things that need work, not things that need a decision.
What the owner has not yet decided is in
[OpenDecisions.md](OpenDecisions.md), and the decisions themselves are in
[Outline.md](Outline.md).

An item is taken off this list when it has been put right and seen to be
right. Before changing anything listed here, put it to the owner.

## Contents

- [Decided, and not yet in the code](#decided-and-not-yet-in-the-code)
- [Left uncovered](#left-uncovered)
- [Built, and never seen to run](#built-and-never-seen-to-run)
- [Suspected mistakes in the code](#suspected-mistakes-in-the-code)
- [Not understood](#not-understood)

## Decided, and not yet in the code

These are decisions made after the code they concern was written. The code
still does what it did before.

- **As built, what Starter hands the kernel carries no number.** The
  decision is that it is in a fixed form that carries a number, so that
  any Starter can start a kernel from before it or after it. The form as
  built is in `System/Kernel/Source/handover.rs`. The build plan puts
  the change in stage 5.
- **As built, xOS starts on a computer that has no fence for devices.**
  The decision is that the kernel fences each device to the memory its
  driver has been given, and that xOS does not start without the fence.
  The build plan puts the change in stage 5.
- **As built, the kernel leaves no last message in the firmware's small
  storage.** The decision is that it writes there what it said when it
  failed, and that Starter hands it on at the next start. As built it
  writes on the screen only. The build plan puts the change in stage 5.

## Left uncovered

The kernel switches on every protection the processor offers against
leaking memory from one program to another. Three known leaks have no
such switch, and nothing in xOS guards against them yet.

- **One on Intel's processors from before about 2019.** Guarding against
  it needs the kernel and the programs to have separate maps of memory.
- **One on a family of AMD's processors.** Guarding against it needs the
  kernel's code to be built in a special way.
- **One on every processor that guesses ahead.** Guarding against it
  needs care in how the kernel's own code is written, at each place where
  the kernel uses a number a program handed it to reach into memory.

## Built, and never seen to run

- **The emptying of the processor's small buffers on the way back to a
  program.** The kernel does it where a processor offers it. xOS has not
  yet been run on a processor that does, so that path has never run.
- **Most of the protections can only be read back.** That a program
  cannot ask where the kernel's tables are is tested from a program. For
  the others, the kernel checks that the processor took each setting, and
  nothing more can be seen from outside.

## Suspected mistakes in the code

These were found by reading the code against the outline. None has been
seen to go wrong when xOS runs, and none has been changed.

- **Starter stops without a word where the firmware uses the deeper kind
  of map of memory.** In `Starter/Source/main.rs`, as it hands over,
  Starter gives one of the processor's settings a fixed number. On a
  computer whose firmware runs with five levels of tables in its map of
  memory, the processor refuses that number, and what the person sees is
  the firmware's own doing. The owner's desktop is not such a computer.

## Not understood

- **xOS stalls under QEMU in software on the strict processor model.**
  Where the computer does not let QEMU run on its own processor, QEMU runs
  the processor in software. On the strict x86-64-v3 model the tests use,
  xOS then stalls where Starter switches on the vector registers. Why has
  not been found. On QEMU's fullest model in software xOS runs, though the
  shares it measures are too uneven there for the tests that check them
  closely.
