// SPDX-License-Identifier: AGPL-3.0-only
//! Decides which operations of a note may be used yet.

use std::collections::BTreeMap;

use crate::{MAX_OPERATION_BYTES, Note, NoteError};

/// `device → highest sequence number`, every lower number included.
pub type Seen = BTreeMap<String, u64>;

/// More devices than this in one map are refused.
pub const MAX_DEVICES: usize = 64;

/// One stored or received operation.
#[derive(Debug, Clone, Copy)]
pub struct Operation<'a> {
    pub device: &'a str,
    /// Counts up from 1 per device and note.
    pub seq: u64,
    /// Everything that was applied to the writer's live document when it closed this batch. The
    /// writer's own previous operation is implied by `seq`.
    pub seen: &'a Seen,
    pub bytes: &'a [u8],
}

/// A verified base for loading, and exactly which operations it contains.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub bytes: Vec<u8>,
    pub covers: Seen,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Held {
    seen: Seen,
    bytes: Vec<u8>,
}

/// A note plus the operations that are here but not usable yet.
///
/// Yjs does not record what a *deletion* depends on, and `yrs` integrates past a gap, so the bytes
/// alone cannot tell whether something is missing. The writers' `seen` maps can: an operation is
/// ready when its own predecessor and everything its writer had seen is ready. Only ready
/// operations reach [`Replica::note`], and only they may be given to an editor.
#[derive(Default)]
pub struct Replica {
    note: Note,
    covers: Seen,
    held: BTreeMap<String, BTreeMap<u64, Held>>,
}

impl Replica {
    /// Loads a stored note. Operations that the snapshot covers may be included; they are skipped.
    ///
    /// **Not for input from outside** (sync, import, any restore) until KI-7 to KI-10
    /// and KI-23 are closed, and never on the interface thread: an accepted update can still need
    /// gigabytes or minutes. See the README and ADR-0003.
    pub fn open<'a>(
        snapshot: Option<&Snapshot>,
        operations: impl IntoIterator<Item = Operation<'a>>,
    ) -> Result<Self, NoteError> {
        Self::open_with(Note::new(), snapshot, operations)
    }

    /// The same for a view that only reads, with the names of a newer app: see [`Note::load_to_read`].
    pub fn open_to_read<'a>(
        snapshot: Option<&Snapshot>,
        operations: impl IntoIterator<Item = Operation<'a>>,
    ) -> Result<Self, NoteError> {
        Self::open_with(Note::to_read(), snapshot, operations)
    }

    fn open_with<'a>(
        note: Note,
        snapshot: Option<&Snapshot>,
        operations: impl IntoIterator<Item = Operation<'a>>,
    ) -> Result<Self, NoteError> {
        let mut replica = Self {
            note,
            ..Self::default()
        };
        if let Some(snapshot) = snapshot {
            replica.note.apply([snapshot.bytes.as_slice()])?;
            replica.covers = snapshot.covers.clone();
        }
        replica.receive(operations)?;
        Ok(replica)
    }

    /// Takes operations in any order, repeated or not, and returns those that became ready, in the
    /// order an open editor must apply them. On an error nothing has changed.
    ///
    /// **Not for input from outside** (sync, import, any restore) until KI-7 to KI-10
    /// and KI-23 are closed, and never on the interface thread: an accepted update can still need
    /// gigabytes or minutes. See the README and ADR-0003.
    pub fn receive<'a>(
        &mut self,
        operations: impl IntoIterator<Item = Operation<'a>>,
    ) -> Result<Vec<(String, u64)>, NoteError> {
        let mut held = self.held.clone();
        for op in operations {
            // Its own previous operation is implied, so a list that names the writer is wrong (KI-18).
            if op.seq == 0 || op.seen.len() > MAX_DEVICES || op.seen.contains_key(op.device) {
                return Err(NoteError::Decode("operation header".to_owned()));
            }
            if op.bytes.len() > MAX_OPERATION_BYTES {
                return Err(NoteError::TooLarge(op.bytes.len()));
            }
            if op.seq <= self.covered(op.device) {
                continue;
            }
            let new = Held {
                seen: op.seen.clone(),
                bytes: op.bytes.to_vec(),
            };
            let slots = held.entry(op.device.to_owned()).or_default();
            if *slots.entry(op.seq).or_insert_with(|| new.clone()) != new {
                return Err(NoteError::Decode("one operation, two contents".to_owned()));
            }
        }

        let mut covers = self.covers.clone();
        let mut updates: Vec<Vec<u8>> = Vec::new();
        let ready = release(&mut held, &mut covers, &mut updates);
        if !updates.is_empty() {
            self.note.apply(updates.iter().map(Vec::as_slice))?;
        }
        self.covers = covers;
        self.held = held;
        Ok(ready)
    }

    /// Takes a snapshot into the loaded note: a predecessor that exists nowhere else, or a newer base. Returns the
    /// operations that waited and are now ready; an open editor must get the snapshot and these as one step. On an error
    /// nothing has changed.
    ///
    /// **Not for input from outside**, as [`Replica::receive`].
    pub fn merge_snapshot(&mut self, snapshot: &Snapshot) -> Result<Vec<(String, u64)>, NoteError> {
        let mut covers = self.covers.clone();
        for (device, seq) in &snapshot.covers {
            let own = covers.entry(device.clone()).or_default();
            *own = (*own).max(*seq);
        }
        let mut held = self.held.clone();
        for (device, slots) in &mut held {
            let covered = covers.get(device).copied().unwrap_or(0);
            slots.retain(|seq, _| *seq > covered);
        }
        let mut updates = vec![snapshot.bytes.clone()];
        let ready = release(&mut held, &mut covers, &mut updates);
        self.note.apply(updates.iter().map(Vec::as_slice))?;
        self.covers = covers;
        self.held = held;
        Ok(ready)
    }

    fn covered(&self, device: &str) -> u64 {
        self.covers.get(device).copied().unwrap_or(0)
    }

    /// The content of every ready operation.
    pub fn note(&self) -> &Note {
        &self.note
    }

    pub fn into_note(self) -> Note {
        self.note
    }

    /// What [`Replica::note`] contains.
    pub fn covers(&self) -> &Seen {
        &self.covers
    }

    /// How many operations are here but wait for one that is not.
    pub fn waiting(&self) -> usize {
        self.held.values().map(BTreeMap::len).sum()
    }

    /// False while an operation waits. An operation nobody here has heard of cannot be noticed.
    pub fn is_complete(&self) -> bool {
        self.held.is_empty()
    }

    /// Refused while anything waits. `covers` is closed by construction: whatever a covered
    /// operation had seen is covered too.
    pub fn snapshot(&self) -> Result<Snapshot, NoteError> {
        if !self.is_complete() {
            return Err(NoteError::Incomplete);
        }
        Ok(Snapshot {
            bytes: self.note.state().to_vec(),
            covers: self.covers.clone(),
        })
    }
}

/// Moves what is ready from `held` to `updates`, in an order in which it can be applied.
fn release(
    held: &mut BTreeMap<String, BTreeMap<u64, Held>>,
    covers: &mut Seen,
    updates: &mut Vec<Vec<u8>>,
) -> Vec<(String, u64)> {
    let mut ready: Vec<(String, u64)> = Vec::new();
    loop {
        let before = ready.len();
        for (device, slots) in held.iter_mut() {
            while let Some(entry) = slots.first_entry() {
                let has = |other: &str| covers.get(other).copied().unwrap_or(0);
                let seq = *entry.key();
                if seq != has(device) + 1 || entry.get().seen.iter().any(|(d, upto)| *upto > has(d))
                {
                    break;
                }
                updates.push(entry.remove().bytes);
                covers.insert(device.clone(), seq);
                ready.push((device.clone(), seq));
            }
        }
        if ready.len() == before {
            break;
        }
    }
    held.retain(|_, slots| !slots.is_empty());
    ready
}

/// What the next own operation of `device` has to list as seen (DATA_MODEL §3.6): everything the live document contains
/// from other devices (`covers`), minus everything that `device` has listed in its stored operations (`listed`). In
/// portions of [`MAX_DEVICES`]: all but the last go with empty operations of their own, put before the edit. Never empty:
/// without news there is one empty portion.
pub fn news<'a>(
    device: &str,
    covers: &Seen,
    listed: impl IntoIterator<Item = &'a Seen>,
) -> Vec<Seen> {
    let mut news = covers.clone();
    news.remove(device);
    for seen in listed {
        for (other, seq) in seen {
            if news.get(other).is_some_and(|has| has <= seq) {
                news.remove(other);
            }
        }
    }
    let mut portions = vec![Seen::new()];
    for (other, seq) in news {
        if portions.last().is_none_or(|last| last.len() == MAX_DEVICES) {
            portions.push(Seen::new());
        }
        if let Some(last) = portions.last_mut() {
            last.insert(other, seq);
        }
    }
    portions
}
