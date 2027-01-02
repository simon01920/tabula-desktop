// SPDX-License-Identifier: AGPL-3.0-only
//! A refresh from a school through the one way to write: it is no step of undo, and the student's own steps stay.

use tabula_core::mutations::timetables::archive_timetable;
use tabula_core::mutations::{EditError, Editing};
use tabula_core::{Id, Json, JsonCodec, Lesson, Record};
use tabula_school::SchoolSnapshot;
use tabula_school::planner::{Answer, SchoolSyncError};
use tabula_school::sync::{delete_school_data, sync};

use super::edits::Run;
use crate::state::school::SchoolError;
use crate::state::{ChangeError, Changed, Step};

/// A class with maths on Monday in this room, and physics on Tuesday if it is wanted.
fn answer(room: &str, has_physics: bool) -> SchoolSnapshot {
    let lesson = |name: &str, weekday: u8, room: &str| {
        format!(
            r#"{{"externalID":"{name}","subjectID":"{name}","weekday":{weekday},"span":1,"start":"08:00","end":"08:45","room":"{room}"}}"#
        )
    };
    let mut lessons = vec![lesson("Maths", 1, room)];
    lessons.extend(has_physics.then(|| lesson("Physics", 2, "P")));
    let json = format!(
        r#"{{"version":1,"source":"edupage","scope":"s","name":"1.A","subjects":[{{"externalID":"Maths","name":"Maths"}},
        {{"externalID":"Physics","name":"Physics"}}],"timetable":{{"periods":[],"days":[1,2,3,4,5],"lessons":[{}]}}}}"#,
        lessons.join(",")
    );
    SchoolSnapshot::from_json(&Json::parse(json.as_bytes()).expect("JSON")).expect("snapshot")
}

impl Run {
    fn sync(
        &self,
        label: Option<&'static str>,
        previous: Option<&SchoolSnapshot>,
        current: &SchoolSnapshot,
        is_confirmed: bool,
    ) -> Result<Changed, SchoolError> {
        self.sync_school(label, |edit| {
            let answer = Answer {
                previous,
                current,
                is_confirmed,
                today: Some(edit.today()),
            };
            sync(edit, &answer, None)
        })
    }

    fn refresh(&self, previous: &SchoolSnapshot, current: &SchoolSnapshot) -> Changed {
        self.sync(None, Some(previous), current, true)
            .expect("refresh")
    }

    fn lesson(&self, name: &str) -> Lesson {
        let id: Id<Lesson> = answer("", true).id("lesson", name);
        let data = self.data().expect("data");
        data.lessons
            .iter()
            .find(|lesson| lesson.id == id)
            .expect("lesson")
            .clone()
    }

    /// The student writes a note on a lesson.
    fn note(&self, name: &str) {
        let mut lesson = self.lesson(name);
        lesson.notes = Some("mine".to_owned());
        let change = |edit: &mut Editing| -> Result<(), EditError> { edit.put(&lesson) };
        self.change(Step::Edit(Some("lesson.save"), &change))
            .expect("saved");
    }

    fn labels(&self) -> (Option<String>, Option<String>) {
        self.undo_labels().expect("labels")
    }
}

const CONNECT: Option<&str> = Some("school.connect");

fn connected(first: &SchoolSnapshot) -> Run {
    let run = Run::new();
    run.sync(CONNECT, None, first, false).expect("connected");
    run
}

#[test]
fn undo_after_a_refresh_takes_back_the_last_step_of_the_student() {
    let (first, second) = (answer("A", true), answer("B", true));
    let run = connected(&first);
    run.note("Maths");
    let before = run.labels();
    assert_eq!(before, (Some("lesson.save".to_owned()), None));

    let changed = run.refresh(&first, &second);
    assert_eq!((changed.label, changed.changed.len()), (None, 1));
    assert_eq!(run.labels(), before, "the refresh is no step");
    let room = |run: &Run| run.lesson("Maths").room;
    assert_eq!(room(&run).as_deref(), Some("B"));

    let undone = run.change(Step::Undo).expect("undo");
    assert_eq!(undone.label.as_deref(), Some("lesson.save"));
    assert_eq!(run.lesson("Maths").notes, None);
    assert_eq!(
        room(&run).as_deref(),
        Some("B"),
        "what the school brought stays"
    );

    // A refresh leaves the way to repeat it open, too.
    run.refresh(&second, &first);
    assert_eq!(run.labels().1.as_deref(), Some("lesson.save"));
    run.change(Step::Redo).expect("redo");
    assert_eq!(run.lesson("Maths").notes.as_deref(), Some("mine"));
    assert_eq!(room(&run).as_deref(), Some("A"));
}

#[test]
fn the_same_answer_again_writes_nothing() {
    let (first, second) = (answer("A", true), answer("B", true));
    let run = connected(&first);
    assert!(!run.refresh(&first, &second).changed.is_empty());
    let before = run.data().expect("data").to_json();
    let again = run.refresh(&second, &second);
    assert!(again.changed.is_empty());
    assert_eq!(run.data().expect("data").to_json(), before);
}

#[test]
fn a_lesson_that_the_school_removed_keeps_the_note_of_the_student() {
    let (first, second) = (answer("A", true), answer("A", false));
    let run = connected(&first);
    run.note("Physics");
    run.refresh(&first, &second);
    let lesson = run.lesson("Physics");
    assert!(!lesson.is_deleted(), "its past stays");
    assert_eq!(lesson.notes.as_deref(), Some("mine"));
    // The student takes the note back; the lesson stays ended.
    run.change(Step::Undo).expect("undo");
    let after = run.lesson("Physics");
    assert_eq!((after.notes, after.validity), (None, lesson.validity));
}

#[test]
fn an_answer_that_lost_much_changes_nothing_until_it_is_confirmed() {
    let first = answer("A", true);
    let run = connected(&first);
    let mut empty = first.clone();
    empty.timetable.as_mut().expect("timetable").lessons.clear();
    let before = run.data().expect("data").to_json();
    let refused = run.sync(None, Some(&first), &empty, false);
    let expected = SchoolSyncError::SuspiciousAnswer;
    assert!(matches!(refused, Err(SchoolError::School(error)) if error == expected));
    assert_eq!(run.data().expect("data").to_json(), before);
    run.refresh(&first, &empty);
    assert_ne!(run.data().expect("data").to_json(), before);
}

/// What the student starts is a step: connecting, and deleting what came.
#[test]
fn connecting_and_deleting_can_be_undone() {
    let first = answer("A", true);
    let run = connected(&first);
    let is_there = |run: &Run| !run.lesson("Maths").is_deleted();
    let delete = |edit: &mut Editing| delete_school_data(edit, &first, edit.today());
    run.sync_school(Some("school.delete"), delete)
        .expect("deleted");
    assert_eq!(run.labels().0.as_deref(), Some("school.delete"));
    assert!(!is_there(&run));
    run.change(Step::Undo).expect("undo");
    assert!(is_there(&run));
    let undone = run.change(Step::Undo).expect("undo");
    assert_eq!(undone.label.as_deref(), CONNECT);
    assert!(!is_there(&run));
    // The connection is gone with its timetable, so a refresh does not bring it back.
    let refused = run.sync(None, Some(&first), &first, true);
    let expected = SchoolSyncError::TimetableDeleted;
    assert!(matches!(refused, Err(SchoolError::School(error)) if error == expected));
}

/// Like any other data of an archived timetable.
#[test]
fn a_refresh_leaves_an_archived_timetable_alone() {
    let first = answer("A", true);
    let run = connected(&first);
    let id = first.timetable_id();
    let archive = |edit: &mut Editing| archive_timetable(edit, id);
    run.change(Step::Edit(Some("timetable.archive"), &archive))
        .expect("archived");
    let refused = run.sync(None, Some(&first), &answer("B", true), true);
    let expected = EditError::Archived(id);
    assert!(
        matches!(refused, Err(SchoolError::Change(ChangeError::Refused(error))) if error == expected)
    );
    assert_eq!(run.lesson("Maths").room.as_deref(), Some("A"));
}
