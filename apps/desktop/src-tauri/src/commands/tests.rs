// SPDX-License-Identifier: AGPL-3.0-only
//! Every command's answer on the fixtures, and the agreement of names and types.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use tabula_core::calendar::Calendar;
use tabula_core::{Database, DayKey, LessonLink, TaskDue, TaskKind, Weekday};

use super::views::*;
use super::*;
use crate::state::{AppState, Dev, calendar, fixture, zone};

mod calendar_import;
mod edits;
mod files;
mod notes;
mod once;
mod school;
pub use edits::one_at_a_time;

/// The reference instant of the scenarios: Tuesday 2026-10-13 10:20 in Bratislava, a week B.
const NOW: i64 = 1_791_879_600_000;

fn setup(name: &str) -> (Database, Calendar) {
    let data = fixture(name).expect("fixture");
    (
        data,
        calendar(zone(Some("Europe/Bratislava")), Weekday::Monday),
    )
}

fn id(number: &str) -> String {
    format!("7AB0DE30-0000-4000-8000-0000000000{number}")
}

fn week(data: &Database, calendar: &Calendar, date: &str) -> WeekView {
    week_view(data, calendar, NOW, Some(date), None)
        .expect("week")
        .week
        .expect("a timetable")
}

fn lessons(week: &WeekView) -> impl Iterator<Item = &LessonView> {
    week.days.iter().flat_map(|day| &day.lessons)
}

#[test]
fn today_at_the_five_scripted_instants() {
    let (data, calendar) = setup("secondary");
    let lesson = |number: &str, date: &str| Some(format!("lesson:{}:{date}", id(number)));
    let cases = [
        (
            1_791_868_500_000,
            TodayState::BeforeSchool,
            None,
            lesson("22", "2026-10-13"),
        ),
        (
            NOW,
            TodayState::InLesson,
            lesson("24", "2026-10-13"),
            lesson("25", "2026-10-13"),
        ),
        (
            1_791_881_400_000,
            TodayState::Break,
            None,
            lesson("25", "2026-10-13"),
        ),
        (
            1_791_896_400_000,
            TodayState::AfterSchool,
            None,
            lesson("2A", "2026-10-14"),
        ),
        (
            1_793_260_800_000,
            TodayState::Holiday,
            None,
            lesson("1C", "2026-11-02"),
        ),
    ];
    for (now, state, current, next) in cases {
        let today = today_view(&data, &calendar, now);
        assert_eq!(today.state, state, "{now}");
        assert_eq!(
            today.current.as_ref().map(|item| item.id.clone()),
            current,
            "{now}"
        );
        assert_eq!(
            today.next.as_ref().map(|item| item.id.clone()),
            next,
            "{now}"
        );
    }

    let today = today_view(&data, &calendar, NOW);
    assert_eq!(today.remaining_ms, Some(1_500_000));
    assert_eq!(today.until_next_ms, Some(2_100_000));
    let progress = today.progress.expect("progress");
    assert!(progress > 0.0 && progress < 1.0);
    assert!(today.rest_of_today.iter().all(|item| item.end > NOW));
    assert!(!today.tasks_due_today.is_empty());
    assert_eq!(today.overdue_count, 1);
    assert!(today.next_exam.is_some());
    assert!(
        today_view(&data, &calendar, 1_793_260_800_000)
            .holiday_name
            .is_some()
    );
}

#[test]
fn week_has_rotation_cancelled_changed_and_double_lessons() {
    let (data, calendar) = setup("secondary");
    let this = week(&data, &calendar, "2026-10-13");
    let next = week(&data, &calendar, "2026-10-19");
    let index = |week: &WeekView| week.rotation.as_ref().map(|rotation| rotation.index);
    assert_eq!((index(&this), index(&next)), (Some(2), Some(1)));
    assert!(!this.periods.is_empty() && this.days.len() >= 5);
    assert_eq!(this.current_lesson_id, today_id(&data, &calendar));
    assert_eq!(next.current_lesson_id, None);

    let find = |number: &str, date: &str| {
        let wanted = format!("lesson:{}:{date}", id(number));
        lessons(&this)
            .find(|item| item.id == wanted)
            .unwrap_or_else(|| panic!("{wanted}"))
    };
    let cancelled = find("32", "2026-10-15");
    assert_eq!(cancelled.status, "cancelled");
    assert_eq!(cancelled.badges.first(), Some(&Badge::Cancelled));
    let changed = find("30", "2026-10-15");
    assert_eq!(changed.status, "modified");
    assert!(changed.badges.contains(&Badge::Change));
    assert!(changed.changes.iter().any(|change| change == "roomChanged"));
    assert_eq!(find("2D", "2026-10-14").span, 2);
    assert!(lessons(&this).any(|item| item.status == "added"));
    assert!(lessons(&this).any(|item| item.badges.contains(&Badge::Exam)));
    assert!(lessons(&this).any(|item| item.open_tasks > 0));
    for item in lessons(&this) {
        assert!(item.badges.is_sorted_by_key(|badge| *badge as u8));
    }
}

fn today_id(data: &Database, calendar: &Calendar) -> Option<String> {
    today_view(data, calendar, NOW).current.map(|item| item.id)
}

#[test]
fn a_missed_lesson_is_marked_and_counted() {
    let (data, calendar) = setup("university");
    let week = week(&data, &calendar, "2026-10-12");
    let missed = lessons(&week)
        .find(|item| item.badges.contains(&Badge::Absent))
        .expect("a missed lesson");
    let detail =
        lesson_view(&data, &calendar, NOW, &missed.id, &missed.date, None).expect("detail");
    assert!(detail.is_absent);

    let summary = absence_view(&data, &calendar, NOW)
        .summary
        .expect("summary");
    assert!(summary.tracking_enabled);
    assert!(summary.total > 0 && !summary.groups.is_empty());
}

#[test]
fn lesson_detail_of_the_double_lesson_lists_its_task() {
    let (data, calendar) = setup("secondary");
    let occurrence = format!("lesson:{}:2026-10-21", id("2D"));
    let detail =
        lesson_view(&data, &calendar, NOW, &occurrence, "2026-10-21", None).expect("found");
    assert!(detail.tasks.iter().any(|task| task.id == id("4F")));
    let error = lesson_view(&data, &calendar, NOW, "lesson:x", "2026-10-21", None).unwrap_err();
    assert_eq!(error.code, ErrorCode::NotFound);
    let error = lesson_view(&data, &calendar, NOW, "lesson:x", "tomorrow", None).unwrap_err();
    assert_eq!(error.code, ErrorCode::InvalidArgument);
}

#[test]
fn tasks_are_grouped_counted_and_filtered() {
    let (data, calendar) = setup("secondary");
    let all = task_list(&data, &calendar, NOW, None, None).expect("tasks");
    assert_eq!(all.groups[0].group, Group::Overdue);
    assert_eq!(all.groups[0].tasks[0].id, id("48"));
    assert!(
        all.groups
            .windows(2)
            .all(|pair| (pair[0].group as u8) < pair[1].group as u8)
    );
    assert!(
        all.groups
            .iter()
            .all(|group| group.count as usize == group.tasks.len())
    );
    assert!(!all.completed.is_empty());

    let homework = task_list(&data, &calendar, NOW, None, Some("homework")).expect("tasks");
    let mut found = homework.groups.iter().flat_map(|group| &group.tasks);
    assert!(found.all(|task| task.kind == "homework"));
    let subject = all.groups[0].tasks[0]
        .subject
        .as_ref()
        .expect("subject")
        .id
        .clone();
    let one = task_list(&data, &calendar, NOW, Some(&subject), None).expect("tasks");
    let mut found = one.groups.iter().flat_map(|group| &group.tasks);
    assert!(found.all(|task| task.subject.as_ref().is_some_and(|item| item.id == subject)));
}

#[test]
fn exams_count_down_and_grades_are_averaged() {
    let (data, calendar) = setup("secondary");
    let exams = exam_view_all(&data, &calendar, NOW, Some("all")).expect("exams");
    let next = exams.next.expect("next exam");
    assert!(next.days_until >= 0 && !next.completed);
    assert!(!exams.history.is_empty());
    assert_eq!(exams.grades.grades.len(), 11);
    assert!(exams.grades.overall_hundredths.is_some() && !exams.grades.subjects.is_empty());
    let error = exam_view_all(&data, &calendar, NOW, Some("week")).unwrap_err();
    assert_eq!(error.code, ErrorCode::InvalidArgument);

    let (data, calendar) = setup("university");
    let exams = exam_view_all(&data, &calendar, NOW, None).expect("exams");
    assert!(!exams.periods.is_empty());
    assert!(exams.grades.credits.is_some());
}

#[test]
fn credits_are_summed_and_weigh_the_average() {
    let (mut data, calendar) = setup("university");
    let grades = |data: &Database| {
        let exams = exam_view_all(data, &calendar, NOW, Some("all")).expect("exams");
        exams.grades
    };
    let shown = grades(&data);
    let credits = shown.credits.expect("credits");
    assert_eq!(
        (credits.earned_hundredths, credits.total_hundredths),
        (900, 2500)
    );
    // (6 × 78 + 5 × 91.5 + 6 × 92.67 + 5 × 84) / 22; statistics has a grade but no credits.
    assert_eq!(credits.average_hundredths, Some(8643));
    assert!(credits.leaves_out);
    let without = |item: &&SubjectAverageView| item.credits.is_none();
    assert_eq!(shown.subjects.iter().filter(without).count(), 1);

    data.subjects
        .iter_mut()
        .for_each(|item| item.set_credits(None));
    assert!(grades(&data).credits.is_none());
}

#[test]
fn library_names_the_active_timetable() {
    let (data, calendar) = setup("secondary");
    let library = library_view(&data);
    let active = library.active_timetable_id.expect("active");
    assert!(
        library
            .timetables
            .iter()
            .any(|item| item.id == active && item.is_active)
    );
    assert!(!library.subjects.is_empty());

    let empty = Database::new(tabula_core::AppSettings::untouched());
    assert_eq!(
        today_view(&empty, &calendar, NOW).state,
        TodayState::NoTimetable
    );
    assert!(
        week_view(&empty, &calendar, NOW, None, None)
            .expect("answer")
            .week
            .is_none()
    );
    assert!(absence_view(&empty, &calendar, NOW).summary.is_none());
}

/// The path of the commands that need the store: a fixture run.
#[test]
fn a_fixture_run_loads_searches_and_cleans_up() {
    let dev = Dev {
        fixture: Some("secondary".to_owned()),
        now: Some(NOW),
        ..Dev::default()
    };
    let _alone = one_at_a_time();
    let state = AppState::open(Path::new("unused"), dev);
    assert_eq!(state.now(), NOW);
    let webview = state.webview_dir().expect("own web view folder");
    assert!(webview.starts_with(std::env::temp_dir()));
    assert!(webview.to_string_lossy().contains("tabula-webview-"));
    let data = state.data().expect("data");
    let title = data.tasks[0].title.clone();
    state.maintain();
    let found: SearchAnswer = state.search(&title, 10).expect("search").into();
    assert!(found.is_complete);
    let marked = found.hits.iter().flat_map(|hit| &hit.title);
    assert!(marked.into_iter().any(|segment| segment.is_match));
    // Sample data never reaches the notifications of the computer, and a change of the last seconds is not lost.
    let reminders = state.reminders();
    let status = reminders.status(&data, &state.calendar(), &|| state.now());
    assert!(status.is_simulated && status.is_on && status.scheduled > 5);
    assert_eq!(status.problem, None);
    assert!(reminders.cancel_all());
    reminders.data_changed();
    reminders.finish(&state);
    let again = reminders.status(&data, &state.calendar(), &|| state.now());
    assert_eq!(again, status);
    state.leave_note("test");
    assert!(state.take_notice() && !state.take_notice(), "told once");
    state.close();
    let error = state.search(&title, 10).unwrap_err();
    assert_eq!(error.code, ErrorCode::SearchUnavailable);

    let bad = Dev {
        fixture: Some("../x".to_owned()),
        ..Dev::default()
    };
    let error = AppState::open(Path::new("unused"), bad)
        .data()
        .err()
        .expect("no data");
    assert_eq!(error.code, ErrorCode::InvalidArgument);
}

/// The `dev-switches` feature honours the environment in a release build: nothing that builds a bundle may turn it on.
#[test]
fn development_switches_cannot_ship_by_accident() {
    // The gates test the default features.
    if cfg!(feature = "dev-switches") {
        panic!("dev-switches is on by default");
    }
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest = include_str!("../../Cargo.toml");
    assert!(
        !manifest
            .lines()
            .any(|line| line.starts_with("default") && line.contains("dev-switches"))
    );
    let entries = |directory: &Path| {
        std::fs::read_dir(directory)
            .expect("directory")
            .map(|entry| entry.expect("entry").path())
            .collect::<Vec<_>>()
    };
    let configs = entries(crate_dir).into_iter().filter(|path| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        name.starts_with("tauri") && (name.ends_with(".json") || name.ends_with(".toml"))
    });
    let workflows = entries(&crate_dir.join("../../../.github/workflows"));
    let package = crate_dir.join("../package.json");
    for path in configs.chain(workflows).chain([package]) {
        let text = std::fs::read_to_string(&path).expect("file");
        assert!(!text.contains("dev-switches"), "{}", path.display());
        // The one job that builds with them hands nothing out.
        if text.contains("installed-update") {
            assert!(path.ends_with("update-install.yml"), "{}", path.display());
            for word in [
                "secrets.",
                "upload-artifact",
                ": write",
                "gh ",
                "push:",
                "schedule:",
            ] {
                assert!(!text.contains(word), "{word}");
            }
        }
        assert!(!text.contains("all-features"), "{}", path.display());
    }
}

fn read(directory: &Path) -> BTreeMap<String, String> {
    let entries = std::fs::read_dir(directory).expect("bindings directory");
    entries
        .map(|entry| {
            let entry = entry.expect("entry");
            let text = std::fs::read_to_string(entry.path()).expect("binding");
            (entry.file_name().to_string_lossy().into_owned(), text)
        })
        .collect()
}

/// The committed TypeScript types are exactly those the commands answer with.
/// Regenerate with `UPDATE_BINDINGS=1 cargo test -p tabula-desktop`.
#[test]
fn typescript_bindings_are_current() {
    let committed: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/lib/bindings");
    let update = std::env::var_os("UPDATE_BINDINGS").is_some();
    let own = tempfile::tempdir().expect("folder");
    let temporary = own.path().join("bindings");
    let target = if update { &committed } else { &temporary };
    if target.exists() {
        std::fs::remove_dir_all(target).expect("clear");
    }
    let config = ts_rs::Config::default()
        .with_large_int("number")
        .with_out_dir(target);
    let commands = export(&config);

    if !update {
        let (expected, found) = (read(&temporary), read(&committed));
        assert_eq!(
            found.keys().collect::<Vec<_>>(),
            expected.keys().collect::<Vec<_>>()
        );
        for (name, text) in expected {
            assert_eq!(
                found[&name].replace("\r\n", "\n"),
                text,
                "{name} is out of date"
            );
        }
    }

    // The same commands everywhere else they are written by hand.
    // `ask` is `invoke` with the answer kept.
    let wrappers = include_str!("../../../src/lib/commands.ts").replace("ask<", "invoke<");
    let build = include_str!("../../build.rs");
    let total = commands.len();
    for (name, answer, arguments) in &commands {
        let wrapper = format!("invoke<{answer}>(\"{name}\"");
        let (_, call) = wrappers
            .split_once(&wrapper)
            .unwrap_or_else(|| panic!("commands.ts lacks {wrapper}"));
        let call = call.split_once(");").expect("end of the call").0;
        let sent: BTreeSet<_> = call
            .split(['{', '}', ',', ' ', '\n', '\r'])
            .filter(|word| !word.is_empty())
            .map(str::to_owned)
            .collect();
        let wanted: BTreeSet<_> = arguments.iter().map(|name| camel(name)).collect();
        assert_eq!(sent, wanted, "arguments of {name} in commands.ts");
        assert!(
            build.contains(&format!("\"{name}\"")),
            "build.rs lacks {name}"
        );
    }
    assert_eq!(build.matches("            \"").count(), total);

    // The window gets these commands, may hear events (the updates send them) but send none, what its own title bar
    // needs, and nothing else, from one capability file.
    let capability: serde_json::Value =
        serde_json::from_str(include_str!("../../capabilities/main.json")).expect("JSON");
    let granted: BTreeSet<_> = capability["permissions"]
        .as_array()
        .expect("permissions")
        .iter()
        .map(|item| item.as_str().expect("a plain permission").to_owned())
        .collect();
    let title_bar = [
        "start-dragging",
        "internal-toggle-maximize",
        "minimize",
        "toggle-maximize",
        "is-maximized",
        "close",
    ];
    let expected: BTreeSet<_> = commands
        .iter()
        .map(|(name, ..)| format!("allow-{}", name.replace('_', "-")))
        .chain(title_bar.map(|name| format!("core:window:allow-{name}")))
        .chain(["listen", "unlisten"].map(|name| format!("core:event:allow-{name}")))
        .collect();
    assert_eq!(granted, expected);
    assert_eq!(capability["windows"], serde_json::json!(["main"]));
    let keys: Vec<_> = capability.as_object().expect("object").keys().collect();
    assert_eq!(
        keys,
        [
            "$schema",
            "description",
            "identifier",
            "permissions",
            "windows"
        ]
    );
    let files = std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("capabilities"));
    assert_eq!(files.expect("capabilities").count(), 1);
}

fn camel(name: &str) -> String {
    let mut upper = false;
    name.chars()
        .filter_map(|character| {
            if character == '_' {
                upper = true;
                return None;
            }
            let next = if upper {
                character.to_ascii_uppercase()
            } else {
                character
            };
            upper = false;
            Some(next)
        })
        .collect()
}

/// A task linked to a lesson that falls on a holiday moves to the first lesson of its subject on its due date.
#[test]
fn a_task_linked_to_a_lesson_on_a_holiday_is_shown_on_its_due_date() {
    let (mut data, calendar) = setup("secondary");
    let thursday = DayKey::Weekday {
        weekday: Weekday::Thursday,
    };
    let physics = data
        .lessons
        .iter()
        .find(|lesson| {
            lesson.occurrence.day == thursday
                && data
                    .subjects
                    .iter()
                    .any(|subject| subject.id == lesson.subject_id && subject.name == "Fyzika")
        })
        .expect("physics on Thursday")
        .clone();
    let mut task = data.tasks[0].clone();
    task.id = id("F0").parse().expect("id");
    task.kind = TaskKind::Homework;
    task.completed_at = None;
    task.subject_id = Some(physics.subject_id);
    task.due = Some(TaskDue::Date {
        date: "2026-10-22".parse().expect("date"),
    });
    task.linked_lesson = Some(LessonLink {
        lesson_id: physics.id,
        date: "2026-10-29".parse().expect("date"),
    });
    data.tasks.push(task);

    let occurrence = format!("lesson:{}:2026-10-22", physics.id);
    let detail =
        lesson_view(&data, &calendar, NOW, &occurrence, "2026-10-22", None).expect("detail");
    assert!(detail.tasks.iter().any(|task| task.id == id("F0")));
    assert!(detail.lesson.badges.contains(&Badge::Tasks));
}

#[test]
fn archived_timetables_stay_out_of_today_tasks_and_exams() {
    let (mut data, calendar) = setup("secondary");
    let before = today_view(&data, &calendar, NOW);
    assert!(before.overdue_count > 0 && !before.tasks_due_today.is_empty());

    for timetable in &mut data.timetables {
        timetable.archived_at = tabula_core::Millis::new(NOW);
    }
    assert!(data.tasks.iter().any(|task| task.timetable_id.is_some()));
    let kept = |id: &String| {
        data.tasks
            .iter()
            .any(|task| task.id.to_string() == *id && task.timetable_id.is_none())
    };

    let today = today_view(&data, &calendar, NOW);
    assert!(today.tasks_due_today.iter().all(|task| kept(&task.id)));
    assert_eq!(today.overdue_count, 0);
    assert!(today.next_exam.is_none());
    let list = task_list(&data, &calendar, NOW, None, None).expect("tasks");
    let grouped = list.groups.iter().flat_map(|group| &group.tasks);
    assert!(grouped.chain(&list.completed).all(|task| kept(&task.id)));
    let exams = exam_view_all(&data, &calendar, NOW, None).expect("exams");
    assert!(exams.next.is_none() && exams.history.is_empty() && exams.grades.grades.is_empty());
}
