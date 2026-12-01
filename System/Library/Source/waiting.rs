//! Waiting for an answer without stopping.
//!
//! A program sends a message and carries on. An answer is another message,
//! arriving later. Rust has a way of writing that built into the language:
//! a function marked `async` can say "ask, and when the answer has come,
//! carry on from here", and gives way to other work in between. Something
//! still has to run such a function, and go back to it when there is
//! reason to. That is `run`, here: the small scheduler in each program.
//!
//! `run` drives one piece of `async` code on the thread that calls it.
//! Whenever that code cannot go on, `run` asks the library for the next
//! thing to arrive, which rests the thread until there is one. An answer is
//! paired with its question by the number both carry. Any other message,
//! and the news of a connection made or removed, is kept for the program to
//! take with `next_news`. Every question still waiting on a connection that
//! is removed is answered with `Gone`.
//!
//! Only the one thread waits for answers. Other threads of the program may
//! send messages, and do not wait.
//!
//! Something too large for a message is lent. A program lends a service
//! some of its memory with `lend`, and names the piece in a message. The
//! service finds the piece with `lent`, reads it, and says it has finished
//! with `release`. In between, the program can read what it lent and cannot
//! change it, so what the service checks is what the service uses.

use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::vec::Vec;
use core::cell::UnsafeCell;
use core::future::Future;
use core::pin::{Pin, pin};
use core::sync::atomic::{AtomicBool, Ordering};
use core::task::{Context, Poll, Waker};

use crate::offers::RawNews;

/// The bit of a message's kind that says it is an answer.
const AN_ANSWER: u32 = 1 << 31;

/// How many connections a program can hold.
const PLACES: usize = 64;

/// A connection this program holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Connection {
    /// Which of the program's places the connection is in.
    pub place: u64,
    /// The number of the program on the other side.
    pub other: u64,
    /// Whether this program is the service's side of it.
    pub is_services_side: bool,
}

/// The connection is gone: it was cut, or was never held.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Gone;

/// Something that has arrived.
pub enum News {
    /// A connection was made for this program.
    Made(Connection),
    /// A connection was cut. The program's side has left it already. The
    /// service's side keeps it, and may still be given what was in its
    /// queue, until it calls `leave`.
    Removed(Connection),
    /// A message that is not an answer to a question of this program's.
    Message { connection: Connection, kind: u32, number: u64, content: Vec<u8> },
    /// The service has finished with a piece of memory this program lent
    /// it, which the program can change again. This can come after the
    /// news that the connection was cut.
    Released { connection: Connection, piece: u64 },
}

/// A piece of another program's memory, lent to this one on a connection.
/// It can be read until it is released, and not after.
pub struct Lent {
    connection: Connection,
    piece: u64,
    start: *const u8,
    length: usize,
}

impl Lent {
    /// What was lent. The program that lent it cannot change it while it is
    /// lent.
    pub fn bytes(&self) -> &[u8] {
        // Safety: the kernel shows this program the piece, at this length,
        // until the piece is released, which uses this value up.
        unsafe { core::slice::from_raw_parts(self.start, self.length) }
    }

    /// Says this program has finished with the piece. Says whether it did.
    pub fn release(self) -> bool {
        release(self.connection, self.piece)
    }
}

/// A question that has been sent, and its answer once that has come.
struct Asked {
    place: u64,
    number: u64,
    answer: Option<Result<Vec<u8>, Gone>>,
}

struct Waiting {
    /// The connections this program holds, by place.
    connections: [Option<Connection>; PLACES],
    /// What has arrived and not yet been taken.
    news: VecDeque<News>,
    asked: Vec<Asked>,
    /// The number the next question carries. It is never zero.
    next_number: u64,
}

/// The one of these a program has, behind a lock.
struct Kept {
    held: AtomicBool,
    waiting: UnsafeCell<Waiting>,
}

// Safety: what is inside is touched only while the lock is held.
unsafe impl Sync for Kept {}

static KEPT: Kept = Kept {
    held: AtomicBool::new(false),
    waiting: UnsafeCell::new(Waiting {
        connections: [None; PLACES],
        news: VecDeque::new(),
        asked: Vec::new(),
        next_number: 1,
    }),
};

/// Does something with what is kept, with the lock held.
fn with<T>(act: impl FnOnce(&mut Waiting) -> T) -> T {
    while KEPT.held.swap(true, Ordering::Acquire) {
        core::hint::spin_loop();
    }
    // Safety: the lock is held.
    let result = act(unsafe { &mut *KEPT.waiting.get() });
    KEPT.held.store(false, Ordering::Release);
    result
}

/// Runs a piece of `async` code to its end, on the thread that calls this.
pub fn run(code: impl Future<Output = ()>) {
    let mut code = pin!(code);
    // Rust has the code say when it is worth going back to. Here that is
    // always "when the next thing arrives", so nothing needs to be said.
    let mut context = Context::from_waker(Waker::noop());
    while code.as_mut().poll(&mut context).is_pending() {
        take_in(u64::MAX);
    }
}

/// Asks the library for the next thing to arrive, resting for a number of
/// millionths of a second at most, and puts it where it belongs. Says
/// whether anything arrived.
fn take_in(microseconds: u64) -> bool {
    let mut raw = RawNews::nothing();
    if !(crate::offers().next_news)(microseconds, &mut raw) {
        return false;
    }
    with(|waiting| match raw.what {
        RawNews::MADE => {
            let connection =
                Connection { place: raw.place, other: raw.other, is_services_side: raw.is_services_side != 0 };
            waiting.connections[raw.place as usize] = Some(connection);
            waiting.news.push_back(News::Made(connection));
        }
        RawNews::REMOVED => {
            let Some(connection) = waiting.connections[raw.place as usize] else {
                return;
            };
            // The service's side keeps the connection until it leaves it.
            // The program's side is kept here too, though it is gone, since
            // news that memory it lent was released may still come for it.
            for asked in waiting.asked.iter_mut().filter(|asked| asked.place == raw.place) {
                asked.answer.get_or_insert(Err(Gone));
            }
            waiting.news.push_back(News::Removed(connection));
        }
        RawNews::RELEASED => {
            if let Some(connection) = waiting.connections[raw.place as usize] {
                waiting.news.push_back(News::Released { connection, piece: raw.number });
            }
        }
        _ => {
            // Safety: the library made the content with the heap this
            // program's own lists use, and hands it over for good.
            let content =
                unsafe { Box::from_raw(core::ptr::slice_from_raw_parts_mut(raw.content, raw.length)) }.into_vec();
            let Some(connection) = waiting.connections[raw.place as usize] else {
                return;
            };
            if raw.kind & AN_ANSWER != 0 {
                let asked = waiting.asked.iter_mut().find(|asked| asked.place == raw.place && asked.number == raw.number);
                if let Some(asked) = asked {
                    asked.answer.get_or_insert(Ok(content));
                }
            } else {
                waiting.news.push_back(News::Message { connection, kind: raw.kind, number: raw.number, content });
            }
        }
    });
    true
}

/// Sends a message that expects no answer.
pub fn send_message(connection: Connection, kind: u32, content: &[u8]) -> Result<(), Gone> {
    send(connection, kind & !AN_ANSWER, 0, content)
}

/// Answers a question, by the number the question carried.
pub fn answer(connection: Connection, number: u64, content: &[u8]) -> Result<(), Gone> {
    send(connection, AN_ANSWER, number, content)
}

fn send(connection: Connection, kind: u32, number: u64, content: &[u8]) -> Result<(), Gone> {
    match (crate::offers().send_message)(connection.place, kind, number, content.as_ptr(), content.len()) {
        0 => Ok(()),
        _ => Err(Gone),
    }
}

/// Sends a question, and gives its answer when that has arrived. Written as
/// `ask(connection, kind, content).await` in `async` code.
pub fn ask(connection: Connection, kind: u32, content: &[u8]) -> Ask {
    Ask { connection, kind: kind & !AN_ANSWER, content: Some(content.to_vec()), number: 0 }
}

/// A question on its way, which `ask` gives.
pub struct Ask {
    connection: Connection,
    kind: u32,
    /// The content, until the question has been sent.
    content: Option<Vec<u8>>,
    number: u64,
}

impl Future for Ask {
    type Output = Result<Vec<u8>, Gone>;

    fn poll(mut self: Pin<&mut Self>, _: &mut Context) -> Poll<Self::Output> {
        if let Some(content) = self.content.take() {
            // The first time: the question is given a number and sent.
            let place = self.connection.place;
            self.number = with(|waiting| {
                let number = waiting.next_number;
                waiting.next_number += 1;
                waiting.asked.push(Asked { place, number, answer: None });
                number
            });
            if send(self.connection, self.kind, self.number, &content).is_err() {
                let number = self.number;
                with(|waiting| waiting.asked.retain(|asked| asked.number != number));
                return Poll::Ready(Err(Gone));
            }
        }
        let number = self.number;
        with(|waiting| {
            let index = waiting.asked.iter().position(|asked| asked.number == number);
            match index {
                Some(index) if waiting.asked[index].answer.is_some() => {
                    Poll::Ready(waiting.asked.swap_remove(index).answer.unwrap_or(Err(Gone)))
                }
                Some(_) => Poll::Pending,
                None => Poll::Ready(Err(Gone)),
            }
        })
    }
}

/// Gives the next thing to arrive that is not an answer: a connection made,
/// one removed, or a message. Written as `next_news().await`.
pub fn next_news() -> NextNews {
    NextNews
}

/// What `next_news` gives.
pub struct NextNews;

impl Future for NextNews {
    type Output = News;

    fn poll(self: Pin<&mut Self>, _: &mut Context) -> Poll<News> {
        match with(|waiting| waiting.news.pop_front()) {
            Some(news) => Poll::Ready(news),
            None => Poll::Pending,
        }
    }
}

/// Gives what has arrived already, if anything has, without resting.
pub fn news_now() -> Option<News> {
    loop {
        if let Some(news) = with(|waiting| waiting.news.pop_front()) {
            return Some(news);
        }
        if !take_in(0) {
            return None;
        }
    }
}

/// Leaves a connection that has been cut. This is for a service's side,
/// which keeps such a connection, and what was still in its queue, until it
/// says. Says whether it did.
pub fn leave(connection: Connection) -> bool {
    let left = (crate::offers().leave_connection)(connection.place);
    if left {
        with(|waiting| waiting.connections[connection.place as usize] = None);
    }
    left
}

/// Lends the service on a connection some of this program's memory: whole
/// pages that `take_memory` gave, from an address, as many as are named.
/// Until the service has finished with them this program can read them and
/// cannot change them; a write to them stops the program. Gives the piece's
/// number, which a message can carry to the service, or nothing if the
/// memory was not lent.
pub fn lend(connection: Connection, memory: *mut u8, pages: u64) -> Option<u64> {
    match (crate::offers().lend_memory)(connection.place, memory, pages) {
        0 => None,
        piece => Some(piece),
    }
}

/// For a service's side. Finds a piece that was lent on a connection, by
/// the number the program on the other side gave it. Gives nothing if no
/// such piece is lent. How long the piece is comes from the kernel, and
/// never from the other program. This is for the thread that takes the
/// program's news.
pub fn lent(connection: Connection, piece: u64) -> Option<Lent> {
    let (mut start, mut length) = (core::ptr::null(), 0);
    (crate::offers().lent_memory)(connection.place, piece, &mut start, &mut length)
        .then_some(Lent { connection, piece, start, length })
}

/// For a service's side. Says this program has finished with a piece it was
/// lent, by its number. Says whether it did: there has to be such a piece.
pub fn release(connection: Connection, piece: u64) -> bool {
    (crate::offers().release_memory)(connection.place, piece)
}
