//! What the app side would be: starts the worker under OS limits, gives every request a deadline, kills and restarts.
#![allow(dead_code)] // the tests include this file and use a part of it
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

pub const WORKER_ARG: &str = "--spell-worker";
pub const MEMORY_CAP: usize = 300 << 20;
pub const LOAD_LIMIT: Duration = Duration::from_secs(10);
pub const WORD_LIMIT: Duration = Duration::from_millis(500);
pub const SUGGEST_LIMIT: Duration = Duration::from_secs(3);
pub const RESTARTS_PER_MINUTE: usize = 3;
/// A limit counts the worker's own processor time; by the clock it may take this many times as long.
pub const PATIENCE: u32 = 10;
/// Windows counts processor time in steps of this size.
const TICK: Duration = Duration::from_millis(16);
/// The worker never answered for this word: shown unmarked, not sent again.
pub const UNCHECKED: u8 = 3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fault {
    /// the time limit passed; the worker was killed
    Late,
    /// the worker ended by itself (crash, memory cap, damaged frame)
    Died,
}

/// What one answer may cost, counted from the moment it was asked for.
struct Budget {
    start: Instant,
    before: Duration,
    limit: Duration,
}

pub struct Worker {
    child: Child,
    requests: Option<Sender<Vec<u8>>>,
    replies: Receiver<Vec<u8>>,
    buffer: Vec<u8>,
    #[cfg(windows)]
    _job: win::Job,
}

fn ms(t: Duration) -> f64 {
    t.as_secs_f64() * 1e3
}

/// A request: the kind, then every part with its length in front.
pub fn request(kind: u8, parts: &[&[u8]]) -> Vec<u8> {
    let len = 1 + parts.iter().map(|p| p.len() + 4).sum::<usize>();
    let mut frame = Vec::with_capacity(len + 4);
    frame.extend((len as u32).to_le_bytes());
    frame.push(kind);
    for part in parts {
        frame.extend((part.len() as u32).to_le_bytes());
        frame.extend(*part);
    }
    frame
}

impl Worker {
    pub fn start(program: &PathBuf) -> std::io::Result<Self> {
        let mut command = Command::new(program);
        command.arg(WORKER_ARG).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000); // CREATE_NO_WINDOW
        let mut child = command.spawn()?;
        // The worker waits for its first request, so it does nothing before the limits hold.
        #[cfg(windows)]
        let _job = match win::Job::around(&child, MEMORY_CAP) {
            Ok(job) => job,
            Err(why) => {
                let _ = child.kill();
                return Err(why);
            }
        };
        let mut stdin = child.stdin.take().expect("piped");
        let mut stdout = child.stdout.take().expect("piped");
        let (requests, queue) = channel::<Vec<u8>>();
        let (answers, replies) = channel();
        // Writing has its own thread: a hung worker stops reading, and a full pipe would block the caller for ever.
        std::thread::spawn(move || {
            for frame in queue {
                if stdin.write_all(&frame).and_then(|()| stdin.flush()).is_err() {
                    break;
                }
            }
        });
        std::thread::spawn(move || {
            let mut chunk = vec![0; 64 << 10];
            while let Ok(n @ 1..) = stdout.read(&mut chunk) {
                if answers.send(chunk[..n].to_vec()).is_err() {
                    break;
                }
            }
        });
        Ok(Self {
            child,
            requests: Some(requests),
            replies,
            buffer: Vec::new(),
            #[cfg(windows)]
            _job,
        })
    }

    pub fn send(&self, kind: u8, parts: &[&[u8]]) {
        // an error means the worker is gone; the next read reports it
        let _ = self.requests.as_ref().expect("open").send(request(kind, parts));
    }

    fn budget(&self, limit: Duration) -> Budget {
        Budget { start: Instant::now(), before: self.processor_time(), limit }
    }

    /// Waits until `n` bytes are here. Several calls for one answer share one budget.
    fn take(&mut self, n: usize, budget: &Budget) -> Result<Vec<u8>, Fault> {
        let &Budget { start, before, limit } = budget;
        let mut end = start + limit;
        while self.buffer.len() < n {
            match self.replies.recv_timeout(end.saturating_duration_since(Instant::now())) {
                Ok(bytes) => self.buffer.extend(bytes),
                // On a busy computer a healthy worker waits for its turn: what counts is the time it really worked.
                Err(std::sync::mpsc::RecvTimeoutError::Timeout)
                    if start.elapsed() < limit * PATIENCE && self.processor_time() - before < limit =>
                {
                    end = Instant::now() + limit.saturating_sub(self.processor_time() - before).max(TICK);
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => return Err(Fault::Late),
                Err(_) => return Err(Fault::Died),
            }
        }
        Ok(self.buffer.drain(..n).collect())
    }

    pub fn reply(&mut self, limit: Duration) -> Result<Vec<u8>, Fault> {
        let budget = self.budget(limit);
        let len = u32::from_le_bytes(self.take(4, &budget)?.try_into().expect("4 bytes")) as usize;
        if len > crate::worker::MAX_FRAME {
            return Err(Fault::Died);
        }
        self.take(len, &budget)
    }

    pub fn id(&self) -> u32 {
        self.child.id()
    }

    pub fn has_ended(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(Some(_)))
    }

    /// Closes the worker's input and waits for it to go by itself.
    pub fn close(mut self) -> bool {
        self.requests = None;
        let end = Instant::now() + Duration::from_secs(2);
        while Instant::now() < end {
            if self.has_ended() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        false
    }

    #[cfg(windows)]
    fn processor_time(&self) -> Duration {
        win::processor_time(&self.child)
    }
    /// shortcut: no processor time elsewhere, so the limit counts by the clock with ten times the patience; macOS needs its own call
    #[cfg(not(windows))]
    fn processor_time(&self) -> Duration {
        Duration::ZERO
    }

    /// Resident now, resident at most, private now, private at most, in bytes.
    #[cfg(windows)]
    pub fn memory(&self) -> [usize; 4] {
        win::memory(&self.child)
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[derive(Debug, PartialEq)]
pub enum Load {
    /// microseconds inside the engine
    Ready(u32),
    Damaged(String),
}

/// One language: its files, its worker, the words that broke it.
pub struct Checker {
    program: PathBuf,
    aff: Vec<u8>,
    dic: Vec<u8>,
    worker: Option<Worker>,
    restarts: Vec<Instant>,
    pub allowed: usize,
    pub suggest_limit: Duration,
    /// leave out the engine's slow search for similar words
    pub edits_only: bool,
    /// checking them broke the worker: unmarked, not sent again
    bad: std::collections::HashSet<Vec<u8>>,
    /// only their suggestions did: "No suggestions" from now on, but checked and marked as before
    mute: std::collections::HashSet<Vec<u8>>,
    pub log: Vec<String>,
}

impl Checker {
    pub fn new(program: PathBuf, aff: Vec<u8>, dic: Vec<u8>) -> (Self, Load) {
        let mut checker = Self {
            program,
            aff,
            dic,
            worker: None,
            restarts: Vec::new(),
            allowed: RESTARTS_PER_MINUTE,
            suggest_limit: SUGGEST_LIMIT,
            edits_only: false,
            bad: Default::default(),
            mute: Default::default(),
            log: Vec::new(),
        };
        let load = checker.load();
        (checker, load)
    }

    fn load(&mut self) -> Load {
        self.worker = None; // ends the old one
        let mut worker = match Worker::start(&self.program) {
            Ok(worker) => worker,
            Err(why) => return Load::Damaged(format!("no worker: {why}")),
        };
        worker.send(b'L', &[&self.aff, &self.dic]);
        match worker.reply(LOAD_LIMIT).as_deref() {
            Ok([b'R', micros @ ..]) if micros.len() == 4 => {
                self.worker = Some(worker);
                Load::Ready(u32::from_le_bytes(micros.try_into().expect("4 bytes")))
            }
            Ok([_, why @ ..]) => Load::Damaged(String::from_utf8_lossy(why).into_owned()),
            Ok([]) => Load::Damaged("empty answer".into()),
            Err(fault) => Load::Damaged(format!("{fault:?} while loading")),
        }
    }

    pub fn worker(&mut self) -> Option<&mut Worker> {
        self.worker.as_mut()
    }

    fn fail(&mut self, word: &[u8], fault: Fault, after: Duration) {
        self.bad.insert(word.to_vec());
        self.worker = None;
        self.restarts.retain(|t| t.elapsed() < Duration::from_secs(60));
        let start = Instant::now();
        let outcome = if self.restarts.len() >= self.allowed {
            "paused".to_string()
        } else {
            self.restarts.push(start);
            format!("restarted {:?} in {:.0} ms", self.load(), ms(start.elapsed()))
        };
        self.log.push(format!("{fault:?} after {:.0} ms; {outcome}", ms(after)));
    }

    /// One state per word, always, whatever the worker does.
    pub fn check(&mut self, words: &[&[u8]]) -> Vec<u8> {
        let mut states = Vec::with_capacity(words.len());
        while states.len() < words.len() {
            let rest = &words[states.len()..];
            let run = rest.iter().position(|w| self.bad.contains(*w)).unwrap_or(rest.len());
            let Some(worker) = self.worker.as_mut() else {
                states.resize(words.len(), UNCHECKED);
                break;
            };
            if run == 0 {
                states.push(UNCHECKED);
                continue;
            }
            worker.send(b'C', &rest[..run]);
            let mut begun = Instant::now();
            let mut fault = worker.take(4, &worker.budget(WORD_LIMIT)).err();
            for _ in 0..run {
                if fault.is_some() {
                    break;
                }
                match worker.take(1, &worker.budget(WORD_LIMIT)) {
                    Ok(state) => states.push(state[0]),
                    Err(why) => fault = Some(why),
                }
                if fault.is_none() {
                    begun = Instant::now();
                }
            }
            if let Some(fault) = fault {
                let word = words[states.len()].to_vec();
                states.push(UNCHECKED);
                self.fail(&word, fault, begun.elapsed());
            }
        }
        states
    }

    /// `None`: a limit was passed or the word is known to be bad ("No suggestions").
    pub fn suggest(&mut self, word: &[u8]) -> Option<Vec<String>> {
        if self.bad.contains(word) || self.mute.contains(word) {
            return None;
        }
        let worker = self.worker.as_mut()?;
        let (start, before) = (Instant::now(), worker.processor_time());
        worker.send(if self.edits_only { b'E' } else { b'S' }, &[word]);
        match worker.reply(self.suggest_limit) {
            Ok(text) => Some(String::from_utf8_lossy(&text).split('\n').filter(|s| !s.is_empty()).map(String::from).collect()),
            Err(fault) => {
                // Not counted towards the pause: that would take the marks off every word.
                self.mute.insert(word.to_vec());
                let worked = self.worker.as_ref().map_or(Duration::ZERO, |w| w.processor_time().saturating_sub(before));
                let (after, again) = (start.elapsed(), Instant::now());
                let load = self.load();
                self.log.push(format!(
                    "{fault:?} after {:.0} ms, {:.0} of them at work; restarted {load:?} in {:.0} ms",
                    ms(after),
                    ms(worked),
                    ms(again.elapsed())
                ));
                None
            }
        }
    }
}

#[cfg(windows)]
pub mod win {
    use std::io::Error;
    use std::mem::{size_of, zeroed};
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use std::process::Child;
    use windows_sys::Win32::System::JobObjects::*;
    use windows_sys::Win32::System::ProcessStatus::*;

    /// Ends the worker when the driver ends, for whatever reason, and caps its memory.
    pub struct Job(#[allow(dead_code)] OwnedHandle);

    impl Job {
        pub fn around(child: &Child, memory: usize) -> Result<Self, Error> {
            unsafe {
                let raw = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if raw.is_null() {
                    return Err(Error::last_os_error());
                }
                let job = OwnedHandle::from_raw_handle(raw);
                let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = zeroed();
                limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
                    | JOB_OBJECT_LIMIT_PROCESS_MEMORY
                    | JOB_OBJECT_LIMIT_ACTIVE_PROCESS
                    | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
                limits.BasicLimitInformation.ActiveProcessLimit = 1;
                limits.ProcessMemoryLimit = memory;
                let size = size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32;
                if SetInformationJobObject(raw, JobObjectExtendedLimitInformation, (&raw const limits).cast(), size) == 0
                    || AssignProcessToJobObject(raw, child.as_raw_handle()) == 0
                {
                    return Err(Error::last_os_error());
                }
                Ok(Self(job))
            }
        }
    }

    pub fn memory(child: &Child) -> [usize; 4] {
        unsafe {
            let mut c: PROCESS_MEMORY_COUNTERS_EX = zeroed();
            let size = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
            K32GetProcessMemoryInfo(child.as_raw_handle(), (&raw mut c).cast(), size);
            [c.WorkingSetSize, c.PeakWorkingSetSize, c.PrivateUsage, c.PeakPagefileUsage]
        }
    }

    pub fn processor_time(child: &Child) -> std::time::Duration {
        unsafe {
            let (mut made, mut ended, mut kernel, mut user) = (zeroed(), zeroed(), zeroed(), zeroed());
            windows_sys::Win32::System::Threading::GetProcessTimes(child.as_raw_handle(), &mut made, &mut ended, &mut kernel, &mut user);
            let n = |t: windows_sys::Win32::Foundation::FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
            std::time::Duration::from_nanos((n(kernel) + n(user)) * 100)
        }
    }

    pub fn cycles(worker: &super::Worker) -> u64 {
        let mut n = 0;
        unsafe { windows_sys::Win32::System::WindowsProgramming::QueryProcessCycleTime(worker.child.as_raw_handle(), &mut n) };
        n
    }

    /// Idle time and all time of the processors so far.
    pub fn cpu_times() -> (u64, u64) {
        use windows_sys::Win32::System::Threading::GetSystemTimes;
        unsafe {
            let (mut idle, mut kernel, mut user) = (zeroed(), zeroed(), zeroed());
            GetSystemTimes(&mut idle, &mut kernel, &mut user);
            let n = |t: windows_sys::Win32::Foundation::FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
            (n(idle), n(kernel) + n(user)) // kernel time includes idle time
        }
    }
}
