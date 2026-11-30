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

- **A wrong reason is given for damaged firmware tables.** In
  `System/Kernel/Source/acpi.rs`, a pointer to the firmware's tables that
  is of the newer form but fails its check is reported as "This computer's
  firmware tables are older than xOS can read." Every other failed check
  in that file says the tables are damaged.
- **A First Programs file that holds the library and no programs leaves a
  blank screen.** In `System/Kernel/Source/schedule.rs`, the kernel notes
  that it has programs to run even when the file gave it none, so the
  cores neither count the seconds nor show a line for any program. The
  Workshop never writes such a file.
- **The test of the three levels would pass with a program getting
  nothing.** In `Workshop/Source/main.rs`, each of the two programs at the
  lowest level is expected to have about 3 hundredths of the processor,
  with 4 allowed either way, so 0 passes. The test cannot tell a small
  share from none.
- **A comment claims a check that is not made.** In
  `System/Kernel/Source/program_file.rs`, the comment says that each place
  holding an address lies inside a piece "and the address it holds is
  inside the program". Only the first half is checked.
- **A comment leaves out when a thread is not started.** The comment on
  Start Thread in `System/Kernel/Source/calls.rs` says the answer is "not
  started" when the program has as many threads as it may. It is also "not
  started" when the program has already ended or been stopped. Whether a
  program should be told at all is in the open decisions.
- **Three comments say something the code does not do.**
  - `System/Library/Source/main.rs` begins "A program cannot reach the
    kernel directly." As built it can, as the first item on this page
    says.
  - `Workshop/Source/main.rs` says of building that it "Builds every part
    of xOS". It builds the kernel and Starter. The library and the test
    programs are built only when programs are wanted.
  - In the same file, the comment "Copies what building produced to its
    place on the drive." sits on the wrong function.

## Not understood

- **xOS stalls under QEMU in software on the strict processor model.**
  Where the computer does not let QEMU run on its own processor, QEMU runs
  the processor in software. On the strict x86-64-v3 model the tests use,
  xOS then stalls where Starter switches on the vector registers. Why has
  not been found. On QEMU's fullest model in software xOS runs, though the
  shares it measures are too uneven there for the tests that check them
  closely.
