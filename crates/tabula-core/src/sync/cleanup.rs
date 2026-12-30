// SPDX-License-Identifier: MIT OR Apache-2.0
//! Clean-ups after a merge: records that one device added while another deleted what they belong to.
//!
//! They touch absences, grades and revision sessions, nothing else. Run them only on a complete state, never on a
//! half-received one.

use std::collections::BTreeSet;

use super::{HybridLogicalClock, StampError, delete};
use crate::model::{
    Absence, Database, Entity, EntityType, Grade, Id, LocalDate, Record, TaskItem, TaskKind, Uuid,
};

fn ids<E: Entity>(records: &[E], deleted: bool) -> BTreeSet<Id<E>> {
    records
        .iter()
        .filter(|record| record.is_deleted() == deleted)
        .map(Record::id)
        .collect()
}

fn live<E: Entity>(records: &[E], is_orphan: impl Fn(&E) -> bool) -> Vec<Id<E>> {
    let mut found: Vec<_> = records
        .iter()
        .filter(|record| !record.is_deleted() && is_orphan(record))
        .map(Record::id)
        .collect();
    found.sort();
    found
}

/// Live absences of deleted timetables, by ID.
pub fn orphaned_absences(database: &Database) -> Vec<Id<Absence>> {
    let deleted = &ids(&database.timetables, true) - &ids(&database.timetables, false);
    live(&database.absences, |absence| {
        deleted.contains(&absence.timetable_id)
    })
}

/// Live grades of deleted timetables or subjects, by ID.
pub fn orphaned_grades(database: &Database) -> Vec<Id<Grade>> {
    let (timetables, subjects) = (
        ids(&database.timetables, true),
        ids(&database.subjects, true),
    );
    live(&database.grades, |grade| {
        timetables.contains(&grade.timetable_id) || subjects.contains(&grade.subject_id)
    })
}

/// Open revision sessions whose exam is deleted, or finished and not later than `today`, by ID.
/// `today` is the date in the time zone of the settings, else of the device.
pub fn obsolete_study_sessions(database: &Database, today: LocalDate) -> Vec<Id<TaskItem>> {
    let is_over = |exam: &&crate::Exam| {
        exam.meta.is_deleted || exam.completed_at.is_some() && exam.date <= today
    };
    let over: BTreeSet<_> = database
        .exams
        .iter()
        .filter(is_over)
        .map(|exam| exam.id)
        .collect();
    live(&database.tasks, |task| {
        task.kind == TaskKind::Study
            && task.completed_at.is_none()
            && task.exam_id.is_some_and(|exam| over.contains(&exam))
    })
}

/// Deletes what the three functions above find, as ordinary local deletes that sync like any edit. Returns what was
/// deleted, in order. On an error nothing is changed, only the clock may have moved.
pub fn clean_up_after_merge(
    database: &mut Database,
    today: LocalDate,
    clock: &mut HybridLogicalClock,
    now_ms: i64,
) -> Result<Vec<(EntityType, Uuid)>, StampError> {
    fn tombstone<E: Entity>(
        records: &[E],
        targets: Vec<Id<E>>,
        clock: &mut HybridLogicalClock,
        now_ms: i64,
        done: &mut Vec<(EntityType, Uuid)>,
    ) -> Result<Vec<E>, StampError> {
        let mut records = records.to_vec();
        for id in targets {
            if let Some(record) = records.iter_mut().find(|record| record.id() == id) {
                *record = delete(record, clock, now_ms)?;
                done.push((E::TYPE, id.uuid()));
            }
        }
        Ok(records)
    }
    let mut done = Vec::new();
    let absences = tombstone(
        &database.absences,
        orphaned_absences(database),
        clock,
        now_ms,
        &mut done,
    )?;
    let grades = tombstone(
        &database.grades,
        orphaned_grades(database),
        clock,
        now_ms,
        &mut done,
    )?;
    let tasks = tombstone(
        &database.tasks,
        obsolete_study_sessions(database, today),
        clock,
        now_ms,
        &mut done,
    )?;
    (database.absences, database.grades, database.tasks) = (absences, grades, tasks);
    Ok(done)
}
