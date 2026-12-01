# xOS

A modern operating system for a modern computer.

xOS is an operating system designed from nothing, with no backwards
compatibility. It is written in Rust, for computers with an x86-64-v3
processor that are started by UEFI. Its kernel is a microkernel: the kernel
is kept small, and drivers and system services run outside it as ordinary
programs. It is one person's project, and the documents call that person
the owner.

xOS is early. The kernel starts on a real computer, shares the cores
among programs that run outside it, and stops a program that faults
without harm to the rest. Two programs exchange messages where the kernel
has connected them, and nowhere else. There is no desktop yet. Where the
work stands, stage by stage, is in
[the build plan](Docs/BuildPlan.md#where-the-work-stands).

## The documents

- [Docs/Outline.md](Docs/Outline.md) records every design decision, area
  by area.
- [Docs/OpenDecisions.md](Docs/OpenDecisions.md) lists what has not yet
  been decided.
- [Docs/KnownIssues.md](Docs/KnownIssues.md) lists what is known to be
  wrong or unfinished.
- [Docs/Architecture.md](Docs/Architecture.md) shows how the parts fit
  together. It is the easiest place to start reading.
- [Docs/BuildPlan.md](Docs/BuildPlan.md) sets out the order in which xOS
  is built.
- [CLAUDE.md](CLAUDE.md) holds the rules for working on xOS, written for
  an AI assistant.

## Building and starting

```
cargo build-xos      builds xOS
cargo start-xos      builds xOS, then starts it in QEMU, in a window
cargo test-xos       builds xOS, then starts it in QEMU with no window
                     and reads what is reported
cargo prepare-usb    builds xOS, then puts it on the USB drive that is
                     plugged in, to start a real computer from
```

These need Rust, installed with rustup, and QEMU with its UEFI firmware.
On Ubuntu those are the packages `qemu-system-x86` and `ovmf`. The
version of Rust is pinned, and rustup fetches it by itself the first time
anything is built.

`cargo test-xos` needs QEMU to run on the computer's own processor. Where
it cannot, see [the known issues](Docs/KnownIssues.md#not-understood).

`cargo prepare-usb` can erase a USB drive, and asks for a word to be
typed before it does. It has Windows do its work, so it runs only where
the repository is inside WSL on Windows.

## License

xOS is licensed under the GNU General Public License, version 3 only. See
[LICENSE](LICENSE).

## The design so far

The owner has answered about 500 design questions, over about 27 hours.
