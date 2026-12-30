// SPDX-License-Identifier: AGPL-3.0-only
//! The state machine of UPDATES §5.6: every transition and who may trigger it. It does no work itself: it answers with
//! the [`Work`] to be done, and is told the result.
//!
//! Invariants:
//! 1. A command in a state where it is not allowed changes nothing.
//! 2. `ready` and `scheduled` are only reached by a file that was verified (`downloaded`, or at the start).
//! 3. Each piece of work has a number (`run`). The result of one that was given up changes nothing.
//! 4. Nothing is downloaded unasked while `automatic` is off, on a metered connection, or for a version that is held.
//!    A retry counts as unasked, except that of a download the student asked for, and that one still waits for an
//!    unmetered connection. With `daily_check` off nothing at all happens unasked.
//! 5. A verified file stays installable when something newer cannot be fetched.

use semver::Version;

use super::manifest::{Manifest, Notes, notes_in};
use super::net::Transport;
use super::record::{Hidden, Known, Record};
use super::status::*;

pub const MINUTE: i64 = 60_000;
pub const HOUR: i64 = 60 * MINUTE;
pub const DAY: i64 = 24 * HOUR;
/// How long "Later" on an available update hides the line.
const HIDDEN: i64 = 3 * DAY;
/// How long a version whose file was refused is not tried by itself.
const HELD: i64 = 7 * DAY;
/// Before the first attempt to reach the network again. It doubles up to [`LONGEST_RETRY`].
const RETRY: i64 = 5 * MINUTE;
const LONGEST_RETRY: i64 = 4 * HOUR;
/// After failed checks by itself.
const BACKOFF: [i64; 3] = [HOUR, 4 * HOUR, DAY];
/// Larger files are never ours.
const LARGEST: u64 = 200 * 1024 * 1024;
/// Failed installations of one version before it is left to the student.
const FAILURES: u32 = 2;
/// For the interface to close what is open.
pub const PREPARE: i64 = 10_000;

/// A version that could be installed here.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub offer: UpdateOffer,
    pub version: Version,
    /// Signed; read again for the download and the installation.
    pub envelope: String,
    /// In all languages.
    pub notes: Notes,
}

impl Candidate {
    fn say_in(&mut self, languages: &[String]) {
        (self.offer.lines, self.offer.lines_language) = notes_in(&self.notes, languages);
    }
}

#[derive(Debug, PartialEq)]
pub enum Work {
    Check,
    Download(Candidate),
    /// Ask the interface; answered by `prepared` or `unanswered`.
    Prepare(UpdatePrepare),
    Install(Candidate, PrepareReason),
}

/// About this build and computer.
pub struct Facts {
    pub current: Version,
    /// The database version of this build or of the student's data, whichever is higher.
    pub schema: u32,
    /// In seconds. Older manifests are never news.
    pub built_at: i64,
    /// Whether the app may replace itself without asking for a password.
    pub is_writable: bool,
    pub languages: Vec<String>,
    pub transport: Transport,
}

pub struct Core {
    pub status: UpdateStatus,
    pub record: Record,
    pub current: Version,
    /// The number of the present work.
    pub run: u64,
    /// A check is on its way, also when the state does not show it.
    is_looking: bool,
    /// Where a check or a preparation returns to.
    before: (UpdateState, Option<UpdateProblem>),
    /// What `status.offer` shows.
    candidate: Option<Candidate>,
    /// The version whose verified file lies in the folder.
    stored: Option<Candidate>,
    /// Checks that failed in a row, and when the last one did.
    misses: usize,
    missed_at: i64,
    /// Added to the 24 hours, so that not everybody asks at the same time.
    delay: i64,
    /// Of the failed work: a download or a check, and whether it had started by itself.
    is_download: bool,
    was_quiet: bool,
    /// How often in a row the network was not there.
    retries: u32,
    /// Of the question to the interface.
    token: i64,
    reason: PrepareReason,
    is_answered: bool,
}

impl Core {
    pub fn new(current: Version, record: Record, state: UpdateState, delay: i64) -> Self {
        let mut core = Core {
            status: UpdateStatus::new(current.to_string(), state),
            record,
            current,
            run: 0,
            is_looking: false,
            before: (state, None),
            candidate: None,
            stored: None,
            misses: 0,
            missed_at: 0,
            delay,
            is_download: false,
            was_quiet: false,
            retries: 0,
            token: 0,
            reason: PrepareReason::Restart,
            is_answered: false,
        };
        core.show_record();
        core
    }

    /// What the student sees of the record.
    pub fn show_record(&mut self) {
        let (record, status) = (&self.record, &mut self.status);
        status.options = UpdateOptions {
            automatic: record.automatic && record.daily_check,
            daily_check: record.daily_check,
            channel: record.channel,
        };
        status.automatic_available = record.daily_check;
        status.current.channel = record.channel;
        status.last_checked_at = record.last_success;
        let newest = record.newest(record.channel);
        status.newest_manifest_at = newest.map(|seconds| seconds.saturating_mul(1000));
        let minimum = record.security_minimum.as_ref();
        status.security = minimum
            .filter(|minimum| self.current < **minimum)
            .map(|minimum| UpdateSecurity {
                minimum: minimum.to_string(),
                online_off: true,
            });
        status.updated_from.clone_from(&record.updated_from);
        status.updated_while_closed = record.updated_while_closed;
    }

    /// At the start: the version of the last run. `is_there`: its file is in the folder.
    pub fn restore(
        &mut self,
        manifest: Option<&Manifest>,
        facts: &Facts,
        is_there: bool,
        now: i64,
    ) {
        let current = self.current.clone();
        self.record.failures.retain(|version, _| *version > current);
        self.record
            .held
            .retain(|version, until| *version > current && *until > now);
        let Some(known) = self.record.known.clone() else {
            return;
        };
        let candidate = manifest.and_then(|manifest| self.candidate(manifest, facts));
        let Some(candidate) = candidate else {
            self.record.known = None;
            return;
        };
        if known.downloaded && !is_there {
            // Taken away, most likely by security software: not again and again.
            self.hold(&candidate.version, now);
            self.record.known = None;
        } else if known.downloaded {
            self.stored = Some(candidate);
            self.rest();
        } else {
            self.offer(candidate, now);
        }
    }

    #[cfg(test)]
    pub fn is_looking(&self) -> bool {
        self.is_looking
    }

    #[cfg(test)]
    pub fn candidate_shown(&self) -> Option<Candidate> {
        self.candidate.clone()
    }

    /// The version whose file must stay in the folder.
    pub fn stored_version(&self) -> Option<&Version> {
        self.stored.as_ref().map(|stored| &stored.version)
    }

    // What the student does.

    pub fn check(&mut self) -> Option<Work> {
        use UpdateState::*;
        matches!(self.status.state, Idle | Available | Failed | Manual).then(|| {
            self.retries = 0;
            self.look(true)
        })
    }

    pub fn download(&mut self) -> Option<Work> {
        use UpdateError::*;
        let again = |code| {
            matches!(
                code,
                Offline | Server | Clock | Download | Verification | DiskSpace
            )
        };
        let may = match self.status.state {
            UpdateState::Available => true,
            UpdateState::Failed => self
                .status
                .error
                .as_ref()
                .is_some_and(|error| again(error.code)),
            _ => false,
        };
        if !may {
            return None;
        }
        self.retries = 0;
        match self.candidate.clone() {
            Some(candidate) => Some(self.fetch(candidate, false)),
            // A check by hand failed: there is nothing to download yet.
            None => Some(self.look(true)),
        }
    }

    pub fn later(&mut self, now: i64) {
        match self.status.state {
            UpdateState::Ready => {
                if let Some(known) = &mut self.record.known {
                    known.scheduled = true;
                }
                self.status.state = UpdateState::Scheduled;
                self.status.error = None;
            }
            UpdateState::Available => {
                if let Some(candidate) = &self.candidate {
                    self.record.hidden = Some(Hidden {
                        version: candidate.version.clone(),
                        until: now + HIDDEN,
                    });
                    self.status.hidden = true;
                }
            }
            _ => {}
        }
    }

    /// "Restart to update"; for a security update also "Update now".
    pub fn restart(&mut self, now: i64) -> Option<Work> {
        match self.status.state {
            UpdateState::Ready | UpdateState::Scheduled => {
                self.prepare(PrepareReason::Restart, now)
            }
            UpdateState::Available | UpdateState::Failed => {
                let urgent = self
                    .candidate
                    .clone()
                    .filter(|found| found.offer.security)?;
                let work = self.fetch(urgent, false);
                self.status.then_restart = true;
                Some(work)
            }
            _ => None,
        }
    }

    pub fn seen(&mut self) {
        self.record.updated_from = None;
        self.record.updated_while_closed = false;
        self.show_record();
    }

    pub fn set_options(
        &mut self,
        options: &UpdateOptions,
        now: i64,
        is_metered: &dyn Fn() -> bool,
    ) -> Option<Work> {
        use UpdateState::*;
        if self.status.state == Preparing {
            return None;
        }
        // The switch shows "off" while the daily check is off; that must not overwrite the student's choice.
        if self.record.daily_check && options.daily_check {
            self.record.automatic = options.automatic;
        }
        self.record.daily_check = options.daily_check;
        let is_other_channel = self.record.channel != options.channel;
        self.record.channel = options.channel;
        self.show_record();
        if self.status.state == Disabled {
            return None;
        }

        if is_other_channel {
            // Whatever is on its way belongs to the old channel. What waits on disk stays until a manifest decides.
            self.give_up();
            self.rest();
            return self.record.daily_check.then(|| self.look(false));
        }
        if self.status.options.automatic {
            return self.fetch_unasked(now, is_metered);
        }
        let is_waiting = self.retry_at().is_some();
        if (self.status.state == Downloading && self.status.quiet)
            || (is_waiting && self.is_download && self.was_quiet)
        {
            self.give_up();
            if self.stored.is_some() {
                self.rest();
            } else if let Some(candidate) = self.candidate.clone() {
                self.offer(candidate, now);
            }
        } else if !self.record.daily_check
            && let Some(error) = &mut self.status.error
        {
            error.retry_at = None;
        }
        None
    }

    /// The interface has closed what was open, or has not.
    pub fn prepared(&mut self, token: i64, result: PreparedResult) -> Option<Work> {
        let is_asked = self.status.state == UpdateState::Preparing && !self.is_answered;
        if !is_asked || token != self.token {
            return None;
        }
        self.is_answered = true;
        match result {
            PreparedResult::Ready => {
                let stored = self.stored.clone()?;
                self.run += 1;
                return Some(Work::Install(stored, self.reason));
            }
            PreparedResult::Unsaved => self.back(Some(UpdateError::Unsaved)),
            PreparedResult::Cancelled => self.back(None),
        }
        None
    }

    // What Rust does.

    /// Once a minute, and after the start.
    pub fn tick(&mut self, now: i64, is_metered: &dyn Fn() -> bool) -> Option<Work> {
        use UpdateState::*;
        if matches!(
            self.status.state,
            Disabled | Checking | Downloading | Preparing
        ) || self.is_looking
        {
            return None;
        }
        let hidden = self.record.hidden.as_ref();
        if self.status.hidden && hidden.is_none_or(|hidden| hidden.until <= now) {
            self.status.hidden = false;
        }
        if self.record.daily_check && self.retry_at().is_some_and(|at| at <= now) {
            let Some(candidate) = self.candidate.clone().filter(|_| self.is_download) else {
                return Some(self.look(false));
            };
            if self.was_quiet {
                return self.choose(candidate, now, is_metered);
            }
            if !is_metered() {
                return Some(self.fetch(candidate, false));
            }
            // The student asked for it, but not at this price.
            self.offer(candidate, now);
            self.status.wait_reason = Some(WaitReason::Metered);
            return None;
        }
        if let Some(work) = self.fetch_unasked(now, is_metered) {
            return Some(work);
        }
        self.is_due(now).then(|| self.look(false))
    }

    /// When a failed check or download is tried again.
    fn retry_at(&self) -> Option<i64> {
        let error = self.status.error.as_ref();
        error
            .filter(|_| self.status.state == UpdateState::Failed)?
            .retry_at
    }

    fn next_retry(&mut self, now: i64) -> Option<i64> {
        let wait = (RETRY << self.retries.min(10)).min(LONGEST_RETRY);
        self.retries += 1;
        // With the daily check off, nothing is tried again by itself.
        self.record.daily_check.then_some(now + wait)
    }

    fn is_due(&self, now: i64) -> bool {
        let due = if self.misses > 0 {
            self.missed_at + BACKOFF[(self.misses - 1).min(BACKOFF.len() - 1)]
        } else {
            match self.record.last_success.max(self.record.last_empty) {
                // The clock was set back.
                Some(at) if at > now => now,
                Some(at) => at + DAY + self.delay,
                None => now,
            }
        };
        self.record.daily_check && due <= now
    }

    fn look(&mut self, by_hand: bool) -> Work {
        use UpdateState::*;
        self.run += 1;
        self.is_looking = true;
        self.status.checked_by_hand = by_hand;
        if !matches!(self.status.state, Ready | Scheduled) {
            self.before = (self.status.state, self.status.error.take());
            self.status.state = Checking;
        }
        Work::Check
    }

    /// The state a check began in.
    fn unlook(&mut self) {
        self.is_looking = false;
        if self.status.state == UpdateState::Checking {
            (self.status.state, self.status.error) = self.before.clone();
        }
    }

    /// A check found a manifest that may be believed.
    pub fn found(
        &mut self,
        run: u64,
        manifest: &Manifest,
        facts: &Facts,
        now: i64,
        is_metered: &dyn Fn() -> bool,
    ) -> Option<Work> {
        if run != self.run || !self.is_looking {
            return None;
        }
        self.unlook();
        self.misses = 0;
        self.retries = 0;
        self.record.last_success = Some(now);
        self.remember(manifest, facts);

        if self.withdraw(manifest, facts) {
            self.stored = None;
            self.nothing();
        }
        let candidate = self.candidate(manifest, facts).filter(|candidate| {
            let is_known = self
                .candidate
                .as_ref()
                .is_some_and(|known| known.version == candidate.version);
            let is_free = is_known || candidate.offer.security || self.status.checked_by_hand;
            is_free || self.stage() <= manifest.rollout
        });
        if let Some(stored) = &mut self.stored {
            match candidate {
                Some(candidate) if candidate.version > stored.version => {
                    return self.choose(candidate, now, is_metered);
                }
                // Copied from beta to stable, say.
                Some(candidate) if candidate.version == stored.version => *stored = candidate,
                _ => {}
            }
            self.rest();
            return None;
        }
        // Without a file for this system it still says that updating by hand is needed.
        if manifest.manual_only
            && manifest.version > self.current
            && manifest.is_after(facts.built_at)
        {
            return self.by_hand(candidate, ManualReason::Keys);
        }
        let Some(candidate) = candidate else {
            self.nothing();
            return None;
        };
        if !facts.is_writable {
            return self.by_hand(Some(candidate), ManualReason::NotWritable);
        }
        if self
            .record
            .failures
            .get(&candidate.version)
            .is_some_and(|count| *count >= FAILURES)
        {
            return self.by_hand(Some(candidate), ManualReason::RepeatedFailure);
        }
        self.choose(candidate, now, is_metered)
    }

    /// No manifest of this channel was ever published: nothing is newer, and that is no error. `last_checked_at` stays, as
    /// nothing signed was seen. An answer that anybody could give, so it counts only until a first manifest was seen.
    pub fn nothing_published(&mut self, run: u64, now: i64) {
        if run != self.run || !self.is_looking {
            return;
        }
        if self.has_manifest() {
            return self.missed(run, UpdateError::Server, now);
        }
        self.unlook();
        self.misses = 0;
        self.retries = 0;
        self.record.last_empty = Some(now);
        // What waits from a channel that the student has left is not in this one.
        self.stored
            .take_if(|stored| stored.offer.channel != self.record.channel);
        self.rest();
    }

    fn has_manifest(&self) -> bool {
        self.record.newest(self.record.channel).is_some()
    }

    /// The language of the interface, for the notes.
    pub fn say_in(&mut self, languages: &[String]) {
        for candidate in [&mut self.candidate, &mut self.stored]
            .into_iter()
            .flatten()
        {
            candidate.say_in(languages);
        }
        if let (Some(offer), Some(candidate)) = (&mut self.status.offer, &self.candidate) {
            offer.clone_from(&candidate.offer);
        }
    }

    /// A check did not lead to a manifest that may be believed.
    pub fn missed(&mut self, run: u64, code: UpdateError, now: i64) {
        if run != self.run || !self.is_looking {
            return;
        }
        self.unlook();
        self.misses += 1;
        self.missed_at = now;
        let is_offline = code == UpdateError::Offline;
        let retry_at = is_offline.then(|| self.next_retry(now)).flatten();
        let problem = UpdateProblem {
            retry_at,
            ..UpdateProblem::new(code)
        };
        if self.status.checked_by_hand {
            self.is_download = false;
            self.status.state = UpdateState::Failed;
            self.status.error = Some(problem);
        } else if code == UpdateError::Clock {
            self.status.error = Some(problem);
        } else if let Some(error) = &mut self.status.error
            && error.retry_at.is_some()
        {
            error.retry_at = retry_at;
        }
    }

    pub fn progress(&mut self, run: u64, done: i64) {
        if run == self.run
            && let Some(progress) = &mut self.status.progress
        {
            progress.done = done;
        }
    }

    /// The file of the present download is verified and in the folder.
    pub fn downloaded(&mut self, run: u64, now: i64) -> Option<Work> {
        if run != self.run || self.status.state != UpdateState::Downloading {
            return None;
        }
        self.retries = 0;
        let candidate = self.candidate.clone()?;
        self.record.known = Some(Known {
            envelope: candidate.envelope.clone(),
            downloaded: true,
            scheduled: false,
        });
        self.stored = Some(candidate);
        let is_urgent = self.status.then_restart;
        self.rest();
        is_urgent
            .then(|| self.prepare(PrepareReason::Restart, now))
            .flatten()
    }

    pub fn download_failed(&mut self, run: u64, mut problem: UpdateProblem, now: i64) {
        if run != self.run || self.status.state != UpdateState::Downloading {
            return;
        }
        self.is_download = true;
        self.was_quiet = self.status.quiet;
        if self.stored.is_some() {
            // The verified file still waits. The newer one is found again by the next check.
            self.hold_refused(&problem, now);
            self.rest();
            self.status.error = (!self.was_quiet).then_some(problem);
            return;
        }
        if problem.code == UpdateError::Offline {
            problem.retry_at = self.next_retry(now);
        }
        self.refuse(problem, now);
    }

    fn hold_refused(&mut self, problem: &UpdateProblem, now: i64) {
        let is_refused = matches!(
            problem.code,
            UpdateError::Verification | UpdateError::Blocked
        );
        if let Some(candidate) = self.candidate.clone().filter(|_| is_refused) {
            self.hold(&candidate.version, now);
            if self.stored.is_none() {
                self.record.known = None;
            }
        }
    }

    /// `failed`. A version whose file was refused is not tried by itself for a while.
    fn refuse(&mut self, problem: UpdateProblem, now: i64) {
        self.hold_refused(&problem, now);
        self.clear();
        self.status.state = UpdateState::Failed;
        self.status.error = Some(problem);
    }

    fn hold(&mut self, version: &Version, now: i64) {
        self.record.held.insert(version.clone(), now + HELD);
    }

    /// Restart, quit or the tray: asks the interface to close what is open.
    pub fn prepare(&mut self, reason: PrepareReason, now: i64) -> Option<Work> {
        use UpdateState::*;
        if !matches!(self.status.state, Ready | Scheduled) || self.stored.is_none() {
            return None;
        }
        self.run += 1;
        self.token += 1;
        self.is_looking = false;
        self.is_answered = false;
        self.reason = reason;
        self.before = (self.status.state, None);
        self.status.state = Preparing;
        self.status.error = None;
        Some(Work::Prepare(UpdatePrepare {
            token: self.token,
            reason,
            deadline: now + PREPARE,
        }))
    }

    /// No answer in time counts as "not ready".
    pub fn unanswered(&mut self, token: i64) {
        if self.status.state == UpdateState::Preparing && !self.is_answered && token == self.token {
            self.back(Some(UpdateError::Busy));
        }
    }

    fn back(&mut self, code: Option<UpdateError>) {
        self.run += 1;
        self.status.state = self.before.0;
        self.status.error = code.map(UpdateProblem::new);
    }

    /// The last look before the installation. `false`: the version was withdrawn and must not be installed.
    pub fn may_install(&mut self, run: u64, manifest: &Manifest, facts: &Facts, now: i64) -> bool {
        if run != self.run || self.status.state != UpdateState::Preparing {
            return false;
        }
        self.record.last_success = Some(now);
        self.remember(manifest, facts);
        if self.withdraw(manifest, facts) {
            self.stored = None;
            self.nothing();
            return false;
        }
        true
    }

    /// Before the installer took over. (Afterwards this program has ended.)
    pub fn install_failed(&mut self, run: u64, code: UpdateError, now: i64) {
        use UpdateError::*;
        if run != self.run || self.status.state != UpdateState::Preparing {
            return;
        }
        match code {
            Offline | Unsaved | Busy | Backup => return self.back(Some(code)),
            Installer => {
                let version = self.stored_version().cloned();
                if let Some(version) = version {
                    let count = self.record.failures.entry(version).or_default();
                    // From a file, so it may be anything.
                    *count = count.saturating_add(1);
                    if *count >= FAILURES {
                        let stored = self.stored.take();
                        self.record.known = None;
                        self.by_hand(stored, ManualReason::RepeatedFailure);
                        return;
                    }
                }
            }
            // The file is gone or is not the one that was downloaded.
            Verification | Blocked => self.stored = None,
            _ => {}
        }
        self.refuse(UpdateProblem::new(code), now);
    }

    // Steps of the above.

    /// The newest sequence, and what the newest manifest says about security.
    fn remember(&mut self, manifest: &Manifest, facts: &Facts) {
        self.record
            .remember(manifest.channel, &manifest.signer, manifest.sequence);
        self.record.retired.extend(manifest.replaces.clone());
        if manifest.is_after(facts.built_at) {
            self.record
                .security_minimum
                .clone_from(&manifest.security_minimum);
        }
        self.show_record();
    }

    /// Whether the version on disk must go: withdrawn, or of a channel the student has left and not in the new one.
    fn withdraw(&self, manifest: &Manifest, facts: &Facts) -> bool {
        let Some(stored) = self
            .stored
            .as_ref()
            .filter(|_| manifest.is_after(facts.built_at))
        else {
            return false;
        };
        let has_left =
            stored.offer.channel != manifest.channel && stored.version != manifest.version;
        has_left || manifest.withdrawn.contains(&stored.version)
    }

    /// What this manifest offers to this computer, apart from the stage.
    fn candidate(&self, manifest: &Manifest, facts: &Facts) -> Option<Candidate> {
        let (entry, bytes) = manifest.entry.as_ref()?;
        let is_safe = reqwest::Url::parse(&entry.url).is_ok_and(|url| facts.transport.allows(&url));
        let is_news = manifest.version > facts.current && manifest.is_after(facts.built_at);
        let is_right = manifest.database_schema >= facts.schema
            && (1..=LARGEST).contains(bytes)
            && !manifest.withdrawn.contains(&manifest.version);
        let minimum = manifest.security_minimum.as_ref();
        let (lines, lines_language) = notes_in(&manifest.notes, &facts.languages);
        (is_news && is_right && is_safe).then(|| Candidate {
            offer: UpdateOffer {
                version: manifest.version.to_string(),
                channel: manifest.channel,
                bytes: *bytes as i64,
                lines,
                lines_language,
                published_at: manifest.published_at,
                security: minimum.is_some_and(|minimum| {
                    facts.current < *minimum && manifest.version >= *minimum
                }),
            },
            version: manifest.version.clone(),
            envelope: manifest.envelope.clone(),
            notes: manifest.notes.clone(),
        })
    }

    fn stage(&self) -> u8 {
        self.record.stage.unwrap_or(100)
    }

    fn is_held(&self, version: &Version, now: i64) -> bool {
        self.record
            .held
            .get(version)
            .is_some_and(|until| *until > now)
    }

    /// Ends whatever is on its way.
    fn give_up(&mut self) {
        self.run += 1;
        self.unlook();
    }

    /// Everything that belongs to one state only.
    fn clear(&mut self) {
        let status = &mut self.status;
        status.progress = None;
        status.quiet = false;
        status.hidden = false;
        status.then_restart = false;
        status.wait_reason = None;
        status.error = None;
        status.manual_reason = None;
    }

    fn nothing(&mut self) {
        self.clear();
        self.candidate = None;
        self.record.known = None;
        self.status.offer = None;
        self.status.state = UpdateState::Idle;
    }

    /// `ready` or `scheduled` when a file waits, else nothing.
    fn rest(&mut self) {
        let Some(stored) = self.stored.clone() else {
            return self.nothing();
        };
        self.clear();
        let known = self.record.known.as_mut();
        let is_scheduled = known.is_some_and(|known| {
            known.envelope.clone_from(&stored.envelope);
            known.scheduled
        });
        self.show(stored);
        self.status.state = if is_scheduled {
            UpdateState::Scheduled
        } else {
            UpdateState::Ready
        };
    }

    fn show(&mut self, candidate: Candidate) {
        self.status.offer = Some(candidate.offer.clone());
        self.candidate = Some(candidate);
    }

    /// `available`. A file of an older version makes room.
    fn offer(&mut self, candidate: Candidate, now: i64) {
        self.clear();
        self.stored = None;
        self.record.known = Some(Known {
            envelope: candidate.envelope.clone(),
            downloaded: false,
            scheduled: false,
        });
        let hidden = self.record.hidden.as_ref();
        self.status.hidden =
            hidden.is_some_and(|hidden| hidden.version == candidate.version && hidden.until > now);
        self.show(candidate);
        self.status.state = UpdateState::Available;
        self.status.wait_reason = Some(WaitReason::AskFirst);
    }

    pub fn by_hand(&mut self, candidate: Option<Candidate>, reason: ManualReason) -> Option<Work> {
        self.clear();
        self.status.offer = candidate.as_ref().map(|candidate| candidate.offer.clone());
        self.candidate = candidate;
        self.status.state = UpdateState::Manual;
        self.status.manual_reason = Some(reason);
        None
    }

    fn choose(
        &mut self,
        candidate: Candidate,
        now: i64,
        is_metered: &dyn Fn() -> bool,
    ) -> Option<Work> {
        let may = self.status.options.automatic && !self.is_held(&candidate.version, now);
        if may && !is_metered() {
            return Some(self.fetch(candidate, true));
        }
        self.offer(candidate, now);
        if may {
            self.status.wait_reason = Some(WaitReason::Metered);
        }
        None
    }

    /// An available version, when nothing is in the way any more.
    fn fetch_unasked(&mut self, now: i64, is_metered: &dyn Fn() -> bool) -> Option<Work> {
        let is_available = self.status.state == UpdateState::Available;
        let candidate = self
            .candidate
            .clone()
            .filter(|_| is_available && self.status.options.automatic)?;
        self.choose(candidate, now, is_metered)
    }

    fn fetch(&mut self, candidate: Candidate, is_quiet: bool) -> Work {
        self.run += 1;
        self.clear();
        self.status.state = UpdateState::Downloading;
        self.status.quiet = is_quiet;
        self.status.progress = Some(UpdateProgress {
            done: 0,
            total: candidate.offer.bytes,
        });
        if self.stored.is_none() {
            self.record.known = Some(Known {
                envelope: candidate.envelope.clone(),
                downloaded: false,
                scheduled: false,
            });
        }
        self.show(candidate.clone());
        Work::Download(candidate)
    }
}

/// Shortcuts of the fake status.
impl Core {
    pub fn fake_found(
        &mut self,
        candidate: Candidate,
        now: i64,
        is_metered: &dyn Fn() -> bool,
    ) -> Option<Work> {
        self.choose(candidate, now, is_metered)
    }

    pub fn fake_checked(&mut self, run: u64, candidate: Candidate, now: i64) -> Option<Work> {
        if run != self.run || !self.is_looking {
            return None;
        }
        self.unlook();
        self.record.last_success = Some(now);
        self.show_record();
        self.choose(candidate, now, &|| false)
    }
}
