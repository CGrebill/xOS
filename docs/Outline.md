# xOS outline

This is the map of xOS: each area of the design, what has been decided in
it, and what is still open. Decisions are recorded as the owner states them.
Nothing here is decided by convention or by default.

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

## Hardware

- xOS runs on x86-64-v3 processors only.

x86-64-v3 is the third level of the standard x86-64 feature levels. On top
of the baseline it guarantees AVX, AVX2, BMI1, BMI2, FMA, F16C, LZCNT, MOVBE
and OSXSAVE. In practice that means Intel processors from Haswell (2013) and
AMD processors from Excavator (2015) and Zen (2017) onward. Some low-end
chips newer than that lack AVX2 and are not supported.

## Language

- xOS is written in Rust.

## Kernel

- xOS is a microkernel.

Open:

- Which functions live in the kernel and which run outside it.

## Programs

- A program is fully self-contained. Everything that belongs to a program
  lives in that program's own folder.
- Running software written for other systems is the job of a compatibility
  layer. The compatibility layer is an ordinary program, as Wine is on
  Linux. It is not part of xOS itself.

Open:

- Where a program keeps what it writes.

## Memory

- There is no swap.
- When memory runs out, the application that has gone longest without being
  touched is parked: it is frozen whole and written to storage.
- Parking exists so that the computer stays usable and no data is lost.

Open:

- What counts as touching an application.
- What brings a parked application back.

## Filesystem

- The filesystem is copy on write.
- Hardware is not shown as files.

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

- A program's folder is laid out as:

  ```
  /Programs/example-program/
      Data/        the program itself: the executable and the files it ships with
      Settings/    how the program is configured, one folder per person
      Info/        information about the program
  ```

- A program's settings are kept apart for each person, inside the program's
  own folder. For example:
  `/Programs/example-program/Settings/User-1/`

Open:

- The layout inside `/System`.
- The layout inside a person's folder in `/Users`.

### File metadata

- A file name does not carry the file's type as an extension.
- A file's type, its permissions and everything else about it are stored as
  metadata.
- Files that cross between xOS and other systems are handled by a conversion
  program, which turns an extension into a type and back. It converts only
  the files the user chooses. It may be possible to set it to convert
  automatically.

Open:

- What a file type is and who defines the set of types.

## Access control and message passing

Deferred by the owner. To be designed later.
