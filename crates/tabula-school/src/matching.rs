// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where the subjects of a school go when its grades, tasks and exams are synced into the student's own timetable. For each
//! of them, in this order:
//!
//! 1. the subject that the connection kept from the last time or the student chose, also a deleted one (it stays deleted), or
//!    the derived ID itself ("none of mine": a subject of its own). When rule 2 finds the stored items on another subject of
//!    the student, they move right after the student chose; otherwise the kept choice gives way, so two devices with
//!    different choices settle on where the items are instead of moving them back and forth;
//! 2. the subject that the stored items of it are on. Their derived IDs find them on a second device too, and keep the match
//!    when the student renames the subject or adds another of the same name;
//! 3. the subject that the sync made for it earlier, while it is live;
//! 4. the one live subject whose short name or name is the school's code ("Algebra (KX/ALG1)" too);
//! 5. the one live subject of the same name; case, accents, a trailing "(…)" and the short name do not matter;
//! 6. a subject of its own with the derived ID.
//!
//! Two candidates in 4 or 5 are no match. Every device with the same data comes to the same result.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use tabula_core::text_fold::{fold, is_blank};
use tabula_core::{Database, Exam, Grade, Id, Record, Subject, TaskItem, Timetable};

use crate::snapshot::{SchoolSnapshot, SchoolSubject};

/// School subject, by its ID at the school, and the subject that it goes to.
pub type Matches = BTreeMap<String, Id<Subject>>;

pub(crate) struct SubjectMatch {
    /// For every subject that either answer names.
    pub targets: Matches,
    /// The derived IDs of them: the subjects that the sync makes itself.
    pub derived: BTreeSet<Id<Subject>>,
    /// Where the items are of a school subject for which the student chose another one.
    pub moves_from: Matches,
    /// A live item of this connection, or a live subject that it made and this run would use, is in another live timetable.
    pub is_elsewhere: bool,
}

/// By ID; of two with the same the first counts.
pub(crate) fn by_id<'a, E: Record>(
    records: impl IntoIterator<Item = &'a E>,
) -> BTreeMap<Id<E>, &'a E> {
    let mut found = BTreeMap::new();
    for record in records {
        found.entry(record.id()).or_insert(record);
    }
    found
}

impl SubjectMatch {
    pub fn new(
        previous: Option<&SchoolSnapshot>,
        current: &SchoolSnapshot,
        database: &Database,
        timetable: Id<Timetable>,
        matches: &Matches,
        corrected: &BTreeSet<String>,
    ) -> Self {
        let snapshots: Vec<_> = [current].into_iter().chain(previous).collect();
        let mut names: BTreeMap<&str, &SchoolSubject> = BTreeMap::new();
        for subject in snapshots.iter().flat_map(|snapshot| &snapshot.subjects) {
            names.entry(&subject.external_id).or_insert(subject);
        }
        let live: BTreeSet<_> = live(&database.timetables).map(|item| item.id).collect();

        // Which stored item says which subject. Deleted ones too: they keep their subject.
        let mut externals: BTreeSet<&str> = names.keys().copied().collect();
        let mut votes: BTreeMap<&str, BTreeMap<Id<Subject>, usize>> = BTreeMap::new();
        let mut is_elsewhere = false;
        type Stored = (Option<Id<Subject>>, Option<Id<Timetable>>, bool);
        let grades = by_id(&database.grades);
        let tasks = by_id(&database.tasks);
        let exams = by_id(&database.exams);
        for snapshot in &snapshots {
            let mut found: Vec<(Option<&str>, Option<Stored>)> = Vec::new();
            for item in snapshot.grades.iter().flat_map(|part| &part.items) {
                let stored = grades.get(&current.id::<Grade>("grade", &item.external_id));
                let stored = stored.map(|grade| {
                    (
                        Some(grade.subject_id),
                        Some(grade.timetable_id),
                        grade.is_deleted(),
                    )
                });
                found.push((Some(&item.subject_id), stored));
            }
            for item in snapshot.tasks.iter().flat_map(|part| &part.items) {
                let stored = tasks.get(&current.id::<TaskItem>("task", &item.external_id));
                let stored =
                    stored.map(|task| (task.subject_id, task.timetable_id, task.is_deleted()));
                found.push((item.subject_id.as_deref(), stored));
            }
            for item in snapshot.exams.iter().flat_map(|part| &part.items) {
                let stored = exams.get(&current.id::<Exam>("exam", &item.external_id));
                let stored =
                    stored.map(|exam| (exam.subject_id, exam.timetable_id, exam.is_deleted()));
                found.push((item.subject_id.as_deref(), stored));
            }
            for (external, stored) in found {
                externals.extend(external);
                let Some((subject, own, is_deleted)) = stored else {
                    continue;
                };
                if own != Some(timetable) {
                    is_elsewhere |= !is_deleted && own.is_some_and(|own| live.contains(&own));
                } else if let (Some(external), Some(subject)) = (external, subject) {
                    *votes
                        .entry(external)
                        .or_default()
                        .entry(subject)
                        .or_default() += 1;
                }
            }
        }

        let made = |external: &str| current.id::<Subject>("subject", external);
        let derived: BTreeSet<_> = externals.iter().map(|external| made(external)).collect();
        let is_own = |subject: &&Subject| subject.timetable_id == timetable;
        let own = by_id(database.subjects.iter().filter(is_own));
        let users = database.subjects.iter().filter(is_own);
        let users = users.filter(|item| !item.is_deleted() && !derived.contains(&item.id));
        let users: Vec<_> = users.map(|subject| (subject.id, keys(subject))).collect();
        let only = |keys: BTreeSet<String>| {
            let mut fits = users.iter().filter(|(_, own)| !own.is_disjoint(&keys));
            let first = fits.next()?;
            fits.next().is_none().then_some(first.0)
        };

        let (mut targets, mut moves_from) = (Matches::new(), Matches::new());
        for external in externals {
            let made = made(external);
            let votes = votes.get(external).into_iter().flatten();
            let winner = votes
                .filter(|(id, _)| own.contains_key(id) && !derived.contains(id))
                .max_by_key(|(id, count)| (**count, Reverse(**id)))
                .map(|(id, _)| *id);
            let chosen = matches.get(external).copied();
            let chosen = chosen.filter(|id| *id == made || own.contains_key(id));
            let chosen = chosen.filter(|id| {
                winner.is_none_or(|winner| winner == *id) || corrected.contains(external)
            });
            if let (Some(chosen), Some(winner)) = (chosen, winner)
                && chosen != winner
            {
                moves_from.insert(external.to_owned(), winner);
            }
            let is_made = own.get(&made).is_some_and(|subject| !subject.is_deleted());
            let target = chosen
                .or(winner)
                .or(is_made.then_some(made))
                .or_else(|| only(code_keys(external)))
                .or_else(|| only(name_keys(names.get(external).copied())))
                .unwrap_or(made);
            targets.insert(external.to_owned(), target);
        }

        // One in another timetable that this run would not use does not count: it is deleted when nothing uses it.
        let used: BTreeSet<_> = targets.values().copied().collect();
        is_elsewhere |= database.subjects.iter().any(|subject| {
            used.contains(&subject.id)
                && derived.contains(&subject.id)
                && !subject.is_deleted()
                && subject.timetable_id != timetable
                && live.contains(&subject.timetable_id)
        });
        SubjectMatch {
            targets,
            derived,
            moves_from,
            is_elsewhere,
        }
    }
}

pub(crate) fn live<E: Record>(records: &[E]) -> impl Iterator<Item = &E> {
    records.iter().filter(|record| !record.is_deleted())
}

fn without_empty<const N: usize>(keys: [String; N]) -> BTreeSet<String> {
    keys.into_iter().filter(|key| !key.is_empty()).collect()
}

/// The name, the name without a trailing "(…)", the code in it, and the short name.
fn keys(subject: &Subject) -> BTreeSet<String> {
    let short = subject.short_name.as_deref().unwrap_or_default();
    let (stripped, bracket) = split_code(&subject.name);
    without_empty([fold(&subject.name), stripped, bracket, fold(short)])
}

/// "code:KX/ALG1" is "kx/alg1".
fn code_keys(external: &str) -> BTreeSet<String> {
    let code = external.strip_prefix("code:").unwrap_or_default();
    without_empty([fold(code)])
}

fn name_keys(subject: Option<&SchoolSubject>) -> BTreeSet<String> {
    let Some(subject) = subject else {
        return BTreeSet::new();
    };
    let short = subject.short_name.as_deref().unwrap_or_default();
    without_empty([
        fold(&subject.name),
        split_code(&subject.name).0,
        fold(short),
    ])
}

/// "Algebra 1 (KX/ALG1)" is "algebra 1" and "kx/alg1".
fn split_code(name: &str) -> (String, String) {
    let text = name.trim_matches(is_blank);
    let open = text.rfind('(').filter(|_| text.ends_with(')'));
    let Some(open) = open else {
        return (fold(text), String::new());
    };
    let name = if open > 0 { &text[..open] } else { text };
    (fold(name), fold(&text[open + 1..text.len() - 1]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_and_the_code_in_it() {
        for (name, stripped, code) in [
            ("Algebra 1 (KX/ALG1)", "algebra 1", "kx/alg1"),
            (" Šport ", "sport", ""),
            ("(KX)", "(kx)", "kx"),
            ("A (B) C", "a (b) c", ""),
            ("A ()", "a", ""),
        ] {
            assert_eq!(
                split_code(name),
                (stripped.to_owned(), code.to_owned()),
                "{name}"
            );
        }
        assert!(code_keys("code:").is_empty() && code_keys("KX").is_empty());
    }
}
