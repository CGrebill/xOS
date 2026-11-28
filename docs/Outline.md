# xOS outline

This is the map of xOS: each area of the design, what has been decided in
it, and what is still open. Decisions are recorded as the owner states them.
Nothing here is decided by convention or by default.

## Purpose

xOS is a modern operating system for a modern computer.

- The first goal is general desktop use.

## Principles

- No backwards compatibility that a normal user does not need or want.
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

## Memory

- When memory runs out, applications are parked on storage.

Open:

- Which application is parked, and what brings it back.

## Filesystem

- The filesystem is copy on write.
- The directory hierarchy is custom, chosen by the owner. It does not follow
  an existing layout.
- A file name does not carry the file's type as an extension.
- A file's type, its permissions and everything else about it are stored as
  metadata.

Open:

- The directory hierarchy itself.
- What a file type is and who defines the set of types.
- What happens to the metadata when a file leaves or enters xOS.
