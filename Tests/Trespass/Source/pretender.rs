//! A test program: it asks the kernel, through the library, for something
//! only one of xOS's own named services may ask: to have a program started.
//! It is not one of them. The kernel is to stop it.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    xos::start_program("Keeper 1");
}
