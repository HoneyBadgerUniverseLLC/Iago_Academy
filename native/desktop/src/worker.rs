//! Background search.
//!
//! The interface never searches on its own thread. Every request spawns a short
//! lived worker that owns its transposition table and principal-variation buffer,
//! polls a wall-clock deadline, and publishes exactly one reply on a channel.
//!
//! Two rules keep old work harmless:
//!
//! * a request carries a token, and the interface only accepts a reply whose
//!   token matches the request it is still waiting for;
//! * starting a new request cancels the previous one through an atomic flag, so
//!   a slow search cannot keep a core busy after the position has moved on.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use iago_engine::Position;
use iago_engine::levels::Level;
use iago_engine::search::{Entry, search};

/// One unit of work for the engine. The token is assigned by [`Worker::start`],
/// so a caller cannot pick one that is already in flight.
#[derive(Clone, Copy, Debug)]
pub struct Request {
    pub position: Position,
    pub level: &'static Level,
    pub seed: u64,
    /// Wall-clock budget. Zero means "as long as the node budget allows".
    pub time_limit: Duration,
    /// Transposition slots. Kept small enough that a laptop stays comfortable.
    pub table_slots: usize,
}

/// The worker's answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    pub token: u64,
    pub best: Option<u8>,
    pub score: i32,
    pub depth: u8,
    pub nodes: u64,
    pub exact: bool,
    pub interrupted: bool,
    pub pv: Vec<u8>,
    pub elapsed: Duration,
}

impl Reply {
    pub fn nps(&self) -> f64 {
        let seconds = self.elapsed.as_secs_f64();
        if seconds <= 0.0 {
            0.0
        } else {
            self.nodes as f64 / seconds
        }
    }
}

/// Owner of the in-flight search, if any.
pub struct Worker {
    token: u64,
    cancel: Option<Arc<AtomicBool>>,
    receiver: Option<Receiver<Reply>>,
    started: Option<Instant>,
}

impl Default for Worker {
    fn default() -> Self {
        Self::new()
    }
}

impl Worker {
    pub fn new() -> Self {
        Self {
            token: 0,
            cancel: None,
            receiver: None,
            started: None,
        }
    }

    /// Current request token.
    pub fn token(&self) -> u64 {
        self.token
    }

    pub fn busy(&self) -> bool {
        self.receiver.is_some()
    }

    /// How long the current request has been running.
    pub fn elapsed(&self) -> Duration {
        self.started.map(|t| t.elapsed()).unwrap_or_default()
    }

    /// Cancel the current request and forget it.
    pub fn cancel(&mut self) {
        if let Some(flag) = self.cancel.take() {
            flag.store(true, Ordering::Relaxed);
        }
        self.receiver = None;
        self.started = None;
    }

    /// Start a search, cancelling any request already running.
    pub fn start(&mut self, request: Request) -> u64 {
        self.cancel();
        self.token = self.token.wrapping_add(1);
        let token = self.token;
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&cancel);
        let (sender, receiver) = mpsc::channel();
        let started = Instant::now();
        thread::Builder::new()
            .name("iago-search".to_string())
            .spawn(move || {
                let mut table = vec![None::<Entry>; request.table_slots];
                let mut pv = vec![0u8; u8::MAX as usize];
                let deadline = if request.time_limit.is_zero() {
                    None
                } else {
                    Some(Instant::now() + request.time_limit)
                };
                let limits = request.level.limits(request.seed);
                let out = search(request.position, limits, &mut table, &mut pv, || {
                    flag.load(Ordering::Relaxed)
                        || deadline.is_some_and(|limit| Instant::now() >= limit)
                });
                let reply = Reply {
                    token,
                    best: out.best,
                    score: out.score,
                    depth: out.depth,
                    nodes: out.nodes,
                    exact: out.exact,
                    interrupted: out.interrupted,
                    pv: pv[..out.pv_len].to_vec(),
                    elapsed: started.elapsed(),
                };
                // The receiver may be gone because the request was cancelled;
                // that is expected and not an error.
                let _ = sender.send(reply);
            })
            .expect("search thread");

        self.cancel = Some(cancel);
        self.receiver = Some(receiver);
        self.started = Some(started);
        token
    }

    /// Collect a finished reply, if one has arrived.
    ///
    /// The reply carries the token of the request that produced it, so a
    /// cancelled search whose thread finishes late can never be mistaken for the
    /// current one.
    pub fn poll(&mut self) -> Option<Reply> {
        let receiver = self.receiver.as_ref()?;
        match receiver.try_recv() {
            Ok(reply) => {
                self.receiver = None;
                self.cancel = None;
                self.started = None;
                Some(reply)
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                self.receiver = None;
                self.cancel = None;
                self.started = None;
                None
            }
        }
    }

    /// Block until the current request answers, for tests and headless use.
    pub fn wait(&mut self) -> Option<Reply> {
        let receiver = self.receiver.take()?;
        self.cancel = None;
        self.started = None;
        receiver.recv().ok()
    }
}
