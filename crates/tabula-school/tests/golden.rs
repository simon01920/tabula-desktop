// SPDX-License-Identifier: MIT OR Apache-2.0
//! Against `tests/fixtures/school/scenarios.json`, written by the mobile Swift core: random and damaged answers of invented
//! schools, two phones each.

use std::collections::{BTreeMap, BTreeSet};

use sha2::{Digest, Sha256};
use tabula_core::calendar::Calendar;
use tabula_core::credits::SubjectCredits;
use tabula_core::json::Object;
use tabula_core::mutations::timetables::delete_timetable;
use tabula_core::mutations::{EditError, Editing};
use tabula_core::sync::{HybridLogicalClock, merge_databases};
use tabula_core::{
    AppSettings, Database, DayKey, EntityMeta, Hlc, Id, Json, JsonCodec, LessonPatch, LocalDate,
    Millis, OverrideChange, Record, ScheduleOverride, Subject, Timetable, Weekday,
};
use tabula_school::matching::Matches;
use tabula_school::planner::{
    Answer, SchoolSyncError, SchoolSyncPlan, connected_timetable, plan, plan_into,
};
use tabula_school::sync::{sync, sync_into};
use tabula_school::{SchoolSnapshot, SchoolWeekCycle};

const FILE: &str = include_str!("../../../tests/fixtures/school/scenarios.json");

/// Every scenario with the line it was read from.
fn scenarios() -> Vec<(&'static str, Json)> {
    let lines = FILE.lines().filter(|line| line.starts_with('{'));
    let read = |line: &'static str| {
        let line = line.trim_end_matches(',');
        (line, Json::parse(line.as_bytes()).expect("JSON"))
    };
    lines.map(read).collect()
}

fn list<'a>(json: &'a Json, key: &str) -> &'a [Json] {
    match json.get(key) {
        Some(Json::Array(items)) => items,
        _ => &[],
    }
}

fn text<'a>(json: &'a Json, key: &str) -> &'a str {
    json.get(key).and_then(Json::as_str).unwrap_or_default()
}

/// Swift's answer under `key`, read into the types and written again to the bytes of the file.
fn snapshot(line: &str, out: &Json, key: &str) -> Option<SchoolSnapshot> {
    let json = out.get(key)?;
    let snapshot = SchoolSnapshot::from_json(json).unwrap_or_else(|error| panic!("{key}: {error}"));
    let bytes = snapshot.to_json().to_canonical();
    assert!(
        line.contains(&format!("\"{key}\":{bytes}")),
        "{key}: {bytes}"
    );
    Some(snapshot)
}

/// A device of the scenario.
struct Phone {
    database: Database,
    clock: HybridLogicalClock,
    previous: Option<SchoolSnapshot>,
    matches: Matches,
    saved: Option<Database>,
}

impl Phone {
    fn new(node: u64) -> Self {
        Phone {
            database: Database::new(AppSettings::untouched()),
            clock: HybridLogicalClock::new(node, Hlc::ZERO),
            previous: None,
            matches: Matches::new(),
            saved: None,
        }
    }

    fn change<T, E: std::fmt::Debug>(
        &mut self,
        now: i64,
        change: impl FnOnce(&mut Editing) -> Result<T, E>,
    ) -> T {
        let calendar = calendar();
        let mut edit = Editing::new(&self.database, &self.clock, &calendar, now);
        let result = change(&mut edit).expect("change");
        let applied = edit.finish().expect("valid data");
        (self.database, self.clock) = (applied.database, applied.clock);
        result
    }
}

fn calendar() -> Calendar {
    Calendar::new(|_| 3600, Weekday::Monday)
}

fn id<E>(json: &Json, key: &str) -> Id<E> {
    Id::new(text(json, key).parse().expect(key))
}

fn number(json: &Json, key: &str) -> Option<i64> {
    json.get(key).map(|json| i64::from_json(json).expect(key))
}

fn meta() -> EntityMeta {
    EntityMeta::created(Hlc::ZERO)
}

fn record<E: JsonCodec>(json: String) -> E {
    E::from_json(&Json::parse(json.as_bytes()).expect("JSON")).expect("record")
}

/// The student's own timetables and subjects.
fn own(edit: &mut Editing, step: &Json) -> Result<(), EditError> {
    let word = |row: &Json, place: usize| match row {
        Json::Array(items) => items[place].as_str().expect("text").to_owned(),
        _ => panic!("a row"),
    };
    let meta = meta().to_json().to_canonical();
    for (index, row) in list(step, "timetables").iter().enumerate() {
        edit.put(&record::<Timetable>(format!(
            r#"{{"id":"{}","meta":{meta},"name":"{}","sortIndex":{index},"defaultView":"grid","density":"comfortable",
            "enabledDays":[1,2,3,4,5],"fieldVisibility":[],"rotation":{{"kind":"none"}},"rotationWeekStart":1,
            "timeStructure":{{"kind":"freeForm","defaultDurationMinutes":90}}}}"#,
            word(row, 0), word(row, 1),
        )))?;
    }
    for (index, row) in list(step, "subjects").iter().enumerate() {
        let mut subject = record::<Subject>(format!(
            r##"{{"id":"{}","meta":{meta},"timetableID":"{}","name":"{}","color":"#285AA0"}}"##,
            word(row, 0),
            word(row, 1),
            word(row, 2),
        ));
        subject.short_name = Some(word(row, 3)).filter(|name| !name.is_empty());
        subject.sort_index = (index % 2 == 0).then_some(index as i64);
        edit.put(&subject)?;
    }
    Ok(())
}

/// What the student does in the own timetable, mostly to the n-th live record.
fn own_edit(phone: &mut Phone, step: &Json, now: i64) {
    let at = number(step, "at").unwrap_or(0) as usize;
    fn nth<E: Record>(records: &[E], at: usize, keep: impl Fn(&E) -> bool) -> Option<E> {
        let live = records
            .iter()
            .filter(|record| !record.is_deleted() && keep(record));
        let mut live: Vec<_> = live.collect();
        live.sort_by_key(|record| record.id());
        (!live.is_empty()).then(|| live[at % live.len()].clone())
    }
    let database = phone.database.clone();
    let subject = nth(&database.subjects, at, |_| true);
    let grade = nth(&database.grades, at, |_| true);
    let exam = nth(&database.exams, at, |_| true);
    match text(step, "edit") {
        "save" => phone.saved = Some(database),
        "restore" => {
            if let Some(saved) = phone.saved.clone() {
                phone.clock.receive(saved.latest_timestamp(), now);
                phone.change(now, |edit| restore(edit, &saved));
            }
        }
        "deleteTimetable" => {
            let id = id(step, "id");
            let live = database.timetables.iter().filter(|item| !item.is_deleted());
            let live: Vec<_> = live.map(|item| item.id).collect();
            if live.len() > 1 && live.contains(&id) {
                phone.change(now, |edit| delete_timetable(edit, id));
            }
        }
        "tombstone" => phone.change(now, |edit| edit.delete(id::<Timetable>(step, "id"))),
        kind => phone.change(now, |edit| -> Result<(), EditError> {
            match (kind, subject, grade, exam) {
                ("renameSubject", Some(mut subject), ..) => {
                    subject.name += " (nové)";
                    edit.put(&subject)
                }
                ("deleteSubject", Some(subject), ..) => {
                    let grades = database.grades.iter();
                    for grade in
                        grades.filter(|item| !item.is_deleted() && item.subject_id == subject.id)
                    {
                        edit.delete(grade.id)?;
                    }
                    edit.delete(subject.id)
                }
                ("typeCredits", Some(mut subject), ..) => {
                    let of = |hundredths, earned| Some(SubjectCredits { hundredths, earned });
                    let typed = [None, of(600, false), of(600, true), of(450, false)];
                    subject.set_credits(typed[number(step, "credits").expect("credits") as usize]);
                    edit.put(&subject)
                }
                ("deleteGrade", _, Some(grade), _) => edit.delete(grade.id),
                ("moveGrade", _, Some(mut grade), _) => {
                    let to = nth(&database.subjects, at, |item| {
                        item.timetable_id == grade.timetable_id
                    });
                    let Some(to) = to else { return Ok(()) };
                    grade.subject_id = to.id;
                    edit.put(&grade)
                }
                ("editGrade", _, Some(mut grade), _) => {
                    grade.value_hundredths = 333;
                    edit.put(&grade)
                }
                ("noteTask", ..) => {
                    let Some(mut task) = nth(&database.tasks, at, |_| true) else {
                        return Ok(());
                    };
                    task.notes = Some("moja poznámka".to_owned());
                    edit.put(&task)
                }
                ("noteExam", .., Some(mut exam)) => {
                    exam.topics = vec!["moja téma".to_owned()];
                    edit.put(&exam)
                }
                ("deleteExam", .., Some(exam)) => edit.delete(exam.id),
                _ => Ok(()),
            }
        }),
    }
}

/// A backup put in the place of everything, as the mobile apps do it.
fn restore(edit: &mut Editing, saved: &Database) -> Result<(), EditError> {
    edit.settings(|settings| *settings = saved.settings.clone())?;
    macro_rules! put_back {
        ($($records:ident),*) => {$(
            let mut backup = saved.$records.clone();
            backup.sort_by_key(|record| record.id);
            for record in &backup {
                edit.put(record)?;
            }
            let mut rest = edit.database().$records.clone();
            rest.retain(|record| !record.is_deleted() && backup.iter().all(|old| old.id != record.id));
            rest.sort_by_key(|record| record.id);
            for record in rest {
                edit.delete(record.id)?;
            }
        )*};
    }
    put_back!(
        timetables,
        subjects,
        bell_schedules,
        lessons,
        terms,
        breaks,
        overrides,
        tasks,
        exams,
        reminder_rules,
        absences,
        grades
    );
    Ok(())
}

/// What the student does in the timetable of a school.
fn edit(edit: &mut Editing, kind: &str, today: LocalDate, now: i64) -> Result<(), EditError> {
    let own: Id<ScheduleOverride> =
        Id::new("00000000-0000-4000-8000-00000000C4A6".parse().expect("ID"));
    let database = edit.database().clone();
    let lessons = database
        .lessons
        .iter()
        .filter(|lesson| !lesson.is_deleted());
    let mut lessons: Vec<_> = lessons.cloned().collect();
    lessons.sort_by_key(|lesson| lesson.id);
    let is_first = matches!(kind, "note" | "change");
    let lesson = if is_first {
        lessons.first()
    } else {
        lessons.last()
    };
    let Some(mut lesson) = lesson.cloned() else {
        return Ok(());
    };
    match kind {
        "note" => {
            lesson.notes = Some("moja poznámka".to_owned());
            lesson.bring_list = vec!["ceruzka".to_owned()];
            edit.put(&lesson)
        }
        "room" => {
            lesson.room = Some("Moja 1".to_owned());
            edit.put(&lesson)
        }
        "delete" => edit.delete(lesson.id),
        "change" => {
            let DayKey::Weekday { weekday } = lesson.occurrence.day else {
                return Ok(());
            };
            edit.put(&ScheduleOverride {
                id: own,
                meta: meta(),
                timetable_id: lesson.timetable_id,
                date: today.add_days(today.weekday().days_until(weekday)),
                change: OverrideChange::ModifyLesson {
                    lesson_id: lesson.id,
                    patch: LessonPatch {
                        room: Some("Moja 2".to_owned()),
                        ..LessonPatch::default()
                    },
                },
                extra: Default::default(),
            })
        }
        "unchange" => {
            let mut changes = database.overrides.iter();
            match changes.any(|item| item.id == own && !item.is_deleted()) {
                true => edit.delete(own),
                false => Ok(()),
            }
        }
        "tick" => {
            let mut tasks = database.tasks.iter().filter(|task| !task.is_deleted());
            let Some(task) = tasks.next() else {
                return Ok(());
            };
            let mut task = task.clone();
            task.completed_at = Millis::new(now);
            edit.put(&task)
        }
        other => panic!("{other}"),
    }
}

/// A plan as the file writes it.
fn tree(plan: &SchoolSyncPlan) -> Json {
    fn all<T: JsonCodec>(items: &[T]) -> Json {
        Json::Array(items.iter().map(T::to_json).collect())
    }
    let mut lists = vec![("unmatchedSubjects", all(&plan.unmatched_subjects))];
    macro_rules! lists {
        ($($key:literal: $field:ident),* $(,)?) => { $(lists.push(($key, all(&plan.$field)));)* };
    }
    lists!(
        "timetables": timetables, "bellSchedules": bell_schedules, "subjects": subjects, "lessons": lessons,
        "overrides": overrides, "grades": grades, "tasks": tasks, "exams": exams,
        "deletedSubjects": deleted_subjects, "deletedLessons": deleted_lessons, "deletedOverrides": deleted_overrides,
        "deletedGrades": deleted_grades, "deletedTasks": deleted_tasks, "deletedExams": deleted_exams,
    );
    lists.retain(|(_, items)| *items != Json::Array(Vec::new()));
    let mut tree: Object = lists
        .into_iter()
        .map(|(key, items)| (key.to_owned(), items))
        .collect();
    if !plan.subject_matches.is_empty() {
        let matches = plan.subject_matches.iter();
        let matches = matches.map(|(external, id)| (external.clone(), id.to_json()));
        tree.insert("subjectMatches".to_owned(), Json::Object(matches.collect()));
    }
    let counts = plan.counts.iter().map(|(kind, count)| {
        let numbers = [count.added, count.changed, count.removed];
        let numbers = numbers.map(|number| Json::Int(number as i64));
        (kind.as_str().to_owned(), Json::Array(numbers.to_vec()))
    });
    tree.insert("counts".to_owned(), Json::Object(counts.collect()));
    Json::Object(tree)
}

/// Runs one step like the generator of the file and compares everything that the step says. The snapshot is read from the
/// file: making one from the pages of a school belongs to the connectors.
fn run(
    phones: &mut BTreeMap<String, Phone>,
    index: usize,
    line: &str,
    step: &Json,
    place: &str,
) -> bool {
    let out = step.get("out").expect("out");
    let now = 1_798_700_000_000 + index as i64 * 60_000;
    let name = Some(text(step, "phone")).filter(|name| !name.is_empty());
    let name = name.unwrap_or("A").to_owned();
    let today = Some(text(step, "today")).filter(|today| !today.is_empty());
    let today: LocalDate = today.unwrap_or("2026-12-14").parse().expect("date");
    let mut phone = phones.remove(&name).expect("phone");
    let same = |key: &str, found: Option<String>| {
        let expected = out.get(key).map(Json::to_canonical);
        if expected != found {
            let (expected, found) = (expected.unwrap_or_default(), found.unwrap_or_default());
            let at = expected
                .bytes()
                .zip(found.bytes())
                .take_while(|(a, b)| a == b)
                .count();
            let around = |text: &str| {
                let bytes = &text.as_bytes()[at.saturating_sub(200).min(text.len())..];
                String::from_utf8_lossy(&bytes[..bytes.len().min(400)]).into_owned()
            };
            panic!(
                "{place}: {key}\nSwift: {}\nRust:  {}",
                around(&expected),
                around(&found)
            );
        }
    };
    let error = |error: SchoolSyncError| Json::from(&*format!("sync.{error}")).to_canonical();

    match text(step, "op") {
        "own" => phone.change(now, |edit| own(edit, step)),
        "ownEdit" => own_edit(&mut phone, step, now),
        "edit" => phone.change(now, |own| edit(own, text(step, "edit"), today, now)),
        "merge" => {
            let other = &phones[text(step, "from")].database;
            phone.database = merge_databases(&phone.database, other).expect("merge");
            phone.clock.receive(other.latest_timestamp(), now);
        }
        _ => {
            let current = snapshot(line, out, "snapshot");
            let (Some(current), true) =
                (current, out.get("plan").or(out.get("planError")).is_some())
            else {
                phones.insert(name, phone);
                return false;
            };
            let is_into = step.get("into").is_some();
            let recognised = snapshot(line, out, "recognised");
            let previous = recognised.or_else(|| phone.previous.clone());
            let previous = previous.filter(|_| step.get("connect").is_none());
            let answer = |is_confirmed| Answer {
                previous: previous.as_ref(),
                current: &current,
                is_confirmed,
                today: Some(today),
            };
            let (own, mut matches) = if is_into {
                (id(step, "into"), phone.matches.clone())
            } else {
                (current.timetable_id(), Matches::new())
            };
            if step.get("forget").is_some() {
                matches.clear();
            }
            let mut corrected = BTreeSet::new();
            if let Some(Json::Object(choices)) = step.get("choices") {
                let mine = phone.database.subjects.iter();
                let mine = mine.filter(|item| !item.is_deleted() && item.timetable_id == own);
                let mut mine: Vec<_> = mine.map(|subject| subject.id).collect();
                mine.sort();
                for external in choices.keys() {
                    let pick = number(step.get("choices").expect("choices"), external);
                    let pick = usize::try_from(pick.expect("number")).ok();
                    let pick = pick.filter(|_| !mine.is_empty());
                    let chosen = pick.map(|pick| mine[pick % mine.len()]);
                    let chosen = chosen.unwrap_or_else(|| current.id("subject", external));
                    matches.insert(external.clone(), chosen);
                }
                if step.get("corrected").is_some() {
                    corrected.extend(choices.keys().cloned());
                }
            }
            let database = phone.database.clone();
            let plan = |is_confirmed| match is_into {
                true => plan_into(&answer(is_confirmed), &database, own, &matches, &corrected),
                false => plan(&answer(is_confirmed), &database, own),
            };
            if is_into {
                let connected = connected_timetable(previous.as_ref(), &current, &database);
                let connected = connected.map_or("-".to_owned(), |id| id.to_string());
                same("connected", Some(Json::from(&*connected).to_canonical()));
            }
            same("check", plan(false).err().map(error));
            let planned = plan(true);
            same("planError", planned.as_ref().err().copied().map(error));
            let Ok(planned) = planned else {
                phones.insert(name, phone);
                return true;
            };
            same("plan", Some(tree(&planned).to_canonical()));
            if is_into {
                phone.change(now, |edit| {
                    sync_into(edit, &answer(true), own, &matches, &corrected, false)
                });
                phone.previous = Some(current.keeping_unread(previous.as_ref()));
                phone.matches = planned.subject_matches;
            } else {
                phone.change(now, |edit| sync(edit, &answer(true), None));
                let kept = current.keeping_unread(phone.previous.as_ref());
                let is_other = kept != current;
                same("kept", is_other.then(|| kept.to_json().to_canonical()));
                phone.previous = Some(kept);
            }
        }
    }

    let bytes = phone.database.to_json().to_canonical();
    if out.get("database").is_some() {
        same("database", Some(bytes.clone()));
    }
    let sha: String = Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    same("sha", Some(format!("\"{sha}\"")));
    phones.insert(name, phone);
    true
}

/// Plans and databases, clocks included, step by step. `TABULA_SCHOOL=<file>` runs another list of the mobile repository.
#[test]
fn every_step_equals_the_mobile_core() {
    let file = std::env::var("TABULA_SCHOOL").ok();
    let file = file.map(|path| std::fs::read_to_string(path).expect("TABULA_SCHOOL"));
    let (mut scenarios, mut steps) = (0, 0);
    for line in file
        .as_deref()
        .unwrap_or(FILE)
        .lines()
        .filter(|line| line.starts_with('{'))
    {
        let line = line.trim_end_matches(',');
        let scenario = Json::parse(line.as_bytes()).expect("JSON");
        let mut phones = BTreeMap::from(
            [("A", 0xA), ("B", 0xB)].map(|(name, node)| (name.to_owned(), Phone::new(node))),
        );
        for (index, step) in list(&scenario, "steps").iter().enumerate() {
            let place = format!("{} step {index}", text(&scenario, "name"));
            steps += usize::from(run(&mut phones, index, line, step, &place));
        }
        scenarios += 1;
    }
    println!("{scenarios} scenarios, {steps} steps");
    if file.is_none() {
        assert_eq!((scenarios, steps), (39, 518));
    }
}

#[test]
fn damaged_snapshots_are_an_error_and_never_a_panic() {
    let (_, scenario) = scenarios().remove(0);
    let out = list(&scenario, "steps")[0].get("out").expect("out");
    let bytes = out
        .get("snapshot")
        .expect("snapshot")
        .to_canonical()
        .into_bytes();
    for position in 0..bytes.len() {
        let mut damaged = bytes.clone();
        damaged[position] = b"\"{[]}:,0-\\\xFF"[position % 11];
        if let Ok(json) = Json::parse(&damaged) {
            let _ = SchoolSnapshot::from_json(&json);
        }
    }
    let empty = Json::parse(b"{}").expect("JSON");
    assert!(SchoolSnapshot::from_json(&empty).is_err());
}

#[test]
fn credits_that_were_not_read_stay() {
    let read = |subjects: &str| {
        let text = format!(
            r#"{{"name":"N","scope":"s","source":"mais","subjects":[{subjects}],"version":1}}"#
        );
        let snapshot = SchoolSnapshot::from_json(&Json::parse(text.as_bytes()).expect("JSON"));
        let snapshot = snapshot.expect("snapshot");
        assert_eq!(snapshot.to_json().to_canonical(), text);
        snapshot
    };
    let earned = r#"{"credits":{"earned":true,"hundredths":600},"externalID":"code:A","name":"A"}"#;
    let unread = r#"{"externalID":"code:A","name":"A"}"#;
    let zero = r#"{"credits":{"earned":false,"hundredths":0},"externalID":"code:A","name":"A"}"#;
    let previous = read(earned);
    assert_eq!(read(unread).keeping_unread(Some(&previous)), previous);
    assert_eq!(read(zero).keeping_unread(Some(&previous)), read(zero));
    // Nothing uses the subject any more, and another scope has nothing to do with it.
    assert_eq!(read("").keeping_unread(Some(&previous)), read(""));
    let mut other = previous.clone();
    other.scope.push('x');
    assert_eq!(read(unread).keeping_unread(Some(&other)), read(unread));
}

#[test]
fn a_week_cycle_counts_from_its_date_or_by_the_printed_week() {
    for (offset, anchor) in [
        (
            "",
            r#"{"cycleWeek":2,"date":"2026-09-07","kind":"referenceWeek"}"#,
        ),
        (
            r#","isoWeekParityOffset":1"#,
            r#"{"kind":"isoWeekParity","offset":1,"policy":"strict"}"#,
        ),
    ] {
        let text = format!(r#"{{"anchorDate":"2026-09-07","anchorWeek":2{offset},"length":2}}"#);
        let json = Json::parse(text.as_bytes()).expect("JSON");
        let cycle = SchoolWeekCycle::from_json(&json).expect("cycle");
        assert_eq!(cycle.anchor().to_json().to_canonical(), anchor);
    }
}
