//! A test program: it holds no connection, and tries to use one all the
//! same. It tells the other side of a connection to look, where it has no
//! connection. The kernel is to stop it.

#![no_std]
#![no_main]

xos::program!(main);

fn main() {
    // Long enough for the others to have been connected.
    xos::wait(1_500_000);
    xos::signal_side(0);
}
