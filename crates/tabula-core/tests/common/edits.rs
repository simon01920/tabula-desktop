// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edits of `tools/core-compare`, done with this crate. The Swift side is `Edits.swift`.

use std::collections::BTreeSet;

use tabula_core::calendar::Calendar;
use tabula_core::json::{Json, JsonCodec};
use tabula_core::mutations::absences::*;
use tabula_core::mutations::bells::*;
use tabula_core::mutations::day_changes::*;
use tabula_core::mutations::exams::*;
use tabula_core::mutations::lessons::*;
use tabula_core::mutations::study::*;
use tabula_core::mutations::subjects::*;
use tabula_core::mutations::tasks::*;
use tabula_core::mutations::terms::*;
use tabula_core::mutations::timetables::*;
use tabula_core::mutations::validation::{Issue, Severity, validate};
use tabula_core::mutations::{Applied, EditError, Editing, Undo, undo};
use tabula_core::sync::{HybridLogicalClock, merge_databases};
use tabula_core::*;

/// How many edits changed something, by name.
pub type Counts = std::collections::BTreeMap<String, (usize, usize)>;

/// `names` is the line of Swift with the names of subjects in order.
pub fn run(
    names: &str,
    start: Database,
    edits: &Json,
    calendar: &Calendar,
    counts: &mut Counts,
) -> Vec<String> {
    let Json::Array(edits) = edits else { panic!() };
    let names: Vec<&str> = names.split('|').skip(1).collect();
    let mut lines = issues(&start);
    let clock = |node| HybridLogicalClock::new(node, start.latest_timestamp());
    let mut devices = [(start.clone(), clock(0xB)), (start.clone(), clock(0xC))];
    for (index, edit) in edits.iter().enumerate() {
        let edit = Edit(edit);
        let op: String = edit.need("op");
        if op == "meet" {
            let merge = |a: &Database, b: &Database| merge_databases(a, b).unwrap();
            let merged = [
                merge(&devices[0].0, &devices[1].0),
                merge(&devices[1].0, &devices[0].0),
            ];
            for (device, database) in devices.iter_mut().zip(merged) {
                lines.extend(state(&database));
                device.0 = database;
            }
            lines.extend(issues(&devices[0].0));
            continue;
        }
        let (database, clock) = &mut devices[edit.need::<i64>("device") as usize];
        let mut editing = Editing::new(database, clock, calendar, edit.need("now"));
        let result = apply(&mut editing, &op, &edit, index, &names).and_then(|()| editing.finish());
        // Mobile does not bring back a record that had an error, here it comes with a warning.
        let has_error = |issue: &Issue| issue.severity == Severity::Error;
        let result = match result {
            Ok(applied) if op == "restoreTask" && applied.warnings.iter().any(has_error) => {
                Err(EditError::Rejected(applied.warnings))
            }
            result => result,
        };
        let count = counts.entry(op.clone()).or_default();
        count.0 += 1;
        let Ok(applied) = result else {
            lines.push(format!("E|{index}|{op}|"));
            continue;
        };
        check_undo(database, &applied, calendar);
        count.1 += usize::from(!applied.changes.is_empty());
        let mut changed: Vec<_> = applied.changes.iter().collect();
        changed.sort_by_key(|change| change.id());
        let changed: Vec<_> = changed
            .into_iter()
            .map(|change| change.to_json().to_canonical())
            .collect();
        lines.push(format!("E|{index}|{op}|{}", changed.join("|")));
        (*database, *clock) = (applied.database, applied.clock);
    }
    lines
}

/// Taking an edit back gives the fields of before, with two exceptions: records it created are deleted, and the next task
/// of a repeating one stays.
fn check_undo(before: &Database, applied: &Applied, calendar: &Calendar) {
    let mut editing = Editing::new(&applied.database, &applied.clock, calendar, 0);
    let step = Undo::from_json(&applied.undo.to_json()).unwrap();
    assert_eq!(step, applied.undo);
    undo(&mut editing, &step).unwrap();
    // What was wrong before may come back.
    let database = &editing.finish().unwrap().database;
    let old: std::collections::HashMap<String, Json> = fields(before).collect();
    for (id, mut record) in fields(database) {
        match old.get(&id) {
            Some(old) => {
                // A child record cannot go away either.
                if let (Some(Json::Array(new)), Some(Json::Array(old))) =
                    (record.get("subtasks"), old.get("subtasks"))
                {
                    let known =
                        |item: &&Json| old.iter().any(|old| old.get("id") == item.get("id"));
                    let kept: Vec<Json> = new.iter().filter(known).cloned().collect();
                    let Json::Object(object) = &mut record else {
                        panic!()
                    };
                    object.insert("subtasks".to_owned(), Json::Array(kept));
                }
                assert_eq!(&record, old);
            }
            None => {
                let is_next = record.get("repeatRule").is_some();
                assert!(
                    record.get("isDeleted") == Some(&Json::Bool(true)) || is_next,
                    "{record:?}"
                );
            }
        }
    }
}

/// Every record without its clocks.
fn fields(database: &Database) -> impl Iterator<Item = (String, Json)> {
    fn plain(record: &Json) -> Json {
        let Json::Object(object) = record else {
            return record.clone();
        };
        let mut object = object.clone();
        if let Some(meta) = object.remove("meta") {
            object.insert(
                "isDeleted".to_owned(),
                meta.get("isDeleted").unwrap().clone(),
            );
        }
        if let Some(Json::Array(children)) = object.get("subtasks").cloned() {
            object.insert(
                "subtasks".to_owned(),
                Json::Array(children.iter().map(plain).collect()),
            );
        }
        Json::Object(object)
    }
    let records: Vec<_> = database.records().collect();
    records.into_iter().map(|(_, record)| {
        let id = record.get("id").and_then(Json::as_str).unwrap().to_owned();
        (id, plain(&Json::Object(record)))
    })
}

fn issues(database: &Database) -> Vec<String> {
    let id = |id: Option<Uuid>| id.map(|id| id.to_string()).unwrap_or_default();
    let found = validate(database).into_iter();
    found
        .map(|issue| {
            format!(
                "V|{}|{}|{}|{}|{}|{}|{}|{}",
                issue.entity,
                issue.id,
                issue.field,
                issue.code.as_str(),
                id(issue.child),
                id(issue.related),
                issue.value.unwrap_or_default(),
                issue.severity.as_str()
            )
        })
        .collect()
}

fn state(database: &Database) -> Vec<String> {
    let mut lines: Vec<_> = database
        .records()
        .map(|(_, record)| {
            let id = record.get("id").and_then(Json::as_str).unwrap().to_owned();
            let text = Json::Object(record).to_canonical();
            let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
                (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)
            });
            format!("Y|{id}|{hash:x}")
        })
        .collect();
    lines.sort();
    lines
}

struct Edit<'a>(&'a Json);

impl Edit<'_> {
    fn get<T: JsonCodec>(&self, key: &str) -> Option<T> {
        let value = self.0.get(key)?;
        Some(T::from_json(value).unwrap_or_else(|error| panic!("{key}: {error}")))
    }
    fn need<T: JsonCodec>(&self, key: &str) -> T {
        self.get(key).unwrap_or_else(|| panic!("{key} is missing"))
    }
    fn id<T>(&self) -> Id<T> {
        self.need("id")
    }
    fn has(&self, key: &str) -> bool {
        self.get(key) == Some(true)
    }
    /// Sets a field of a form when the edit has the key.
    fn set<T: JsonCodec>(&self, key: &str, field: &mut T) {
        if let Some(value) = self.get(key) {
            *field = value;
        }
    }
    /// The same for an optional text, where the edit may have an empty one.
    fn text(&self, key: &str, field: &mut Option<String>) {
        if let Some(value) = self.get(key) {
            *field = Some(value);
        }
    }
    /// The chosen subject: absent when the edit does not touch it, `Some(None)` = none.
    fn subject(&self) -> Option<Option<Id<Subject>>> {
        let text: String = self.get("subject")?;
        Some(text.parse().ok())
    }
}

fn stored<E: Entity>(records: &[E], id: Id<E>) -> Option<&E> {
    records
        .iter()
        .find(|record| record.id() == id && !record.is_deleted())
}

type Result = std::result::Result<(), tabula_core::mutations::EditError>;

fn apply(editing: &mut Editing, op: &str, edit: &Edit, index: usize, names: &[&str]) -> Result {
    let mut count = 0;
    let mut new_id = || {
        count += 1;
        let text = format!("{:08X}-0000-4000-8000-{count:012X}", index + 1);
        text.parse::<Uuid>().unwrap()
    };
    let database = editing.database().clone();
    // A form of a record that is gone does not open.
    let is_open = |id: String| {
        fields(&database).any(|(other, record)| {
            other == id && record.get("isDeleted") == Some(&Json::Bool(false))
        })
    };
    if edit.get("isNew") == Some(false) && !is_open(edit.need("id")) {
        return Ok(());
    }
    // As the interface shows the subjects of a timetable: by the names in the order of the language.
    let shown = |timetable: Id<Timetable>| {
        let position = |name: &str| {
            names
                .iter()
                .position(|same| same.split(';').any(|other| other == name))
        };
        let subjects = database.subjects.iter();
        let own = subjects.filter(|item| item.timetable_id == timetable && !item.is_deleted());
        let key = |item: &Subject| {
            (
                item.sort_index.is_none(),
                item.sort_index,
                position(&item.name),
                item.id,
            )
        };
        let mut own: Vec<_> = own.map(key).collect();
        own.sort();
        own.into_iter().map(|(_, _, _, id)| id).collect::<Vec<_>>()
    };
    match op {
        "saveTask" => save_task_edit(editing, edit, &database),
        "completeTask" => complete_task(editing, edit.id()),
        "reopenTask" => reopen_task(editing, edit.id()),
        "tickSubtask" => {
            let Some(task) = stored(&database.tasks, edit.id()) else {
                return Ok(());
            };
            let form = TaskForm::of(task);
            match form
                .subtasks
                .get(edit.need::<i64>("toggleSubtask") as usize)
            {
                Some(item) => set_subtask_done(editing, task.id, item.id, !item.is_done),
                None => Ok(()),
            }
        }
        "deleteTask" => delete_task(editing, edit.id()),
        "restoreTask" => editing.restore::<TaskItem>(edit.id()),
        "saveExam" => {
            let id = edit.id();
            let old = stored(&database.exams, id).map(ExamForm::of);
            let is_new = edit.has("isNew");
            let mut form = match old.clone() {
                Some(form) if !is_new => form,
                _ => ExamForm::new(None, editing.today()),
            };
            edit.set("title", &mut form.title);
            if let Some(subject) = edit.subject() {
                form.subject_id = subject;
                let subject = subject.and_then(|id| stored(&database.subjects, id));
                form.timetable_id = subject.map(|subject| subject.timetable_id);
            }
            edit.set("date", &mut form.date);
            if let Some(start) = edit.get::<String>("start") {
                form.start = start.parse().ok();
                form.end = form.end.filter(|_| form.start.is_some());
            }
            if let Some(end) = edit.get::<String>("end") {
                form.end = end.parse().ok();
            }
            edit.text("room", &mut form.room);
            edit.set("topics", &mut form.topics);
            let opened = if is_new { None } else { old };
            save_exam(editing, id, opened.as_ref(), &form)
        }
        "completeExam" => complete_exam(editing, edit.id()),
        "reopenExam" => reopen_exam(editing, edit.id()),
        "deleteExam" => delete_exam(editing, edit.id()),
        "studyPlan" => {
            let now = edit.need("now");
            let Some(planner) = StudyPlanner::new(&database, editing.calendar(), edit.id(), now)
            else {
                return Ok(());
            };
            let mut options = planner.options().clone();
            if let Some(sessions) = edit.get::<i64>("sessions") {
                options.sessions = sessions as usize;
            }
            if let Some(minutes) = edit.get::<i64>("minutes") {
                options.minutes = minutes as u16;
            }
            edit.set("freePeriods", &mut options.in_free_periods);
            edit.set("afterSchool", &mut options.after_school);
            edit.set("daysOff", &mut options.on_days_off);
            edit.set("latestEnd", &mut options.latest_end);
            set_study_plan(editing, edit.id(), &planner.plan(&options).sessions)
        }
        "saveGrade" => {
            let id = edit.id();
            let old = stored(&database.grades, id).map(GradeForm::of);
            let is_new = edit.has("isNew");
            let mut form = match old.clone() {
                Some(form) if !is_new => form,
                _ => GradeForm::new(None, None, editing.today()),
            };
            if let Some(Some(subject)) = edit.subject()
                && stored(&database.subjects, subject).is_some()
            {
                form.subject_id = Some(subject);
            }
            edit.set("title", &mut form.title);
            edit.set("value", &mut form.value);
            edit.set("weight", &mut form.weight);
            edit.set("date", &mut form.date);
            let opened = if is_new { None } else { old };
            save_grade(editing, id, opened.as_ref(), &form)
        }
        "deleteGrade" => delete_grade(editing, edit.id()),
        "markAbsence" => mark_absence(editing, edit.need("lesson"), edit.need("date")),
        "clearAbsence" => clear_absence(editing, edit.need("lesson"), edit.need("date")),
        "absenceSettings" => {
            let opened = AbsenceSettingsForm::of(&database.settings);
            let mut form = opened.clone();
            edit.set("mode", &mut form.mode);
            edit.set("enabled", &mut form.is_enabled);
            edit.set("period", &mut form.period);
            edit.set("allowances", &mut form.type_allowances);
            form.default_allowance = Some(edit.need("allowance")).filter(|value| *value >= 0);
            if let Some(untracked) = edit.get::<Vec<String>>("untracked") {
                form.untracked_types = untracked.into_iter().collect();
            }
            save_absence_settings(editing, &opened, &form)
        }
        "subjectAllowance" => {
            let allowance = Some(edit.need("allowance")).filter(|value| *value >= 0);
            let lesson_type: Option<LessonType> = edit.get("lessonType");
            set_subject_allowance(editing, edit.id(), lesson_type.as_ref(), allowance)
        }
        "dayChange" => day_change_edit(editing, edit),
        "deleteDayChange" => delete_day_change(editing, edit.id()),
        "saveLesson" => save_lesson_edit(editing, edit, &database),
        "deleteLesson" => delete_lesson(editing, edit.id()),
        "saveSubject" => {
            let id = edit.id();
            let old = stored(&database.subjects, id);
            let is_new = edit.has("isNew");
            let opened = old.map(SubjectForm::of);
            let mut form = match opened.clone() {
                Some(form) if !is_new => form,
                _ => SubjectForm {
                    name: String::new(),
                    short_name: None,
                    color: "#112233".parse().unwrap(),
                    color_name: None,
                    symbol: None,
                    default_room: None,
                    default_building: None,
                    default_teacher: None,
                    notes: None,
                    credits: String::new(),
                    credits_earned: false,
                },
            };
            edit.set("title", &mut form.name);
            edit.text("short", &mut form.short_name);
            edit.set("color", &mut form.color);
            edit.text("room", &mut form.default_room);
            edit.text("teacher", &mut form.default_teacher);
            edit.text("notes", &mut form.notes);
            let timetable = match old {
                Some(old) => old.timetable_id,
                None => edit.need("timetable"),
            };
            let opened = if is_new { None } else { opened };
            save_subject(
                editing,
                id,
                timetable,
                &shown(timetable),
                opened.as_ref(),
                &form,
            )
        }
        "deleteSubject" => delete_subject(editing, edit.id()),
        "orderSubjects" => {
            let mut order: Vec<Id<Subject>> = edit.need("order");
            let timetable = edit.need("timetable");
            order.extend(shown(timetable));
            reorder_subjects(editing, timetable, &order)
        }
        "saveTerms" => {
            let timetable = edit.need("timetable");
            let opened = TermsForm::of(&database, timetable);
            let mut form = opened.clone();
            let title: String = edit.need("title");
            if edit.0.get("add").is_some() {
                let (name, range) = (title, edit.need("range"));
                if edit.has("addsBreak") {
                    let (id, kind) = (edit.need("add"), BreakKind::ExamPeriod);
                    form.breaks.push(BreakForm {
                        id,
                        name,
                        range,
                        kind,
                    });
                } else {
                    form.terms.push(TermForm {
                        id: edit.need("add"),
                        name,
                        range,
                    });
                }
            }
            if let Some(index) = edit.get::<i64>("rename") {
                let terms = form
                    .terms
                    .get_mut(index as usize)
                    .map(|item| &mut item.name);
                let breaks = form
                    .breaks
                    .get_mut(index as usize)
                    .map(|item| &mut item.name);
                for name in terms.into_iter().chain(breaks) {
                    *name = "Renamed ".to_owned();
                }
            }
            if let Some(index) = edit.get::<i64>("drop") {
                let index = index as usize;
                if index < form.breaks.len() {
                    form.breaks.remove(index);
                }
                if index < form.terms.len() {
                    form.terms.remove(index);
                }
            }
            save_terms(editing, timetable, &opened, &form)
        }
        "saveBells" => save_bells_edit(editing, edit, &database, &mut new_id),
        "saveTimetable" => {
            let id = edit.need("timetable");
            let Some(timetable) = stored(&database.timetables, id) else {
                return Ok(());
            };
            let opened = TimetableForm::of(timetable);
            let mut form = opened.clone();
            edit.set("title", &mut form.name);
            edit.set("weekdays", &mut form.enabled_days);
            edit.set("rotation", &mut form.rotation);
            edit.set("density", &mut form.density);
            edit.set("view", &mut form.default_view);
            edit.set("weekStart", &mut form.rotation_week_start);
            edit.set("fields", &mut form.field_visibility);
            edit.text("emoji", &mut form.emoji);
            if let Some(minutes) = edit.get::<i64>("free") {
                form.free_minutes = Some(minutes).filter(|minutes| *minutes >= 0);
            }
            save_timetable(editing, id, &opened, &form, "Regular", new_id)
        }
        "addTimetable" => {
            let new = NewTimetable {
                name: edit.need("title"),
                emoji: None,
                times: match (edit.get("copyOf"), edit.get("free")) {
                    (Some(source), _) => NewTimes::CopyOf(source),
                    (None, Some(minutes)) => NewTimes::Free(minutes),
                    (None, None) => NewTimes::Template(BellTemplate::secondary_school()),
                },
                bell_name: "Regular".to_owned(),
                like: edit.get("like"),
                school_year: None,
                school: None,
            };
            let id = Id::new(new_id());
            add_timetable(editing, id, &new, new_id)?;
            set_active_timetable(editing, id)
        }
        "duplicateTimetable" => {
            duplicate_timetable(editing, edit.need("timetable"), "Copy", new_id).map(|_| ())
        }
        "orderTimetables" => {
            let order: Vec<Id<Timetable>> = edit.need("order");
            reorder_timetables(editing, &order)
        }
        "activeTimetable" => set_active_timetable(editing, edit.need("timetable")),
        "resetTimetable" => reset_timetable(editing, edit.need("timetable")),
        "deleteTimetable" => delete_timetable(editing, edit.need("timetable")),
        _ => panic!("{op}"),
    }
}

fn save_task_edit(editing: &mut Editing, edit: &Edit, database: &Database) -> Result {
    let id = edit.id();
    let old = stored(&database.tasks, id).map(TaskForm::of);
    let is_new = edit.has("isNew");
    let mut form = match old.clone() {
        Some(form) if !is_new => form,
        _ => TaskForm::new(None, false, editing.today()),
    };
    // What the pickers of the mobile form hold when the edit names no date or time.
    let old_due = stored(&database.tasks, id).and_then(|task| task.due.as_ref());
    let picker_date = old_due
        .and_then(TaskDue::date)
        .unwrap_or(editing.today().add_days(1));
    let eight = "08:00".parse().unwrap();
    let picker_time = old_due.and_then(TaskDue::time).unwrap_or(eight);
    edit.set("title", &mut form.title);
    edit.set("kind", &mut form.kind);
    if let Some(subject) = edit.subject() {
        form.subject_id = subject;
        let subject = subject.and_then(|id| stored(&database.subjects, id));
        form.timetable_id = subject.map(|subject| subject.timetable_id);
    }
    edit.set("priority", &mut form.priority);
    edit.text("notes", &mut form.notes);
    if let Some(reminder) = edit.get("reminder") {
        form.reminder = Some(reminder);
    }
    if let Some(due) = edit.0.get("due") {
        let due = Edit(due);
        let date = due.get("date").unwrap_or(picker_date);
        form.due = match due.need::<String>("kind").as_str() {
            // The mobile picker stands on "none" already for a due date of a newer version, which then stays.
            "none" if form.due == DueChoice::Unknown => DueChoice::Unknown,
            "none" => DueChoice::None,
            "date" => DueChoice::Date(date),
            "dateTime" => DueChoice::DateTime(date, due.get("time").unwrap_or(picker_time)),
            _ => DueChoice::NextLesson,
        };
    }
    if edit.has("stopsRepeating") {
        let is_unknown = |rule: &RepeatRule| matches!(rule.frequency, RepeatFrequency::Unknown(_));
        form.repeat = form.repeat.filter(is_unknown);
    }
    if let Some(rule) = edit.get("repeatRule") {
        form.repeat = Some(rule);
    }
    if let Some(id) = edit.get("addSubtask") {
        let title = "New part ".to_owned();
        form.subtasks.push(SubtaskForm {
            id,
            title,
            is_done: false,
        });
    }
    if let Some(index) = edit.get::<i64>("toggleSubtask")
        && let Some(item) = form.subtasks.get_mut(index as usize)
    {
        item.is_done = !item.is_done;
    }
    if edit.has("reversesSubtasks") {
        form.subtasks.reverse();
    }
    if let Some(index) = edit.get::<i64>("dropSubtask")
        && (index as usize) < form.subtasks.len()
    {
        form.subtasks.remove(index as usize);
    }
    let opened = if is_new { None } else { old };
    // Mobile numbers the subtasks anew on every save, here only a new order does. Two devices can have used one number.
    let mut opened = opened;
    let task = stored(&database.tasks, id);
    let live = task.iter().flat_map(|task| &task.subtasks);
    let mut numbers: Vec<_> = live
        .filter(|item| !item.is_deleted())
        .map(|item| item.sort_index)
        .collect();
    numbers.sort_unstable();
    if let Some(opened) = &mut opened
        && !numbers.iter().copied().eq(0..numbers.len() as i64)
    {
        let title = String::new();
        opened.subtasks.push(SubtaskForm {
            id: Id::new(Uuid::from_random([0; 16])),
            title,
            is_done: false,
        });
    }
    save_task(editing, id, opened.as_ref(), &form)
}

fn day_change_edit(editing: &mut Editing, edit: &Edit) -> Result {
    let subject = edit.subject().flatten();
    let slot: Option<LessonSlot> = edit.get("slot");
    // The mobile form never holds less than one period.
    let slot = slot.map(one_period);
    let change = match edit.need::<String>("kind").as_str() {
        "cancelLesson" => OverrideChange::CancelLesson {
            lesson_id: edit.need("lesson"),
        },
        "changeLesson" => OverrideChange::ModifyLesson {
            lesson_id: edit.need("lesson"),
            patch: LessonPatch {
                subject_id: subject,
                slot,
                room: edit.get("room"),
                teacher: edit.get("teacher"),
                notes: edit.get("notes"),
                ..LessonPatch::default()
            },
        },
        "cancelDay" => OverrideChange::CancelDay {
            note: edit.get("notes"),
        },
        "shortDay" => match edit.get("bell") {
            Some(bell_schedule_id) => OverrideChange::UseBellSchedule { bell_schedule_id },
            None => return Ok(()),
        },
        "followDay" => match edit.get("day") {
            Some(day) => OverrideChange::FollowDay {
                day,
                cycle_week: edit.get("week"),
            },
            None => return Ok(()),
        },
        _ => match (subject, slot) {
            (Some(subject_id), Some(slot)) => OverrideChange::AddLesson {
                lesson: OneOffLesson {
                    subject_id,
                    slot,
                    room: edit.get("room"),
                    building: None,
                    teacher: None,
                    lesson_type: None,
                    notes: edit.get("notes"),
                    bring_list: Vec::new(),
                },
            },
            // The generator always gives both.
            _ => return Ok(()),
        },
    };
    add_day_change(
        editing,
        edit.id(),
        edit.need("timetable"),
        edit.need("date"),
        &change,
    )
}

fn one_period(slot: LessonSlot) -> LessonSlot {
    match slot {
        LessonSlot::Period { period_id, span } => LessonSlot::Period {
            period_id,
            span: span.max(1),
        },
        slot => slot,
    }
}

fn save_lesson_edit(editing: &mut Editing, edit: &Edit, database: &Database) -> Result {
    let id = edit.id();
    let old = stored(&database.lessons, id);
    let is_new = edit.has("isNew");
    let opened = old.map(LessonForm::of);
    let mut form = match opened.clone() {
        Some(form) if !is_new => form,
        _ => {
            let subject = edit.subject().flatten();
            let subject = subject.and_then(|id| stored(&database.subjects, id));
            LessonForm::new(subject, edit.need("day"), edit.get("slot"))
        }
    };
    if let Some(subject) = edit.subject() {
        form.subject_id = subject;
    }
    edit.set("day", &mut form.day);
    edit.set("weeks", &mut form.cycle_weeks);
    if let Some(slot) = edit.get("slot") {
        form.slot = Some(one_period(slot));
    }
    edit.set("validity", &mut form.validity);
    edit.text("room", &mut form.room);
    edit.text("teacher", &mut form.teacher);
    edit.text("notes", &mut form.notes);
    if let Some(lesson_type) = edit.get("lessonType") {
        form.lesson_type = Some(lesson_type);
    }
    edit.set("bring", &mut form.bring_list);
    let timetable = match old {
        Some(old) => old.timetable_id,
        None => edit.need("timetable"),
    };
    let opened = if is_new { None } else { opened };
    save_lesson(editing, id, timetable, opened.as_ref(), &form)
}

fn save_bells_edit(
    editing: &mut Editing,
    edit: &Edit,
    database: &Database,
    new_id: &mut dyn FnMut() -> Uuid,
) -> Result {
    let id = edit.need("timetable");
    let timetable = stored(&database.timetables, id);
    let Some(opened) = timetable.and_then(|timetable| BellsForm::of(database, timetable)) else {
        return Ok(());
    };
    let mut entries = vec![opened.usual.clone()];
    entries.extend(opened.others.iter().cloned());
    let index = edit.need::<i64>("inEntry") as usize % entries.len();
    // Every step of the other side starts from the entry as it was opened.
    let before = entries[index].clone();
    let title: String = edit.need("title");
    if let Some(id) = edit.get("add") {
        let weekdays: BTreeSet<Weekday> = edit.get("weekdays").unwrap_or_default();
        for entry in &mut entries[1..] {
            entry.weekdays = &entry.weekdays - &weekdays;
        }
        entries.push(BellForm {
            id,
            name: title.clone(),
            periods: before.periods.clone(),
            weekdays,
        });
    }
    if edit.0.get("rename").is_some() {
        entries[index].name = title;
    }
    if edit.has("setsDays") && index != 0 {
        let weekdays: BTreeSet<Weekday> = edit.get("weekdays").unwrap_or_default();
        for entry in &mut entries[1..] {
            entry.weekdays = &entry.weekdays - &weekdays;
        }
        entries[index].weekdays = weekdays;
    }
    if let Some(number) = edit.get::<i64>("changePeriod")
        && let Some(LessonSlot::Time { start, end }) = edit.get("slot")
        && let Some(period) = entries[index].periods.get_mut(number as usize)
    {
        (period.start, period.end) = (start, end);
        period.label = edit.get("title");
        edit.set("periodKind", &mut period.kind);
    }
    if let Some(LessonSlot::Time { start, end }) = edit.get("times") {
        entries[index].periods.push(Period {
            id: Id::new(new_id()),
            label: None,
            start,
            end,
            kind: PeriodKind::Lesson,
        });
    }
    if let Some(drop) = edit.get::<i64>("drop")
        && let Some(period) = before.periods.get(drop as usize)
    {
        entries[index].periods.retain(|other| other.id != period.id);
    }
    let kind: Option<String> = edit.get("kind");
    if kind.as_deref() == Some("regenerate") {
        let usage = period_usage(database, id);
        let in_use: BTreeSet<_> = usage.into_keys().collect();
        let is_lesson = |period: &&Period| period.kind == PeriodKind::Lesson;
        let mut old: Vec<_> = before.periods.iter().filter(is_lesson).collect();
        old.sort_by_key(|period| (period.start, period.end, period.id));
        let last_used = old.iter().rposition(|period| in_use.contains(&period.id));
        let minutes = |time: LocalTime| i64::from(time.minute_of_day());
        let gap = |index: usize| {
            let next = old.get(index + 1)?;
            Some((minutes(next.start) - minutes(old[index].end)).clamp(0, 60) as u16)
        };
        let (short, long) = (gap(0).unwrap_or(10), gap(1).or(gap(0)).unwrap_or(10));
        let template = BellTemplate {
            first_start: old
                .first()
                .map_or("08:00".parse().unwrap(), |period| period.start),
            lesson_minutes: edit.need::<i64>("minutes") as u16,
            break_minutes: vec![short, long, short],
            lessons: (edit.need::<i64>("sessions") as usize)
                .max(last_used.map_or(1, |last| last + 1)),
        };
        // Based on the periods as they are after the steps before, like the other side.
        let current = entries[index].periods.clone();
        entries[index].periods = template.regenerate(&current, &in_use, new_id);
    }
    if kind.as_deref() == Some("remove") && index != 0 {
        entries.remove(index);
    }
    let usual = entries.remove(0);
    save_bells(
        editing,
        id,
        Some(&opened),
        &BellsForm {
            usual,
            others: entries,
        },
    )
}
