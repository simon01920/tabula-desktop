// SPDX-License-Identifier: MIT OR Apache-2.0
//! Values inside records. Each merges as a whole.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

use super::time::text_codec;
use super::{
    BellSchedule, DeliveryTier, Id, Lesson, LessonType, LocalDate, LocalDateRange, LocalTime,
    PeriodKind, RepeatFrequency, Subject, Term, WeekParityPolicy, Weekday,
};
use crate::json::codec::{put, read_member, tagged_union, take, value_object};
use crate::json::{DecodeError, Json, JsonCodec, Object};

/// An sRGB colour, written `#RRGGBB`, or `#RRGGBBAA` when not opaque.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: u8,
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02X}{:02X}{:02X}", self.red, self.green, self.blue)?;
        if self.alpha < 255 {
            write!(f, "{:02X}", self.alpha)
        } else {
            Ok(())
        }
    }
}

impl FromStr for Color {
    type Err = DecodeError;
    fn from_str(text: &str) -> Result<Self, DecodeError> {
        let parse = || {
            let digits = text
                .strip_prefix('#')
                .filter(|digits| matches!(digits.len(), 6 | 8))?;
            let value = digits
                .chars()
                .try_fold(0u32, |value, digit| Some(value << 4 | digit.to_digit(16)?))?;
            let value = if digits.len() == 6 {
                value << 8 | 0xFF
            } else {
                value
            };
            let [red, green, blue, alpha] = value.to_be_bytes();
            Some(Color {
                red,
                green,
                blue,
                alpha,
            })
        };
        parse().ok_or_else(|| DecodeError::invalid("not a colour in the form #RRGGBB"))
    }
}
text_codec!(Color);

tagged_union! {
    TimeZoneMode {
        FollowDevice = "followDevice",
        /// An IANA name; it may be unknown to this system.
        Fixed { identifier: String = "identifier" } = "fixed",
    }
}

tagged_union! {
    /// Text that is either a localisation key or the user's own.
    TextValue {
        Key { value: String = "value" } = "key",
        Literal { value: String = "value" } = "literal",
    }
}

tagged_union! {
    SubjectSymbol {
        Emoji { value: String = "value" } = "emoji",
        /// A name from Apple's symbol set.
        SystemImage { value: String = "value" } = "systemImage",
    }
}

value_object! {
    /// From `start` up to but not including `end`; crosses midnight when `end` is earlier.
    QuietHours {
        start: LocalTime = "start",
        end: LocalTime = "end",
    }
}

impl QuietHours {
    /// Never true when `start` equals `end`.
    pub fn contains(&self, time: LocalTime) -> bool {
        if self.crosses_midnight() {
            time >= self.start || time < self.end
        } else {
            time >= self.start && time < self.end
        }
    }

    pub fn crosses_midnight(&self) -> bool {
        self.end < self.start
    }
}

value_object! {
    TimeSensitivePolicy {
        is_enabled: bool = "isEnabled",
        max_lead_minutes: i64 = "maxLeadMinutes",
    }
}

value_object! {
    AlarmPolicy {
        is_enabled: bool = "isEnabled",
        allows_preset_rules: bool = "allowsPresetRules",
    }
}

/// The dates absences are counted over. Open, and unlike the other unions it also keeps a known kind with a
/// damaged payload, so that one bad setting never makes the whole database unreadable.
#[derive(Clone, Debug, PartialEq)]
pub enum AbsencePeriod {
    CurrentTerm,
    SchoolYear,
    Range(LocalDateRange),
    Term(Id<Term>),
    Unknown(Json),
}

impl JsonCodec for AbsencePeriod {
    fn to_json(&self) -> Json {
        let (kind, payload) = match self {
            Self::CurrentTerm => ("currentTerm", None),
            Self::SchoolYear => ("schoolYear", None),
            Self::Range(range) => ("range", Some(("range", range.to_json()))),
            Self::Term(id) => ("term", Some(("termID", id.to_json()))),
            Self::Unknown(json) => return json.clone(),
        };
        let members = std::iter::once(("kind", Json::from(kind))).chain(payload);
        Json::Object(
            members
                .map(|(key, value)| (key.to_owned(), value))
                .collect(),
        )
    }
    fn from_json(json: &Json) -> Result<Self, DecodeError> {
        let known = match json.get("kind").and_then(Json::as_str) {
            Some("currentTerm") => Some(Self::CurrentTerm),
            Some("schoolYear") => Some(Self::SchoolYear),
            Some("range") => take(json, "range").ok().map(Self::Range),
            Some("term") => take(json, "termID").ok().map(Self::Term),
            _ => None,
        };
        Ok(known.unwrap_or_else(|| Self::Unknown(json.clone())))
    }
}

tagged_union! {
    Rotation {
        None = "none",
        WeekCycle { cycle: WeekCycle = "weekCycle" } = "weekCycle",
        DayCycle { cycle: DayCycle = "dayCycle" } = "dayCycle",
    }
}

value_object! {
    /// 2 to 6 repeating weeks, numbered from 1.
    WeekCycle {
        length: i64 = "length",
        anchor: WeekCycleAnchor = "anchor",
        labels: Option<Vec<String>> = "labels",
    }
}

tagged_union! {
    WeekCycleAnchor {
        IsoWeekParity { policy: WeekParityPolicy = "policy", offset: i64 = "offset" or 0 } = "isoWeekParity",
        ReferenceWeek { date: LocalDate = "date", cycle_week: i64 = "cycleWeek" } = "referenceWeek",
    }
}

value_object! {
    /// 2 to 10 repeating school days, numbered from 1.
    DayCycle {
        length: i64 = "length",
        anchor_date: LocalDate = "anchorDate",
        anchor_index: i64 = "anchorIndex",
        school_days: BTreeSet<Weekday> = "schoolDays",
        skips_breaks: bool = "skipsBreaks",
        labels: Option<Vec<String>> = "labels",
    }
}

tagged_union! {
    /// The day of the schedule a lesson belongs to.
    DayKey {
        Weekday { weekday: Weekday = "weekday" } = "weekday",
        CycleDay { index: i64 = "index" } = "cycleDay",
    }
}

impl Eq for DayKey {}
impl PartialOrd for DayKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
/// Weekdays before cycle days.
impl Ord for DayKey {
    fn cmp(&self, other: &Self) -> Ordering {
        let key = |day: &DayKey| match day {
            DayKey::Weekday { weekday } => (0, weekday.iso()),
            DayKey::CycleDay { index } => (1, *index),
        };
        key(self).cmp(&key(other))
    }
}

tagged_union! {
    TimeStructure {
        BellSchedule {
            default_id: Id<BellSchedule> = "defaultID",
            per_weekday: BTreeMap<Weekday, Id<BellSchedule>> = "perWeekday" or BTreeMap::new(),
        } = "bellSchedule",
        FreeForm { default_duration_minutes: i64 = "defaultDurationMinutes" } = "freeForm",
    }
}

impl TimeStructure {
    /// The bell schedule of this weekday; `None` with free times.
    pub fn bell_schedule_on(&self, weekday: Weekday) -> Option<Id<BellSchedule>> {
        match self {
            TimeStructure::BellSchedule {
                default_id,
                per_weekday,
            } => Some(*per_weekday.get(&weekday).unwrap_or(default_id)),
            TimeStructure::FreeForm { .. } => None,
        }
    }
}

impl<T: JsonCodec> JsonCodec for BTreeMap<Weekday, T> {
    fn to_json(&self) -> Json {
        Json::Object(
            self.iter()
                .map(|(day, value)| (day.iso().to_string(), value.to_json()))
                .collect(),
        )
    }
    fn from_json(json: &Json) -> Result<Self, DecodeError> {
        let member = |(key, value): (&String, _)| {
            let day = key.parse().ok().and_then(Weekday::from_iso);
            let day =
                day.ok_or_else(|| DecodeError::invalid("not a weekday from 1 to 7").at(key))?;
            Ok((day, T::from_json(value).map_err(|error| error.at(key))?))
        };
        json.object()?.iter().map(member).collect()
    }
}

value_object! {
    /// One period of a bell schedule. The same ID in another schedule of the timetable is the same period of
    /// another day, so IDs are unique only within a schedule.
    Period {
        id: Id<Period> = "id",
        label: Option<String> = "label",
        start: LocalTime = "start",
        end: LocalTime = "end",
        kind: PeriodKind = "kind",
    }
}

value_object! {
    LessonOccurrence {
        day: DayKey = "day",
        /// Weeks of the week cycle, from 1; `None` = every week.
        cycle_weeks: Option<BTreeSet<i64>> = "cycleWeeks",
    }
}

tagged_union! {
    LessonSlot {
        /// `span` lesson periods starting with this one.
        Period { period_id: Id<Period> = "periodID", span: i64 = "span" } = "period",
        Time { start: LocalTime = "start", end: LocalTime = "end" } = "time",
    }
}

tagged_union! {
    /// The dates on which a lesson exists. An unknown kind means none.
    LessonValidity {
        Always = "always",
        Terms { term_ids: BTreeSet<Id<Term>> = "termIDs" } = "terms",
        Range { range: LocalDateRange = "range" } = "range",
    } unknown Unknown
}

tagged_union! {
    OverrideChange {
        CancelLesson { lesson_id: Id<Lesson> = "lessonID" } = "cancelLesson",
        ModifyLesson { lesson_id: Id<Lesson> = "lessonID", patch: LessonPatch = "patch" } = "modifyLesson",
        AddLesson { lesson: OneOffLesson = "lesson" } = "addLesson",
        CancelDay { note: Option<String> = "note" } = "cancelDay",
        UseBellSchedule { bell_schedule_id: Id<BellSchedule> = "bellScheduleID" } = "useBellSchedule",
        /// `cycle_week` `None` = the week of the date itself.
        FollowDay { day: DayKey = "day", cycle_week: Option<i64> = "cycleWeek" } = "followDay",
    } unknown Unknown
}

value_object! {
    /// Changes to one occurrence. `None` keeps the value; an empty text or list clears it.
    #[derive(Default)]
    LessonPatch {
        subject_id: Option<Id<Subject>> = "subjectID",
        slot: Option<LessonSlot> = "slot",
        room: Option<String> = "room",
        building: Option<String> = "building",
        teacher: Option<String> = "teacher",
        lesson_type: Option<LessonType> = "lessonType",
        notes: Option<String> = "notes",
        bring_list: Option<Vec<String>> = "bringList",
    }
}

value_object! {
    /// A lesson on a single date.
    OneOffLesson {
        subject_id: Id<Subject> = "subjectID",
        slot: LessonSlot = "slot",
        room: Option<String> = "room",
        building: Option<String> = "building",
        teacher: Option<String> = "teacher",
        lesson_type: Option<LessonType> = "lessonType",
        notes: Option<String> = "notes",
        bring_list: Vec<String> = "bringList",
    }
}

tagged_union! {
    /// An unknown kind means undated.
    TaskDue {
        Date { date: LocalDate = "date" } = "date",
        DateTime { date: LocalDate = "date", time: LocalTime = "time" } = "dateTime",
    } unknown Unknown
}

impl TaskDue {
    /// `None` for an unknown kind: the task then counts as undated.
    pub fn date(&self) -> Option<LocalDate> {
        match self {
            TaskDue::Date { date } | TaskDue::DateTime { date, .. } => Some(*date),
            TaskDue::Unknown(_) => None,
        }
    }

    pub fn time(&self) -> Option<LocalTime> {
        match self {
            TaskDue::DateTime { time, .. } => Some(*time),
            _ => None,
        }
    }
}

value_object! {
    /// One occurrence of a recurring lesson.
    LessonLink {
        lesson_id: Id<Lesson> = "lessonID",
        date: LocalDate = "date",
    }
}

/// A page of notes. Not a record of this crate yet; it only names the type of an ID.
#[derive(Clone, Copy, Debug)]
pub enum Page {}

value_object! {
    /// A place in the notes. Never gets more keys: mobile drops unknown keys inside values.
    SourceNote {
        page_id: Id<Page> = "pageID",
        /// The editor's name of the block, compared as text.
        block_id: String = "blockID",
    }
}

value_object! {
    RepeatRule {
        frequency: RepeatFrequency = "frequency",
        interval: i64 = "interval",
        /// Empty = the weekday of the due date.
        weekdays: BTreeSet<Weekday> = "weekdays",
        /// The last possible date, included.
        until: Option<LocalDate> = "until",
    }
}

tagged_union! {
    ReminderOffset {
        MinutesBefore { minutes: i64 = "minutes" } = "minutesBefore",
        DaysBefore { days: i64 = "days", at: LocalTime = "at" } = "daysBefore",
    } unknown Unknown
}

tagged_union! {
    /// A second reminder while the item is still open.
    FollowUp {
        AfterMinutes { minutes: i64 = "minutes" } = "afterMinutes",
        NextMorning { at: LocalTime = "at" } = "nextMorning",
    } unknown Unknown
}

tagged_union! {
    FollowUpOverride {
        Inherit = "inherit",
        None = "none",
        Custom { follow_up: FollowUp = "followUp" } = "custom",
    }
}

value_object! {
    /// Reminder choices of a single task or exam; `None` = as the matching rule says.
    ReminderOverride {
        is_enabled: bool = "isEnabled",
        offsets: Option<Vec<ReminderOffset>> = "offsets",
        tier: Option<DeliveryTier> = "tier",
        follow_up: FollowUpOverride = "followUp",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read<T: JsonCodec>(text: &str) -> Result<T, DecodeError> {
        T::from_json(&Json::parse(text.as_bytes()).unwrap())
    }

    fn round_trip<T: JsonCodec>(text: &str) {
        assert_eq!(read::<T>(text).unwrap().to_json().to_canonical(), text);
    }

    const ID: &str = "00000000-0000-4000-8000-000000000001";

    #[test]
    fn persisted_shapes() {
        round_trip::<LessonSlot>(&format!(
            r#"{{"kind":"period","periodID":"{ID}","span":2}}"#
        ));
        round_trip::<LessonSlot>(r#"{"end":"09:30","kind":"time","start":"08:00"}"#);
        round_trip::<LessonValidity>(r#"{"kind":"always"}"#);
        round_trip::<LessonValidity>(
            r#"{"kind":"range","range":{"end":"2026-10-06","start":"2026-10-06"}}"#,
        );
        round_trip::<LessonOccurrence>(
            r#"{"cycleWeeks":[1,3],"day":{"kind":"weekday","weekday":1}}"#,
        );
        round_trip::<LessonOccurrence>(r#"{"day":{"index":4,"kind":"cycleDay"}}"#);
        round_trip::<Rotation>(r#"{"kind":"none"}"#);
        round_trip::<Rotation>(
            r#"{"kind":"weekCycle","weekCycle":{"anchor":{"kind":"isoWeekParity","offset":1,"policy":"continuous"},"length":2}}"#,
        );
        round_trip::<Rotation>(
            r#"{"dayCycle":{"anchorDate":"2026-09-01","anchorIndex":2,"length":6,"schoolDays":[1,3,5],"skipsBreaks":false},"kind":"dayCycle"}"#,
        );
        round_trip::<WeekCycleAnchor>(
            r#"{"cycleWeek":1,"date":"2026-09-01","kind":"referenceWeek"}"#,
        );
        round_trip::<TimeStructure>(&format!(
            r#"{{"defaultID":"{ID}","kind":"bellSchedule","perWeekday":{{"1":"{ID}","5":"{ID}"}}}}"#
        ));
        round_trip::<TimeStructure>(r#"{"defaultDurationMinutes":90,"kind":"freeForm"}"#);
        round_trip::<OverrideChange>(&format!(
            r#"{{"kind":"modifyLesson","lessonID":"{ID}","patch":{{"room":"204","teacher":""}}}}"#
        ));
        round_trip::<OverrideChange>(&format!(
            r#"{{"kind":"addLesson","lesson":{{"bringList":[],"slot":{{"kind":"period","periodID":"{ID}","span":1}},"subjectID":"{ID}"}}}}"#
        ));
        round_trip::<OverrideChange>(r#"{"kind":"cancelDay"}"#);
        round_trip::<OverrideChange>(
            r#"{"cycleWeek":2,"day":{"kind":"weekday","weekday":5},"kind":"followDay"}"#,
        );
        round_trip::<TaskDue>(r#"{"date":"2026-10-08","kind":"dateTime","time":"08:00"}"#);
        round_trip::<RepeatRule>(r#"{"frequency":"weekly","interval":1,"weekdays":[1,5]}"#);
        round_trip::<ReminderOverride>(
            r#"{"followUp":{"followUp":{"kind":"afterMinutes","minutes":5},"kind":"custom"},"isEnabled":true}"#,
        );
        round_trip::<AbsencePeriod>(&format!(r#"{{"kind":"term","termID":"{ID}"}}"#));
        round_trip::<SubjectSymbol>(r#"{"kind":"emoji","value":"📐"}"#);
        round_trip::<Color>("\"#12AB9F80\"");
    }

    #[test]
    fn lenient_input_becomes_canonical() {
        let canonical = |json: Json| json.to_canonical();
        assert_eq!(
            canonical(read::<Color>("\"#ab12efFF\"").unwrap().to_json()),
            "\"#AB12EF\""
        );
        let anchor =
            read::<WeekCycleAnchor>(r#"{"kind":"isoWeekParity","policy":"strict"}"#).unwrap();
        assert_eq!(
            canonical(anchor.to_json()),
            r#"{"kind":"isoWeekParity","offset":0,"policy":"strict"}"#
        );
        let rule = read::<RepeatRule>(
            r#"{"frequency":"weekly","interval":1,"weekdays":[5,1,5],"until":null}"#,
        )
        .unwrap();
        assert_eq!(
            canonical(rule.to_json()),
            r#"{"frequency":"weekly","interval":1,"weekdays":[1,5]}"#
        );
    }

    #[test]
    fn open_unions_keep_what_they_do_not_know() {
        for text in [
            r#"{"kind":"swapRooms","with":"B2","x":[1,2.5,true,null]}"#,
            r#"{"note":"no kind"}"#,
            r#"{"kind":7}"#,
            "\"legacy\"",
            "42",
            "null",
        ] {
            round_trip::<OverrideChange>(text);
            round_trip::<TaskDue>(text);
            round_trip::<LessonValidity>(text);
            round_trip::<ReminderOffset>(text);
            round_trip::<FollowUp>(text);
            round_trip::<AbsencePeriod>(text);
        }
        assert!(read::<OverrideChange>(r#"{"kind":"cancelLesson"}"#).is_err());
        assert!(read::<TaskDue>(r#"{"kind":"date","date":"tomorrow"}"#).is_err());
        assert!(matches!(
            read(r#"{"kind":"range"}"#),
            Ok(AbsencePeriod::Unknown(_))
        ));
    }

    #[test]
    fn closed_unions_reject_other_kinds() {
        for text in [r#"{"kind":"lunar"}"#, "{}", "null", "3"] {
            assert!(read::<Rotation>(text).is_err());
            assert!(read::<WeekCycleAnchor>(text).is_err());
            assert!(read::<DayKey>(text).is_err());
            assert!(read::<TimeStructure>(text).is_err());
            assert!(read::<LessonSlot>(text).is_err());
            assert!(read::<FollowUpOverride>(text).is_err());
            assert!(read::<SubjectSymbol>(text).is_err());
            assert!(read::<TextValue>(text).is_err());
            assert!(read::<TimeZoneMode>(text).is_err());
        }
        assert!(
            read::<TimeStructure>(&format!(
                r#"{{"defaultID":"{ID}","kind":"bellSchedule","perWeekday":{{"8":"{ID}"}}}}"#
            ))
            .is_err()
        );
        assert!(read::<LessonPatch>("[]").is_err());
        for bad in [
            "\"#12345\"",
            "\"123456\"",
            "\"#12345G\"",
            "\"#+12345\"",
            "\"#ééé\"",
        ] {
            assert!(read::<Color>(bad).is_err(), "{bad}");
        }
    }
}
