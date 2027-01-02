// SPDX-License-Identifier: AGPL-3.0-only
#![doc = include_str!("../README.md")]

pub mod child;
mod system;

use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// The first bytes a helper writes. Whatever came before is not ours (a test harness, a security program).
const HELLO: &[u8; 8] = b"TABULA\x01\n";
const LONGEST_PREFACE: usize = 4096;
/// Windows counts processor time in steps of this size.
const TICK: Duration = Duration::from_millis(16);

/// What is started: this program itself, with an argument that `main` looks for before anything else.
#[derive(Clone, Debug)]
pub struct Program {
    pub path: PathBuf,
    pub arguments: Vec<OsString>,
}

/// For one whole answer.
#[derive(Clone, Copy, Debug)]
pub struct Limit {
    /// Processor time of the helper.
    pub work: Duration,
    /// By the clock, for one that waits for ever.
    pub clock: Duration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// A limit passed, also when the helper has ended since: who asks may not have had a turn for a while. One that still
    /// runs does so until it is dropped.
    Late,
    /// It ended by itself within its limits, or answers nonsense.
    Died,
}

/// Counts from the moment it was made.
#[derive(Clone, Copy)]
pub struct Budget {
    start: Instant,
    worked: Option<Duration>,
    limit: Limit,
}

/// Ends the helper from another thread, also while an answer is waited for.
#[derive(Clone)]
pub struct Killer(Arc<Mutex<Child>>);

impl Killer {
    fn child(&self) -> MutexGuard<'_, Child> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether there is still something to end.
    pub fn is_running(&self) -> bool {
        matches!(self.child().try_wait(), Ok(None))
    }

    pub fn kill(&self) {
        let mut child = self.child();
        // It may have gone already.
        let _ = child.kill();
        let _ = child.wait();
    }
}

pub struct Helper {
    child: Killer,
    requests: Option<Sender<Vec<u8>>>,
    answers: Receiver<Vec<u8>>,
    buffer: Vec<u8>,
    /// Ends the helper when this process ends, for whatever reason.
    _job: system::Job,
}

/// A frame: its length, a byte that says what it is, and the parts with their own lengths.
pub fn frame(kind: u8, parts: &[&[u8]]) -> Vec<u8> {
    let length = 1 + parts.iter().map(|part| part.len() + 4).sum::<usize>();
    let mut frame = Vec::with_capacity(length + 4);
    let number = |length: usize| u32::try_from(length).expect("below 4 GiB").to_le_bytes();
    frame.extend(number(length));
    frame.push(kind);
    for part in parts {
        frame.extend(number(part.len()));
        frame.extend(*part);
    }
    frame
}

/// The parts of a frame behind its first byte. `None`: it is damaged.
pub fn parts(mut rest: &[u8]) -> Option<Vec<&[u8]>> {
    let mut all = Vec::new();
    while !rest.is_empty() {
        let (length, tail) = rest.split_first_chunk::<4>()?;
        let (part, tail) = tail.split_at_checked(u32::from_le_bytes(*length) as usize)?;
        all.push(part);
        rest = tail;
    }
    Some(all)
}

impl Helper {
    /// `memory`: the most it may take, in bytes.
    pub fn start(program: &Program, memory: usize) -> io::Result<Self> {
        let mut command = Command::new(&program.path);
        command
            .args(&program.arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        system::without_window(&mut command);
        let mut child = command.spawn()?;
        // It waits for its first request, so it does nothing before the limits hold.
        let job = system::Job::around(&child, memory).inspect_err(|_| {
            let _ = child.kill();
            let _ = child.wait();
        })?;
        let mut input = child.stdin.take().expect("piped");
        let mut output = child.stdout.take().expect("piped");
        let (requests, queue) = channel::<Vec<u8>>();
        let (sender, answers) = channel();
        // Writing has a thread of its own: a hung helper stops reading, and a full pipe would hold the caller for ever.
        thread::spawn(move || {
            for frame in queue {
                let sent = input.write_all(&frame).and_then(|()| input.flush());
                if sent.is_err() {
                    break;
                }
            }
        });
        thread::spawn(move || {
            let mut chunk = vec![0; 64 << 10];
            loop {
                match output.read(&mut chunk) {
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                    Ok(count @ 1..) if sender.send(chunk[..count].to_vec()).is_ok() => {}
                    _ => break,
                }
            }
        });
        Ok(Helper {
            child: Killer(Arc::new(Mutex::new(child))),
            requests: Some(requests),
            answers,
            buffer: Vec::new(),
            _job: job,
        })
    }

    pub fn killer(&self) -> Killer {
        self.child.clone()
    }

    pub fn send(&self, frame: Vec<u8>) {
        // An error means that it is gone; the next answer says so.
        let _ = self.requests.as_ref().map(|queue| queue.send(frame));
    }

    pub fn budget(&self, limit: Limit) -> Budget {
        Budget {
            start: Instant::now(),
            worked: system::processor_time(&self.child.child()),
            limit,
        }
    }

    /// Waits for more bytes, as long as the budget lasts.
    fn receive(&mut self, budget: &Budget) -> Result<(), Fault> {
        let Budget {
            start,
            worked,
            limit,
        } = *budget;
        let end = start + limit.clock;
        let mut until = match worked {
            Some(_) => end.min(start + limit.work),
            None => end,
        };
        loop {
            let wait = until.saturating_duration_since(Instant::now());
            match self.answers.recv_timeout(wait) {
                Ok(bytes) => {
                    self.buffer.extend(bytes);
                    return Ok(());
                }
                Err(ended) => {
                    let now = Instant::now();
                    // Where the system does not tell the work, only the clock counts.
                    let used = worked.map_or(Duration::ZERO, |_| self.spent(budget));
                    if now >= end || used >= limit.work {
                        return Err(Fault::Late);
                    }
                    if ended == RecvTimeoutError::Disconnected {
                        return Err(Fault::Died);
                    }
                    until = end.min(now + (limit.work - used).max(TICK));
                }
            }
        }
    }

    /// Before the first request is answered: the helper has started and is ours.
    pub fn greet(&mut self, limit: Limit) -> Result<(), Fault> {
        let budget = self.budget(limit);
        loop {
            let found = self
                .buffer
                .windows(HELLO.len())
                .position(|bytes| bytes == HELLO);
            if let Some(at) = found {
                self.buffer.drain(..at + HELLO.len());
                return Ok(());
            }
            if self.buffer.len() > LONGEST_PREFACE {
                return Err(Fault::Died);
            }
            self.receive(&budget)?;
        }
    }

    /// Exactly `count` bytes. Several calls for one answer share one budget.
    pub fn take(&mut self, count: usize, budget: &Budget) -> Result<Vec<u8>, Fault> {
        while self.buffer.len() < count {
            self.receive(budget)?;
        }
        Ok(self.buffer.drain(..count).collect())
    }

    /// A whole answer of [`child::reply`], of at most `longest` bytes.
    pub fn reply(&mut self, longest: usize, limit: Limit) -> Result<Vec<u8>, Fault> {
        let budget = self.budget(limit);
        let length = self.take(4, &budget)?.try_into().expect("4 bytes");
        let length = u32::from_le_bytes(length) as usize;
        if length > longest {
            return Err(Fault::Died);
        }
        self.take(length, &budget)
    }

    /// Whether it has not ended by itself or from outside since the last answer.
    pub fn is_running(&self) -> bool {
        self.child.is_running()
    }

    /// How much of the work has been spent since the budget was made; time by the clock where the system does not say.
    pub fn spent(&self, budget: &Budget) -> Duration {
        let now = system::processor_time(&self.child.child());
        let worked = budget.worked.zip(now);
        worked.map_or(budget.start.elapsed(), |(from, to)| to.saturating_sub(from))
    }

    /// The most memory it ever had, in bytes. 0 where the system does not say.
    pub fn most_memory(&self) -> usize {
        system::most_memory(&self.child.child())
    }

    /// Closes its input and waits for it to go by itself. False: it did not, and is ended when it is dropped.
    pub fn close(mut self, patience: Duration) -> bool {
        self.requests = None;
        let end = Instant::now() + patience;
        loop {
            if !self.is_running() {
                return true;
            }
            if Instant::now() >= end {
                return false;
            }
            thread::sleep(Duration::from_millis(5));
        }
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        self.child.kill();
    }
}
