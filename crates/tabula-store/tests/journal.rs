// SPDX-License-Identifier: AGPL-3.0-only
//! Edits of the core through the store: one transaction, undo and redo across restarts, replaced values of an import.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use rusqlite::Connection;
use sha2::{Digest, Sha256};
use tabula_core::calendar::Calendar;
use tabula_core::mutations::subjects::delete_subject;
use tabula_core::mutations::tasks::{
    DueChoice, SubtaskForm, TaskForm, complete_task, delete_task, save_task,
};
use tabula_core::mutations::timetables::archive_timetable;
use tabula_core::mutations::{EditError, Editing, SkipReason, Skipped};
use tabula_core::sync::merge_databases;
use tabula_core::{
    Database, EntityType, Id, Json, LocalDate, Record, RepeatRule, SourceNote, Subject, TaskItem,
    Uuid, Weekday,
};
use tabula_store::{
    Change, Cleared, Device, Edited, Outcome, Reason, RecordType, Session, Store, StoreError,
    restore,
};
use tempfile::TempDir;

const NOW: i64 = 1_799_676_300_000;
const DAY: i64 = 86_400_000;
const A: Device = Device {
    id: Uuid::from_bytes([0xA; 16]),
    hlc_node: 0x0A_11CE,
};
const B: Device = Device {
    id: Uuid::from_bytes([0xB; 16]),
    hlc_node: 0xB0B,
};

fn open(dir: &TempDir, device: Device) -> Store {
    Store::open(dir.path(), device, NOW).unwrap()
}

fn new_store() -> (TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = open(&dir, A);
    (dir, store)
}

fn golden() -> Database {
    let path = "../../tests/fixtures/mobile-golden/secondary.database.json";
    let bytes = fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
    Database::open(&bytes).unwrap()
}

fn id<T>(number: u8) -> Id<T> {
    Id::new(Uuid::from_random([number; 16]))
}

fn date(text: &str) -> LocalDate {
    text.parse().unwrap()
}

fn edit(session: &Session, now: i64, change: impl FnOnce(&mut Editing)) -> Edited<'_> {
    let calendar = Calendar::new(|_| 3600, Weekday::Monday);
    let change = |edit: &mut Editing| -> Result<(), EditError> {
        change(edit);
        Ok(())
    };
    session.edit(&calendar, now, change).unwrap()
}

/// Saves an edit of the newest state.
fn save(store: &mut Store, label: &str, now: i64, change: impl FnOnce(&mut Editing)) -> Session {
    let session = store.session().unwrap();
    let edited = edit(&session, now, change);
    store.save_edit(edited, label, now).unwrap()
}

/// The app stays open and looks once a day.
fn pass_days(store: &mut Store, from: i64, days: i64) {
    for day in 1..=days {
        let _ = store.expire_journals(from + day * DAY).unwrap();
    }
}

fn form(title: &str) -> TaskForm {
    TaskForm {
        title: title.to_owned(),
        due: DueChoice::None,
        ..TaskForm::new(None, false, date("2027-01-12"))
    }
}

/// Changes the form of a stored task.
fn change_task(edit: &mut Editing, id: Id<TaskItem>, change: impl FnOnce(&mut TaskForm)) {
    let task = edit.database().tasks.iter().find(|task| task.id == id);
    let opened = TaskForm::of(task.unwrap());
    let mut form = opened.clone();
    change(&mut form);
    save_task(edit, id, Some(&opened), &form).unwrap();
}

fn stored(store: &Store, id: Id<TaskItem>) -> TaskItem {
    let database = store.load().unwrap();
    let mut tasks = database.tasks.into_iter();
    tasks.find(|task| task.id == id).unwrap()
}

/// SYNC_CONTRACT §4.4, with its times, clocks and hash.
#[test]
fn a_deadline_on_one_store_and_a_completion_on_the_other_both_survive() {
    let (_dir_a, mut a) = new_store();
    let dir_b = tempfile::tempdir().unwrap();
    let mut b = open(&dir_b, B);
    let task: Id<TaskItem> = "11111111-1111-4111-8111-111111111111".parse().unwrap();
    let base = save(&mut a, "task.create", NOW, |edit| {
        let mut form = form("Worksheet 12");
        form.kind = tabula_core::TaskKind::Homework;
        form.due = DueChoice::Date(date("2027-01-14"));
        save_task(edit, task, None, &form).unwrap();
    });
    b.import(base.database(), NOW).unwrap();

    save(&mut a, "task.save", 1_799_775_000_000, |edit| {
        change_task(edit, task, |form| {
            form.due = DueChoice::Date(date("2027-01-18"))
        });
    });
    save(&mut b, "task.complete", 1_799_777_400_000, |edit| {
        complete_task(edit, task).unwrap();
    });

    let (from_a, from_b) = (a.load().unwrap(), b.load().unwrap());
    let at_a = merge_databases(&from_a, &from_b).unwrap();
    a.import(&at_a, NOW + DAY).unwrap();
    b.import(&merge_databases(&from_b, &from_a).unwrap(), NOW + DAY)
        .unwrap();
    assert_eq!(a.load().unwrap().encode(), b.load().unwrap().encode());
    let merged = stored(&a, task);
    assert_eq!(merged.completed_at.unwrap().get(), 1_799_777_400_000);
    assert_eq!(
        TaskForm::of(&merged).due,
        DueChoice::Date(date("2027-01-18"))
    );

    // What the other side replaced is in the journal of each store, and nothing else.
    let lost = |store: &Store| -> Vec<(String, Option<String>)> {
        let values = store.overwritten_values().unwrap().into_iter();
        values
            .map(|value| (value.field, value.lost.map(|lost| lost.to_canonical())))
            .collect()
    };
    assert_eq!(lost(&a), [("completedAt".to_owned(), None)]);
    let old_due = r#"{"date":"2027-01-14","kind":"date"}"#.to_owned();
    assert_eq!(lost(&b), [("due".to_owned(), Some(old_due))]);

    // The published record has a subject and a timetable that do not matter here; with them the bytes are the same.
    let mut published = merged;
    published.subject_id = Some("22222222-2222-4222-8222-222222222222".parse().unwrap());
    published.timetable_id = Some("33333333-3333-4333-8333-333333333333".parse().unwrap());
    let hash = Sha256::digest(published.encode());
    let hash: String = hash.iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(
        hash,
        "b6850c736927af6fffc82a07ab14b45300bff05d9797cbbb3bd746ec5d0a6256"
    );
}

#[test]
fn an_edit_of_an_old_session_is_refused() {
    let (_dir, mut store) = new_store();
    let old = store.session().unwrap();
    let first = edit(&old, NOW, |edit| {
        save_task(edit, id(1), None, &form("Prvá")).unwrap()
    });
    let second = edit(&old, NOW, |edit| {
        save_task(edit, id(2), None, &form("Druhá")).unwrap()
    });
    let session = store.save_edit(first, "task.create", NOW).unwrap();
    // Another record, so a merge would be possible; it is still the caller's decision.
    let result = store.save_edit(second, "task.create", NOW);
    assert!(matches!(result, Err(StoreError::Changed)));
    assert!(matches!(store.undo(&old, NOW), Err(StoreError::Changed)));
    assert_eq!(&store.load().unwrap(), session.database());
    assert_eq!(
        store.undo_labels().unwrap().0.as_deref(),
        Some("task.create")
    );

    // The returned session is good for the next edit without reading again; an empty edit stores nothing.
    let nothing = edit(&session, NOW, |_| {});
    let session = store.save_edit(nothing, "nothing", NOW).unwrap();
    let applied = edit(&session, NOW, |edit| {
        save_task(edit, id(2), None, &form("Druhá")).unwrap()
    });
    let session = store.save_edit(applied, "task.create", NOW).unwrap();
    assert_eq!(&store.load().unwrap(), session.database());
    assert_eq!(&store.clock(session.database()).unwrap(), session.clock());
    assert_eq!(store.search("druha", 9).unwrap().hits.len(), 1);
}

/// For a refresh from a school: Undo takes back the student's own edit, and what came since stays.
#[test]
fn an_edit_without_a_label_is_no_step_of_undo() {
    let (_dir, mut store) = new_store();
    for (number, title) in [(1, "Mine"), (2, "School")] {
        save(&mut store, "task.create", NOW, |edit| {
            save_task(edit, id(number), None, &form(title)).unwrap();
        });
    }
    save(&mut store, "task.save", NOW, |edit| {
        change_task(edit, id(1), |form| form.title = "Mine, edited".to_owned());
    });
    let labels = store.undo_labels().unwrap();
    let session = store.session().unwrap();
    let refresh = edit(&session, NOW, |edit| {
        change_task(edit, id(2), |form| form.title = "School, edited".to_owned());
    });
    let session = store.save_edit(refresh, None, NOW).unwrap();
    assert_eq!(&store.load().unwrap(), session.database());
    assert_eq!(store.undo_labels().unwrap(), labels);
    let undone = store.undo(&session, NOW).unwrap().unwrap();
    assert_eq!(undone.label, "task.save");
    assert_eq!(stored(&store, id(1)).title, "Mine");
    assert_eq!(stored(&store, id(2)).title, "School, edited");
}

#[test]
fn undo_and_redo_survive_a_restart_and_are_new_edits() {
    let (dir, mut store) = new_store();
    let empty = store.load().unwrap();
    let task = id(1);
    save(&mut store, "task.create", NOW, |edit| {
        let mut form = form("Referát");
        form.subtasks = vec![SubtaskForm {
            id: id(9),
            title: "Osnova".to_owned(),
            is_done: false,
        }];
        save_task(edit, task, None, &form).unwrap();
    });
    save(&mut store, "task.save", NOW + 1, |edit| {
        change_task(edit, task, |form| {
            form.notes = Some("Strana 12".to_owned());
            form.subtasks[0].title = "Úvod".to_owned();
        });
    });
    save(&mut store, "task.delete", NOW + 2, |edit| {
        delete_task(edit, task).unwrap()
    });
    let deleted = stored(&store, task);
    assert!(deleted.is_deleted());

    // Every step in a process of its own.
    let step = |store: Store, redo: bool, now: i64| {
        drop(store);
        let mut store = open(&dir, A);
        let session = store.session().unwrap();
        let undone = if redo {
            store.redo(&session, now)
        } else {
            store.undo(&session, now)
        };
        let undone = undone.unwrap().unwrap();
        assert_eq!(undone.outcome, Outcome::Done);
        assert_eq!(undone.session.database(), &store.load().unwrap());
        (store, undone.label)
    };
    let (store, label) = step(store, false, NOW + 3);
    assert_eq!(label, "task.delete");
    let back = stored(&store, task);
    assert!(!back.is_deleted() && back.meta.updated_at > deleted.meta.updated_at);
    assert_eq!(back.notes.as_deref(), Some("Strana 12"));
    assert_eq!(store.search("referat", 9).unwrap().hits.len(), 1);

    let (store, label) = step(store, false, NOW + 4);
    assert_eq!(label, "task.save");
    let first = stored(&store, task);
    assert_eq!((first.notes, &*first.subtasks[0].title), (None, "Osnova"));
    let (store, _) = step(store, false, NOW + 5);
    assert!(stored(&store, task).is_deleted());
    assert_eq!(
        store.undo_labels().unwrap(),
        (None, Some("task.create".to_owned()))
    );

    let (store, _) = step(store, true, NOW + 6);
    let (store, label) = step(store, true, NOW + 7);
    assert_eq!(label, "task.save");
    let again = stored(&store, task);
    assert_eq!(
        (again.notes.as_deref(), &*again.subtasks[0].title),
        (Some("Strana 12"), "Úvod")
    );
    let (store, _) = step(store, true, NOW + 8);
    assert!(stored(&store, task).is_deleted());
    let (mut store, label) = step(store, false, NOW + 9);
    assert_eq!(label, "task.delete");

    // A new edit ends the redo.
    assert!(store.undo_labels().unwrap().1.is_some());
    save(&mut store, "task.create", NOW + 10, |edit| {
        save_task(edit, id(2), None, &form("Iná")).unwrap();
    });
    assert_eq!(store.undo_labels().unwrap().1, None);
    let session = store.session().unwrap();
    assert!(store.redo(&session, NOW).unwrap().is_none());
    // Tombstones stay, as everywhere.
    assert!(store.load().unwrap().tasks.len() > empty.tasks.len());
}

#[test]
fn an_undo_leaves_what_was_changed_since() {
    let (_dir, mut store) = new_store();
    let task = id(1);
    save(&mut store, "task.create", NOW, |edit| {
        save_task(edit, task, None, &form("Názov")).unwrap();
    });
    let before = store.load().unwrap();
    save(&mut store, "task.save", NOW + 1, |edit| {
        change_task(edit, task, |form| {
            form.title = "Môj názov".to_owned();
            form.notes = Some("moja poznámka".to_owned());
        });
    });
    // Another device renames the task later. Sync will store that with `apply`.
    let session = store.session().unwrap();
    let other = edit(&session, NOW + 2, |edit| {
        change_task(edit, task, |form| form.title = "Cudzí názov".to_owned());
    });
    let changes: Vec<_> = other.changes.iter().map(Into::into).collect();
    store.apply(&changes, &other.clock).unwrap();

    let session = store.session().unwrap();
    assert_eq!(
        store.undo(&session, NOW + 3).unwrap().unwrap().outcome,
        Outcome::Done
    );
    let now = stored(&store, task);
    assert_eq!(
        (&*now.title, now.notes),
        ("Cudzí názov", before.tasks[0].notes.clone())
    );

    // Nothing left to take back: said, not hidden, and the entry is gone.
    save(&mut store, "task.save", NOW + 4, |edit| {
        change_task(edit, task, |form| form.title = "Znova".to_owned());
    });
    let session = store.session().unwrap();
    let other = edit(&session, NOW + 5, |edit| {
        change_task(edit, task, |form| form.title = "Cudzí".to_owned());
    });
    let changes: Vec<_> = other.changes.iter().map(Into::into).collect();
    store.apply(&changes, &other.clock).unwrap();
    let session = store.session().unwrap();
    let undone = store.undo(&session, NOW + 6).unwrap().unwrap();
    assert_eq!(
        (undone.outcome, &*undone.label),
        (Outcome::NothingLeft, "task.save")
    );
    assert_eq!(
        store.undo_labels().unwrap(),
        (Some("task.create".to_owned()), None)
    );
}

#[test]
fn undo_follows_the_rules_of_the_core() {
    // The next task of a repeating one stays.
    let (_dir, mut store) = new_store();
    let task = id(1);
    save(&mut store, "task.create", NOW, |edit| {
        let mut form = form("Slovíčka");
        form.due = DueChoice::Date(date("2027-01-14"));
        form.repeat = Some(RepeatRule::from_json_text(
            r#"{"frequency":"weekly","interval":1,"weekdays":[]}"#,
        ));
        save_task(edit, task, None, &form).unwrap();
    });
    save(&mut store, "task.complete", NOW + 1, |edit| {
        complete_task(edit, task).unwrap()
    });
    let session = store.session().unwrap();
    assert_eq!(session.database().tasks.len(), 2);
    let session = store.undo(&session, NOW + 2).unwrap().unwrap().session;
    assert!(
        session
            .database()
            .tasks
            .iter()
            .all(|task| !task.is_deleted() && task.completed_at.is_none())
    );

    // The same result as the undo of the core, for an edit of many records.
    let (_dir, mut store) = new_store();
    store.import(&golden(), NOW).unwrap();
    let session = store.session().unwrap();
    let subject: Id<Subject> = session.database().lessons[0].subject_id;
    let applied = edit(&session, NOW + 1, |edit| {
        delete_subject(edit, subject).unwrap();
    });
    assert!(applied.changes.len() > 3);
    let after = Session::clone(
        &store
            .save_edit(applied.clone(), "subject.delete", NOW + 1)
            .unwrap(),
    );
    let by_core = edit(&after, NOW + 2, |edit| {
        tabula_core::mutations::undo(edit, &applied.undo).unwrap();
    });
    store.undo(&after, NOW + 2).unwrap().unwrap();
    assert_eq!(store.load().unwrap().encode(), by_core.database.encode());
}

#[test]
fn an_undo_gives_a_link_back_to_an_archived_timetable() {
    let (dir, mut store) = new_store();
    store.import(&golden(), NOW).unwrap();
    let archived = id(50);
    let session = store.session().unwrap();
    let exams = &session.database().exams;
    let exam = exams
        .iter()
        .find(|exam| exam.subject_id.is_some())
        .unwrap()
        .clone();
    save(&mut store, "setup", NOW + 1, |edit| {
        let mut timetable = edit.database().timetables[0].clone();
        timetable.id = archived;
        edit.put(&timetable).unwrap();
        let mut exam = exam.clone();
        exam.timetable_id = Some(archived);
        edit.put(&exam).unwrap();
    });
    save(&mut store, "timetable.archive", NOW + 2, |edit| {
        archive_timetable(edit, archived).unwrap();
    });
    save(&mut store, "subject.delete", NOW + 3, |edit| {
        delete_subject(edit, exam.subject_id.unwrap()).unwrap();
    });
    let link = |store: &Store| {
        let database = store.load().unwrap();
        let mut exams = database.exams.iter();
        exams.find(|item| item.id == exam.id).unwrap().subject_id
    };
    assert_eq!(link(&store), None);
    // Read back from the file
    drop(store);
    let mut store = open(&dir, A);
    let session = store.session().unwrap();
    let undone = store.undo(&session, NOW + 4).unwrap().unwrap();
    assert_eq!(
        (undone.outcome, &*undone.label),
        (Outcome::Done, "subject.delete")
    );
    assert_eq!(link(&store), exam.subject_id);
}

#[test]
fn a_refused_undo_is_reported_and_does_not_block_older_ones() {
    let (_dir, mut store) = new_store();
    store.import(&golden(), NOW).unwrap();
    let session = store.session().unwrap();
    let mut exam = session.database().exams[0].clone();
    let timetable = exam.timetable_id.unwrap();
    save(&mut store, "task.create", NOW + 1, |edit| {
        save_task(edit, id(1), None, &form("Staršia")).unwrap();
    });
    save(&mut store, "exam.save", NOW + 2, |edit| {
        exam.title = "Iný názov".to_owned();
        edit.put(&exam).unwrap();
    });
    // Another device archives the timetable.
    let session = store.session().unwrap();
    let other = edit(&session, NOW + 3, |edit| {
        archive_timetable(edit, timetable).unwrap()
    });
    let changes: Vec<Change> = other.changes.iter().map(Into::into).collect();
    store.apply(&changes, &other.clock).unwrap();

    let session = store.session().unwrap();
    let refused = store.undo(&session, NOW + 4).unwrap().unwrap();
    assert_eq!(
        refused.outcome,
        Outcome::Refused(EditError::Archived(timetable))
    );
    assert_eq!(refused.label, "exam.save");
    assert_eq!(&store.load().unwrap(), session.database());
    let undone = store.undo(&refused.session, NOW + 5).unwrap().unwrap();
    assert_eq!(
        (undone.outcome, &*undone.label),
        (Outcome::Done, "task.create")
    );
}

#[test]
fn an_undo_names_what_it_skipped_and_passes_warnings_on() {
    let (_dir, mut store) = new_store();
    save(&mut store, "task.create", NOW, |edit| {
        for number in [1, 2] {
            save_task(edit, id(number), None, &form("Názov")).unwrap();
        }
    });
    save(&mut store, "task.save", NOW + 1, |edit| {
        for number in [1, 2] {
            change_task(edit, id(number), |form| form.title = "Iný".to_owned());
        }
    });
    // Another device deletes the first one.
    let session = store.session().unwrap();
    let other = edit(&session, NOW + 2, |edit| delete_task(edit, id(1)).unwrap());
    let changes: Vec<Change> = other.changes.iter().map(Into::into).collect();
    store.apply(&changes, &other.clock).unwrap();
    let tombstone = stored(&store, id(1));
    let session = store.session().unwrap();
    let undone = store.undo(&session, NOW + 3).unwrap().unwrap();
    let first: Id<TaskItem> = id(1);
    assert_eq!(undone.outcome, Outcome::Done);
    let left = Skipped {
        entity: EntityType::Task,
        id: first.uuid(),
        reason: SkipReason::DeletedSince,
    };
    assert_eq!(undone.skipped, [left]);
    let second: Id<TaskItem> = id(2);
    assert_eq!(
        undone.changed,
        [(RecordType::Planner(EntityType::Task), second.uuid())]
    );
    assert!(undone.warnings.is_empty());
    assert_eq!(stored(&store, id(1)), tombstone);
    assert_eq!(stored(&store, id(2)).title, "Názov");

    // An imported file has a grade with an error; deleting it repairs that, and the undo brings it back.
    let (_dir, mut store) = new_store();
    let mut file = golden();
    let subject = file.subjects[0].clone();
    let grade = tabula_core::Grade {
        id: id(3),
        meta: subject.meta.clone(),
        timetable_id: subject.timetable_id,
        subject_id: subject.id,
        title: "Test".to_owned(),
        value_hundredths: 100,
        weight_hundredths: -100,
        date: date("2027-01-12"),
        exam_id: None,
        extra: Default::default(),
    };
    file.grades.push(grade);
    store.import(&file, NOW).unwrap();
    let session = save(&mut store, "grade.delete", NOW + 1, |edit| {
        edit.delete::<tabula_core::Grade>(id(3)).unwrap();
    });
    let undone = store.undo(&session, NOW + 2).unwrap().unwrap();
    assert_eq!(undone.outcome, Outcome::Done);
    assert!(!undone.warnings.is_empty());
}

#[test]
fn a_session_of_another_store_is_refused() {
    let ((dir_a, mut a), (_dir_b, mut b)) = (new_store(), new_store());
    let of_b = b.session().unwrap();
    let applied = edit(&of_b, NOW, |edit| {
        save_task(edit, id(1), None, &form("Tajomstvo B")).unwrap()
    });
    // Both stores have the same number of writes.
    let result = a.save_edit(applied.clone(), "task.create", NOW);
    assert!(matches!(result, Err(StoreError::Changed)));
    assert!(matches!(a.undo(&of_b, NOW), Err(StoreError::Changed)));
    assert!(a.load().unwrap().tasks.is_empty());
    let next = b.save_edit(applied, "task.create", NOW).unwrap();
    assert!(matches!(a.undo(&next, NOW), Err(StoreError::Changed)));

    // Same content, same number of writes, and A has a good session of its own: the edit is still one of B.
    let ((_dir_c, mut c), (_dir_d, d)) = (new_store(), new_store());
    let (of_c, of_d) = (c.session().unwrap(), d.session().unwrap());
    let made_on_d = edit(&of_d, NOW, |edit| {
        save_task(edit, id(1), None, &form("Tajomstvo D")).unwrap()
    });
    let result = c.save_edit(made_on_d.clone(), "task.create", NOW);
    assert!(matches!(result, Err(StoreError::Changed)));
    let note = c.create_linked_task(made_on_d, None, "task.create", NOW);
    assert!(note.is_err());
    assert!(c.load().unwrap().tasks.is_empty());
    let own = edit(&of_c, NOW, |edit| {
        save_task(edit, id(1), None, &form("Vlastná")).unwrap()
    });
    c.save_edit(own, "task.create", NOW).unwrap();

    // The same directory before and after a restore, and before and after a restart
    let before = a.session().unwrap();
    let applied = edit(&before, NOW, |edit| {
        save_task(edit, id(1), None, &form("Stará")).unwrap()
    });
    let backup = a.backup(Reason::Manual, NOW).unwrap();
    drop(a);
    let mut a = restore(dir_a.path(), &backup.path, B, NOW).unwrap();
    let result = a.save_edit(applied.clone(), "task.create", NOW);
    assert!(matches!(result, Err(StoreError::Changed)));
    drop(a);
    let mut a = open(&dir_a, A);
    let result = a.save_edit(applied, "task.create", NOW);
    assert!(matches!(result, Err(StoreError::Changed)));
}

#[test]
fn clearing_says_when_a_reader_keeps_the_text() {
    let (dir, mut store) = new_store();
    save(&mut store, "task.create", NOW, |edit| {
        let form = TaskForm {
            notes: Some("TAJNETAJNE".to_owned()),
            ..form("Denník")
        };
        save_task(edit, id(1), None, &form).unwrap();
    });
    save(&mut store, "task.save", NOW + 1, |edit| {
        change_task(edit, id(1), |form| form.notes = Some("nič".to_owned()));
    });
    let reader = Connection::open(dir.path().join("tabula.db")).unwrap();
    reader
        .execute_batch("BEGIN; SELECT count(*) FROM entities;")
        .unwrap();
    let start = std::time::Instant::now();
    assert_eq!(store.clear_undo().unwrap(), Cleared::HeldByReader);
    assert!(start.elapsed() < Duration::from_secs(2));
    assert!(is_in_files(dir.path(), "TAJNETAJNE"));
    // The next write tries again.
    drop(reader);
    save(&mut store, "task.create", NOW + 2, |edit| {
        save_task(edit, id(2), None, &form("Iná")).unwrap();
    });
    assert!(!is_in_files(dir.path(), "TAJNETAJNE"));
    assert_eq!(store.expire_journals(NOW).unwrap(), Cleared::Gone);
}

#[test]
fn expiry_runs_in_an_open_app_and_survives_a_wrong_clock() {
    let (_dir, mut store) = new_store();
    let create = |store: &mut Store, number: u8, now: i64| {
        save(store, "task.create", now, |edit| {
            save_task(edit, id(number), None, &form("Úloha")).unwrap();
        })
    };
    // Undo itself does not reach further back than 30 days, and neither does the daily look.
    create(&mut store, 1, NOW);
    pass_days(&mut store, NOW, 29);
    assert!(store.undo_labels().unwrap().0.is_some());
    let session = store.session().unwrap();
    assert!(store.undo(&session, NOW + 31 * DAY).unwrap().is_none());

    // One start ten years ahead costs 14 days at most, and going back costs nothing.
    let now = NOW + 31 * DAY;
    create(&mut store, 2, now);
    let _ = store.expire_journals(now + 3_650 * DAY).unwrap();
    let _ = store.expire_journals(now).unwrap();
    pass_days(&mut store, now, 15);
    assert!(store.undo_labels().unwrap().0.is_some());
    pass_days(&mut store, now + 15 * DAY, 2);
    assert_eq!(store.undo_labels().unwrap().0, None);

    // Written while the clock was ahead: 30 days all the same.
    create(&mut store, 3, now + 3_650 * DAY);
    pass_days(&mut store, now, 30);
    assert!(store.undo_labels().unwrap().0.is_some());
    // The step back to the right clock counted as nothing.
    pass_days(&mut store, now + 30 * DAY, 2);
    assert_eq!(store.undo_labels().unwrap().0, None);
}

#[test]
fn set_aside_is_bounded_and_has_no_undo_journal() {
    let (dir, mut store) = new_store();
    save(&mut store, "task.create", NOW, |edit| {
        let form = TaskForm {
            notes: Some("TAJNETAJNE".to_owned()),
            ..form("Denník")
        };
        save_task(edit, id(1), None, &form).unwrap();
    });
    save(&mut store, "task.save", NOW + 1, |edit| {
        change_task(edit, id(1), |form| form.notes = Some("nič".to_owned()));
    });
    let backup = store.backup(Reason::Manual, NOW).unwrap();
    drop(store);
    let folder = dir.path().join("set-aside");
    let count = || fs::read_dir(&folder).unwrap().count();
    for number in 0..13 {
        drop(restore(dir.path(), &backup.path, B, NOW + number).unwrap());
    }
    assert_eq!(count(), 10);
    // A clock that is ten years ahead takes nothing away.
    drop(restore(dir.path(), &backup.path, B, NOW + 3_650 * DAY).unwrap());
    assert_eq!(count(), 10);
    assert!(folder.join((NOW + 3_650 * DAY).to_string()).exists());
    assert!(!is_in_files(&folder, "TAJNETAJNE"));
    // After 30 days only the newest is left, and it stays.
    let mut store = open(&dir, A);
    pass_days(&mut store, NOW, 31);
    assert_eq!(count(), 1);
    pass_days(&mut store, NOW + 31 * DAY, 100);
    assert_eq!(count(), 1);
    assert!(folder.join((NOW + 3_650 * DAY).to_string()).exists());
}

#[test]
fn a_new_lock_file_starts_the_ages_again() {
    let (dir, mut store) = new_store();
    pass_days(&mut store, NOW, 100);
    save(&mut store, "task.create", NOW + 100 * DAY, |edit| {
        save_task(edit, id(1), None, &form("Úloha")).unwrap();
    });
    drop(store);
    fs::remove_file(dir.path().join("tabula.lock")).unwrap();
    let mut store = Store::open(dir.path(), A, NOW + 101 * DAY).unwrap();
    assert!(store.undo_labels().unwrap().0.is_some());
    pass_days(&mut store, NOW + 101 * DAY, 31);
    assert_eq!(store.undo_labels().unwrap().0, None);
}

#[test]
fn the_undo_journal_of_a_replaced_database_is_emptied() {
    let (dir, mut store) = new_store();
    let backup = store.backup(Reason::Manual, NOW).unwrap();
    save(&mut store, "task.create", NOW, |edit| {
        save_task(edit, id(1), None, &form("Denník")).unwrap();
    });
    drop(store);
    drop(restore(dir.path(), &backup.path, B, NOW).unwrap());
    let old = dir
        .path()
        .join("set-aside")
        .join(NOW.to_string())
        .join("tabula.db");
    let conn = Connection::open(old).unwrap();
    let rows = |table: &str| -> i64 {
        conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .unwrap()
    };
    assert_eq!((rows("edit_journal"), rows("entities")), (0, 1));
}

#[test]
fn an_import_is_written_down_as_a_whole_and_the_oldest_go_first() {
    let (dir, mut store) = new_store();
    let base = save(&mut store, "task.create", NOW, |edit| {
        let form = TaskForm {
            notes: Some("x".repeat(9 << 20)),
            ..form("Veľká")
        };
        save_task(edit, id(1), None, &form).unwrap();
    });
    let query = |sql: &str| -> i64 {
        let conn = Connection::open(dir.path().join("tabula.db")).unwrap();
        conn.query_row(sql, [], |row| row.get(0)).unwrap()
    };
    let mut from = base;
    let mut import = |store: &mut Store, letter: &str, now: i64| {
        let file = edit(&from, now, |edit| {
            change_task(edit, id(1), |form| {
                form.notes = Some(letter.repeat(9 << 20))
            });
            save_task(edit, id(now as u8), None, &form("Nová")).unwrap();
        });
        let changes = file.changes.len();
        store.import(&file.database, now).unwrap();
        from = store.session().unwrap();
        changes
    };
    assert_eq!(import(&mut store, "y", NOW + 1), 2);
    assert_eq!(query("SELECT count(*) FROM import_batches"), 1);
    assert_eq!(query("SELECT count(*) FROM import_created"), 1);
    assert_eq!(
        query("SELECT count(*) FROM overwritten_values WHERE kept_clock > lost_clock"),
        1
    );
    let batch = store.overwritten_values().unwrap()[0].batch;
    // 9 MB more is over the limit: the whole older import goes, the newest stays.
    import(&mut store, "z", NOW + 2);
    let values = store.overwritten_values().unwrap();
    assert!(values.len() == 1 && values[0].batch > batch);
    assert_eq!(query("SELECT count(*) FROM import_created"), 1);
    let _ = store.clear_overwritten_values().unwrap();
    assert_eq!(query("SELECT count(*) FROM import_created"), 0);
}

trait FromText: tabula_core::JsonCodec {
    fn from_json_text(text: &str) -> Self {
        Self::from_json(&Json::parse(text.as_bytes()).unwrap()).unwrap()
    }
}
impl FromText for RepeatRule {}

fn count(store: &mut Store) -> usize {
    let mut session = store.session().unwrap();
    let mut count = 0;
    while let Some(undone) = store.undo(&session, NOW).unwrap() {
        session = undone.session;
        count += 1;
    }
    count
}

#[test]
fn the_undo_journal_is_bounded() {
    // By number
    let (dir, mut store) = new_store();
    for number in 0..60 {
        save(&mut store, "task.create", NOW, |edit| {
            save_task(edit, id(number), None, &form("Úloha")).unwrap();
        });
    }
    assert_eq!(count(&mut store), 50);

    // By age, at the next start and with the next edit
    let edit_at = |store: &mut Store, number: u8, now: i64| {
        save(store, "task.create", now, |edit| {
            save_task(edit, id(100 + number), None, &form("Staršia")).unwrap();
        });
    };
    edit_at(&mut store, 0, NOW);
    pass_days(&mut store, NOW, 20);
    edit_at(&mut store, 1, NOW + 20 * DAY);
    pass_days(&mut store, NOW + 20 * DAY, 11);
    edit_at(&mut store, 2, NOW + 31 * DAY);
    pass_days(&mut store, NOW + 31 * DAY, 19);
    drop(store);
    let mut store = Store::open(dir.path(), A, NOW + 52 * DAY).unwrap();
    assert_eq!(count(&mut store), 1);

    // By size; the newest stays although it is too large alone
    for (number, megabytes) in [(3, 3), (4, 3), (5, 3), (6, 9)] {
        save(&mut store, "task.create", NOW, |edit| {
            let mut form = form("Veľká");
            form.notes = Some("x".repeat(megabytes << 20));
            save_task(edit, id(100 + number), None, &form).unwrap();
        });
        let kept: i64 = Connection::open(dir.path().join("tabula.db"))
            .unwrap()
            .query_row("SELECT count(*) FROM edit_journal", [], |row| row.get(0))
            .unwrap();
        assert_eq!(kept, [1, 2, 2, 1][usize::from(number) - 3]);
    }
}

fn is_in_files(dir: &Path, needle: &str) -> bool {
    fs::read_dir(dir).unwrap().any(|entry| {
        let path = entry.unwrap().path();
        // Another process may not read the locked file, and it holds no text.
        !path.ends_with("tabula.lock")
            && if path.is_dir() {
                is_in_files(&path, needle)
            } else {
                let bytes = fs::read(path).unwrap();
                bytes
                    .windows(needle.len())
                    .any(|part| part == needle.as_bytes())
            }
    })
}

#[test]
fn old_text_leaves_the_files_when_the_journal_is_cleared_and_never_enters_a_backup() {
    let (dir, mut store) = new_store();
    let task = id(1);
    save(&mut store, "task.create", NOW, |edit| {
        let mut form = form("Denník");
        form.notes = Some("TAJNETAJNE".to_owned());
        save_task(edit, task, None, &form).unwrap();
    });
    save(&mut store, "task.save", NOW + 1, |edit| {
        change_task(edit, task, |form| form.notes = Some("nič".to_owned()));
    });
    let backup = store.backup(Reason::Manual, NOW).unwrap();
    assert!(!is_in_files(&dir.path().join("backups"), "TAJNETAJNE"));
    assert!(is_in_files(dir.path(), "TAJNETAJNE"));
    assert!(store.undo_labels().unwrap().0.is_some());
    assert_eq!(store.clear_undo().unwrap(), Cleared::Gone);
    assert_eq!(store.undo_labels().unwrap(), (None, None));
    assert!(!is_in_files(dir.path(), "TAJNETAJNE"));
    drop(store);

    // After a restore there is nothing to undo.
    let store = restore(dir.path(), &backup.path, B, NOW).unwrap();
    assert_eq!(store.undo_labels().unwrap(), (None, None));
    assert_eq!(stored(&store, task).notes.as_deref(), Some("nič"));
}

#[test]
fn an_import_keeps_replaced_values_and_ends_the_undo() {
    let (dir, mut store) = new_store();
    let task = id(1);
    let sub = id(9);
    let base = save(&mut store, "task.create", NOW, |edit| {
        let mut form = form("Pôvodná");
        form.notes = Some("moja poznámka".to_owned());
        form.subtasks = vec![SubtaskForm {
            id: sub,
            title: "Krok".to_owned(),
            is_done: false,
        }];
        save_task(edit, task, None, &form).unwrap();
        save_task(edit, id(2), None, &form).unwrap();
    });
    let file = edit(&base, NOW + 1, |edit| {
        change_task(edit, task, |form| {
            form.title = "Z telefónu".to_owned();
            form.notes = None;
            form.subtasks[0].title = "Iný krok".to_owned();
        });
        delete_task(edit, id(2)).unwrap();
    });
    let import = |store: &mut Store, file: &Database| {
        let merged = merge_databases(&store.load().unwrap(), file).unwrap();
        store.import(&merged, NOW + 2).unwrap();
    };
    import(&mut store, &file.database);
    assert_eq!(store.undo_labels().unwrap(), (None, None));
    let values = store.overwritten_values().unwrap();
    let find = |field: &str, has_child: bool| {
        let mut values = values.iter();
        values
            .find(|value| value.field == field && value.child.is_some() == has_child)
            .unwrap()
            .clone()
    };
    assert_eq!(values.len(), 4, "{values:?}");
    assert_eq!(find("title", false).lost, Some(Json::from("Pôvodná")));
    // The same file again replaces nothing.
    import(&mut store, &file.database);
    assert_eq!(store.overwritten_values().unwrap(), values);

    // They survive a restart and a restore, and each comes back as an edit.
    let backup = store.backup(Reason::Manual, NOW).unwrap();
    drop(store);
    let mut store = restore(dir.path(), &backup.path, B, NOW).unwrap();
    assert_eq!(store.overwritten_values().unwrap(), values);
    let mut session = store.session().unwrap();
    for value in &values {
        session = store
            .restore_overwritten(&session, value.number, "import.restore", NOW + 3)
            .unwrap();
    }
    let now = stored(&store, task);
    assert_eq!(
        (&*now.title, now.notes.as_deref()),
        ("Pôvodná", Some("moja poznámka"))
    );
    assert_eq!(now.subtasks[0].title, "Krok");
    assert!(!stored(&store, id(2)).is_deleted());
    assert!(store.overwritten_values().unwrap().is_empty());
    let gone = store.restore_overwritten(&session, values[0].number, "import.restore", NOW);
    assert!(matches!(gone, Err(StoreError::NoSuchEntry(_))));
    // Restoring wins over the file on every device, and can be undone.
    let merged = merge_databases(&file.database, session.database()).unwrap();
    assert_eq!(merged.encode(), session.database().encode());
    store.undo(&session, NOW + 4).unwrap().unwrap();
}

#[test]
fn replaced_values_roll_over_and_a_deleted_record_has_to_come_back_first() {
    let (dir, mut store) = new_store();
    let base = save(&mut store, "task.create", NOW, |edit| {
        save_task(edit, id(1), None, &form("Pôvodná")).unwrap();
    });
    let file = edit(&base, NOW + 1, |edit| {
        change_task(edit, id(1), |form| form.title = "Z telefónu".to_owned());
    });
    store.import(&file.database, NOW).unwrap();
    let session = save(&mut store, "task.delete", NOW + 2, |edit| {
        delete_task(edit, id(1)).unwrap()
    });
    let number = store.overwritten_values().unwrap()[0].number;
    let result = store.restore_overwritten(&session, number, "import.restore", NOW);
    assert!(matches!(
        result,
        Err(StoreError::Edit(EditError::Deleted { .. }))
    ));
    pass_days(&mut store, NOW, 89);
    drop(store);
    let store = Store::open(dir.path(), A, NOW + 90 * DAY).unwrap();
    assert_eq!(store.overwritten_values().unwrap().len(), 1);
    drop(store);
    let mut store = Store::open(dir.path(), A, NOW + 91 * DAY).unwrap();
    assert!(store.overwritten_values().unwrap().is_empty());
    assert_eq!(store.clear_overwritten_values().unwrap(), Cleared::Gone);
}

#[test]
fn a_linked_task_names_its_note() {
    let (_dir, mut store) = new_store();
    let note = SourceNote {
        page_id: id(7),
        block_id: "b-1".to_owned(),
    };
    let session = store.session().unwrap();
    let linked = |note: Option<SourceNote>| {
        edit(&session, NOW, |edit| {
            let form = TaskForm {
                source_note: note,
                ..form("Z poznámky")
            };
            save_task(edit, id(1), None, &form).unwrap();
        })
    };
    let result = store.create_linked_task(linked(None), None, "task.create", NOW);
    assert!(matches!(result, Err(StoreError::NotALinkedTask)));
    assert!(store.load().unwrap().tasks.is_empty());
    let applied = linked(Some(note.clone()));
    let session = store
        .create_linked_task(applied, None, "task.create", NOW)
        .unwrap();
    assert_eq!(stored(&store, id(1)).source_note, Some(note));
    // One undo takes the whole creation back.
    store.undo(&session, NOW + 1).unwrap().unwrap();
    assert!(stored(&store, id(1)).is_deleted());
}

const TASKS: u8 = 30;

/// Not a test: edits, undoes and repeats without end, for `killing_an_edit_or_an_undo_never_splits_it` to kill.
#[test]
#[ignore = "helper process"]
fn endless_editor() {
    let Ok(dir) = std::env::var("TABULA_STORE_KILL_DIR") else {
        return;
    };
    let mut store = Store::open(Path::new(&dir), A, NOW).unwrap();
    let mut session = store.session().unwrap();
    let first = session
        .database()
        .tasks
        .first()
        .map_or(0, |task| task.title.parse().unwrap());
    let say = |what: &str| writeln!(std::io::stderr(), "{what}").unwrap();
    for round in first + 1..=u32::MAX {
        let title = round.to_string();
        let applied = edit(&session, NOW, |edit| {
            for number in 0..TASKS {
                if edit
                    .database()
                    .tasks
                    .iter()
                    .any(|task| task.id == id(number))
                {
                    change_task(edit, id(number), |form| {
                        form.title = title.clone();
                        form.notes = Some(title.repeat(1_000));
                    });
                } else {
                    save_task(edit, id(number), None, &form(&title)).unwrap();
                }
            }
        });
        session = store.save_edit(applied, &*title, NOW).unwrap();
        say("edit");
        if round > 1 {
            session = store.undo(&session, NOW).unwrap().unwrap().session;
            say("undo");
            session = store.redo(&session, NOW).unwrap().unwrap().session;
            say("redo");
        }
    }
}

/// `TABULA_STORE_KILLS=200 cargo test -p tabula-store --test journal killing -- --nocapture`
#[test]
fn killing_an_edit_or_an_undo_never_splits_it() {
    let kills: u32 = std::env::var("TABULA_STORE_KILLS").map_or(12, |text| text.parse().unwrap());
    let dir = tempfile::tempdir().unwrap();
    let mut after = std::collections::BTreeMap::new();
    for number in 0..kills {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["endless_editor", "--exact", "--ignored", "--nocapture"])
            .env("TABULA_STORE_KILL_DIR", dir.path())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
        let mut last = String::new();
        // Past the first round, then in turn during an undo, a redo and an edit.
        let mut wanted = 4 + number % 3;
        while wanted > 0 {
            let line = lines.next().expect("the editor stopped by itself").unwrap();
            if ["edit", "undo", "redo"].contains(&&*line) {
                last = line;
                wanted -= 1;
            }
        }
        std::thread::sleep(Duration::from_micros(u64::from(number * 977 % 12_000)));
        child.kill().unwrap();
        child.wait().unwrap();
        *after.entry(last).or_insert(0) += 1;

        // The records are of one round, and the journal is of the same one.
        let mut store = open(&dir, A);
        let session = store.session().unwrap();
        let round = |database: &Database| -> u32 {
            let tasks = &database.tasks;
            assert_eq!(tasks.len(), usize::from(TASKS));
            assert!(tasks.iter().all(|task| task.title == tasks[0].title));
            tasks[0].title.parse().unwrap()
        };
        let now = round(session.database());
        let (undo, redo) = store.undo_labels().unwrap();
        assert_eq!(undo, Some(now.to_string()));
        assert!(redo.is_none() || redo == Some((now + 1).to_string()));
        assert_eq!(
            store.clock(session.database()).unwrap().last(),
            session.clock().last()
        );
        if now > 1 {
            let undone = store.undo(&session, NOW).unwrap().unwrap();
            assert_eq!(round(undone.session.database()), now - 1);
            let undone = store.redo(&undone.session, NOW).unwrap().unwrap();
            assert_eq!(round(undone.session.database()), now);
        }
    }
    println!("{kills} kills, 0 failures; last finished step before the kill: {after:?}");
}
