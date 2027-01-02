// SPDX-License-Identifier: MIT OR Apache-2.0
//! From what a school delivers and what is stored to changes: a merge of three sides, pure and deterministic
//! (docs/specs/SCHOOL_SYNC.md §7).
//!
//! - IDs come from source, scope, kind and the ID at the school, so every device and every refresh names an item alike.
//! - A field is written only when the school changed it since `previous`, or the record is new. What the student edited stays.
//! - A record is deleted only when it was in `previous`, is gone, and its part and its day were read. Subjects that something
//!   else uses, and tasks, exams and grades that the student touched, stay.
//! - What the student deleted stays deleted. Only an item that is new at the school comes back.
//! - Without `previous`: into a timetable that is missing or deleted everything is written; into a live one, which another
//!   device connected, only what is missing.
//! - Nothing before today changes.
//! - A change for one day that the student made wins over the school's on that lesson and day.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use tabula_core::credits::SubjectCredits;
use tabula_core::palette::classic;
use tabula_core::{
    BellSchedule, Database, DayKey, Density, EntityMeta, Exam, Grade, Hlc, Id, Lesson, LessonField,
    LessonOccurrence, LessonPatch, LessonSlot, LessonValidity, LocalDate, LocalDateRange,
    LocalTime, OneOffLesson, OverrideChange, Period, PeriodKind, Record, Rotation,
    ScheduleOverride, Subject, TaskDue, TaskItem, TaskPriority, TimeStructure, Timetable,
    TimetableView, WeekCycle, Weekday, closed_vocabulary,
};

use crate::matching::{Matches, SubjectMatch, by_id, live};
use crate::snapshot::{
    Dated, SchoolChange, SchoolChangeKind, SchoolExam, SchoolGrade, SchoolLesson, SchoolPart,
    SchoolSnapshot, SchoolSubject, SchoolTask, SchoolTimetable, SchoolWeekCycle,
};

closed_vocabulary! {
    /// Why an answer is not applied.
    SchoolSyncError {
        /// Less than half of the last lessons, grades, tasks or exams is left, or more than half of them is gone. The student
        /// has to confirm before data goes away.
        SuspiciousAnswer = "suspiciousAnswer",
        /// No lessons at all. Confirm to apply it anyway.
        NoLessons = "noLessons",
        /// The student deleted the timetable of this connection; nothing is brought back.
        TimetableDeleted = "timetableDeleted",
        /// The answer has a timetable or changes, so it cannot go into the student's own.
        OwnTimetable = "ownTimetable",
        /// Items of this connection are in another timetable; [`connected_timetable`] names it.
        ConnectedElsewhere = "connectedElsewhere",
    }
    /// What a sync counts.
    SchoolSyncKind {
        Subjects = "subjects", Lessons = "lessons", Changes = "changes", Grades = "grades", Tasks = "tasks",
        Exams = "exams",
    }
}

impl fmt::Display for SchoolSyncError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::error::Error for SchoolSyncError {}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SchoolSyncCount {
    pub added: usize,
    pub changed: usize,
    pub removed: usize,
}

/// Records to store, without clocks, and IDs to delete.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SchoolSyncPlan {
    pub timetables: Vec<Timetable>,
    pub bell_schedules: Vec<BellSchedule>,
    pub subjects: Vec<Subject>,
    pub lessons: Vec<Lesson>,
    pub overrides: Vec<ScheduleOverride>,
    pub grades: Vec<Grade>,
    pub tasks: Vec<TaskItem>,
    pub exams: Vec<Exam>,
    pub deleted_subjects: Vec<Id<Subject>>,
    pub deleted_lessons: Vec<Id<Lesson>>,
    pub deleted_overrides: Vec<Id<ScheduleOverride>>,
    pub deleted_grades: Vec<Id<Grade>>,
    pub deleted_tasks: Vec<Id<TaskItem>>,
    pub deleted_exams: Vec<Id<Exam>>,
    pub counts: BTreeMap<SchoolSyncKind, SchoolSyncCount>,
    /// Into the student's own timetable: keep it with the connection, and pass it the next time with the student's choices.
    pub subject_matches: Matches,
    /// School subjects for which no subject of the student was found. Each has one of its own; the student can choose another.
    pub unmatched_subjects: Vec<SchoolSubject>,
}

impl SchoolSyncPlan {
    /// Whether applying it would change nothing.
    pub fn is_empty(&self) -> bool {
        let nothing = SchoolSyncPlan {
            counts: self.counts.clone(),
            subject_matches: self.subject_matches.clone(),
            unmatched_subjects: self.unmatched_subjects.clone(),
            ..SchoolSyncPlan::default()
        };
        *self == nothing
    }
}

/// What a plan is made from, besides the data.
#[derive(Clone, Copy, Debug)]
pub struct Answer<'a> {
    /// The last answer applied on this device, as [`SchoolSnapshot::keeping_unread`] made it. One of another source or scope
    /// does not count.
    pub previous: Option<&'a SchoolSnapshot>,
    pub current: &'a SchoolSnapshot,
    /// The student has confirmed it: an answer that looks wrong is applied too.
    pub is_confirmed: bool,
    /// Lessons that the school removed and that took place already end the day before instead of being deleted. `None`
    /// deletes them.
    pub today: Option<LocalDate>,
}

impl<'a> Answer<'a> {
    fn previous(&self) -> Option<&'a SchoolSnapshot> {
        let same = |old: &&SchoolSnapshot| {
            old.source == self.current.source && old.scope == self.current.scope
        };
        self.previous.filter(same)
    }

    fn check(&self) -> Result<(), SchoolSyncError> {
        if self.is_confirmed {
            return Ok(());
        }
        check(self.previous(), self.current)
    }
}

/// The plan for a connection with a timetable of its own, [`SchoolSnapshot::timetable_id`].
pub fn plan(
    answer: &Answer,
    database: &Database,
    timetable: Id<Timetable>,
) -> Result<SchoolSyncPlan, SchoolSyncError> {
    answer.check()?;
    let previous = answer.previous();
    let stored = database.timetables.iter().find(|item| item.id == timetable);
    let mode = match (previous, stored) {
        (Some(_), Some(stored)) if stored.is_deleted() => {
            return Err(SchoolSyncError::TimetableDeleted);
        }
        (Some(_), _) => Mode::Refresh,
        (None, Some(stored)) if !stored.is_deleted() => Mode::Attach,
        (None, _) => Mode::Connect,
    };
    let mut run = Run::new(answer, database, timetable, mode);
    run.timetable_and_bells(stored);
    run.subjects();
    run.lessons();
    run.changes();
    run.grades();
    run.tasks();
    run.exams();
    run.unused_subjects();
    run.subject_credits();
    Ok(run.plan)
}

/// The plan for grades, tasks and exams of a school that publishes no timetable, **into the student's own** one. The
/// timetable is never written, and of the student's subjects only the credits. Each school subject goes to one of them (see
/// [`matching`](crate::matching)); one without a match gets a subject of its own.
///
/// `matches`: those of the last plan with the student's choices. `corrected`: the school subjects for which the student chose
/// just now; only in that run do their items move away from another subject of the student.
pub fn plan_into(
    answer: &Answer,
    database: &Database,
    own: Id<Timetable>,
    matches: &Matches,
    corrected: &BTreeSet<String>,
) -> Result<SchoolSyncPlan, SchoolSyncError> {
    let current = answer.current;
    if current.timetable.is_some() || current.changes.is_some() {
        return Err(SchoolSyncError::OwnTimetable);
    }
    if !live(&database.timetables).any(|timetable| timetable.id == own) {
        return Err(SchoolSyncError::TimetableDeleted);
    }
    answer.check()?;
    let previous = answer.previous();
    let database = without_dead_timetables(database);
    let find = |matches: &Matches, corrected: &BTreeSet<String>| {
        SubjectMatch::new(previous, current, &database, own, matches, corrected)
    };
    let found = find(matches, corrected);
    let is_removal = current.subjects.is_empty()
        && current
            .grades
            .as_ref()
            .is_none_or(|part| part.items.is_empty())
        && current
            .tasks
            .as_ref()
            .is_none_or(|part| part.items.is_empty())
        && current
            .exams
            .as_ref()
            .is_none_or(|part| part.items.is_empty());
    // shortcut: a connection stays in the timetable that its items are in, until there is a step that moves it.
    if found.is_elsewhere && !is_removal {
        return Err(SchoolSyncError::ConnectedElsewhere);
    }

    // Where the last answer went: the kept match; for a subject that was corrected just now where its items are, else what the
    // rules say without the choice.
    let before = (!corrected.is_empty()).then(|| {
        let kept = matches
            .iter()
            .filter(|(external, _)| !corrected.contains(*external));
        let kept = kept.map(|(external, id)| (external.clone(), *id)).collect();
        find(&kept, &BTreeSet::new())
    });
    let is_own = |id: &Id<Subject>| {
        let mut subjects = database.subjects.iter();
        subjects.any(|subject| subject.id == *id && subject.timetable_id == own)
    };
    let written = found.targets.iter().map(|(external, target)| {
        let before = || before.as_ref()?.targets.get(external);
        let went = if corrected.contains(external) {
            found.moves_from.get(external).or_else(before)
        } else {
            matches.get(external).filter(|id| is_own(id))
        };
        (external.clone(), *went.unwrap_or(target))
    });
    let written = written.collect();
    let added_as_new = corrected.iter().filter(|external| {
        let chosen = matches.get(*external);
        chosen.is_some() && chosen == found.targets.get(*external)
    });
    let added_as_new = added_as_new.cloned().collect();

    let mode = match previous {
        Some(_) => Mode::Refresh,
        None => Mode::Attach,
    };
    let mut run = Run::new(answer, &database, own, mode);
    run.is_removal = is_removal;
    run.written_targets = written;
    run.added_as_new = added_as_new;
    run.found = Some(found);
    run.own_subjects();
    run.grades();
    run.tasks();
    run.exams();
    run.unused_subjects();
    run.subject_credits();
    let Run {
        mut plan, found, ..
    } = run;
    let Some(found) = found else { return Ok(plan) };
    let mut kept = found.targets;
    kept.retain(|external, target| {
        !found.derived.contains(target) || matches.get(external) == Some(target)
    });
    plan.subject_matches = kept;
    Ok(plan)
}

/// What is left in a timetable that the student deleted is not there: the plan makes it again under the same IDs, which takes
/// it over.
fn without_dead_timetables(database: &Database) -> Cow<'_, Database> {
    let dead = database.timetables.iter().filter(|item| item.is_deleted());
    let dead: BTreeSet<_> = dead.map(|timetable| timetable.id).collect();
    if dead.is_empty() {
        return Cow::Borrowed(database);
    }
    let mut database = database.clone();
    let is_dead = |id: Option<Id<Timetable>>| id.is_some_and(|id| dead.contains(&id));
    database
        .subjects
        .retain(|item| !dead.contains(&item.timetable_id));
    database
        .grades
        .retain(|item| !dead.contains(&item.timetable_id));
    database.tasks.retain(|item| !is_dead(item.timetable_id));
    database.exams.retain(|item| !is_dead(item.timetable_id));
    Cow::Owned(database)
}

/// The live timetable with the most live items of this connection, then the one with the smallest ID.
pub fn connected_timetable(
    previous: Option<&SchoolSnapshot>,
    current: &SchoolSnapshot,
    database: &Database,
) -> Option<Id<Timetable>> {
    let snapshots: Vec<_> = [current].into_iter().chain(previous).collect();
    let (mut subjects, mut grades) = (BTreeSet::new(), BTreeSet::new());
    let (mut tasks, mut exams) = (BTreeSet::new(), BTreeSet::new());
    let subject = |external: &str| current.id::<Subject>("subject", external);
    for snapshot in snapshots {
        subjects.extend(
            snapshot
                .subjects
                .iter()
                .map(|item| subject(&item.external_id)),
        );
        for item in snapshot.grades.iter().flat_map(|part| &part.items) {
            subjects.insert(subject(&item.subject_id));
            grades.insert(current.id::<Grade>("grade", &item.external_id));
        }
        for item in snapshot.tasks.iter().flat_map(|part| &part.items) {
            subjects.extend(item.subject_id.as_deref().map(subject));
            tasks.insert(current.id::<TaskItem>("task", &item.external_id));
        }
        for item in snapshot.exams.iter().flat_map(|part| &part.items) {
            subjects.extend(item.subject_id.as_deref().map(subject));
            exams.insert(current.id::<Exam>("exam", &item.external_id));
        }
    }
    let subjects = live(&database.subjects).filter(|item| subjects.contains(&item.id));
    let grades = live(&database.grades).filter(|item| grades.contains(&item.id));
    let tasks = live(&database.tasks).filter(|item| tasks.contains(&item.id));
    let exams = live(&database.exams).filter(|item| exams.contains(&item.id));
    let places = subjects
        .map(|item| Some(item.timetable_id))
        .chain(grades.map(|item| Some(item.timetable_id)))
        .chain(tasks.map(|item| item.timetable_id))
        .chain(exams.map(|item| item.timetable_id));
    let mut counts: BTreeMap<Id<Timetable>, usize> = BTreeMap::new();
    for place in places.flatten() {
        *counts.entry(place).or_default() += 1;
    }
    let alive = |id: &Id<Timetable>| live(&database.timetables).any(|item| item.id == *id);
    let found = counts.into_iter().filter(|(id, _)| alive(id));
    found
        .max_by_key(|(id, count)| (*count, std::cmp::Reverse(*id)))
        .map(|(id, _)| id)
}

/// Refuses an answer in which a part that was read lost much of what it had: a new numbering, an empty page, a broken answer.
fn check(
    previous: Option<&SchoolSnapshot>,
    current: &SchoolSnapshot,
) -> Result<(), SchoolSyncError> {
    fn is_shrunk<I: Dated>(old: &[I], new: &[I], is_read: impl Fn(&I) -> bool) -> bool {
        let before: Vec<_> = old.iter().filter(|item| is_read(item)).collect();
        let now: BTreeSet<_> = new.iter().map(I::external_id).collect();
        let gone = before
            .iter()
            .filter(|item| !now.contains(item.external_id()));
        let left = new.iter().filter(|item| is_read(item)).count();
        !before.is_empty() && (left * 2 < before.len() || gone.count() * 2 > before.len())
    }
    /// A short list changes a lot by itself, so it counts only from `least` items on.
    fn is_part_shrunk<I: Dated>(
        old: Option<&SchoolPart<I>>,
        new: Option<&SchoolPart<I>>,
        least: usize,
    ) -> bool {
        let (Some(old), Some(new)) = (old, new) else {
            return false;
        };
        let is_read = |item: &I| item.day().is_none_or(|day| new.covers(day));
        old.items.len() >= least && is_shrunk(&old.items, &new.items, is_read)
    }

    if let Some(timetable) = &current.timetable {
        let old = previous.and_then(|old| old.timetable.as_ref());
        let old = old.map_or(&[][..], |old| &old.lessons);
        if timetable.lessons.is_empty() {
            return Err(if old.is_empty() {
                SchoolSyncError::NoLessons
            } else {
                SchoolSyncError::SuspiciousAnswer
            });
        }
        let is_read = |lesson: &SchoolLesson| match (&timetable.range, &lesson.validity) {
            (Some(window), Some(validity)) => validity.overlaps(window),
            _ => true,
        };
        if is_shrunk(old, &timetable.lessons, is_read) {
            return Err(SchoolSyncError::SuspiciousAnswer);
        }
    }
    let Some(previous) = previous else {
        return Ok(());
    };
    let is_shrunk = is_part_shrunk(previous.grades.as_ref(), current.grades.as_ref(), 3)
        || is_part_shrunk(previous.tasks.as_ref(), current.tasks.as_ref(), 5)
        || is_part_shrunk(previous.exams.as_ref(), current.exams.as_ref(), 5);
    match is_shrunk {
        true => Err(SchoolSyncError::SuspiciousAnswer),
        false => Ok(()),
    }
}

/// The one thing that a sync writes on the student's own subjects. Credits are filled while there are none, and follow the
/// school while they are what the sync wrote, `written`. Without a last answer the same number counts as the sync's. What the
/// student typed stays. `None` = no change.
fn next_credits(
    stored: Option<SubjectCredits>,
    written: Option<SubjectCredits>,
    school: Option<SubjectCredits>,
) -> Option<SubjectCredits> {
    let school = school.filter(|school| stored != Some(*school))?;
    let same_number = stored.is_some_and(|stored| stored.hundredths == school.hundredths);
    let is_ours = stored.is_none() || stored == written || written.is_none() && same_number;
    is_ours.then_some(school)
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    /// Into a timetable that is missing or deleted.
    Connect,
    /// Another device filled the timetable; only what is missing is made.
    Attach,
    Refresh,
}

const ALL_DAYS: LocalDateRange = LocalDateRange {
    start: LocalDate::MIN,
    end: LocalDate::MAX,
};

/// How the items of one kind become records.
struct Rules<'r, I, E: Record> {
    make: &'r dyn Fn(&I, usize) -> Option<E>,
    /// Writes the fields that the school changed; without an old item all of them.
    update: &'r dyn Fn(Option<&I>, &I, &mut E),
    /// Whether a record stays that the school removed.
    keep: &'r dyn Fn(&E, &I) -> bool,
    /// The record of an item; the second value: the item is new at the school.
    resolve: &'r dyn Fn(&str, bool) -> Id<E>,
    /// Takes a record into this timetable whose own was deleted.
    adopt: &'r dyn Fn(&mut E, &I) -> bool,
}

struct Merged<E> {
    upserts: Vec<E>,
    deletes: Vec<Id<E>>,
    count: SchoolSyncCount,
}

fn merge<I: Dated, E: Record>(
    mode: Mode,
    previous: &[I],
    current: Option<&SchoolPart<I>>,
    stored: &[E],
    rules: &Rules<I, E>,
) -> Merged<E> {
    let mut merged = Merged {
        upserts: Vec::new(),
        deletes: Vec::new(),
        count: SchoolSyncCount::default(),
    };
    let Some(current) = current else {
        return merged;
    };
    let stored = by_id(stored);
    let mut old: BTreeMap<&str, &I> = BTreeMap::new();
    for item in previous {
        old.entry(item.external_id()).or_insert(item);
    }
    let mut seen = BTreeSet::new();
    for (index, item) in current.items.iter().enumerate() {
        if !seen.insert(item.external_id()) {
            continue;
        }
        let before = old.get(item.external_id()).copied();
        let id = (rules.resolve)(item.external_id(), before.is_none());
        let Some(existing) = stored.get(&id).copied() else {
            if let Some(made) = (rules.make)(item, index) {
                merged.upserts.push(made);
                merged.count.added += 1;
            }
            continue;
        };
        let mut edited = existing.clone();
        let is_adopted = !existing.is_deleted() && (rules.adopt)(&mut edited, item);
        if mode == Mode::Attach {
            if is_adopted {
                merged.upserts.push(edited);
                merged.count.changed += 1;
            }
            continue;
        }
        (rules.update)(before, item, &mut edited);
        if existing.is_deleted() {
            // In the last answer and deleted since: somebody deleted it, and that stays.
            if before.is_none() {
                edited.meta_mut().is_deleted = false;
                merged.upserts.push(edited);
                merged.count.added += 1;
            }
        } else if edited != *existing {
            merged.upserts.push(edited);
            merged.count.changed += 1;
        }
    }
    for item in previous {
        let was_not_read = item.day().is_some_and(|day| !current.covers(day));
        if seen.contains(item.external_id()) || was_not_read {
            continue;
        }
        let id = (rules.resolve)(item.external_id(), false);
        let existing = stored.get(&id).filter(|existing| !existing.is_deleted());
        if existing.is_none_or(|existing| (rules.keep)(existing, item)) {
            continue;
        }
        seen.insert(item.external_id());
        merged.deletes.push(id);
        merged.count.removed += 1;
    }
    merged
}

fn part<T>(part: Option<&SchoolPart<T>>) -> &[T] {
    part.map_or(&[], |part| &part.items)
}

/// Everything there is, read on every day.
fn whole<T>(items: Vec<T>) -> SchoolPart<T> {
    SchoolPart {
        items,
        range: None,
        dates: None,
    }
}

/// Metadata of a record that is not stored yet; the clock comes when it is.
fn no_meta() -> EntityMeta {
    EntityMeta::created(Hlc::ZERO)
}

/// A lesson of a day, or the whole day.
type Spot = (LocalDate, Option<Id<Lesson>>);
type Lessons = BTreeMap<Id<Lesson>, Lesson>;

struct Run<'a> {
    previous: Option<&'a SchoolSnapshot>,
    current: &'a SchoolSnapshot,
    database: &'a Database,
    timetable: Id<Timetable>,
    today: Option<LocalDate>,
    mode: Mode,
    plan: SchoolSyncPlan,
    /// Subjects that left the school. They go at the end, when nothing uses them any more.
    leaving: Vec<Id<Subject>>,
    // Into the student's own timetable:
    /// Where each school subject goes.
    found: Option<SubjectMatch>,
    /// Nothing is left in the answer: the connection is removed with its data.
    is_removal: bool,
    /// Where each school subject went when the last answer was written.
    written_targets: Matches,
    /// The school subjects for which the student chose "Add as New" just now.
    added_as_new: BTreeSet<String>,
}

impl<'a> Run<'a> {
    fn new(
        answer: &Answer<'a>,
        database: &'a Database,
        timetable: Id<Timetable>,
        mode: Mode,
    ) -> Self {
        Run {
            previous: answer.previous(),
            current: answer.current,
            database,
            timetable,
            today: answer.today,
            mode,
            plan: SchoolSyncPlan::default(),
            leaving: Vec::new(),
            found: None,
            is_removal: false,
            written_targets: Matches::new(),
            added_as_new: BTreeSet::new(),
        }
    }

    fn id<E>(&self, kind: &str, external: &str) -> Id<E> {
        self.current.id(kind, external)
    }

    /// The subject that a school subject goes to.
    fn target(&self, external: &str) -> Id<Subject> {
        let found = self
            .found
            .as_ref()
            .and_then(|found| found.targets.get(external));
        found
            .copied()
            .unwrap_or_else(|| self.id("subject", external))
    }

    /// Whether an item moves to the subject that it goes to now: from one that the sync made, or from one that the student
    /// corrected away from. Never onto a deleted one. What the student moved one by one stays.
    fn moves(&self, stored: Option<Id<Subject>>, external: Option<&str>, live: &Live) -> bool {
        let (Some(found), Some(stored), Some(external)) = (&self.found, stored, external) else {
            return false;
        };
        let target = self.target(external);
        let leaves =
            found.derived.contains(&stored) || found.moves_from.get(external) == Some(&stored);
        leaves && stored != target && live.contains(&target)
    }

    /// The subjects that are live after the plan.
    fn live_subjects(&self) -> Live {
        let stored = live(&self.database.subjects);
        let all = stored.chain(live(&self.plan.subjects));
        all.map(|subject| subject.id).collect()
    }

    fn timetable_and_bells(&mut self, stored: Option<&Timetable>) {
        let read = self.current.timetable.as_ref();
        let old = self.previous.map(|previous| previous.timetable.as_ref());
        let structure = self.structure(read);
        match stored {
            None => {
                let places = live(&self.database.timetables).map(|item| item.sort_index);
                let last = places.max().unwrap_or(-1);
                self.plan.timetables.push(Timetable {
                    id: self.timetable,
                    meta: no_meta(),
                    name: self.current.name.clone(),
                    emoji: None,
                    enabled_days: read.map_or_else(
                        || Weekday::ALL[..5].iter().copied().collect(),
                        |read| read.days.clone(),
                    ),
                    rotation: rotation(read.and_then(|read| read.week_cycle.as_ref())),
                    rotation_week_start: Weekday::Monday,
                    time_structure: structure,
                    field_visibility: self.fields(),
                    default_view: TimetableView::Grid,
                    density: Density::Comfortable,
                    palette_pack_id: None,
                    // The one who applies the plan numbers it.
                    sort_index: last.saturating_add(1),
                    archived_at: None,
                    school_year: None,
                    school: None,
                    extra: Default::default(),
                });
            }
            Some(stored) if self.mode != Mode::Attach => {
                let mut edited = stored.clone();
                // Without a timetable in the answer, its days, cycle and times stay as they are.
                if let Some(read) = read {
                    let before = old.flatten();
                    if before.map(|old| &old.days) != Some(&read.days) {
                        edited.enabled_days = read.days.clone();
                    }
                    let cycle = before.and_then(|old| old.week_cycle.as_ref());
                    if old.is_none() || cycle != read.week_cycle.as_ref() {
                        edited.rotation = rotation(read.week_cycle.as_ref());
                    }
                    if old.is_none_or(|old| self.structure(old) != structure) {
                        edited.time_structure = structure;
                    }
                }
                if self.mode == Mode::Connect {
                    edited.meta.is_deleted = false;
                }
                if edited != *stored {
                    self.plan.timetables.push(edited);
                }
            }
            Some(_) => {}
        }

        let Some(read) = read.filter(|read| !read.periods.is_empty()) else {
            return;
        };
        let made = read.periods.iter().map(|period| Period {
            id: self.id("period", &period.external_id),
            label: period.label.clone(),
            start: period.start,
            end: period.end,
            kind: PeriodKind::Lesson,
        });
        let made: Vec<_> = made.collect();
        let id = self.bell_id();
        let Some(bell) = self
            .database
            .bell_schedules
            .iter()
            .find(|bell| bell.id == id)
        else {
            self.plan.bell_schedules.push(BellSchedule {
                id,
                meta: no_meta(),
                timetable_id: self.timetable,
                name: self.current.name.clone(),
                periods: made,
                extra: Default::default(),
            });
            return;
        };
        if self.mode == Mode::Attach {
            return;
        }
        let before = old.flatten();
        let mut edited = bell.clone();
        if before.map(|old| &old.periods) != Some(&read.periods) || self.mode == Mode::Connect {
            edited.periods = made;
        }
        if bell.is_deleted() && (edited != *bell || before.is_none()) {
            edited.meta.is_deleted = false;
        }
        if edited != *bell {
            self.plan.bell_schedules.push(edited);
        }
    }

    fn bell_id(&self) -> Id<BellSchedule> {
        self.id("bellSchedule", "main")
    }

    /// A bell schedule when there are periods, else free times with the most frequent length.
    fn structure(&self, timetable: Option<&SchoolTimetable>) -> TimeStructure {
        if timetable.is_some_and(|timetable| !timetable.periods.is_empty()) {
            return TimeStructure::BellSchedule {
                default_id: self.bell_id(),
                per_weekday: BTreeMap::new(),
            };
        }
        let mut lengths: BTreeMap<u16, usize> = BTreeMap::new();
        for lesson in timetable.iter().flat_map(|timetable| &timetable.lessons) {
            if let (Some(start), Some(end)) = (lesson.start, lesson.end)
                && start < end
            {
                *lengths
                    .entry(end.minute_of_day() - start.minute_of_day())
                    .or_default() += 1;
            }
        }
        // Of several the shortest.
        let usual = lengths.iter().rev().max_by_key(|(_, count)| **count);
        TimeStructure::FreeForm {
            default_duration_minutes: usual.map_or(45, |(minutes, _)| i64::from(*minutes)),
        }
    }

    fn fields(&self) -> BTreeSet<LessonField> {
        let lessons = self.current.timetable.as_ref();
        let lessons = lessons.map_or(&[][..], |timetable| &timetable.lessons);
        let mut fields = BTreeSet::from([LessonField::Room, LessonField::Teacher]);
        if lessons.iter().any(|lesson| lesson.building.is_some()) {
            fields.insert(LessonField::Building);
        }
        if lessons.iter().any(|lesson| lesson.lesson_type.is_some()) {
            fields.insert(LessonField::LessonType);
        }
        fields
    }

    fn subjects(&mut self) {
        let current = whole(self.current.subjects.clone());
        let previous = self.previous.map_or(&[][..], |previous| &previous.subjects);
        let rules = Rules {
            make: &|item: &SchoolSubject, index| Some(self.made_subject(item, index as i64)),
            update: &|old: Option<&SchoolSubject>, new: &SchoolSubject, subject: &mut Subject| {
                if old.map(|old| &old.name) != Some(&new.name) {
                    subject.name.clone_from(&new.name);
                }
                if old.map(|old| &old.short_name) != Some(&new.short_name) {
                    subject.short_name.clone_from(&new.short_name);
                }
            },
            keep: &|_, _| false,
            resolve: &|external, _| self.id("subject", external),
            adopt: &|_, _| false,
        };
        let merged = merge(
            self.mode,
            previous,
            Some(&current),
            &self.database.subjects,
            &rules,
        );
        self.plan
            .counts
            .insert(SchoolSyncKind::Subjects, merged.count);
        self.plan.subjects = merged.upserts;
        self.leaving = merged.deletes;
    }

    fn made_subject(&self, item: &SchoolSubject, place: i64) -> Subject {
        let (color, color_name) = classic(place);
        Subject {
            id: self.id("subject", &item.external_id),
            meta: no_meta(),
            timetable_id: self.timetable,
            name: item.name.clone(),
            short_name: item.short_name.clone(),
            color,
            color_name: Some(color_name),
            symbol: None,
            default_room: None,
            default_building: None,
            default_teacher: None,
            notes: None,
            sort_index: Some(place),
            absence_allowances: None,
            credits_hundredths: None,
            credits_earned: None,
            continues_subject_id: None,
            extra: Default::default(),
        }
    }

    /// Into the student's own timetable: a subject of its own for each school subject in use that goes to none of the
    /// student's. Those that the sync made earlier and that are no longer needed leave. The student's are neither written nor
    /// deleted.
    fn own_subjects(&mut self) {
        let Some(found) = &self.found else { return };
        let stored = by_id(&self.database.subjects);
        let of = |external: &str| stored.get(&self.id("subject", external)).copied();
        let grades = part(self.current.grades.as_ref())
            .iter()
            .filter_map(Dated::subject);
        let tasks = part(self.current.tasks.as_ref())
            .iter()
            .filter_map(Dated::subject);
        let exams = part(self.current.exams.as_ref())
            .iter()
            .filter_map(Dated::subject);
        // One with credits is in use too: the total needs it. One that the sync made stays while the school lists it.
        let listed = self.current.subjects.iter().filter(|item| {
            let credits = item.credits.map(|credits| credits.hundredths);
            credits.is_some_and(|credits| SubjectCredits::RANGE.contains(&credits))
                || of(&item.external_id).is_some_and(|subject| !subject.is_deleted())
        });
        let listed = listed.map(|item| &*item.external_id);
        let used: BTreeSet<_> = grades.chain(tasks).chain(exams).chain(listed).collect();
        let mut old: BTreeMap<&str, &SchoolSubject> = BTreeMap::new();
        for item in self.previous.iter().flat_map(|previous| &previous.subjects) {
            old.entry(&item.external_id).or_insert(item);
        }

        let places = live(&self.database.subjects);
        let places = places.filter(|subject| subject.timetable_id == self.timetable);
        let last = places.filter_map(|subject| subject.sort_index).max();
        let mut place = last.unwrap_or(-1).saturating_add(1);
        let (mut subjects, mut unmatched) = (Vec::new(), Vec::new());
        let mut count = SchoolSyncCount::default();
        let mut seen = BTreeSet::new();
        for item in &self.current.subjects {
            let external = &*item.external_id;
            let id = self.id("subject", external);
            let is_new = used.contains(external) && seen.insert(external);
            if !is_new || found.targets.get(external) != Some(&id) {
                continue;
            }
            let Some(stored) = of(external) else {
                unmatched.push(item.clone());
                subjects.push(self.made_subject(item, place));
                place = place.saturating_add(1);
                count.added += 1;
                continue;
            };
            // A deleted one stays deleted, with its grades, and is not asked about, unless it was chosen just now.
            let revives = stored.is_deleted() && self.added_as_new.contains(external);
            if stored.is_deleted() && !revives {
                continue;
            }
            unmatched.push(item.clone());
            if self.mode == Mode::Attach && !revives {
                continue;
            }
            let mut edited = stored.clone();
            edited.meta.is_deleted = false;
            if let Some(before) = old.get(external) {
                if before.name != item.name {
                    edited.name.clone_from(&item.name);
                }
                if before.short_name != item.short_name {
                    edited.short_name.clone_from(&item.short_name);
                }
            }
            if edited != *stored {
                subjects.push(edited);
                count.changed += 1;
            }
        }
        let kept = unmatched
            .iter()
            .map(|item| self.id("subject", &item.external_id));
        let kept: BTreeSet<Id<Subject>> = kept.collect();
        // Wherever they are: one that nothing uses goes.
        let leaving = found.derived.iter().copied().filter(|id| {
            !kept.contains(id) && stored.get(id).is_some_and(|subject| !subject.is_deleted())
        });
        let leaving: Vec<_> = leaving.collect();
        count.removed = leaving.len();
        self.leaving = leaving;
        self.plan.subjects = subjects;
        self.plan.unmatched_subjects = unmatched;
        self.plan.counts.insert(SchoolSyncKind::Subjects, count);
    }

    /// A slot in a period or at own times: exactly one of the two.
    fn slot(
        &self,
        period: Option<&str>,
        span: Option<i64>,
        start: Option<LocalTime>,
        end: Option<LocalTime>,
    ) -> Option<LessonSlot> {
        match (period, start, end) {
            (Some(period), None, None) => Some(LessonSlot::Period {
                period_id: self.id("period", period),
                span: span.unwrap_or(1).max(1),
            }),
            (None, Some(start), Some(end)) if start < end => Some(LessonSlot::Time { start, end }),
            _ => None,
        }
    }

    fn lesson_slot(&self, lesson: &SchoolLesson) -> Option<LessonSlot> {
        let period = lesson.period_id.as_deref();
        self.slot(period, Some(lesson.span), lesson.start, lesson.end)
    }

    /// Days before this are never removed or shortened by a refresh: today, else the start of a feed's window.
    fn border(&self) -> Option<LocalDate> {
        let window = self.current.timetable.as_ref();
        let window = window.and_then(|timetable| timetable.range.as_ref());
        self.today.or(window.map(|range| range.start))
    }

    /// The same, for what only a refresh leaves alone.
    fn refresh_border(&self) -> Option<LocalDate> {
        self.border().filter(|_| self.mode == Mode::Refresh)
    }

    /// The new dates of a lesson. The days before the border stay as they were stored, those from it on follow the school.
    ///
    /// shortcut: a lesson has one range, so when the school starts later than today both parts are joined, and the weeks in
    /// between show the lesson; upgrade to a second record for the past when a school is seen doing it.
    fn keeping_past(
        &self,
        stored: &LessonValidity,
        new: Option<&LocalDateRange>,
    ) -> LessonValidity {
        let made = validity(new.cloned());
        let (Some(border), Some(had)) = (self.border(), range_of(stored)) else {
            return made;
        };
        let now = new.cloned().unwrap_or(ALL_DAYS);
        let past = (had.start < border).then_some(had.start);
        let past_end = had.end.min(border.add_days(-1));
        let future = (now.end >= border).then_some(now.start.max(border));
        let range = match (past, future) {
            (Some(start), Some(_)) => LocalDateRange {
                start,
                end: now.end,
            },
            (Some(start), None) => LocalDateRange {
                start,
                end: past_end,
            },
            (None, Some(start)) => LocalDateRange {
                start,
                end: now.end,
            },
            (None, None) => return made,
        };
        validity(Some(range).filter(|range| *range != ALL_DAYS))
    }

    /// The dates of a lesson that a refresh makes: from today on, or it would stand beside the one that covers the days before.
    /// `None` when it lies before today.
    fn refreshed_validity(&self, new: Option<&LocalDateRange>) -> Option<LessonValidity> {
        let Some(border) = self.refresh_border() else {
            return Some(validity(new.cloned()));
        };
        let range = new.cloned().unwrap_or(ALL_DAYS);
        (range.end >= border).then(|| {
            validity(Some(LocalDateRange {
                start: range.start.max(border),
                end: range.end,
            }))
        })
    }

    /// The record of a lesson. One that ended in the past and that the school brings back is a new generation, "…|again", so
    /// its past days stay as they were.
    fn lesson_id(
        &self,
        external: &str,
        revives: bool,
        known: &Lessons,
        is_forced: bool,
    ) -> Id<Lesson> {
        let mut key = external.to_owned();
        let mut id = self.id("lesson", &key);
        while let Some(stored) = known.get(&id) {
            key.push_str("|again");
            let next = self.id("lesson", &key);
            if known.contains_key(&next) {
                id = next;
                continue;
            }
            let has_ended = || {
                let border = self.refresh_border();
                let range = match &stored.validity {
                    LessonValidity::Range { range } => Some(range),
                    _ => None,
                };
                let ended = border.zip(range);
                ended.is_some_and(|(border, range)| range.end < border)
            };
            if is_forced || revives && has_ended() {
                return next;
            }
            break;
        }
        id
    }

    /// The stored lessons with the planned ones in their place.
    fn known_lessons(&self) -> Lessons {
        let stored = by_id(&self.database.lessons).into_iter();
        let mut known: Lessons = stored.map(|(id, lesson)| (id, lesson.clone())).collect();
        known.extend(
            self.plan
                .lessons
                .iter()
                .map(|lesson| (lesson.id, lesson.clone())),
        );
        known
    }

    /// Lessons whose new dates cannot follow their past without filling days in between, such as 4 to 25 January and back from
    /// 15 February. They get a new generation, and the stored ones, the second value, end yesterday at the latest.
    fn gaps(&self, stored: &Lessons) -> (BTreeSet<&'a str>, Vec<Lesson>) {
        let (mut external, mut endings) = (BTreeSet::new(), Vec::new());
        let (Some(border), Some(timetable)) = (self.refresh_border(), &self.current.timetable)
        else {
            return (external, endings);
        };
        let mut old: BTreeMap<&str, &SchoolLesson> = BTreeMap::new();
        for lesson in self.previous_lessons() {
            old.entry(&lesson.external_id).or_insert(lesson);
        }
        for item in &timetable.lessons {
            let before = old.get(&*item.external_id);
            if before.is_some_and(|before| before.validity == item.validity) {
                continue;
            }
            let id = self.lesson_id(&item.external_id, false, stored, false);
            let Some(lesson) = stored.get(&id).filter(|lesson| !lesson.is_deleted()) else {
                continue;
            };
            let Some(had) = range_of(&lesson.validity) else {
                continue;
            };
            let now = item.validity.clone().unwrap_or(ALL_DAYS);
            if had.start >= border || now.end < border {
                continue;
            }
            // They are joined only when the school goes on at the next turn after the last stored day.
            let past_end = had.end.min(border.add_days(-1));
            let length = timetable
                .week_cycle
                .as_ref()
                .map_or(2, |cycle| cycle.length);
            let is_alternating = item
                .cycle_weeks
                .as_ref()
                .is_some_and(|weeks| weeks.len() == 1);
            let step = if is_alternating {
                length.saturating_mul(7)
            } else {
                7
            };
            let last = past_end.add_days(-item.weekday.days_until(past_end.weekday()));
            if now.start.max(border) <= last.add_days(step) {
                continue;
            }
            external.insert(&*item.external_id);
            if had.end > past_end {
                endings.push(Lesson {
                    validity: validity(Some(LocalDateRange {
                        start: had.start,
                        end: past_end,
                    })),
                    ..lesson.clone()
                });
            }
        }
        (external, endings)
    }

    fn previous_lessons(&self) -> &'a [SchoolLesson] {
        let timetable = self
            .previous
            .and_then(|previous| previous.timetable.as_ref());
        timetable.map_or(&[], |timetable| &timetable.lessons)
    }

    fn lessons(&mut self) {
        let live = self.live_subjects();
        let stored = self.known_lessons();
        let (gapped, endings) = self.gaps(&stored);
        // A refresh does not read a lesson that lies before today: it neither adds those days nor rewrites one without them.
        let border = self.refresh_border();
        let is_readable = |lesson: &&SchoolLesson| {
            let end = lesson.validity.as_ref().map(|range| range.end);
            border.zip(end).is_none_or(|(border, end)| end >= border)
        };
        let readable = self.current.timetable.as_ref().map(|timetable| {
            whole(
                timetable
                    .lessons
                    .iter()
                    .filter(is_readable)
                    .cloned()
                    .collect(),
            )
        });
        let id_of = |external: &str, revives| {
            self.lesson_id(external, revives, &stored, gapped.contains(external))
        };
        let rules = Rules {
            make: &|item: &SchoolLesson, _| {
                let subject_id = self.id("subject", &item.subject_id);
                live.contains(&subject_id).then_some(())?;
                Some(Lesson {
                    id: id_of(&item.external_id, true),
                    meta: no_meta(),
                    timetable_id: self.timetable,
                    subject_id,
                    occurrence: occurrence(item),
                    slot: self.lesson_slot(item)?,
                    validity: self.refreshed_validity(item.validity.as_ref())?,
                    room: item.room.clone(),
                    building: item.building.clone(),
                    teacher: item.teacher.clone(),
                    lesson_type: item.lesson_type.clone(),
                    notes: None,
                    bring_list: Vec::new(),
                    extra: Default::default(),
                })
            },
            update: &|old: Option<&SchoolLesson>, new: &SchoolLesson, lesson: &mut Lesson| {
                if old.map(|old| &old.subject_id) != Some(&new.subject_id) {
                    lesson.subject_id = self.id("subject", &new.subject_id);
                }
                let turn = |item: &SchoolLesson| (item.weekday, item.cycle_weeks.clone());
                if old.map(turn) != Some(turn(new)) {
                    lesson.occurrence = occurrence(new);
                }
                let slot = self.lesson_slot(new);
                if old.and_then(|old| self.lesson_slot(old)) != slot
                    && let Some(slot) = slot
                {
                    lesson.slot = slot;
                }
                let dates = new.validity.as_ref();
                if old.map(|old| old.validity.as_ref()) != Some(dates) {
                    lesson.validity = if lesson.is_deleted() {
                        // It has no past to keep: coming back it starts today like a new one.
                        let fresh = self.refreshed_validity(dates);
                        fresh.unwrap_or_else(|| lesson.validity.clone())
                    } else {
                        self.keeping_past(&lesson.validity, dates)
                    };
                }
                if old.map(|old| &old.room) != Some(&new.room) {
                    lesson.room.clone_from(&new.room);
                }
                if old.map(|old| &old.building) != Some(&new.building) {
                    lesson.building.clone_from(&new.building);
                }
                if old.map(|old| &old.teacher) != Some(&new.teacher) {
                    lesson.teacher.clone_from(&new.teacher);
                }
                if old.map(|old| &old.lesson_type) != Some(&new.lesson_type) {
                    lesson.lesson_type.clone_from(&new.lesson_type);
                }
            },
            keep: &|_, _| false,
            resolve: &id_of,
            adopt: &|_, _| false,
        };
        let previous = self.previous_lessons();
        let merged = merge(
            self.mode,
            previous,
            readable.as_ref(),
            &self.database.lessons,
            &rules,
        );
        let Merged {
            mut upserts,
            deletes: removed,
            mut count,
        } = merged;
        let by_id = by_id(&self.database.lessons);
        let added: BTreeSet<_> = upserts.iter().map(|lesson| lesson.id).collect();
        for ending in endings {
            if upserts.iter().all(|lesson| lesson.id != ending.id) {
                upserts.push(ending);
                count.changed += 1;
            }
        }

        let ending = |lesson: &Lesson, start, end: LocalDate| Lesson {
            validity: validity(Some(LocalDateRange { start, end })),
            ..lesson.clone()
        };
        let window = self.current.timetable.as_ref();
        let window = window.and_then(|timetable| timetable.range.as_ref());
        let mut deletes = Vec::new();
        for id in &removed {
            let lesson = by_id.get(id).copied();
            let had = lesson.and_then(|lesson| match &lesson.validity {
                LessonValidity::Range { range } => Some((lesson, range)),
                _ => None,
            });
            // A feed of a window says nothing about the dates outside it.
            if let (Some(window), Some((lesson, had))) = (window, had) {
                if had.end < window.start || had.start > window.end {
                    count.removed -= 1;
                    continue;
                }
                if had.start < window.start {
                    upserts.push(ending(lesson, had.start, window.start.add_days(-1)));
                    continue;
                }
            }
            deletes.push(*id);
        }
        // One that took place already ends yesterday: its days, absences and notes stay.
        deletes.retain(|id| {
            let lesson = by_id.get(id).copied();
            let had = lesson.and_then(|lesson| match &lesson.validity {
                LessonValidity::Terms { .. } => Some((lesson, ALL_DAYS)),
                dates => Some((lesson, range_of(dates)?)),
            });
            let (Some(today), Some((lesson, had))) = (self.today, had) else {
                return true;
            };
            if had.start < today {
                upserts.push(ending(lesson, had.start, had.end.min(today.add_days(-1))));
            }
            had.start >= today
        });

        // One that merely moved takes the student's notes and things to bring along: exactly one left and one came with the same
        // subject, groups and kind.
        let key = |lesson: &SchoolLesson| {
            let kind = lesson.lesson_type.clone();
            (
                lesson.subject_id.clone(),
                lesson.groups.clone().unwrap_or_default(),
                kind,
            )
        };
        let entity = |external: &str, revives| self.lesson_id(external, revives, &stored, false);
        let mut gone: BTreeMap<_, Vec<Id<Lesson>>> = BTreeMap::new();
        for item in previous {
            let id = entity(&item.external_id, false);
            if removed.contains(&id) {
                gone.entry(key(item)).or_default().push(id);
            }
        }
        let mut came: BTreeMap<_, Vec<Id<Lesson>>> = BTreeMap::new();
        for item in self
            .current
            .timetable
            .iter()
            .flat_map(|timetable| &timetable.lessons)
        {
            let id = entity(&item.external_id, true);
            if added.contains(&id) && !by_id.contains_key(&id) {
                came.entry(key(item)).or_default().push(id);
            }
        }
        for (key, left) in gone {
            let (&[left], Some(&[arrived])) = (&left[..], came.get(&key).map(|came| &came[..]))
            else {
                continue;
            };
            let new = upserts.iter_mut().find(|lesson| lesson.id == arrived);
            if let (Some(old), Some(new)) = (by_id.get(&left), new) {
                if new.notes.is_none() {
                    new.notes.clone_from(&old.notes);
                }
                if new.bring_list.is_empty() {
                    new.bring_list.clone_from(&old.bring_list);
                }
            }
        }
        // A lesson whose subject the student deleted stays deleted.
        upserts.retain(|lesson| live.contains(&lesson.subject_id));
        self.plan.counts.insert(SchoolSyncKind::Lessons, count);
        self.plan.lessons = upserts;
        self.plan.deleted_lessons = deletes;
    }

    fn changes(&mut self) {
        let Some(current) = &self.current.changes else {
            return;
        };
        let known = self.known_lessons();
        let mut live_lessons: BTreeSet<_> = live(&self.database.lessons)
            .map(|lesson| lesson.id)
            .collect();
        live_lessons.extend(self.plan.lessons.iter().map(|lesson| lesson.id));
        for id in &self.plan.deleted_lessons {
            live_lessons.remove(id);
        }
        let live = self.live_subjects();
        let previous = self.previous.and_then(|previous| previous.changes.as_ref());
        let ours = part(previous).iter().chain(&current.items);
        let ours: BTreeSet<Id<ScheduleOverride>> = ours
            .map(|item| self.id("change", &item.external_id))
            .collect();

        // What the student changed by hand wins on that lesson and day, while it exists. Of what was removed: when it lived.
        let mut by_hand: BTreeSet<Spot> = BTreeSet::new();
        let mut removed: BTreeMap<Spot, Vec<(Hlc, Hlc)>> = BTreeMap::new();
        for item in &self.database.overrides {
            if item.timetable_id != self.timetable || ours.contains(&item.id) {
                continue;
            }
            let spot = match &item.change {
                OverrideChange::CancelLesson { lesson_id }
                | OverrideChange::ModifyLesson { lesson_id, .. } => (item.date, Some(*lesson_id)),
                OverrideChange::CancelDay { .. } => (item.date, None),
                _ => continue,
            };
            if item.is_deleted() {
                let lived = (item.meta.created_at, item.meta.updated_at);
                removed.entry(spot).or_default().push(lived);
            } else {
                by_hand.insert(spot);
            }
        }
        let lesson_of = |item: &SchoolChange| {
            let external = item.lesson_id.as_deref();
            external.map(|external| self.lesson_id(external, false, &known, false))
        };
        let spots = |item: &SchoolChange| {
            let lesson = lesson_of(item).map(|lesson| (item.date, Some(lesson)));
            [Some((item.date, None)), lesson].into_iter().flatten()
        };
        let is_blocked = |item: &SchoolChange| spots(item).any(|spot| by_hand.contains(&spot));
        let stored = by_id(&self.database.overrides);
        // One that gave way to a change of the student comes back when that one is gone. One that the student deleted does not.
        let is_freed = |item: &SchoolChange| {
            let own = stored.get(&self.id("change", &item.external_id));
            own.filter(|own| own.is_deleted()).is_some_and(|own| {
                let at = own.meta.updated_at;
                let mut lives = spots(item).filter_map(|spot| removed.get(&spot)).flatten();
                lives.any(|(from, to)| *from <= at && at <= *to)
            })
        };
        let change = |item: &SchoolChange| {
            let subject_id = item.subject_id.as_deref();
            let subject_id = subject_id.map(|external| self.id::<Subject>("subject", external));
            if subject_id.is_some_and(|id| !live.contains(&id)) {
                return None;
            }
            let lesson_id = lesson_of(item).filter(|id| live_lessons.contains(id));
            let slot = self.slot(item.period_id.as_deref(), item.span, item.start, item.end);
            let (room, building) = (item.room.clone(), item.building.clone());
            let teacher = item.teacher.clone();
            match item.kind {
                SchoolChangeKind::Cancel => Some(OverrideChange::CancelLesson {
                    lesson_id: lesson_id?,
                }),
                SchoolChangeKind::Modify => {
                    let has_slot =
                        item.period_id.is_some() || item.start.is_some() || item.end.is_some();
                    let patch = LessonPatch {
                        subject_id,
                        slot,
                        room,
                        building,
                        teacher,
                        ..LessonPatch::default()
                    };
                    let is_whole =
                        patch != LessonPatch::default() && (patch.slot.is_some() || !has_slot);
                    is_whole.then_some(OverrideChange::ModifyLesson {
                        lesson_id: lesson_id?,
                        patch,
                    })
                }
                SchoolChangeKind::Add => Some(OverrideChange::AddLesson {
                    lesson: OneOffLesson {
                        subject_id: subject_id?,
                        slot: slot?,
                        room,
                        building,
                        teacher,
                        lesson_type: None,
                        notes: None,
                        bring_list: Vec::new(),
                    },
                }),
                SchoolChangeKind::CancelDay => Some(OverrideChange::CancelDay {
                    note: item.note.clone(),
                }),
            }
        };

        let fits = |item: &&SchoolChange| !is_blocked(item) && change(item).is_some();
        let kept = SchoolPart {
            items: current.items.iter().filter(fits).cloned().collect(),
            range: current.range.clone(),
            dates: current.dates.clone(),
        };
        let freed = kept.items.iter().filter(|item| is_freed(item));
        let freed: BTreeSet<_> = freed.map(|item| &*item.external_id).collect();
        let before = part(previous).iter();
        let before = before.filter(|item| !freed.contains(&*item.external_id));
        let before: Vec<_> = before.cloned().collect();
        let rules = Rules {
            make: &|item: &SchoolChange, _| {
                Some(ScheduleOverride {
                    id: self.id("change", &item.external_id),
                    meta: no_meta(),
                    timetable_id: self.timetable,
                    date: item.date,
                    change: change(item)?,
                    extra: Default::default(),
                })
            },
            update: &|old: Option<&SchoolChange>,
                      new: &SchoolChange,
                      stored: &mut ScheduleOverride| {
                if old != Some(new)
                    && let Some(change) = change(new)
                {
                    stored.date = new.date;
                    stored.change = change;
                }
            },
            keep: &|_, _| false,
            resolve: &|external, _| self.id("change", external),
            adopt: &|_, _| false,
        };
        let merged = merge(
            self.mode,
            &before,
            Some(&kept),
            &self.database.overrides,
            &rules,
        );
        let Merged {
            upserts,
            mut deletes,
            mut count,
        } = merged;
        // Also one that is still in the answer gives way: another device may have written it, or the student's is newer.
        for item in current.items.iter().filter(|item| is_blocked(item)) {
            let id = self.id("change", &item.external_id);
            let is_live = stored.get(&id).is_some_and(|stored| !stored.is_deleted());
            if is_live && !deletes.contains(&id) {
                deletes.push(id);
                count.removed += 1;
            }
        }
        self.plan.counts.insert(SchoolSyncKind::Changes, count);
        self.plan.overrides = upserts;
        self.plan.deleted_overrides = deletes;
    }

    fn grades(&mut self) {
        let live = self.live_subjects();
        let made = |item: &SchoolGrade| {
            let subject_id = self.target(&item.subject_id);
            live.contains(&subject_id).then(|| Grade {
                id: self.id("grade", &item.external_id),
                meta: no_meta(),
                timetable_id: self.timetable,
                subject_id,
                title: item.title.clone(),
                value_hundredths: item.value_hundredths,
                weight_hundredths: item.weight_hundredths,
                date: item.date,
                exam_id: None,
                extra: Default::default(),
            })
        };
        let rules = Rules {
            make: &|item, _| made(item),
            update: &|old: Option<&SchoolGrade>, new: &SchoolGrade, grade: &mut Grade| {
                let external = Some(&*new.subject_id);
                if old.map(|old| &*old.subject_id) != external
                    || self.moves(Some(grade.subject_id), external, &live)
                {
                    grade.subject_id = self.target(&new.subject_id);
                }
                if old.map(|old| &old.title) != Some(&new.title) {
                    grade.title.clone_from(&new.title);
                }
                if old.map(|old| old.value_hundredths) != Some(new.value_hundredths) {
                    grade.value_hundredths = new.value_hundredths;
                }
                if old.map(|old| old.weight_hundredths) != Some(new.weight_hundredths) {
                    grade.weight_hundredths = new.weight_hundredths;
                }
                if old.map(|old| old.date) != Some(new.date) {
                    grade.date = new.date;
                }
            },
            keep: &|stored, item| {
                if !self.is_removal {
                    return is_touched(stored, made(item));
                }
                // Where it is, is no edit of the student then.
                let made = Grade {
                    title: item.title.clone(),
                    value_hundredths: item.value_hundredths,
                    weight_hundredths: item.weight_hundredths,
                    date: item.date,
                    exam_id: None,
                    extra: Default::default(),
                    ..stored.clone()
                };
                is_touched(stored, Some(made))
            },
            resolve: &|external, _| self.id("grade", external),
            adopt: &|_, _| false,
        };
        let previous = self.previous.and_then(|previous| previous.grades.as_ref());
        let current = self.current.grades.as_ref();
        let merged = merge(
            self.mode,
            part(previous),
            current,
            &self.database.grades,
            &rules,
        );
        let Merged {
            mut upserts,
            deletes,
            count,
        } = merged;
        upserts.retain(|grade| live.contains(&grade.subject_id));
        self.plan.counts.insert(SchoolSyncKind::Grades, count);
        self.plan.grades = upserts;
        self.plan.deleted_grades = deletes;
    }

    /// The live subject of an item, if it has one.
    fn subject_of(&self, external: Option<&str>, live: &Live) -> Option<Id<Subject>> {
        let target = external.map(|external| self.target(external));
        target.filter(|target| live.contains(target))
    }

    fn tasks(&mut self) {
        let live = self.live_subjects();
        let made = |item: &SchoolTask| TaskItem {
            id: self.id("task", &item.external_id),
            meta: no_meta(),
            title: item.title.clone(),
            kind: item.kind.clone(),
            subject_id: self.subject_of(item.subject_id.as_deref(), &live),
            timetable_id: Some(self.timetable),
            due: item.due.map(|date| TaskDue::Date { date }),
            linked_lesson: None,
            priority: TaskPriority::Normal,
            notes: item.notes.clone(),
            repeat_rule: None,
            completed_at: None,
            subtasks: Vec::new(),
            attachments: Vec::new(),
            reminder_override: None,
            exam_id: None,
            duration_minutes: None,
            source_note: None,
            extra: Default::default(),
        };
        let rules = Rules {
            make: &|item, _| Some(made(item)),
            update: &|old: Option<&SchoolTask>, new: &SchoolTask, task: &mut TaskItem| {
                let external = new.subject_id.as_deref();
                if old.map(|old| &old.title) != Some(&new.title) {
                    task.title.clone_from(&new.title);
                }
                if old.map(|old| &old.kind) != Some(&new.kind) {
                    task.kind = new.kind.clone();
                }
                if old.map(|old| old.subject_id.as_deref()) != Some(external)
                    || self.moves(task.subject_id, external, &live)
                {
                    task.subject_id = self.subject_of(external, &live);
                }
                if old.map(|old| old.due) != Some(new.due) {
                    task.due = new.due.map(|date| TaskDue::Date { date });
                }
                if old.map(|old| &old.notes) != Some(&new.notes) {
                    task.notes.clone_from(&new.notes);
                }
            },
            keep: &|stored, item| {
                let mut made = made(item);
                if self.is_removal {
                    (made.timetable_id, made.subject_id) = (stored.timetable_id, stored.subject_id);
                }
                is_touched(stored, Some(made))
            },
            resolve: &|external, _| self.id("task", external),
            adopt: &|task: &mut TaskItem, item: &SchoolTask| {
                let is_homeless = self.found.is_some() && task.timetable_id.is_none();
                if is_homeless {
                    task.timetable_id = Some(self.timetable);
                    task.subject_id = self.subject_of(item.subject_id.as_deref(), &live);
                }
                is_homeless
            },
        };
        let previous = self.previous.and_then(|previous| previous.tasks.as_ref());
        let current = self.current.tasks.as_ref();
        let merged = merge(
            self.mode,
            part(previous),
            current,
            &self.database.tasks,
            &rules,
        );
        self.plan.counts.insert(SchoolSyncKind::Tasks, merged.count);
        self.plan.tasks = merged.upserts;
        self.plan.deleted_tasks = merged.deletes;
    }

    fn exams(&mut self) {
        let live = self.live_subjects();
        let made = |item: &SchoolExam| Exam {
            id: self.id("exam", &item.external_id),
            meta: no_meta(),
            timetable_id: Some(self.timetable),
            subject_id: self.subject_of(item.subject_id.as_deref(), &live),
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
        let rules = Rules {
            make: &|item, _| Some(made(item)),
            update: &|old: Option<&SchoolExam>, new: &SchoolExam, exam: &mut Exam| {
                let external = new.subject_id.as_deref();
                if old.map(|old| &old.title) != Some(&new.title) {
                    exam.title.clone_from(&new.title);
                }
                if old.map(|old| &old.kind) != Some(&new.kind) {
                    exam.kind = new.kind.clone();
                }
                if old.map(|old| old.subject_id.as_deref()) != Some(external)
                    || self.moves(exam.subject_id, external, &live)
                {
                    exam.subject_id = self.subject_of(external, &live);
                }
                if old.map(|old| old.date) != Some(new.date) {
                    exam.date = new.date;
                }
                if old.map(|old| &old.notes) != Some(&new.notes) {
                    exam.notes.clone_from(&new.notes);
                }
            },
            keep: &|stored, item| {
                let mut made = made(item);
                if self.is_removal {
                    (made.timetable_id, made.subject_id) = (stored.timetable_id, stored.subject_id);
                }
                is_touched(stored, Some(made))
            },
            resolve: &|external, _| self.id("exam", external),
            adopt: &|exam: &mut Exam, item: &SchoolExam| {
                let is_homeless = self.found.is_some() && exam.timetable_id.is_none();
                if is_homeless {
                    exam.timetable_id = Some(self.timetable);
                    exam.subject_id = self.subject_of(item.subject_id.as_deref(), &live);
                }
                is_homeless
            },
        };
        let previous = self.previous.and_then(|previous| previous.exams.as_ref());
        let current = self.current.exams.as_ref();
        let merged = merge(
            self.mode,
            part(previous),
            current,
            &self.database.exams,
            &rules,
        );
        self.plan.counts.insert(SchoolSyncKind::Exams, merged.count);
        self.plan.exams = merged.upserts;
        self.plan.deleted_exams = merged.deletes;
    }

    /// The subject that a school subject went to with the last answer.
    fn written_target(&self, external: &str) -> Id<Subject> {
        let written = self.written_targets.get(external).copied();
        written.unwrap_or_else(|| self.target(external))
    }

    /// The credits of the subjects that the school subjects go to, also of the student's own. One that a school subject left
    /// is cleared while it still has what the sync wrote, and so are all of them when the connection is removed.
    fn subject_credits(&mut self) {
        let school = match self.is_removal {
            true => BTreeMap::new(),
            false => credits_of(Some(self.current), |external| self.target(external)),
        };
        let written = credits_of(self.previous, |external| self.written_target(external));
        // Of subjects that are still in the answer. A credits cell that is blank once changes nothing.
        let externals = self.current.subjects.iter().map(|item| &*item.external_id);
        let mut left: BTreeSet<_> = externals
            .clone()
            .map(|item| self.written_target(item))
            .collect();
        for external in externals {
            left.remove(&self.target(external));
        }
        let targets: BTreeSet<_> = school.keys().chain(written.keys()).copied().collect();
        for target in targets {
            let planned = self
                .plan
                .subjects
                .iter()
                .position(|subject| subject.id == target);
            let subject = match planned {
                Some(planned) => Some(&self.plan.subjects[planned]),
                None => self
                    .database
                    .subjects
                    .iter()
                    .find(|subject| subject.id == target),
            };
            let is_here = |subject: &&Subject| {
                !subject.is_deleted() && subject.timetable_id == self.timetable
            };
            let Some(subject) = subject.filter(is_here) else {
                continue;
            };
            let (stored, written) = (subject.credits(), written.get(&target).copied());
            let next = if self.is_removal || left.contains(&target) {
                (stored.is_some() && stored == written).then_some(None)
            } else {
                next_credits(stored, written, school.get(&target).copied()).map(Some)
            };
            let Some(next) = next else {
                continue;
            };
            let mut subject = subject.clone();
            subject.set_credits(next);
            if let Some(planned) = planned {
                self.plan.subjects[planned] = subject;
            } else {
                self.plan.subjects.push(subject);
                let count = self.plan.counts.entry(SchoolSyncKind::Subjects);
                count.or_default().changed += 1;
            }
        }
    }

    /// Deletes the subjects that left the school and that nothing live uses after the plan.
    fn unused_subjects(&mut self) {
        /// The live records after the plan.
        fn after<'r, E: Record>(
            stored: &'r [E],
            planned: &'r [E],
            deleted: &[Id<E>],
        ) -> impl Iterator<Item = &'r E> {
            let mut records = by_id(stored);
            records.extend(planned.iter().map(|record| (record.id(), record)));
            records.retain(|id, record| !record.is_deleted() && !deleted.contains(id));
            records.into_values()
        }
        if self.leaving.is_empty() {
            return;
        }
        let (stored, plan) = (self.database, &self.plan);
        let lessons = after(&stored.lessons, &plan.lessons, &plan.deleted_lessons);
        let grades = after(&stored.grades, &plan.grades, &plan.deleted_grades);
        let tasks = after(&stored.tasks, &plan.tasks, &plan.deleted_tasks);
        let exams = after(&stored.exams, &plan.exams, &plan.deleted_exams);
        let overrides = after(&stored.overrides, &plan.overrides, &plan.deleted_overrides);
        let absences = stored
            .absences
            .iter()
            .filter(|absence| !absence.is_deleted());
        let used = lessons
            .map(|lesson| Some(lesson.subject_id))
            .chain(grades.map(|grade| Some(grade.subject_id)))
            .chain(tasks.map(|task| task.subject_id))
            .chain(exams.map(|exam| exam.subject_id))
            .chain(absences.map(|absence| Some(absence.subject_id)))
            .chain(overrides.map(|item| match &item.change {
                OverrideChange::ModifyLesson { patch, .. } => patch.subject_id,
                OverrideChange::AddLesson { lesson } => Some(lesson.subject_id),
                _ => None,
            }));
        let used: BTreeSet<_> = used.flatten().collect();
        let (kept, gone): (Vec<_>, Vec<_>) = std::mem::take(&mut self.leaving)
            .into_iter()
            .partition(|id| used.contains(id));
        self.plan.deleted_subjects = gone;
        if let Some(count) = self.plan.counts.get_mut(&SchoolSyncKind::Subjects) {
            count.removed -= kept.len();
        }
    }
}

type Live = BTreeSet<Id<Subject>>;

/// Whether a record is not what the last answer made of it: the student ticked it, wrote a note, added topics or a reminder.
/// Then it stays when the school removes it.
fn is_touched<E: Record>(stored: &E, made: Option<E>) -> bool {
    made.is_none_or(|mut made| {
        *made.meta_mut() = stored.meta().clone();
        made != *stored
    })
}

/// The credits that each subject gets from an answer. School subjects that go to one add up, and are earned when all are.
fn credits_of(
    snapshot: Option<&SchoolSnapshot>,
    target: impl Fn(&str) -> Id<Subject>,
) -> BTreeMap<Id<Subject>, SubjectCredits> {
    let mut sums: BTreeMap<_, SubjectCredits> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let is_valid = |credits: &SubjectCredits| SubjectCredits::RANGE.contains(&credits.hundredths);
    for item in snapshot.iter().flat_map(|snapshot| &snapshot.subjects) {
        if !seen.insert(&item.external_id) {
            continue;
        }
        let Some(credits) = item.credits.filter(is_valid) else {
            continue;
        };
        let none = SubjectCredits {
            hundredths: 0,
            earned: true,
        };
        let sum = sums.entry(target(&item.external_id)).or_insert(none);
        sum.hundredths += credits.hundredths;
        sum.earned &= credits.earned;
    }
    sums.retain(|_, credits| is_valid(credits));
    sums
}

fn rotation(cycle: Option<&SchoolWeekCycle>) -> Rotation {
    match cycle {
        None => Rotation::None,
        Some(cycle) => Rotation::WeekCycle {
            cycle: WeekCycle {
                length: cycle.length,
                anchor: cycle.anchor(),
                labels: cycle.labels.clone(),
            },
        },
    }
}

fn occurrence(lesson: &SchoolLesson) -> LessonOccurrence {
    LessonOccurrence {
        day: DayKey::Weekday {
            weekday: lesson.weekday,
        },
        cycle_weeks: lesson.cycle_weeks.clone(),
    }
}

fn validity(range: Option<LocalDateRange>) -> LessonValidity {
    range.map_or(LessonValidity::Always, |range| LessonValidity::Range {
        range,
    })
}

/// `None` for terms and for forms of a newer version.
fn range_of(validity: &LessonValidity) -> Option<LocalDateRange> {
    match validity {
        LessonValidity::Range { range } => Some(range.clone()),
        LessonValidity::Always => Some(ALL_DAYS),
        LessonValidity::Terms { .. } | LessonValidity::Unknown(_) => None,
    }
}
