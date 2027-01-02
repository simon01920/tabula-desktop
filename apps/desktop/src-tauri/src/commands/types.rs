// SPDX-License-Identifier: AGPL-3.0-only
//! What the commands answer. Instants are milliseconds since 1970, dates `yyyy-MM-dd`, times `HH:mm`, colours
//! `#RRGGBB`. Names of kinds are those of the data (`homework`, `lecture`, …) and stay open for newer ones.

use serde::Serialize;
use ts_rs::TS;

macro_rules! answer {
    ($($(#[$meta:meta])* struct $name:ident { $($(#[$field_meta:meta])* $field:ident: $type:ty),* $(,)? })*) => {$(
        $(#[$meta])*
        #[derive(Clone, Debug, Serialize, TS)]
        #[serde(rename_all = "camelCase")]
        pub struct $name { $($(#[$field_meta])* pub $field: $type),* }
    )*};
}

macro_rules! choice {
    ($($(#[$meta:meta])* enum $name:ident { $($(#[$variant_meta:meta])* $variant:ident),* $(,)? })*) => {$(
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
        #[serde(rename_all = "camelCase")]
        pub enum $name { $($(#[$variant_meta])* $variant),* }
    )*};
}

choice! {
    enum TodayState {
        NoTimetable,
        BeforeSchool,
        InLesson,
        /// A break or a free period; the data does not tell them apart.
        Break,
        AfterSchool,
        /// No lessons today: a free day or a cancelled one.
        DayOff,
        Holiday,
    }
    /// In the order of priority: a cell with one badge slot shows the first.
    enum Badge { Cancelled, Absent, Exam, Tasks, Change }
    enum Group { Overdue, Today, Tomorrow, ThisWeek, Later, NoDate }
    enum Urgency { Past, Today, Tomorrow, Soon, ThisWeek, Later }
    enum RotationKind { Week, Day }
    enum AbsenceLevel { NoAllowance, Under, Reached, Exceeded }
}

answer! {
    struct AppInfo { version: String, profile: String }

    struct SubjectView {
        id: String,
        name: String,
        short_name: Option<String>,
        color: String,
        emoji: Option<String>,
        /// A name from Apple's symbol set.
        symbol: Option<String>,
    }

    struct LessonView {
        /// The occurrence: `lesson:<id>:<date>` or `override:<id>`.
        id: String,
        timetable_id: String,
        date: String,
        start_time: String,
        end_time: String,
        start: i64,
        end: i64,
        subject: SubjectView,
        room: Option<String>,
        building: Option<String>,
        teacher: Option<String>,
        lesson_type: Option<String>,
        /// `scheduled`, `modified`, `added` or `cancelled`.
        status: String,
        /// `timeChanged`, `roomChanged`, …
        changes: Vec<String>,
        period_id: Option<String>,
        period_number: Option<u32>,
        period_label: Option<String>,
        /// Lesson periods filled; 1 for a lesson with free times.
        span: u32,
        badges: Vec<Badge>,
        open_tasks: u32,
    }

    struct TaskView {
        id: String,
        title: String,
        kind: String,
        priority: String,
        subject: Option<SubjectView>,
        due_date: Option<String>,
        due_time: Option<String>,
        /// Revision sessions: they run from here to `due_time`.
        study_start: Option<String>,
        completed_at: Option<i64>,
        /// Absent for completed tasks.
        group: Option<Group>,
        subtasks_done: u32,
        subtasks_total: u32,
        repeats: bool,
        notes: Option<String>,
    }

    struct ExamView {
        id: String,
        title: String,
        kind: String,
        subject: Option<SubjectView>,
        date: String,
        start_time: Option<String>,
        end_time: Option<String>,
        room: Option<String>,
        building: Option<String>,
        topics: Vec<String>,
        days_until: i64,
        urgency: Urgency,
        completed: bool,
    }

    struct Today {
        now: i64,
        date: String,
        /// From 20:00 on the same clock as `date`: the app's zone, not the window's.
        is_evening: bool,
        state: TodayState,
        holiday_name: Option<String>,
        rotation: Option<RotationView>,
        current: Option<LessonView>,
        remaining_ms: Option<i64>,
        /// Of the current lesson, 0 to 1.
        progress: Option<f64>,
        next: Option<LessonView>,
        until_next_ms: Option<i64>,
        /// Of today, not yet over, without the current one; cancelled ones included.
        rest_of_today: Vec<LessonView>,
        tasks_due_today: Vec<TaskView>,
        overdue_count: u32,
        next_exam: Option<ExamView>,
    }

    struct RotationView {
        kind: RotationKind,
        /// Week or day of the cycle, from 1.
        index: i64,
        /// The user's name for it.
        label: Option<String>,
    }

    struct PeriodView {
        id: String,
        /// Counts lesson periods from 1; absent for breaks.
        number: Option<u32>,
        label: Option<String>,
        start_time: String,
        end_time: String,
        kind: String,
    }

    struct DayView {
        date: String,
        /// ISO: 1 = Monday.
        weekday: u32,
        is_today: bool,
        is_school_day: bool,
        is_cancelled: bool,
        holiday_name: Option<String>,
        rotation: Option<RotationView>,
        /// The bell schedule in use on this date.
        periods: Vec<PeriodView>,
        lessons: Vec<LessonView>,
    }

    struct TimetableRef {
        id: String,
        name: String,
        emoji: Option<String>,
        is_active: bool,
        is_archived: bool,
        /// The name of the school, if the student gave one.
        school: Option<String>,
        /// It was made by a connection to a school.
        is_from_school: bool,
        lesson_count: u32,
    }

    /// Rows of periods and columns of days, or the reverse; one day; or tiles: all from the same data.
    struct WeekView {
        timetable: TimetableRef,
        week_start: String,
        /// Of a week cycle.
        rotation: Option<RotationView>,
        /// The default bell schedule: the rows of the grid.
        periods: Vec<PeriodView>,
        days: Vec<DayView>,
        current_lesson_id: Option<String>,
    }

    /// `week` is absent when there is no timetable.
    struct WeekAnswer { week: Option<WeekView> }

    struct LessonDetail {
        lesson: LessonView,
        notes: Option<String>,
        bring_list: Vec<String>,
        /// Open ones first.
        tasks: Vec<TaskView>,
        exams: Vec<ExamView>,
        is_absent: bool,
    }

    struct TaskGroupView { group: Group, count: u32, tasks: Vec<TaskView> }

    struct TaskList {
        groups: Vec<TaskGroupView>,
        completed: Vec<TaskView>,
    }

    struct ExamPeriodView {
        name: Option<String>,
        start: String,
        end: String,
        has_next: bool,
        exams: Vec<ExamView>,
    }

    struct ExamWeekView { week_start: String, exams: Vec<ExamView> }

    /// Grades and averages in hundredths.
    struct GradeView {
        id: String,
        subject: SubjectView,
        title: String,
        value_hundredths: i64,
        weight_hundredths: i64,
        date: String,
    }

    struct SubjectAverageView {
        subject: SubjectView,
        average_hundredths: i64,
        count: u32,
        credits: Option<CreditsView>,
    }

    struct CreditsView { hundredths: i64, earned: bool }

    /// Of all subjects of the timetable, whatever the period.
    struct CreditTotalsView {
        earned_hundredths: i64,
        total_hundredths: i64,
        /// Over the subjects with credits and a grade in the period.
        average_hundredths: Option<i64>,
        /// Whether subjects with grades but without credits do not count in the average.
        leaves_out: bool,
    }

    struct Grades {
        overall_hundredths: Option<i64>,
        subjects: Vec<SubjectAverageView>,
        grades: Vec<GradeView>,
        /// Absent when no subject has credits.
        credits: Option<CreditTotalsView>,
    }

    struct Exams {
        /// Not repeated in the lists below.
        next: Option<ExamView>,
        periods: Vec<ExamPeriodView>,
        weeks: Vec<ExamWeekView>,
        history: Vec<ExamView>,
        /// Of the active timetable.
        grades: Grades,
    }

    struct AbsenceGroupView {
        subject: Option<SubjectView>,
        lesson_type: Option<String>,
        count: u32,
        allowance: Option<i64>,
        level: AbsenceLevel,
        /// Left when under, too many when exceeded.
        difference: Option<i64>,
    }

    struct AbsenceSummaryView {
        tracking_enabled: bool,
        period_start: String,
        period_end: String,
        total: u32,
        untracked: u32,
        groups: Vec<AbsenceGroupView>,
        /// Records whose lesson was cancelled afterwards.
        cancelled_count: u32,
    }

    /// `summary` is absent when there is no timetable.
    struct AbsenceAnswer { summary: Option<AbsenceSummaryView> }

    struct LibrarySubject {
        subject: SubjectView,
        timetable_id: String,
        teacher: Option<String>,
        room: Option<String>,
    }

    struct Library {
        timetables: Vec<TimetableRef>,
        active_timetable_id: Option<String>,
        subjects: Vec<LibrarySubject>,
    }

    struct Segment { text: String, is_match: bool }

    struct SearchHit {
        /// `subject`, `task`, `exam` or `page`.
        kind: String,
        id: String,
        title: Vec<Segment>,
        excerpt: Vec<Segment>,
    }

    struct SearchAnswer {
        hits: Vec<SearchHit>,
        /// False while records wait to be indexed: results may be missing or old.
        is_complete: bool,
    }
}

impl AppInfo {
    pub fn current() -> Self {
        AppInfo {
            version: env!("CARGO_PKG_VERSION").to_owned(),
            profile: if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            }
            .to_owned(),
        }
    }
}
