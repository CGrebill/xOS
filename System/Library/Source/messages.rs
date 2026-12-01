//! Messages: the queues in a connection, and sending, holding and receiving.
//!
//! A connection is 64 kilobytes of memory that this program and one other
//! both see. Its first 256 bytes are bookkeeping. The rest is two queues of
//! equal size, one for each way: what the program's side sends the
//! service's side, and what comes back.
//!
//! A message in a queue is sixteen bytes followed by its content: what kind
//! of message it is, in four bytes, the top bit of which says that it is an
//! answer; how long the content is, in four; and a number, in eight, that
//! pairs an answer with its question. The content is padded with zeros to a
//! multiple of eight bytes. Content is 4 kilobytes at most; anything larger
//! is not a message's to carry.
//!
//! A queue is a ring: a message that reaches its end carries on from its
//! start. Each side counts every byte it has ever written to the queue it
//! sends on, and every byte it has ever read from the queue it receives on,
//! and puts both counts in the bookkeeping for the other side to see. The
//! difference between written and read is how much is waiting.
//!
//! Nothing in a connection's memory is trusted, because the other side can
//! write all of it. Each side keeps its own counts to itself, takes the
//! other's from the bookkeeping only as a claim, and checks every length
//! before it follows one. A connection whose bookkeeping makes no sense is
//! treated as broken: nothing more is sent on it or taken from it.
//!
//! When a queue has no room, a message is held here and sent once the other
//! side has made room. Nothing is lost.
//!
//! All reading and writing of a connection's memory is done with one lock
//! held, and so is leaving a connection. No thread can then be part-way
//! through a write when the memory is taken away.
//!
//! Something too large for a message is lent: the program's side has the
//! kernel show the service some of its memory, a piece at a time, and names
//! the piece in a message. The kernel tells the service's side of each
//! piece, and how long it is, and that is noted here. The length is never
//! taken from a message. The program's side notes which pieces it has lent
//! and not been told were released, and keeps its place in a connection
//! that was cut until there are none, so that it is told of every one.

use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::vec::Vec;
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use crate::offers::RawNews;

/// How many connections a program can hold, where its first is, and how far
/// apart they are. The kernel lays these down.
const PLACES: usize = 64;
const CONNECTIONS_AT: u64 = 0x0000_2000_0000_0000;
const SPACING: u64 = 0x2_0000;

/// How large a connection is, how much of it is bookkeeping, and so how
/// large each queue is.
const CONNECTION: u64 = 0x1_0000;
const BOOKKEEPING: u64 = 256;
const QUEUE: u64 = (CONNECTION - BOOKKEEPING) / 2;

/// Where each thing in the bookkeeping is, counted from the start.
const FORM: u64 = 0;
const WRITTEN_TO_SERVICE: u64 = 16;
const READ_BY_SERVICE: u64 = 24;
const WRITTEN_TO_PROGRAM: u64 = 32;
const READ_BY_PROGRAM: u64 = 40;
const PROGRAM_RESTS: u64 = 48;
const SERVICE_RESTS: u64 = 52;
const WAITING_FOR_ANSWERS: u64 = 56;
const GONE: u64 = 64;

/// The sixteen bytes before a message's content, and the longest content.
const BEFORE_CONTENT: u64 = 16;
const LONGEST: usize = 4096;

/// The bit of a message's kind that says it is an answer.
pub const AN_ANSWER: u32 = 1 << 31;

/// What the kernel's news says.
const MADE: u64 = 1;
const SIGNALLED: u64 = 2;
const REMOVED: u64 = 3;
const LENT: u64 = 4;
const RELEASED: u64 = 5;

/// How many pieces can be lent through one connection at a time, how many
/// bytes a page is, and where the service's side sees a piece: each of its
/// places has a stretch of addresses, and each piece a stretch within
/// that. The kernel lays these down.
const PIECES: usize = 16;
const PAGE: u64 = 4096;
const LENT_AT: u64 = 0x0000_3000_0000_0000;
const LENT_FOR_A_PIECE: u64 = 0x100_0000;
const LENT_FOR_A_PLACE: u64 = PIECES as u64 * LENT_FOR_A_PIECE;

/// How much news is taken from the kernel ahead of its turn, at most, to
/// find the news of one piece. The kernel gives news of the connections in
/// turn, and in one connection the news of what was lent comes before all
/// but the news that it was made, so this is enough to reach any piece.
const MOST_NEWS_AHEAD: usize = PLACES * (PIECES + 2);

/// One connection this program holds.
struct Joined {
    place: u64,
    start: *mut u8,
    is_services_side: bool,
    /// Told by the kernel that the connection has been cut.
    cut: bool,
    /// The bookkeeping made no sense. Nothing more is done with it.
    broken: bool,
    /// How many bytes this side has written, in all, to the queue it sends
    /// on, and read from the queue it receives on.
    written: u64,
    read: u64,
    /// Messages waiting for room, each whole, as it goes in the queue.
    held: VecDeque<Box<[u8]>>,
    /// For the program's side: which pieces it has lent and not yet been
    /// told were released, a bit for each.
    lent: u16,
    /// For the service's side: how many pages each piece it has been lent
    /// is, as the kernel told it. None means no such piece.
    pieces: [u64; PIECES],
}

impl Joined {
    /// One of the numbers in the bookkeeping. It is used only while the
    /// connection is in its place, with the lock held.
    fn number(&self, at: u64) -> &'static AtomicU64 {
        // Safety: the bookkeeping is inside the connection's memory, which
        // is this program's for as long as the connection is in its place.
        unsafe { &*(self.start.add(at as usize) as *const AtomicU64) }
    }

    fn rests(&self, services_side: bool) -> &'static AtomicU32 {
        let at = if services_side { SERVICE_RESTS } else { PROGRAM_RESTS };
        // Safety: as above.
        unsafe { &*(self.start.add(at as usize) as *const AtomicU32) }
    }

    /// The queue this side sends on, and the other side's count of what it
    /// has read from it.
    fn sends_on(&self) -> (*mut u8, &'static AtomicU64, &'static AtomicU64) {
        let (queue, written, read) = if self.is_services_side {
            (BOOKKEEPING + QUEUE, WRITTEN_TO_PROGRAM, READ_BY_PROGRAM)
        } else {
            (BOOKKEEPING, WRITTEN_TO_SERVICE, READ_BY_SERVICE)
        };
        // Safety: the queue is inside the connection's memory.
        (unsafe { self.start.add(queue as usize) }, self.number(written), self.number(read))
    }

    /// The queue this side receives on, and the other side's count of what
    /// it has written to it.
    fn receives_on(&self) -> (*mut u8, &'static AtomicU64, &'static AtomicU64) {
        let (queue, written, read) = if self.is_services_side {
            (BOOKKEEPING, WRITTEN_TO_SERVICE, READ_BY_SERVICE)
        } else {
            (BOOKKEEPING + QUEUE, WRITTEN_TO_PROGRAM, READ_BY_PROGRAM)
        };
        // Safety: as above.
        (unsafe { self.start.add(queue as usize) }, self.number(written), self.number(read))
    }

    /// Tells the other side to look, if it has said it is resting.
    fn signal_if_resting(&self) {
        if self.rests(!self.is_services_side).load(Ordering::SeqCst) != 0 {
            crate::signal_side(self.place);
        }
    }

    /// Writes one whole message to the queue, if there is room. Says
    /// whether it did.
    fn write(&mut self, message: &[u8]) -> bool {
        let (queue, written, read) = self.sends_on();
        // The other side's claim of how much it has read. It cannot have
        // read more than was written, nor left more than a queue holds.
        let waiting = self.written.wrapping_sub(read.load(Ordering::SeqCst));
        if waiting > QUEUE {
            self.broken = true;
            return false;
        }
        if QUEUE - waiting < message.len() as u64 {
            return false;
        }
        let at = (self.written % QUEUE) as usize;
        let first = message.len().min(QUEUE as usize - at);
        // Safety: both stretches lie inside the queue.
        unsafe {
            queue.add(at).copy_from_nonoverlapping(message.as_ptr(), first);
            queue.copy_from_nonoverlapping(message.as_ptr().add(first), message.len() - first);
        }
        let now = self.written + message.len() as u64;
        self.written = now;
        written.store(now, Ordering::SeqCst);
        true
    }

    /// Sends what is held, for as long as there is room.
    fn send_what_is_held(&mut self) {
        let mut sent = false;
        while let Some(message) = self.held.pop_front() {
            if self.write(&message) {
                sent = true;
            } else {
                if !self.broken {
                    self.held.push_front(message);
                }
                break;
            }
        }
        if self.broken {
            self.held.clear();
        }
        if sent {
            self.signal_if_resting();
        }
    }

    /// Copies bytes out of the queue this side receives on, from how far
    /// this side has read plus `further`.
    fn copy_out(&self, queue: *mut u8, further: u64, to: &mut [u8]) {
        let at = ((self.read + further) % QUEUE) as usize;
        let first = to.len().min(QUEUE as usize - at);
        // Safety: both stretches lie inside the queue.
        unsafe {
            to.as_mut_ptr().copy_from_nonoverlapping(queue.add(at), first);
            to.as_mut_ptr().add(first).copy_from_nonoverlapping(queue, to.len() - first);
        }
    }

    /// Takes the next message out of the queue, if a whole one is there:
    /// its kind, its number and a copy of its content. Everything is copied
    /// out before any of it is looked at, so that what is checked is what
    /// is used.
    fn take(&mut self) -> Option<(u32, u64, Box<[u8]>)> {
        let (queue, written, read) = self.receives_on();
        let waiting = written.load(Ordering::SeqCst).wrapping_sub(self.read);
        if waiting > QUEUE {
            self.broken = true;
            return None;
        }
        if waiting < BEFORE_CONTENT {
            return None;
        }
        let mut before = [0; BEFORE_CONTENT as usize];
        self.copy_out(queue, 0, &mut before);
        let kind = u32::from_le_bytes([before[0], before[1], before[2], before[3]]);
        let length = u32::from_le_bytes([before[4], before[5], before[6], before[7]]) as usize;
        let number = u64::from_le_bytes([
            before[8], before[9], before[10], before[11], before[12], before[13], before[14], before[15],
        ]);
        let whole = BEFORE_CONTENT + length.next_multiple_of(8) as u64;
        if length > LONGEST || whole > waiting {
            self.broken = true;
            return None;
        }
        let mut content = alloc::vec![0; length];
        self.copy_out(queue, BEFORE_CONTENT, &mut content);
        let now = self.read + whole;
        self.read = now;
        read.store(now, Ordering::SeqCst);
        // Room has been made, which the other side may be waiting for.
        self.signal_if_resting();
        Some((kind, number, content.into_boxed_slice()))
    }
}

/// Every connection this program holds, by its place.
pub struct Messages {
    held: AtomicBool,
    joined: UnsafeCell<[Option<Joined>; PLACES]>,
    /// Which place is looked at first for a message next time.
    turn: UnsafeCell<usize>,
    /// News taken from the kernel ahead of its turn, and not yet dealt
    /// with.
    early: UnsafeCell<VecDeque<u64>>,
}

// Safety: what is inside is touched only while the lock is held.
unsafe impl Sync for Messages {}

impl Messages {
    pub const fn new() -> Self {
        Self {
            held: AtomicBool::new(false),
            joined: UnsafeCell::new([const { None }; PLACES]),
            turn: UnsafeCell::new(0),
            early: UnsafeCell::new(VecDeque::new()),
        }
    }

    /// The news taken early. Only for use with the lock held.
    #[allow(clippy::mut_from_ref)]
    fn early(&self) -> &mut VecDeque<u64> {
        // Safety: the lock is held.
        unsafe { &mut *self.early.get() }
    }

    fn hold(&self) -> &mut [Option<Joined>; PLACES] {
        while self.held.swap(true, Ordering::Acquire) {
            core::hint::spin_loop();
        }
        // Safety: the lock is held.
        unsafe { &mut *self.joined.get() }
    }

    fn let_go(&self) {
        self.held.store(false, Ordering::Release);
    }

    /// Sends a message on a connection, or holds it if there is no room.
    /// Gives 0 if it was sent or is held, 1 if the connection is gone, and 2
    /// if the content is longer than a message may carry.
    pub fn send(&self, place: u64, kind: u32, number: u64, content: &[u8]) -> u64 {
        if content.len() > LONGEST {
            return 2;
        }
        let joined = self.hold();
        let Some(connection) = joined.get_mut(place as usize).and_then(Option::as_mut) else {
            self.let_go();
            return 1;
        };
        // The program's side can see at once, in the bookkeeping, that the
        // connection has been cut, before any news of it has been taken.
        let gone = connection.cut
            || connection.broken
            || (!connection.is_services_side && connection.number(GONE).load(Ordering::SeqCst) != 0);
        if gone {
            self.let_go();
            return 1;
        }

        let mut message = Vec::with_capacity(BEFORE_CONTENT as usize + content.len().next_multiple_of(8));
        message.extend_from_slice(&kind.to_le_bytes());
        message.extend_from_slice(&(content.len() as u32).to_le_bytes());
        message.extend_from_slice(&number.to_le_bytes());
        message.extend_from_slice(content);
        message.resize(message.capacity(), 0);

        // A question from the program's side is counted as waiting for its
        // answer, for the kernel to see who is waiting on whom.
        if !connection.is_services_side && kind & AN_ANSWER == 0 && number != 0 {
            connection.number(WAITING_FOR_ANSWERS).fetch_add(1, Ordering::SeqCst);
        }
        connection.held.push_back(message.into_boxed_slice());
        connection.send_what_is_held();
        self.let_go();
        0
    }

    /// Gives the next thing to arrive: a message, a connection made, or one
    /// removed. With nothing there, rests until there is, or for a number
    /// of millionths of a second at most. Says whether it gave anything.
    pub fn next_news(&self, microseconds: u64, news: &mut RawNews) -> bool {
        loop {
            let joined = self.hold();
            if self.look(joined, news) {
                self.let_go();
                return true;
            }
            // Nothing is there. This side says so in each connection, so
            // that the other side signals when it writes, or makes room.
            // Then it looks once more, since something may have arrived in
            // between, and only then rests.
            for connection in joined.iter().flatten() {
                connection.rests(connection.is_services_side).store(1, Ordering::SeqCst);
            }
            if self.look(joined, news) {
                Self::no_longer_resting(joined);
                self.let_go();
                return true;
            }
            // News that was taken from the kernel early comes before any
            // that is asked for now.
            let early = self.early().pop_front();
            self.let_go();

            let told = match early {
                Some(told) => told,
                None => crate::await_news(microseconds),
            };
            let joined = self.hold();
            Self::no_longer_resting(joined);
            let (kind, place) = (told & 0xFF, told >> 8 & 0xFF);
            match kind {
                MADE => {
                    let start = (CONNECTIONS_AT + place * SPACING) as *mut u8;
                    let mut connection = Joined {
                        place,
                        start,
                        is_services_side: told >> 32 & 1 != 0,
                        cut: false,
                        broken: false,
                        written: 0,
                        read: 0,
                        held: VecDeque::new(),
                        lent: 0,
                        pieces: [0; PIECES],
                    };
                    connection.broken = connection.number(FORM).load(Ordering::SeqCst) != 1;
                    *news = RawNews::nothing();
                    news.what = RawNews::MADE;
                    news.place = place;
                    news.other = told >> 16 & 0xFFFF;
                    news.is_services_side = connection.is_services_side as u64;
                    joined[place as usize] = Some(connection);
                    self.let_go();
                    return true;
                }
                REMOVED => {
                    *news = RawNews::nothing();
                    news.what = RawNews::REMOVED;
                    news.place = place;
                    if let Some(connection) = joined[place as usize].as_mut() {
                        connection.cut = true;
                        // What was held can no longer be sent.
                        connection.held.clear();
                        // The program's side has nothing more to do with a
                        // connection that has been cut, and leaves it,
                        // unless the service still has memory it lent: then
                        // it keeps its place until it has been told that
                        // every piece was released. The service's side
                        // keeps the connection, and what is still in its
                        // queue, until the service itself leaves.
                        if !connection.is_services_side && connection.lent == 0 {
                            crate::leave_connection(place);
                            joined[place as usize] = None;
                        }
                    }
                    self.let_go();
                    return true;
                }
                LENT => {
                    // The service's side is told of a piece by the message
                    // that names it. Here it is only noted.
                    Self::note_lent(joined, told);
                    self.let_go();
                }
                RELEASED => {
                    let piece = told >> 16 & 0xFFFF;
                    *news = RawNews::nothing();
                    news.what = RawNews::RELEASED;
                    news.place = place;
                    news.number = piece;
                    if let Some(connection) = joined[place as usize].as_mut() {
                        if (1..=PIECES as u64).contains(&piece) {
                            connection.lent &= !(1 << (piece - 1));
                        }
                        // A connection that was cut was kept only for this.
                        if connection.cut && connection.lent == 0 && !connection.is_services_side {
                            crate::leave_connection(place);
                            joined[place as usize] = None;
                        }
                    }
                    self.let_go();
                    return true;
                }
                SIGNALLED => self.let_go(),
                _ => {
                    // The wait ran out with no news.
                    self.let_go();
                    return false;
                }
            }
        }
    }

    fn no_longer_resting(joined: &[Option<Joined>; PLACES]) {
        for connection in joined.iter().flatten() {
            connection.rests(connection.is_services_side).store(0, Ordering::SeqCst);
        }
    }

    /// Sends what is held wherever there is room, and then looks for a
    /// message in each connection, taking turns between them. A service's
    /// side takes nothing from a connection it has messages held for: its
    /// answers have nowhere to go, so it takes no more questions.
    fn look(&self, joined: &mut [Option<Joined>; PLACES], news: &mut RawNews) -> bool {
        for connection in joined.iter_mut().flatten() {
            if !connection.cut && !connection.broken {
                connection.send_what_is_held();
            }
        }
        // Safety: the lock is held.
        let turn = unsafe { &mut *self.turn.get() };
        for step in 0..PLACES {
            let place = (*turn + step) % PLACES;
            let Some(connection) = joined[place].as_mut() else {
                continue;
            };
            if connection.broken || (connection.is_services_side && !connection.held.is_empty()) {
                continue;
            }
            // A program's side that has been cut has only the memory that
            // leads nowhere, and nothing arrives there.
            if connection.cut && !connection.is_services_side {
                continue;
            }
            if let Some((kind, number, content)) = connection.take() {
                if !connection.is_services_side && kind & AN_ANSWER != 0 {
                    // One question fewer is waiting. The count is only ever
                    // a claim, so it is not let go below nothing.
                    let waiting = connection.number(WAITING_FOR_ANSWERS);
                    let _ = waiting.try_update(Ordering::SeqCst, Ordering::SeqCst, |count| count.checked_sub(1));
                }
                *turn = (place + 1) % PLACES;
                *news = RawNews::nothing();
                news.what = RawNews::MESSAGE;
                news.place = place as u64;
                news.kind = kind;
                news.number = number;
                news.length = content.len();
                news.content = Box::into_raw(content) as *mut u8;
                return true;
            }
        }
        false
    }

    /// Leaves a connection that has been cut, for a service's side, which
    /// keeps such a connection until it says. Says whether it did.
    pub fn leave(&self, place: u64) -> bool {
        let joined = self.hold();
        let left = match joined.get_mut(place as usize) {
            Some(connection)
                if connection.as_ref().is_some_and(|connection| connection.cut && connection.is_services_side) =>
            {
                crate::leave_connection(place);
                *connection = None;
                true
            }
            _ => false,
        };
        self.let_go();
        left
    }

    /// Lends the service on a connection some of this program's memory.
    /// Gives the piece's number, from 1, or 0 if it was not lent: this
    /// program is not the connection's program's side, the connection has
    /// been cut, the memory is not whole pages the program was given as it
    /// ran, or as many pieces are lent as may be.
    pub fn lend(&self, place: u64, address: u64, pages: u64) -> u64 {
        let joined = self.hold();
        let piece = match joined.get_mut(place as usize).and_then(Option::as_mut) {
            Some(connection) if !connection.is_services_side && !connection.cut => {
                let piece = crate::lend_pages(place, address, pages);
                if (1..=PIECES as u64).contains(&piece) {
                    connection.lent |= 1 << (piece - 1);
                }
                piece
            }
            _ => 0,
        };
        self.let_go();
        piece
    }

    /// Notes a piece the kernel says this program has been lent. Says
    /// whether the connection it was lent on is one this program has been
    /// told of.
    fn note_lent(joined: &mut [Option<Joined>; PLACES], told: u64) -> bool {
        let (place, piece, pages) = ((told >> 8 & 0xFF) as usize, (told >> 16 & 0xFFFF) as usize, told >> 32);
        match joined.get_mut(place).and_then(Option::as_mut) {
            Some(connection) if (1..=PIECES).contains(&piece) => {
                connection.pieces[piece - 1] = pages;
                true
            }
            _ => false,
        }
    }

    /// Where a piece this program was lent on a connection is, and how many
    /// bytes long, or nothing if there is no such piece.
    ///
    /// A message that names a piece can be read before the kernel's news of
    /// the piece has been taken. The kernel has that news from before the
    /// program that lent the piece could say anything of it, so if the
    /// piece is not known, the kernel's news is taken, without resting,
    /// until it is. Whatever else comes with it is kept and dealt with in
    /// its turn. For that reason this is for the thread that takes the
    /// program's news: a thread resting for news would not be woken for
    /// what is kept here.
    pub fn lent(&self, place: u64, piece: u64) -> Option<(u64, u64)> {
        let joined = self.hold();
        let index = piece.wrapping_sub(1) as usize;
        let known = |joined: &[Option<Joined>; PLACES]| {
            joined
                .get(place as usize)
                .and_then(Option::as_ref)
                .filter(|connection| connection.is_services_side && index < PIECES)
                .map(|connection| connection.pieces[index])
        };
        let mut pages = known(joined);
        let mut taken = 0;
        // No pages, on a connection that is this program's to serve: the
        // piece is not known yet.
        while pages == Some(0) && taken < MOST_NEWS_AHEAD {
            let told = crate::await_news(0);
            if told == 0 {
                break;
            }
            if told & 0xFF == LENT && Self::note_lent(joined, told) {
                pages = known(joined);
            } else {
                self.early().push_back(told);
            }
            taken += 1;
        }
        self.let_go();
        pages
            .filter(|pages| *pages != 0)
            .map(|pages| (LENT_AT + place * LENT_FOR_A_PLACE + index as u64 * LENT_FOR_A_PIECE, pages * PAGE))
    }

    /// Says this program, a service's side, has finished with a piece it
    /// was lent. Says whether it did: there has to be such a piece.
    pub fn release(&self, place: u64, piece: u64) -> bool {
        let joined = self.hold();
        let released = match joined.get_mut(place as usize).and_then(Option::as_mut) {
            Some(connection) if connection.is_services_side => {
                if let Some(pages) = connection.pieces.get_mut(piece.wrapping_sub(1) as usize) {
                    *pages = 0;
                }
                crate::release_piece(place, piece)
            }
            _ => false,
        };
        self.let_go();
        released
    }
}
