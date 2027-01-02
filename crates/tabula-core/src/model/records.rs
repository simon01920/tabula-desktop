// SPDX-License-Identifier: MIT OR Apache-2.0
//! The thirteen record types and the two child records of a task.

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::json::codec::{put, read_member, take};
use crate::json::{DecodeError, Json, JsonCodec, MAX_VALUES, Object};

/// A record with an ID and sync metadata: an entity, or a child inside one.
pub trait Record: JsonCodec + Clone + PartialEq {
    /// JSON keys of the fields this version knows, without `id` and `meta`.
    const FIELD_KEYS: &'static [&'static str];

    fn id(&self) -> Id<Self>;
    fn meta(&self) -> &EntityMeta;
    fn meta_mut(&mut self) -> &mut EntityMeta;

    fn is_deleted(&self) -> bool {
        self.meta().is_deleted
    }

    /// The record as a JSON object, unknown keys included.
    fn to_object(&self) -> Object;

    /// One record as canonical JSON text, the payload of sync.
    fn encode(&self) -> String {
        self.to_json().to_canonical()
    }

    /// Reads one record from untrusted bytes. The nesting limit is lower than for a database, so that every
    /// record accepted here can also be read back from inside one.
    fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Self::decode_limited(bytes, MAX_VALUES)
    }

    /// [`Record::decode`] with another limit for the number of values, on a phone
    /// [`MAX_VALUES_PHONE`](crate::json::MAX_VALUES_PHONE).
    fn decode_limited(bytes: &[u8], max_values: usize) -> Result<Self, DecodeError> {
        Self::from_json(&Json::parse_record(bytes, max_values)?)
    }
}

/// A top-level record.
pub trait Entity: Record {
    const TYPE: EntityType;

    /// The record a new one is an edit of. Only settings have one: they exist on every device from the start.
    fn creation_base(&self) -> Option<Self> {
        None
    }
}

macro_rules! record {
    ($(#[$meta:meta])* $name:ident $(ordered by $order:ident)? {
        $($(#[$field_meta:meta])* $field:ident: $type:ty = $key:literal $(or $default:expr)?),* $(,)?
    }) => {
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq)]
        pub struct $name {
            pub id: Id<$name>,
            pub meta: EntityMeta,
            $($(#[$field_meta])* pub $field: $type,)*
            /// Keys of newer app versions, written back unchanged. Keys this version knows are ignored here.
            pub extra: Object,
        }

        impl Record for $name {
            const FIELD_KEYS: &'static [&'static str] = &[$($key),*];

            fn id(&self) -> Id<Self> {
                self.id
            }
            fn meta(&self) -> &EntityMeta {
                &self.meta
            }
            fn meta_mut(&mut self) -> &mut EntityMeta {
                &mut self.meta
            }
            fn to_object(&self) -> Object {
                let mut object = self.extra.clone();
                put(&mut object, "id", &self.id);
                put(&mut object, "meta", &self.meta);
                $(put(&mut object, $key, &self.$field);)*
                object
            }
        }

        impl JsonCodec for $name {
            fn to_json(&self) -> Json {
                Json::Object(self.to_object())
            }
            fn from_json(json: &Json) -> Result<Self, DecodeError> {
                let is_known = |key: &str| key == "id" || key == "meta" || Self::FIELD_KEYS.contains(&key);
                let extra = json.object()?.filtered(|key| !is_known(key));
                Ok($name {
                    id: take(json, "id")?,
                    meta: take(json, "meta")?,
                    $($field: read_member!(json, $key $(, $default)?),)*
                    extra,
                })
            }
            fn sort_for_encoding(items: &mut [&Self]) {
                items.sort_by_key(|item| ($(item.$order,)? item.id));
            }
        }
    };
}

macro_rules! entities {
    ($($name:ident = $type:ident),*) => {
        $(impl Entity for $name { const TYPE: EntityType = EntityType::$type; })*
    };
}
entities!(
    Timetable = Timetable,
    Subject = Subject,
    BellSchedule = BellSchedule,
    Lesson = Lesson,
    Term = Term,
    CalendarBreak = CalendarBreak,
    ScheduleOverride = ScheduleOverride,
    TaskItem = Task,
    Exam = Exam,
    ReminderRule = ReminderRule,
    Absence = Absence,
    Grade = Grade
);

impl Entity for AppSettings {
    const TYPE: EntityType = EntityType::Settings;

    fn creation_base(&self) -> Option<Self> {
        Some(AppSettings {
            id: self.id,
            ..AppSettings::untouched()
        })
    }
}

record! {
    /// App-wide settings; one record with the ID [`SETTINGS_ID`].
    AppSettings {
        profile: Profile = "profile",
        /// Absent until onboarding is finished.
        onboarding_completed_at: Option<Millis> = "onboardingCompletedAt",
        active_timetable_id: Option<Id<Timetable>> = "activeTimetableID",
        /// Absent = as the locale says.
        week_start_override: Option<Weekday> = "weekStartOverride",
        hour_cycle: HourCycle = "hourCycle",
        time_zone_mode: TimeZoneMode = "timeZoneMode",
        appearance: Appearance = "appearance",
        palette_pack_id: PalettePack = "palettePackID",
        global_quiet_hours: Option<QuietHours> = "globalQuietHours",
        time_sensitive_policy: TimeSensitivePolicy = "timeSensitivePolicy",
        alarm_policy: AlarmPolicy = "alarmPolicy",
        sync_enabled: bool = "syncEnabled",
        grid_layout: Option<GridLayout> = "gridLayout",
        /// The first four absence settings count only when `absence_settings_customized` is true; before that the
        /// profile decides.
        absence_tracking_enabled: Option<bool> = "absenceTrackingEnabled",
        absence_mode: Option<AbsenceMode> = "absenceMode",
        absence_default_allowance: Option<i64> = "absenceDefaultAllowance",
        absence_period: Option<AbsencePeriod> = "absencePeriod",
        /// By lesson type; the empty key is "no type".
        absence_type_allowances: Option<BTreeMap<String, i64>> = "absenceTypeAllowances",
        absence_untracked_types: Option<Vec<String>> = "absenceUntrackedTypes",
        absence_settings_customized: Option<bool> = "absenceSettingsCustomized",
        quiet_during_lessons: Option<bool> = "quietDuringLessons",
    }
}

impl AppSettings {
    /// What every device starts with, at clock zero, so that any real choice wins over it. The values are frozen:
    /// a field without a clock means "this value" on every device.
    pub fn untouched() -> Self {
        AppSettings {
            id: SETTINGS_ID,
            meta: EntityMeta::created(Hlc::ZERO),
            profile: Profile::Other,
            onboarding_completed_at: None,
            active_timetable_id: None,
            week_start_override: None,
            hour_cycle: HourCycle::Auto,
            time_zone_mode: TimeZoneMode::FollowDevice,
            appearance: Appearance::Auto,
            palette_pack_id: PalettePack::Classic,
            global_quiet_hours: None,
            time_sensitive_policy: TimeSensitivePolicy {
                is_enabled: true,
                max_lead_minutes: 60,
            },
            alarm_policy: AlarmPolicy {
                is_enabled: false,
                allows_preset_rules: false,
            },
            sync_enabled: true,
            grid_layout: None,
            absence_tracking_enabled: None,
            absence_mode: None,
            absence_default_allowance: None,
            absence_period: None,
            absence_type_allowances: None,
            absence_untracked_types: None,
            absence_settings_customized: None,
            quiet_during_lessons: None,
            extra: Object::new(),
        }
    }
}

record! {
    Timetable {
        name: String = "name",
        emoji: Option<String> = "emoji",
        enabled_days: BTreeSet<Weekday> = "enabledDays",
        rotation: Rotation = "rotation",
        /// First day of a week for A/B weeks. Fixed at creation, independent of the user's week start.
        rotation_week_start: Weekday = "rotationWeekStart" or Weekday::Monday,
        time_structure: TimeStructure = "timeStructure",
        /// The optional lesson fields that are shown.
        field_visibility: BTreeSet<LessonField> = "fieldVisibility",
        default_view: TimetableView = "defaultView",
        density: Density = "density",
        palette_pack_id: Option<PalettePack> = "palettePackID",
        sort_index: i64 = "sortIndex",
        /// Desktop: present = archived.
        archived_at: Option<Millis> = "archivedAt",
        /// Desktop: absent = the school year in which the timetable was created.
        school_year: Option<LocalDateRange> = "schoolYear",
        /// Desktop: a label for grouping, the user's own text.
        school: Option<String> = "school",
    }
}

record! {
    Subject {
        timetable_id: Id<Timetable> = "timetableID",
        name: String = "name",
        short_name: Option<String> = "shortName",
        color: Color = "color",
        color_name: Option<TextValue> = "colorName",
        symbol: Option<SubjectSymbol> = "symbol",
        default_room: Option<String> = "defaultRoom",
        default_building: Option<String> = "defaultBuilding",
        default_teacher: Option<String> = "defaultTeacher",
        notes: Option<String> = "notes",
        /// Absent = never ordered by hand; such subjects come last.
        sort_index: Option<i64> = "sortIndex",
        /// By lesson type; the empty key is "no type".
        absence_allowances: Option<BTreeMap<String, i64>> = "absenceAllowances",
        /// A course's credits in hundredths. Read both through [`Subject::credits`](crate::credits), which leaves damaged
        /// values out.
        credits_hundredths: Option<i64> = "creditsHundredths",
        /// `true` or absent.
        credits_earned: Option<bool> = "creditsEarned",
        /// Desktop: the subject of an earlier year that this one continues.
        continues_subject_id: Option<Id<Subject>> = "continuesSubjectID",
    }
}

record! {
    BellSchedule {
        timetable_id: Id<Timetable> = "timetableID",
        name: String = "name",
        periods: Vec<Period> = "periods",
    }
}

record! {
    /// A recurring lesson. An empty optional field takes the subject's default.
    Lesson {
        timetable_id: Id<Timetable> = "timetableID",
        subject_id: Id<Subject> = "subjectID",
        occurrence: LessonOccurrence = "occurrence",
        slot: LessonSlot = "slot",
        validity: LessonValidity = "validity",
        room: Option<String> = "room",
        building: Option<String> = "building",
        teacher: Option<String> = "teacher",
        lesson_type: Option<LessonType> = "lessonType",
        notes: Option<String> = "notes",
        bring_list: Vec<String> = "bringList",
    }
}

record! {
    Term {
        timetable_id: Id<Timetable> = "timetableID",
        name: String = "name",
        range: LocalDateRange = "range",
    }
}

record! {
    CalendarBreak {
        /// Absent = every timetable.
        timetable_id: Option<Id<Timetable>> = "timetableID",
        name: String = "name",
        range: LocalDateRange = "range",
        kind: BreakKind = "kind",
    }
}

record! {
    /// A change to one date of a timetable.
    ScheduleOverride {
        timetable_id: Id<Timetable> = "timetableID",
        date: LocalDate = "date",
        change: OverrideChange = "change",
    }
}

record! {
    TaskItem {
        title: String = "title",
        kind: TaskKind = "kind",
        subject_id: Option<Id<Subject>> = "subjectID",
        timetable_id: Option<Id<Timetable>> = "timetableID",
        due: Option<TaskDue> = "due",
        linked_lesson: Option<LessonLink> = "linkedLesson",
        priority: TaskPriority = "priority",
        notes: Option<String> = "notes",
        repeat_rule: Option<RepeatRule> = "repeatRule",
        completed_at: Option<Millis> = "completedAt",
        subtasks: Vec<Subtask> = "subtasks",
        attachments: Vec<AttachmentRef> = "attachments",
        reminder_override: Option<ReminderOverride> = "reminderOverride",
        /// The exam a revision session prepares for.
        exam_id: Option<Id<Exam>> = "examID",
        /// Length of a revision session, which ends when the task is due.
        duration_minutes: Option<i64> = "durationMinutes",
        /// Desktop: where in the notes the task was written.
        source_note: Option<SourceNote> = "sourceNote",
    }
}

impl TaskItem {
    /// When a revision session starts: its length before the due time. `None` for other tasks, a length outside 5 to
    /// 600 minutes, and a start on the day before.
    pub fn study_start(&self) -> Option<LocalTime> {
        let minutes = self.duration_minutes?;
        if self.kind != TaskKind::Study || !(5..=600).contains(&minutes) {
            return None;
        }
        self.due.as_ref()?.time()?.minutes_earlier(minutes)
    }
}

record! {
    Subtask ordered by sort_index {
        title: String = "title",
        completed_at: Option<Millis> = "completedAt",
        sort_index: i64 = "sortIndex",
    }
}

record! {
    /// Describes an attachment; its bytes are stored elsewhere under this ID.
    AttachmentRef ordered by sort_index {
        kind: AttachmentKind = "kind",
        title: Option<String> = "title",
        file_name: Option<String> = "fileName",
        url: Option<String> = "url",
        /// An Apple type identifier, not a MIME type.
        content_type: Option<String> = "contentType",
        byte_count: Option<i64> = "byteCount",
        sort_index: i64 = "sortIndex",
    }
}

record! {
    Exam {
        timetable_id: Option<Id<Timetable>> = "timetableID",
        subject_id: Option<Id<Subject>> = "subjectID",
        title: String = "title",
        kind: ExamKind = "kind",
        date: LocalDate = "date",
        start: Option<LocalTime> = "start",
        end: Option<LocalTime> = "end",
        room: Option<String> = "room",
        building: Option<String> = "building",
        topics: Vec<String> = "topics",
        notes: Option<String> = "notes",
        reminder_override: Option<ReminderOverride> = "reminderOverride",
        completed_at: Option<Millis> = "completedAt",
    }
}

record! {
    ReminderRule {
        target: ReminderTarget = "target",
        offsets: Vec<ReminderOffset> = "offsets",
        follow_up: Option<FollowUp> = "followUp",
        tier: DeliveryTier = "tier",
        quiet_hours: Option<QuietHours> = "quietHours",
        is_enabled: bool = "isEnabled",
        origin: RuleOrigin = "origin",
    }
}

record! {
    /// One missed occurrence of a recurring lesson, with the ID [`absence_id`].
    Absence {
        timetable_id: Id<Timetable> = "timetableID",
        lesson_id: Id<Lesson> = "lessonID",
        date: LocalDate = "date",
        /// As it was when marked; used once the lesson is gone.
        subject_id: Id<Subject> = "subjectID",
        /// As it was when marked.
        lesson_type: Option<LessonType> = "lessonType",
    }
}

record! {
    Grade {
        timetable_id: Id<Timetable> = "timetableID",
        subject_id: Id<Subject> = "subjectID",
        title: String = "title",
        value_hundredths: i64 = "valueHundredths",
        weight_hundredths: i64 = "weightHundredths",
        date: LocalDate = "date",
        exam_id: Option<Id<Exam>> = "examID",
    }
}
