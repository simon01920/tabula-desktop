// SPDX-License-Identifier: AGPL-3.0-only
//! Importing a calendar file: the preview writes nothing, the import is one step of undo.

use std::path::{Path, PathBuf};

use tabula_core::Record;

use super::super::calendar::*;
use super::super::edits::{EditAnswer, take_back};
use super::edits::Run;
use crate::commands::{CommandError, ErrorCode};
use crate::files::Danger;
use crate::files::system::{Choice, Desktop};
use crate::state::Step;

/// Somebody who chooses this file, or cancels.
struct Student(Option<PathBuf>);

impl Desktop for Student {
    fn pick(&self, _only_pictures: bool) -> Vec<PathBuf> {
        Vec::new()
    }
    fn pick_calendar(&self) -> Option<PathBuf> {
        self.0.clone()
    }
    fn save_as(&self, _name: &str) -> Option<PathBuf> {
        None
    }
    fn ask(&self, _name: &str, _danger: Danger, _language: &str) -> Choice {
        Choice::Cancel
    }
    fn open(&self, _path: &Path) -> std::io::Result<()> {
        Ok(())
    }
    fn show(&self, _path: &Path) -> std::io::Result<()> {
        Ok(())
    }
    fn mark(&self, _path: &Path) -> std::io::Result<()> {
        Ok(())
    }
}

const WEEK: &str = include_str!("../../../../../../tests/fixtures/school/week-and-exams.ics");
/// Two exams and nothing else.
const EXAMS: &str = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nSUMMARY:Matematika - skúška\r\nDTSTART:20261120T080000\r\nDURATION:PT2H\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nSUMMARY:Zkouška\r\nDTSTART;VALUE=DATE:20261121\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

struct Desk {
    run: Run,
    _own: tempfile::TempDir,
}

/// A fixture run, and a student who chooses a file with this content.
fn desk(content: &[u8]) -> Desk {
    let own = tempfile::tempdir().expect("folder");
    let path = own.path().join("calendar.ics");
    std::fs::write(&path, content).expect("file");
    let run = Run::new();
    run.set_desktop(Box::new(Student(Some(path))));
    Desk { run, _own: own }
}

fn pick(run: &Run) -> Result<PickCalendarAnswer, CommandError> {
    pick_calendar(run, "Imported", "No school", "sk")
}

impl Desk {
    fn read(&self) -> CalendarImport {
        match pick(&self.run).expect("no failure") {
            PickCalendarAnswer::Read(calendar) => *calendar,
            other => panic!("{other:?}"),
        }
    }
    fn encoded(&self) -> String {
        self.run.data().expect("data").encode()
    }
}

fn choice(choice: &str, subject: Option<&str>) -> CalendarChoice {
    let json = serde_json::json!({ "choice": choice, "subject": subject });
    serde_json::from_value(json).expect("choice")
}

fn suggested(calendar: &CalendarImport) -> Vec<CalendarChoice> {
    let singles = calendar.singles.iter();
    singles
        .map(|single| choice(&single.suggestion, None))
        .collect()
}

#[test]
fn a_week_and_two_exams_become_a_timetable_in_one_step() {
    let desk = desk(WEEK.as_bytes());
    let before = desk.encoded();
    let calendar = desk.read();
    let titles: Vec<_> = calendar
        .singles
        .iter()
        .map(|item| (&*item.title, &*item.suggestion))
        .collect();
    assert_eq!(
        titles,
        [
            ("Exkurzia", "lesson"),
            ("Skúška z fyziky", "exam"),
            ("Algebra – zápočet", "exam")
        ]
    );
    let preview = &calendar.preview;
    assert!(preview.is_new && !preview.is_too_large);
    assert_eq!(
        (&*preview.name, preview.lesson_count, preview.exam_count),
        ("Zimný semester", 6, 2)
    );
    assert_eq!(preview.conflicts, 2);
    // "Fyziky" is a case of "Fyzika".
    assert_eq!(preview.exam_subjects, ["", "Fyzika", "Algebra"]);
    let times: Vec<_> = preview
        .subjects
        .iter()
        .map(|item| (&*item.name, item.times.len()))
        .collect();
    assert_eq!(
        times,
        [
            ("Algebra", 2),
            ("Fyzika", 2),
            ("Dejiny", 1),
            ("Exkurzia", 1)
        ]
    );

    // The excursion stays out, and one exam gets no subject.
    let mut choices = suggested(&calendar);
    choices[0] = choice("leaveOut", None);
    choices[1] = choice("exam", Some(""));
    let preview = preview_calendar(&desk.run, &calendar.id, &choices).expect("preview");
    assert_eq!((preview.lesson_count, preview.exam_count), (5, 2));
    assert_eq!(preview.exam_subjects, ["", "", "Algebra"]);
    assert_eq!(desk.encoded(), before, "a preview writes nothing");

    let answer = import_calendar(&desk.run, &calendar.id, &choices).expect("no failure");
    let EditAnswer::Saved(saved) = answer else {
        panic!("{answer:?}");
    };
    let count = |entity: &str| {
        let found = saved.changed.iter().find(|item| item.entity == entity);
        found.map(|item| item.count)
    };
    assert_eq!(
        [
            "timetable",
            "subject",
            "lesson",
            "exam",
            "settings",
            "grade"
        ]
        .map(count),
        [Some(1), Some(3), Some(5), Some(2), Some(1), None]
    );
    assert_eq!(saved.history.undo.as_deref(), Some("calendar.import"));
    let backups = tabula_store::backups(desk.run.folder()).expect("backups");
    let reasons = backups.iter().map(|backup| backup.reason);
    let before_it = reasons.filter(|reason| *reason == tabula_store::Reason::Import);
    assert_eq!(before_it.count(), 1);
    {
        let data = desk.run.data().expect("data");
        let active = data.active_timetable().expect("active");
        assert_eq!(
            (active.name.as_str(), active.id.to_string()),
            ("Zimný semester", saved.id)
        );
    }
    // It is imported: a second click finds nothing, and adds nothing.
    let after = desk.encoded();
    let again = import_calendar(&desk.run, &calendar.id, &choices).expect_err("over");
    assert_eq!((again.code, desk.encoded()), (ErrorCode::NotFound, after));

    take_back(&desk.run, Step::Undo).expect("undone");
    let data = desk.run.data().expect("data");
    let names = data.timetables.iter().filter(|item| !item.meta.is_deleted);
    assert!(names.clone().count() > 0 && names.clone().all(|item| item.name != "Zimný semester"));
    let own = |id| {
        data.timetables
            .iter()
            .any(|item| item.id == id && !item.meta.is_deleted)
    };
    let live = data.exams.iter().filter(|item| !item.meta.is_deleted);
    assert!(live.filter_map(|item| item.timetable_id).all(own));
    assert!(
        data.active_timetable()
            .is_some_and(|item| item.name != "Zimný semester")
    );
    assert_eq!(
        take_back(&desk.run, Step::Undo)
            .expect("nothing more")
            .label,
        None
    );
}

#[test]
fn exams_alone_go_into_the_active_timetable_once() {
    let desk = desk(EXAMS.as_bytes());
    let calendar = desk.read();
    let active = desk
        .run
        .data()
        .expect("data")
        .active_timetable()
        .expect("active")
        .clone();
    let preview = &calendar.preview;
    assert_eq!(
        (&preview.name, preview.is_new, preview.already_there),
        (&active.name, false, 0)
    );
    assert_eq!(calendar.singles[1].start, None);
    let math = preview
        .choices
        .iter()
        .find(|item| item.name == "Matematika")
        .expect("subject");
    assert_eq!(preview.exam_subjects, [math.key.clone(), String::new()]);
    let other = preview
        .choices
        .iter()
        .find(|item| item.name != "Matematika")
        .expect("subject");

    let choices = [choice("exam", None), choice("exam", Some(&other.key))];
    import_calendar(&desk.run, &calendar.id, &choices).expect("imported");
    let data = desk.run.data().expect("data");
    let of = |title: &str| {
        let exam = data
            .exams
            .iter()
            .find(|exam| exam.title == title)
            .expect("exam");
        assert_eq!(exam.timetable_id, Some(active.id));
        exam.subject_id.expect("subject").to_string()
    };
    assert_eq!(
        (of("Matematika - skúška"), of("Zkouška")),
        (math.key.clone(), other.key.clone())
    );

    // The same file once more: everything is there, and nothing changes.
    let before = desk.encoded();
    let calendar = desk.read();
    assert_eq!(
        (calendar.preview.exam_count, calendar.preview.already_there),
        (2, 2)
    );
    import_calendar(&desk.run, &calendar.id, &suggested(&calendar)).expect("no failure");
    assert_eq!(desk.encoded(), before);
}

#[test]
fn what_is_no_calendar_changes_nothing() {
    for (content, reason) in [
        (&b"<html>Sign in</html>"[..], CalendarRefusal::NotACalendar),
        (&WEEK.as_bytes()[..WEEK.len() / 2], CalendarRefusal::Damaged),
        (
            b"BEGIN:VCALENDAR\nEND:VCALENDAR",
            CalendarRefusal::NoLessons,
        ),
        (&vec![b' '; 6 * 1024 * 1024], CalendarRefusal::TooLarge),
    ] {
        let desk = desk(content);
        let before = desk.encoded();
        let answer = pick(&desk.run).expect("no failure");
        assert_eq!(answer, PickCalendarAnswer::Refused { reason });
        assert_eq!(desk.encoded(), before);
    }
    let run = Run::new();
    let none = CalendarRefusal::NotAvailable;
    assert_eq!(
        pick(&run).expect("no failure"),
        PickCalendarAnswer::Refused { reason: none }
    );
    run.set_desktop(Box::new(Student(None)));
    assert_eq!(
        pick(&run).expect("no failure"),
        PickCalendarAnswer::Cancelled {}
    );
    drop(run);

    let folder = tempfile::tempdir().expect("folder");
    let run = Run::new();
    run.set_desktop(Box::new(Student(Some(folder.path().to_owned()))));
    let reason = CalendarRefusal::Unreadable;
    assert_eq!(
        pick(&run).expect("no failure"),
        PickCalendarAnswer::Refused { reason }
    );
}

#[test]
fn choices_that_do_not_fit_the_file_are_refused() {
    let desk = desk(WEEK.as_bytes());
    let calendar = desk.read();
    let run = &desk.run;
    let code = |answer: Result<CalendarPreview, CommandError>| answer.expect_err("refused").code;
    assert_eq!(
        code(preview_calendar(run, &calendar.id, &[])),
        ErrorCode::InvalidArgument
    );
    let wrong = [
        choice("exam", None),
        choice("maybe", None),
        choice("exam", None),
    ];
    assert_eq!(
        code(preview_calendar(run, &calendar.id, &wrong)),
        ErrorCode::InvalidArgument
    );
    let id = crate::commands::new_id().expect("ID").to_string();
    assert_eq!(
        code(preview_calendar(run, &id, &suggested(&calendar))),
        ErrorCode::NotFound
    );
    // Another file takes its place.
    desk.read();
    assert_eq!(
        code(preview_calendar(run, &calendar.id, &suggested(&calendar))),
        ErrorCode::NotFound
    );
}

/// Every live record and the active timetable.
#[test]
fn an_undo_gives_back_exactly_what_was_there() {
    let desk = desk(WEEK.as_bytes());
    fn kept<E: Record>(records: &[E]) -> Vec<E> {
        let live = records.iter().filter(|record| !record.is_deleted());
        live.cloned().collect()
    }
    let live = || {
        let data = desk.run.data().expect("data");
        let all = (
            data.settings.active_timetable_id,
            kept(&data.timetables),
            kept(&data.subjects),
            kept(&data.lessons),
            kept(&data.exams),
            kept(&data.breaks),
        );
        format!("{all:?}")
    };
    let before = live();
    let calendar = desk.read();
    import_calendar(&desk.run, &calendar.id, &suggested(&calendar)).expect("imported");
    assert_ne!(live(), before);
    take_back(&desk.run, Step::Undo).expect("undone");
    assert_eq!(live(), before);
}

/// Without lessons the exams go into the active timetable, whose subjects have other keys.
#[test]
fn a_chosen_subject_stays_when_the_last_lesson_is_unticked() {
    let lesson = "BEGIN:VEVENT\r\nSUMMARY:matematika\r\nDTSTART:20261119T080000\r\nDURATION:PT1H\r\nEND:VEVENT\r\nEND:VCALENDAR";
    let desk = desk(EXAMS.replace("END:VCALENDAR", lesson).as_bytes());
    let calendar = desk.read();
    let titles: Vec<_> = calendar
        .singles
        .iter()
        .map(|single| &*single.title)
        .collect();
    assert_eq!(titles, ["matematika", "Matematika - skúška", "Zkouška"]);
    let preview = |lesson, key: &str| {
        let choices = [
            choice(lesson, None),
            choice("exam", None),
            choice("exam", Some(key)),
        ];
        preview_calendar(&desk.run, &calendar.id, &choices).expect("preview")
    };
    let with_lesson = preview("lesson", "matematika");
    assert!(with_lesson.is_new && with_lesson.earlier.is_some());
    assert_eq!(with_lesson.exam_subjects[2], "matematika");
    let without = preview("leaveOut", "matematika");
    assert!(!without.is_new && without.earlier.is_none());
    let own = without
        .choices
        .iter()
        .find(|item| item.name == "Matematika");
    let own = &own.expect("subject").key;
    assert_eq!(&without.exam_subjects[2], own);
    assert_eq!(
        preview("lesson", own).exam_subjects[2],
        "matematika",
        "and back"
    );
    assert_eq!(
        preview("leaveOut", "").exam_subjects[2],
        "",
        "none stays none"
    );
}
