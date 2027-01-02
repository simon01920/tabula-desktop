// SPDX-License-Identifier: MIT OR Apache-2.0
//! Writes the answer of a school into an edit, and takes a connection with its data out again. An edit that fails must not be
//! finished; the store drops it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use tabula_core::mutations::lessons::delete_lesson;
use tabula_core::mutations::timetables::{delete_timetable, next_sort_index, set_active_timetable};
use tabula_core::mutations::{EditError, Editing};
use tabula_core::text_fold::fold;
use tabula_core::{
    Database, EntityType, Exam, Grade, Id, Lesson, LessonValidity, LocalDate, LocalDateRange,
    OverrideChange, Record, ScheduleOverride, Subject, TaskItem, Timetable, Uuid,
};

use crate::matching::{Matches, live};
use crate::planner::{Answer, SchoolSyncError, SchoolSyncPlan, plan, plan_into};
use crate::snapshot::{Dated, SchoolPart, SchoolSnapshot};

/// Why nothing was synced.
#[derive(Clone, Debug, PartialEq)]
pub enum SyncError {
    /// By the rules of the sync; the student may be able to help.
    School(SchoolSyncError),
    /// By the rules of the planner, for example because the timetable is archived.
    Edit(EditError),
}

impl From<SchoolSyncError> for SyncError {
    fn from(error: SchoolSyncError) -> Self {
        SyncError::School(error)
    }
}

impl From<EditError> for SyncError {
    fn from(error: EditError) -> Self {
        SyncError::Edit(error)
    }
}

impl fmt::Display for SyncError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SyncError::School(error) => error.fmt(f),
            SyncError::Edit(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for SyncError {}

/// Stores a plan: records, then deletions. What the school removed keeps no text: it may name a student's results.
fn carry_out(edit: &mut Editing, plan: &SchoolSyncPlan) -> Result<(), EditError> {
    macro_rules! put_all {
        ($($records:ident),*) => {$(for record in &plan.$records { edit.put(record)?; })*};
    }
    put_all!(
        timetables,
        bell_schedules,
        subjects,
        lessons,
        overrides,
        grades,
        tasks,
        exams
    );
    for id in &plan.deleted_overrides {
        edit.delete(*id)?;
    }
    for id in &plan.deleted_lessons {
        delete_lesson(edit, *id)?;
    }
    for id in &plan.deleted_grades {
        if let Some(mut grade) = find(&edit.database().grades, *id) {
            grade.title.clear();
            grade.meta.is_deleted = true;
            edit.put(&grade)?;
        }
    }
    for id in &plan.deleted_tasks {
        if let Some(mut task) = find(&edit.database().tasks, *id) {
            task.title.clear();
            task.notes = None;
            task.meta.is_deleted = true;
            edit.put(&task)?;
        }
    }
    for id in &plan.deleted_exams {
        if let Some(mut exam) = find(&edit.database().exams, *id) {
            exam.title.clear();
            exam.notes = None;
            exam.topics.clear();
            exam.meta.is_deleted = true;
            edit.put(&exam)?;
        }
    }
    for id in &plan.deleted_subjects {
        edit.delete(*id)?;
    }
    Ok(())
}

fn find<E: Record>(records: &[E], id: Id<E>) -> Option<E> {
    records.iter().find(|record| record.id() == id).cloned()
}

/// Syncs an answer into the timetable of the connection. One that this makes becomes the active one.
///
/// `replacing`: it takes the place of this timetable. Grades, absences, tasks and exams of the old one move to the subjects of
/// the same name, see [`replace_impact`]; the rest goes with it. Take a backup first.
pub fn sync(
    edit: &mut Editing,
    answer: &Answer,
    replacing: Option<Id<Timetable>>,
) -> Result<(), SyncError> {
    let id = answer.current.timetable_id();
    let replacing = replacing.filter(|old| *old != id);
    let is_live =
        |database: &Database, id| live(&database.timetables).any(|timetable| timetable.id == id);
    if let Some(old) = replacing
        && !is_live(edit.database(), old)
    {
        let (entity, id) = (EntityType::Timetable, old.uuid());
        return Err(EditError::NotFound { entity, id }.into());
    }
    let mut plan = plan(answer, edit.database(), id)?;
    let is_new = !is_live(edit.database(), id);
    if let Some(timetable) = plan
        .timetables
        .iter_mut()
        .find(|item| item.id == id && is_new)
    {
        let old = replacing.and_then(|old| find(&edit.database().timetables, old));
        timetable.sort_index = match old {
            Some(old) => old.sort_index,
            None => next_sort_index(edit)?,
        };
    }
    carry_out(edit, &plan)?;
    if let Some(old) = replacing {
        move_records(edit, old, id)?;
        delete_timetable(edit, old)?;
    }
    if is_new || replacing.is_some() {
        set_active_timetable(edit, id)?;
    }
    Ok(())
}

/// Syncs grades, tasks and exams into the student's own timetable, see [`plan_into`]. Gives the plan, whose
/// `subject_matches` belong to the connection. `is_connecting`: the connection was just made.
pub fn sync_into(
    edit: &mut Editing,
    answer: &Answer,
    own: Id<Timetable>,
    matches: &Matches,
    corrected: &BTreeSet<String>,
    is_connecting: bool,
) -> Result<SchoolSyncPlan, SyncError> {
    let fresh = is_connecting.then(|| for_connecting(edit.database(), answer.current));
    let database = fresh.as_ref().unwrap_or(edit.database());
    let plan = plan_into(answer, database, own, matches, corrected)?;
    carry_out(edit, &plan)?;
    Ok(plan)
}

/// For another class of the same student: first the grades, tasks and exams of the old connection go as when the school
/// removes them, then the answer is synced. So the same grades are never there twice under new IDs. Only parts that the
/// answer has are taken away.
pub fn sync_retiring(
    edit: &mut Editing,
    answer: &Answer,
    old: &SchoolSnapshot,
    replacing: Option<Id<Timetable>>,
) -> Result<(), SyncError> {
    let current = answer.current;
    let emptied = SchoolSnapshot {
        grades: old
            .grades
            .as_ref()
            .and(current.grades.as_ref())
            .map(|_| nothing()),
        tasks: old
            .tasks
            .as_ref()
            .and(current.tasks.as_ref())
            .map(|_| nothing()),
        exams: old
            .exams
            .as_ref()
            .and(current.exams.as_ref())
            .map(|_| nothing()),
        ..old.clone()
    };
    let retired = Answer {
        previous: Some(old),
        current: &emptied,
        is_confirmed: true,
        today: answer.today,
    };
    match sync(edit, &retired, None) {
        // Nothing is left to take away.
        Ok(()) | Err(SyncError::School(SchoolSyncError::TimetableDeleted)) => {}
        Err(error) => return Err(error),
    }
    sync(edit, answer, replacing)
}

fn nothing<T>() -> SchoolPart<T> {
    SchoolPart {
        items: Vec::new(),
        range: None,
        dates: None,
    }
}

impl SchoolSnapshot {
    /// The same connection with nothing in the parts that it had. Applied with a confirmation it takes the data out; for a
    /// connection with a timetable of its own use [`delete_school_data`], which knows more lessons.
    pub fn emptied(&self) -> SchoolSnapshot {
        SchoolSnapshot {
            subjects: Vec::new(),
            timetable: None,
            changes: None,
            grades: self.grades.as_ref().map(|_| nothing()),
            tasks: self.tasks.as_ref().map(|_| nothing()),
            exams: self.exams.as_ref().map(|_| nothing()),
            ..self.clone()
        }
    }
}

/// Takes everything out that a school ever brought into the timetable of its connection, past weeks too. `previous` is its
/// last answer.
///
/// A lesson on which the student has something (a note, things to bring, a change of their own) ends yesterday, so that its
/// past stays; of the coming weeks nothing stays, their changes on it neither. Tasks and exams that the student touched,
/// absences, their own lessons and touched grades stay. A school's item is known by its derived ID.
pub fn delete_school_data(
    edit: &mut Editing,
    previous: &SchoolSnapshot,
    today: LocalDate,
) -> Result<(), SyncError> {
    let timetable = previous.timetable_id();
    let start = edit.database().clone();
    let lessons: Vec<_> = school_lessons(&start, timetable).collect();
    let kept = lessons
        .iter()
        .filter(|lesson| is_touched(lesson, &start) && days(lesson).start < today);
    let kept: BTreeSet<_> = kept.map(|lesson| lesson.id).collect();
    for lesson in lessons.iter().filter(|lesson| !kept.contains(&lesson.id)) {
        delete_lesson(edit, lesson.id)?;
    }
    for lesson in lessons
        .into_iter()
        .filter(|lesson| kept.contains(&lesson.id))
    {
        let days = days(lesson);
        if days.end >= today {
            let range = LocalDateRange {
                start: days.start,
                end: today.add_days(-1),
            };
            edit.put(&Lesson {
                validity: LessonValidity::Range { range },
                ..lesson.clone()
            })?;
        }
    }
    // Of the changes stay the student's in the past of a lesson that stays, and the school's that are part of such a past.
    let goes = |item: &ScheduleOverride| {
        let is_on_kept = names(&item.change).is_some_and(|lesson| kept.contains(&lesson));
        let is_past = item.date < today;
        match &item.change {
            OverrideChange::CancelDay { .. } if is_derived(item.id.uuid()) => {
                !is_past || kept.is_empty()
            }
            _ if is_derived(item.id.uuid()) => !(is_past && is_on_kept),
            _ => is_on_kept && !is_past,
        }
    };
    let changes = live(&edit.database().overrides);
    let gone = changes.filter(|item| item.timetable_id == timetable && goes(item));
    for id in gone.map(|item| item.id).collect::<Vec<_>>() {
        edit.delete(id)?;
    }
    let rest = Answer {
        previous: Some(previous),
        current: &previous.emptied(),
        is_confirmed: true,
        today: None,
    };
    sync(edit, &rest, None)
}

/// Whether an ID is a derived one (UUID version 8). Those of the student's own lessons and changes are random.
pub fn is_derived(id: Uuid) -> bool {
    id.as_bytes()[6] >> 4 == 8
}

fn school_lessons(database: &Database, timetable: Id<Timetable>) -> impl Iterator<Item = &Lesson> {
    live(&database.lessons)
        .filter(move |lesson| lesson.timetable_id == timetable && is_derived(lesson.id.uuid()))
}

fn names(change: &OverrideChange) -> Option<Id<Lesson>> {
    match change {
        OverrideChange::CancelLesson { lesson_id }
        | OverrideChange::ModifyLesson { lesson_id, .. } => Some(*lesson_id),
        _ => None,
    }
}

/// Whether something of the student is on a lesson of the school.
fn is_touched(lesson: &Lesson, database: &Database) -> bool {
    let has_note = lesson
        .notes
        .as_deref()
        .is_some_and(|notes| !notes.trim().is_empty());
    let mut changes = live(&database.overrides);
    has_note
        || !lesson.bring_list.is_empty()
        || changes.any(|item| !is_derived(item.id.uuid()) && names(&item.change) == Some(lesson.id))
}

/// Terms count as every day.
fn days(lesson: &Lesson) -> LocalDateRange {
    match &lesson.validity {
        LessonValidity::Range { range } => range.clone(),
        _ => LocalDateRange {
            start: LocalDate::MIN,
            end: LocalDate::MAX,
        },
    }
}

/// What to take as the last answer when `current` is connected and this device has none. `known`: what the reader of a
/// calendar recognised in the data.
///
/// After the data of a connection was deleted, no lesson of the school is left that is untouched or still runs. Then the
/// lessons count as new and all come back; what the student changed and kept counts as known and is not written over. Else
/// another device keeps the connection, and what was deleted by hand stays deleted: it is `known`.
pub fn previous_for_connecting(
    known: Option<SchoolSnapshot>,
    current: &SchoolSnapshot,
    database: &Database,
    today: LocalDate,
) -> Option<SchoolSnapshot> {
    let timetable = current.timetable_id();
    let is_there = live(&database.timetables).any(|item| item.id == timetable);
    let is_left = |lesson: &Lesson| !(is_touched(lesson, database) && days(lesson).end < today);
    if !is_there || school_lessons(database, timetable).any(is_left) {
        return known;
    }
    fn ids<E: Record>(records: &[E]) -> BTreeSet<Id<E>> {
        live(records).map(Record::id).collect()
    }
    fn keep<I: Dated, E: Record>(
        current: &SchoolSnapshot,
        kind: &str,
        part: &Option<SchoolPart<I>>,
        records: &[E],
    ) -> Option<SchoolPart<I>> {
        let ids = ids(records);
        let is_there = |item: &&I| ids.contains(&current.id::<E>(kind, item.external_id()));
        part.as_ref().map(|part| SchoolPart {
            items: part.items.iter().filter(is_there).cloned().collect(),
            range: part.range.clone(),
            dates: part.dates.clone(),
        })
    }
    let subjects = ids(&database.subjects);
    let is_subject =
        |external: &str| subjects.contains(&current.id::<Subject>("subject", external));
    let named = current
        .subjects
        .iter()
        .filter(|item| is_subject(&item.external_id));
    Some(SchoolSnapshot {
        timetable: None,
        subjects: named.cloned().collect(),
        changes: keep(current, "change", &current.changes, &database.overrides),
        grades: keep(current, "grade", &current.grades, &database.grades),
        tasks: keep(current, "task", &current.tasks, &database.tasks),
        exams: keep(current, "exam", &current.exams, &database.exams),
        ..current.clone()
    })
}

/// The same question for the student's own timetable. When no grade and no exam is left as the school has it, the deleted
/// ones and the deleted subjects of the sync count as not there, so all of them come back.
fn for_connecting(database: &Database, current: &SchoolSnapshot) -> Database {
    let subjects = current.subjects.iter();
    let made = subjects.map(|item| current.id::<Subject>("subject", &item.external_id));
    let made: BTreeSet<_> = made.collect();
    let mut grades = BTreeMap::new();
    for item in current.grades.iter().flat_map(|part| &part.items) {
        grades
            .entry(current.id::<Grade>("grade", &item.external_id))
            .or_insert(item);
    }
    let mut exams = BTreeMap::new();
    for item in current.exams.iter().flat_map(|part| &part.items) {
        exams
            .entry(current.id::<Exam>("exam", &item.external_id))
            .or_insert(item);
    }
    let is_left = live(&database.grades).any(|grade| {
        grades.get(&grade.id).is_some_and(|item| {
            let as_delivered = Grade {
                title: item.title.clone(),
                value_hundredths: item.value_hundredths,
                weight_hundredths: item.weight_hundredths,
                date: item.date,
                exam_id: None,
                extra: Default::default(),
                ..grade.clone()
            };
            as_delivered == *grade
        })
    }) || live(&database.exams).any(|exam| {
        exams.get(&exam.id).is_some_and(|item| {
            let as_delivered = Exam {
                id: exam.id,
                meta: exam.meta.clone(),
                timetable_id: exam.timetable_id,
                subject_id: exam.subject_id,
                title: item.title.clone(),
                kind: item.kind.clone(),
                date: item.date,
                start: None,
                end: None,
                room: None,
                building: None,
                topics: Vec::new(),
                notes: item.notes.clone(),
                reminder_override: None,
                completed_at: None,
                extra: Default::default(),
            };
            as_delivered == *exam
        })
    });
    let mut database = database.clone();
    if !is_left {
        database
            .subjects
            .retain(|item| !(item.is_deleted() && made.contains(&item.id)));
        database
            .grades
            .retain(|item| !(item.is_deleted() && grades.contains_key(&item.id)));
        database
            .exams
            .retain(|item| !(item.is_deleted() && exams.contains_key(&item.id)));
    }
    database
}

/// The subjects of the same name: case, accents and spaces around do not matter.
fn namesakes(database: &Database, old: Id<Timetable>, new: Id<Timetable>) -> Namesakes {
    let of =
        |timetable| live(&database.subjects).filter(move |item| item.timetable_id == timetable);
    let mut names = BTreeMap::new();
    for subject in of(new) {
        names.entry(fold(&subject.name)).or_insert(subject.id);
    }
    of(old)
        .filter_map(|subject| Some((subject.id, *names.get(&fold(&subject.name))?)))
        .collect()
}

type Namesakes = BTreeMap<Id<Subject>, Id<Subject>>;

/// Before a timetable is deleted because a synced one takes its place.
fn move_records(
    edit: &mut Editing,
    old: Id<Timetable>,
    new: Id<Timetable>,
) -> Result<(), EditError> {
    let database = edit.database().clone();
    let mapped = namesakes(&database, old, new);
    for grade in live(&database.grades).filter(|grade| grade.timetable_id == old) {
        if let Some(subject_id) = mapped.get(&grade.subject_id) {
            edit.put(&Grade {
                timetable_id: new,
                subject_id: *subject_id,
                ..grade.clone()
            })?;
        }
    }
    for absence in live(&database.absences).filter(|absence| absence.timetable_id == old) {
        if let Some(subject_id) = mapped.get(&absence.subject_id) {
            let mut absence = absence.clone();
            (absence.timetable_id, absence.subject_id) = (new, *subject_id);
            edit.put(&absence)?;
        }
    }
    let place = |timetable: Option<Id<Timetable>>| match timetable {
        Some(timetable) if timetable == old => Some(new),
        other => other,
    };
    let goes_to = |subject: Option<Id<Subject>>| {
        subject.map(|subject| *mapped.get(&subject).unwrap_or(&subject))
    };
    for task in live(&database.tasks) {
        let moved = TaskItem {
            timetable_id: place(task.timetable_id),
            subject_id: goes_to(task.subject_id),
            ..task.clone()
        };
        if moved != *task {
            edit.put(&moved)?;
        }
    }
    for exam in live(&database.exams) {
        let moved = Exam {
            timetable_id: place(exam.timetable_id),
            subject_id: goes_to(exam.subject_id),
            ..exam.clone()
        };
        if moved != *exam {
            edit.put(&moved)?;
        }
    }
    Ok(())
}

/// How many grades and absences are deleted when the timetable of `current` takes the place of `old`: those of subjects that
/// have no namesake at the school. For the question before it.
pub fn replace_impact(
    current: &SchoolSnapshot,
    old: Id<Timetable>,
    database: &Database,
) -> (usize, usize) {
    let names: BTreeSet<_> = current
        .subjects
        .iter()
        .map(|subject| fold(&subject.name))
        .collect();
    let lost = live(&database.subjects)
        .filter(|subject| subject.timetable_id == old && !names.contains(&fold(&subject.name)));
    let lost: BTreeSet<_> = lost.map(|subject| subject.id).collect();
    let goes = |timetable, subject| timetable == old && lost.contains(&subject);
    let grades = live(&database.grades);
    let absences = live(&database.absences);
    (
        grades
            .filter(|grade| goes(grade.timetable_id, grade.subject_id))
            .count(),
        absences
            .filter(|item| goes(item.timetable_id, item.subject_id))
            .count(),
    )
}
