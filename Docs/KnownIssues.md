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
- [Suspected mistakes in the code](#suspected-mistakes-in-the-code)
- [Not understood](#not-understood)

## Decided, and not yet in the code

These are decisions made after the code they concern was written. The code
still does what it did before.

- **As built, the kernel still answers a call that does not come through
  the library.** The decision is that everything goes through the library
  and the kernel refuses any other call. As built, it answers a call made
  from anywhere in a program's own memory, and some of the tests in
  `Tests/Trespass` rely on that by calling the kernel directly. The call
  is answered in `System/Kernel/Source/calls.rs`. The build plan puts the
  change in stage 4.
- **As built, what Starter hands the kernel carries no number.** The
  decision is that it is in a fixed form that carries a number, so that
  any Starter can start a kernel from before it or after it. The form as
  built is in `System/Kernel/Source/handover.rs`. The build plan puts
  the change in stage 5.
- **As built, the kernel switches on none of the processor's own
  protections against leaking memory from one program to another.** The
  decision is that it switches them on. Which of them is settled as
  stage 4 begins, and the build plan puts the change in stage 4.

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
