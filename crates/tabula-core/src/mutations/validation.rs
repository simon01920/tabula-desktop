// SPDX-License-Identifier: MIT OR Apache-2.0
//! Finds what is wrong in a database, by the rules of the mobile apps.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::credits::SubjectCredits;
use crate::json::{Json, JsonCodec, Object};
use crate::model::{
    Absence, AbsencePeriod, BellSchedule, CalendarBreak, Database, DayKey, DeliveryTier, Entity,
    EntityMeta, EntityType, Exam, FollowUp, FollowUpOverride, Grade, Id, Lesson, LessonSlot,
    LessonValidity, OverrideChange, Period, PeriodKind, Record, ReminderOffset, ReminderOverride,
    ReminderRule, Rotation, RuleOrigin, SETTINGS_ID, ScheduleOverride, Subject, TaskItem, Term,
    TimeStructure, Timetable, Uuid, Weekday, absence_id, closed_vocabulary,
};

closed_vocabulary! {
    Severity {
        /// Odd, but the data can be used.
        Warning = "warning",
        /// An edit that adds one is refused.
        Error = "error",
    }
    IssueCode {
        UnsupportedSchemaVersion = "unsupportedSchemaVersion",
        DuplicateId = "duplicateID",
        DanglingReference = "danglingReference",
        ReferencesDeletedEntity = "referencesDeletedEntity",
        CrossTimetableReference = "crossTimetableReference",
        InvalidTimeRange = "invalidTimeRange",
        InvalidDateRange = "invalidDateRange",
        OverlappingPeriods = "overlappingPeriods",
        InvalidValue = "invalidValue",
        CycleWeekOutOfRange = "cycleWeekOutOfRange",
        SchoolDaysMismatch = "schoolDaysMismatch",
        /// The lesson has a validity of a newer app version, so it is hidden.
        UnknownValue = "unknownValue",
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Issue {
    // In the order of the list.
    pub entity: &'static str,
    pub id: Uuid,
    /// The JSON key, with dots for parts of it. Empty for a whole bell schedule.
    pub field: &'static str,
    pub code: IssueCode,
    /// A subtask, an attachment or a period.
    pub child: Option<Uuid>,
    /// The record that is missing, deleted or foreign, or the other period.
    pub related: Option<Uuid>,
    /// The number or name that is wrong.
    pub value: Option<String>,
    pub severity: Severity,
}

impl Issue {
    /// What makes two issues the same one before and after an edit.
    pub(super) fn key(mut self) -> Self {
        self.value = None;
        self
    }

    /// With the keys of the mobile apps.
    pub fn to_json(&self) -> Json {
        let mut json = Object::from([
            ("severity".to_owned(), self.severity.to_json()),
            ("code".to_owned(), self.code.to_json()),
            ("entityType".to_owned(), Json::from(self.entity)),
            ("entityID".to_owned(), Json::String(self.id.to_string())),
            ("field".to_owned(), Json::from(self.field)),
        ]);
        let ids = [("childID", self.child), ("relatedID", self.related)];
        for (key, id) in ids {
            if let Some(id) = id {
                json.insert(key.to_owned(), Json::String(id.to_string()));
            }
        }
        if let Some(value) = &self.value {
            json.insert("value".to_owned(), Json::String(value.clone()));
        }
        Json::Object(json)
    }
}

/// All warnings and errors, by type, ID, field and code. Deleted records are not looked at, except for their IDs and
/// metadata.
///
/// Mobile also lists remarks that are neither, for example days without lessons and values of newer versions. An unknown
/// time zone in the settings is a warning there; this crate has no list of zones and says nothing.
pub fn validate(database: &Database) -> Vec<Issue> {
    let mut validator = Validator::new(database);
    validator.run();
    let mut issues = validator.issues;
    issues.sort_by(|a, b| {
        let key = |issue: &Issue| {
            let id = |id: Option<Uuid>| id.map(|id| id.to_string()).unwrap_or_default();
            let ids = (id(issue.child), id(issue.related));
            (
                issue.entity,
                issue.id,
                issue.field,
                issue.code.as_str(),
                ids,
            )
        };
        key(a).cmp(&key(b)).then_with(|| a.value.cmp(&b.value))
    });
    issues
}

/// What a lesson needs to know of a bell schedule.
struct Bells {
    /// Kind, and for lesson periods the position among them.
    periods: HashMap<Id<Period>, (PeriodKind, usize)>,
    lesson_count: usize,
}

struct Validator<'a> {
    database: &'a Database,
    issues: Vec<Issue>,
    timetables: HashMap<Id<Timetable>, &'a Timetable>,
    subjects: HashMap<Id<Subject>, &'a Subject>,
    bell_schedules: HashMap<Id<BellSchedule>, &'a BellSchedule>,
    lessons: HashMap<Id<Lesson>, &'a Lesson>,
    terms: HashMap<Id<Term>, &'a Term>,
    exams: HashMap<Id<Exam>, &'a Exam>,
    /// The periods of all live bell schedules, by timetable.
    periods: HashSet<(Id<Timetable>, Id<Period>)>,
    bells: HashMap<Id<BellSchedule>, Bells>,
}

fn index<E: Entity>(records: &[E]) -> HashMap<Id<E>, &E> {
    let mut index = HashMap::new();
    for record in records {
        index.entry(record.id()).or_insert(record);
    }
    index
}

fn live<E: Entity>(records: &[E]) -> impl Iterator<Item = &E> {
    records.iter().filter(|record| !record.is_deleted())
}

/// The record that an issue is about.
type Owner = (EntityType, Uuid);

fn owner<E: Entity>(record: &E) -> Owner {
    (E::TYPE, record.id().uuid())
}

impl<'a> Validator<'a> {
    fn new(database: &'a Database) -> Self {
        let mut periods = HashSet::new();
        let mut bells = HashMap::new();
        for schedule in &database.bell_schedules {
            if !schedule.is_deleted() {
                let ids = schedule.periods.iter().map(|period| period.id);
                periods.extend(ids.map(|id| (schedule.timetable_id, id)));
            }
            let mut in_order: Vec<_> = schedule.periods.iter().collect();
            in_order.sort_by_key(|period| (period.start, period.end));
            let mut positions = HashMap::new();
            let is_lesson = |period: &&&Period| period.kind == PeriodKind::Lesson;
            for (position, period) in in_order.iter().filter(is_lesson).enumerate() {
                positions.entry(period.id).or_insert(position);
            }
            let mut own = Bells {
                periods: HashMap::new(),
                lesson_count: in_order.iter().filter(is_lesson).count(),
            };
            for period in &schedule.periods {
                let position = positions.get(&period.id).copied().unwrap_or(0);
                let entry = own.periods.entry(period.id);
                entry.or_insert((period.kind.clone(), position));
            }
            bells.entry(schedule.id).or_insert(own);
        }
        Validator {
            database,
            issues: Vec::new(),
            timetables: index(&database.timetables),
            subjects: index(&database.subjects),
            bell_schedules: index(&database.bell_schedules),
            lessons: index(&database.lessons),
            terms: index(&database.terms),
            exams: index(&database.exams),
            periods,
            bells,
        }
    }

    fn run(&mut self) {
        let database = self.database;
        let settings = (EntityType::Settings, database.settings.id.uuid());
        if database.schema_version != Database::SCHEMA_VERSION {
            let version = database.schema_version;
            self.error(
                IssueCode::UnsupportedSchemaVersion,
                settings,
                "schemaVersion",
            )
            .value = Some(version.to_string());
        }
        self.check_ids_and_metadata();
        self.check_settings();
        for timetable in live(&database.timetables) {
            self.check_timetable(timetable);
        }
        for subject in live(&database.subjects) {
            self.timetable(owner(subject), subject.timetable_id);
            let allowances = subject.absence_allowances.iter().flatten();
            self.allowances(owner(subject), "absenceAllowances", allowances);
            if let Some(credits) = subject.credits_hundredths
                && !SubjectCredits::RANGE.contains(&credits)
            {
                let field = "creditsHundredths";
                self.wrong(Severity::Error, owner(subject), field, credits);
            }
        }
        for schedule in live(&database.bell_schedules) {
            self.check_bell_schedule(schedule);
        }
        for lesson in live(&database.lessons) {
            self.check_lesson(lesson);
        }
        for term in live(&database.terms) {
            self.timetable(owner(term), term.timetable_id);
            if term.range.is_empty() {
                self.error(IssueCode::InvalidDateRange, owner(term), "range");
            }
        }
        for item in live(&database.breaks) {
            self.check_break(item);
        }
        for item in live(&database.overrides) {
            self.check_override(item);
        }
        for task in live(&database.tasks) {
            self.check_task(task);
        }
        for exam in live(&database.exams) {
            self.check_exam(exam);
        }
        for rule in live(&database.reminder_rules) {
            self.check_rule(rule);
        }
        for absence in live(&database.absences) {
            self.check_absence(absence);
        }
        for grade in live(&database.grades) {
            self.check_grade(grade);
        }
    }

    fn add(
        &mut self,
        severity: Severity,
        code: IssueCode,
        (entity, id): Owner,
        field: &'static str,
    ) -> &mut Issue {
        self.issues.push(Issue {
            entity: entity.as_str(),
            id,
            field,
            code,
            child: None,
            related: None,
            value: None,
            severity,
        });
        let last = self.issues.len() - 1;
        &mut self.issues[last]
    }

    fn error(&mut self, code: IssueCode, owner: Owner, field: &'static str) -> &mut Issue {
        self.add(Severity::Error, code, owner, field)
    }

    fn warn(&mut self, code: IssueCode, owner: Owner, field: &'static str) -> &mut Issue {
        self.add(Severity::Warning, code, owner, field)
    }

    /// The wrong value of a field.
    fn wrong(
        &mut self,
        severity: Severity,
        owner: Owner,
        field: &'static str,
        value: impl ToString,
    ) {
        let issue = self.add(severity, IssueCode::InvalidValue, owner, field);
        issue.value = Some(value.to_string());
    }

    /// Reports a reference to a record that is missing (`missing`), deleted, or in another timetable than `timetable`.
    fn refer<E: Entity>(
        &mut self,
        owner: Owner,
        field: &'static str,
        id: Id<E>,
        target: Option<&E>,
        missing: Severity,
        timetables: Option<(Id<Timetable>, Id<Timetable>)>,
    ) {
        let (severity, code) = match target {
            None => (missing, IssueCode::DanglingReference),
            Some(target) if target.is_deleted() => {
                (Severity::Warning, IssueCode::ReferencesDeletedEntity)
            }
            Some(_) if timetables.is_some_and(|(own, other)| own != other) => {
                (Severity::Warning, IssueCode::CrossTimetableReference)
            }
            Some(_) => return,
        };
        self.add(severity, code, owner, field).related = Some(id.uuid());
    }

    fn timetable(&mut self, owner: Owner, id: Id<Timetable>) {
        let target = self.timetables.get(&id).copied();
        self.refer(owner, "timetableID", id, target, Severity::Error, None);
    }

    fn subject(
        &mut self,
        owner: Owner,
        field: &'static str,
        id: Id<Subject>,
        timetable: Option<Id<Timetable>>,
    ) {
        let target = self.subjects.get(&id).copied();
        let timetables = timetable.zip(target.map(|subject| subject.timetable_id));
        self.refer(owner, field, id, target, Severity::Error, timetables);
    }

    fn lesson(
        &mut self,
        owner: Owner,
        field: &'static str,
        id: Id<Lesson>,
        timetable: Option<Id<Timetable>>,
    ) {
        let target = self.lessons.get(&id).copied();
        let timetables = timetable.zip(target.map(|lesson| lesson.timetable_id));
        self.refer(owner, field, id, target, Severity::Error, timetables);
    }

    fn exam(&mut self, owner: Owner, id: Id<Exam>) {
        let target = self.exams.get(&id).copied();
        self.refer(owner, "examID", id, target, Severity::Warning, None);
    }

    fn check_ids_and_metadata(&mut self) {
        let database = self.database;
        let mut seen = HashSet::from([database.settings.id.uuid()]);
        let settings = (EntityType::Settings, database.settings.id.uuid());
        self.check_meta(settings, None, &database.settings.meta);
        fn check<E: Entity>(this: &mut Validator, seen: &mut HashSet<Uuid>, records: &[E]) {
            for record in records {
                if !seen.insert(record.id().uuid()) {
                    this.error(IssueCode::DuplicateId, owner(record), "id");
                }
                this.check_meta(owner(record), None, record.meta());
            }
        }
        check(self, &mut seen, &database.timetables);
        check(self, &mut seen, &database.subjects);
        check(self, &mut seen, &database.bell_schedules);
        check(self, &mut seen, &database.lessons);
        check(self, &mut seen, &database.terms);
        check(self, &mut seen, &database.breaks);
        check(self, &mut seen, &database.overrides);
        check(self, &mut seen, &database.tasks);
        check(self, &mut seen, &database.exams);
        check(self, &mut seen, &database.reminder_rules);
        check(self, &mut seen, &database.absences);
        check(self, &mut seen, &database.grades);
        for task in &database.tasks {
            let subtasks = task
                .subtasks
                .iter()
                .map(|item| (item.id.uuid(), &item.meta));
            let attachments = task
                .attachments
                .iter()
                .map(|item| (item.id.uuid(), &item.meta));
            let mut seen = HashSet::new();
            for (id, meta) in subtasks.chain(attachments) {
                if !seen.insert(id) {
                    self.error(IssueCode::DuplicateId, owner(task), "id").child = Some(id);
                }
                self.check_meta(owner(task), Some(id), meta);
            }
        }
        for schedule in &database.bell_schedules {
            let mut seen = HashSet::new();
            for period in &schedule.periods {
                if !seen.insert(period.id) {
                    self.error(IssueCode::DuplicateId, owner(schedule), "periods")
                        .child = Some(period.id.uuid());
                }
            }
        }
    }

    fn check_meta(&mut self, owner: Owner, child: Option<Uuid>, meta: &EntityMeta) {
        if meta.updated_at < meta.created_at {
            self.warn(IssueCode::InvalidValue, owner, "meta.updatedAt")
                .child = child;
        }
        let mut clocks = meta.field_clocks.values();
        if clocks.any(|clock| *clock > meta.updated_at || *clock < meta.created_at) {
            self.warn(IssueCode::InvalidValue, owner, "meta.fieldClocks")
                .child = child;
        }
    }

    fn check_settings(&mut self) {
        let settings = &self.database.settings;
        let me = (EntityType::Settings, settings.id.uuid());
        if settings.id != SETTINGS_ID {
            self.warn(IssueCode::InvalidValue, me, "id");
        }
        if settings.meta.is_deleted {
            self.error(IssueCode::InvalidValue, me, "meta.isDeleted");
        }
        if let Some(id) = settings.active_timetable_id {
            let target = self.timetables.get(&id).copied();
            self.refer(me, "activeTimetableID", id, target, Severity::Error, None);
        }
        let no_type = String::new();
        let default = settings.absence_default_allowance.as_ref();
        let default = default.map(|allowance| (&no_type, allowance));
        self.allowances(me, "absenceDefaultAllowance", default.into_iter());
        let by_type = settings.absence_type_allowances.iter().flatten();
        self.allowances(me, "absenceTypeAllowances", by_type);
        match &settings.absence_period {
            Some(AbsencePeriod::Range(range)) if range.is_empty() => {
                self.error(IssueCode::InvalidDateRange, me, "absencePeriod");
            }
            Some(AbsencePeriod::Term(id)) => {
                let target = self.terms.get(id).copied();
                self.refer(me, "absencePeriod", *id, target, Severity::Error, None);
            }
            _ => {}
        }
        let quiet = settings.global_quiet_hours.as_ref();
        if quiet.is_some_and(|quiet| quiet.start == quiet.end) {
            self.warn(IssueCode::InvalidTimeRange, me, "globalQuietHours");
        }
        let lead = settings.time_sensitive_policy.max_lead_minutes;
        if lead < 0 {
            self.wrong(Severity::Error, me, "timeSensitivePolicy", lead);
        }
    }

    fn allowances<'m>(
        &mut self,
        owner: Owner,
        field: &'static str,
        allowances: impl Iterator<Item = (&'m String, &'m i64)>,
    ) {
        for (lesson_type, allowance) in allowances {
            if !(0..=999).contains(allowance) {
                let value = match lesson_type.as_str() {
                    "" => allowance.to_string(),
                    name => format!("{name}={allowance}"),
                };
                self.wrong(Severity::Error, owner, field, value);
            }
        }
    }

    fn check_timetable(&mut self, timetable: &Timetable) {
        let me = owner(timetable);
        if timetable.enabled_days.is_empty() {
            self.warn(IssueCode::InvalidValue, me, "enabledDays");
        }
        let (length, labels) = match &timetable.rotation {
            Rotation::None => (0, &None),
            Rotation::WeekCycle { cycle } => {
                if !(2..=6).contains(&cycle.length) {
                    self.wrong(Severity::Error, me, "rotation", cycle.length);
                }
                if let crate::model::WeekCycleAnchor::ReferenceWeek { cycle_week, .. } =
                    &cycle.anchor
                    && !(1..=cycle.length.max(1)).contains(cycle_week)
                {
                    self.wrong(Severity::Error, me, "rotation.anchor", cycle_week);
                }
                (cycle.length, &cycle.labels)
            }
            Rotation::DayCycle { cycle } => {
                if !(2..=10).contains(&cycle.length) {
                    self.wrong(Severity::Error, me, "rotation", cycle.length);
                }
                if !(1..=cycle.length.max(1)).contains(&cycle.anchor_index) {
                    self.wrong(
                        Severity::Error,
                        me,
                        "rotation.anchorIndex",
                        cycle.anchor_index,
                    );
                }
                if cycle.school_days.is_empty() {
                    self.error(IssueCode::InvalidValue, me, "rotation.schoolDays");
                } else if !timetable.enabled_days.is_empty() {
                    let (school, shown) = (&cycle.school_days, &timetable.enabled_days);
                    self.mismatch(me, "rotation.schoolDays", &(school - shown));
                    self.mismatch(me, "enabledDays", &(shown - school));
                }
                (cycle.length, &cycle.labels)
            }
        };
        if let Some(labels) = labels
            && i64::try_from(labels.len()) != Ok(length)
        {
            self.wrong(Severity::Warning, me, "rotation.labels", labels.len());
        }
        match &timetable.time_structure {
            TimeStructure::BellSchedule {
                default_id,
                per_weekday,
            } => {
                for id in std::iter::once(default_id).chain(per_weekday.values()) {
                    let target = self.bell_schedules.get(id).copied();
                    let own = target.map(|schedule| (timetable.id, schedule.timetable_id));
                    self.refer(me, "timeStructure", *id, target, Severity::Error, own);
                }
            }
            TimeStructure::FreeForm {
                default_duration_minutes: minutes,
            } => {
                if !(1..24 * 60).contains(minutes) {
                    self.wrong(Severity::Error, me, "timeStructure", minutes);
                }
            }
        }
    }

    fn mismatch(&mut self, owner: Owner, field: &'static str, days: &BTreeSet<Weekday>) {
        for day in days {
            let issue = self.warn(IssueCode::SchoolDaysMismatch, owner, field);
            issue.value = Some(day.iso().to_string());
        }
    }

    fn check_bell_schedule(&mut self, schedule: &BellSchedule) {
        let me = owner(schedule);
        self.timetable(me, schedule.timetable_id);
        let mut valid = Vec::new();
        for period in &schedule.periods {
            if period.end > period.start {
                valid.push(period);
            } else {
                self.error(IssueCode::InvalidTimeRange, me, "periods").child =
                    Some(period.id.uuid());
            }
        }
        valid.sort_by_key(|period| (period.start, period.id));
        for (index, first) in valid.iter().enumerate() {
            let later = valid[index + 1..].iter();
            for second in later.take_while(|second| second.start < first.end) {
                let issue = self.warn(IssueCode::OverlappingPeriods, me, "periods");
                issue.child = Some(second.id.uuid());
                issue.related = Some(first.id.uuid());
            }
        }
    }

    fn check_lesson(&mut self, lesson: &Lesson) {
        let me = owner(lesson);
        self.timetable(me, lesson.timetable_id);
        self.subject(
            me,
            "subjectID",
            lesson.subject_id,
            Some(lesson.timetable_id),
        );
        if let Some(timetable) = self.timetables.get(&lesson.timetable_id).copied() {
            self.check_day_key(me, "occurrence", &lesson.occurrence.day, timetable);
            if let DayKey::Weekday { weekday } = &lesson.occurrence.day
                && !timetable.enabled_days.contains(weekday)
            {
                self.wrong(Severity::Warning, me, "occurrence", weekday.iso());
            }
            if let Some(weeks) = &lesson.occurrence.cycle_weeks {
                let field = "occurrence.cycleWeeks";
                let length = match &timetable.rotation {
                    Rotation::WeekCycle { cycle } => Some(cycle.length.max(1)),
                    _ => None,
                };
                if length.is_none() || weeks.is_empty() {
                    self.warn(IssueCode::InvalidValue, me, field);
                }
                for week in weeks {
                    if length.is_some_and(|length| !(1..=length).contains(week)) {
                        let issue = self.error(IssueCode::CycleWeekOutOfRange, me, field);
                        issue.value = Some(week.to_string());
                    }
                }
            }
        }
        self.check_slot(me, "slot", &lesson.slot, lesson.timetable_id);
        match &lesson.validity {
            LessonValidity::Always => {}
            LessonValidity::Terms { term_ids } => {
                if term_ids.is_empty() {
                    self.warn(IssueCode::InvalidValue, me, "validity");
                }
                for id in term_ids {
                    let target = self.terms.get(id).copied();
                    let own = target.map(|term| (lesson.timetable_id, term.timetable_id));
                    self.refer(me, "validity", *id, target, Severity::Error, own);
                }
            }
            LessonValidity::Range { range } => {
                if range.is_empty() {
                    self.error(IssueCode::InvalidDateRange, me, "validity");
                }
            }
            LessonValidity::Unknown(json) => {
                let kind = json.get("kind").and_then(Json::as_str).map(str::to_owned);
                self.warn(IssueCode::UnknownValue, me, "validity").value = kind;
            }
        }
    }

    fn check_day_key(
        &mut self,
        owner: Owner,
        field: &'static str,
        day: &DayKey,
        timetable: &Timetable,
    ) {
        match (day, &timetable.rotation) {
            (DayKey::Weekday { .. }, Rotation::DayCycle { .. }) => {
                self.wrong(Severity::Error, owner, field, "weekday");
            }
            (DayKey::Weekday { .. }, _) => {}
            (DayKey::CycleDay { index }, Rotation::DayCycle { cycle })
                if (1..=cycle.length.max(1)).contains(index) => {}
            (DayKey::CycleDay { index }, _) => self.wrong(Severity::Error, owner, field, index),
        }
    }

    fn check_slot(
        &mut self,
        owner: Owner,
        field: &'static str,
        slot: &LessonSlot,
        timetable: Id<Timetable>,
    ) {
        let (period_id, span) = match slot {
            LessonSlot::Time { start, end } => {
                if end <= start {
                    self.error(IssueCode::InvalidTimeRange, owner, field);
                }
                return;
            }
            LessonSlot::Period { period_id, span } => (*period_id, *span),
        };
        if span < 1 {
            self.wrong(Severity::Error, owner, field, span);
        }
        let Some(timetable) = self.timetables.get(&timetable) else {
            return;
        };
        let TimeStructure::BellSchedule { default_id, .. } = &timetable.time_structure else {
            return self.wrong(Severity::Warning, owner, field, "freeForm");
        };
        if !self.periods.contains(&(timetable.id, period_id)) {
            self.error(IssueCode::DanglingReference, owner, field)
                .related = Some(period_id.uuid());
            return;
        }
        let Some(bells) = self.bells.get(default_id) else {
            return;
        };
        let Some((kind, position)) = bells.periods.get(&period_id) else {
            return;
        };
        if *kind != PeriodKind::Lesson {
            let kind = kind.as_str().to_owned();
            return self.wrong(Severity::Warning, owner, field, kind);
        }
        let following = bells.lesson_count - position;
        if span >= 1 && usize::try_from(span).is_ok_and(|span| span > following) {
            self.wrong(Severity::Warning, owner, field, span);
        }
    }

    fn check_break(&mut self, item: &CalendarBreak) {
        if let Some(id) = item.timetable_id {
            self.timetable(owner(item), id);
        }
        if item.range.is_empty() {
            self.error(IssueCode::InvalidDateRange, owner(item), "range");
        }
    }

    fn check_override(&mut self, item: &ScheduleOverride) {
        let me = owner(item);
        let timetable_id = item.timetable_id;
        self.timetable(me, timetable_id);
        match &item.change {
            OverrideChange::CancelLesson { lesson_id } => {
                self.lesson(me, "change", *lesson_id, Some(timetable_id));
            }
            OverrideChange::ModifyLesson { lesson_id, patch } => {
                self.lesson(me, "change", *lesson_id, Some(timetable_id));
                if let Some(id) = patch.subject_id {
                    self.subject(me, "change.patch.subjectID", id, Some(timetable_id));
                }
                if let Some(slot) = &patch.slot {
                    self.check_slot(me, "change.patch.slot", slot, timetable_id);
                }
            }
            OverrideChange::AddLesson { lesson } => {
                let field = "change.lesson.subjectID";
                self.subject(me, field, lesson.subject_id, Some(timetable_id));
                self.check_slot(me, "change.lesson.slot", &lesson.slot, timetable_id);
            }
            OverrideChange::UseBellSchedule { bell_schedule_id } => {
                let target = self.bell_schedules.get(bell_schedule_id).copied();
                let own = target.map(|schedule| (timetable_id, schedule.timetable_id));
                let missing = Severity::Error;
                self.refer(me, "change", *bell_schedule_id, target, missing, own);
            }
            OverrideChange::FollowDay { day, cycle_week } => {
                let Some(timetable) = self.timetables.get(&timetable_id).copied() else {
                    return;
                };
                self.check_day_key(me, "change.day", day, timetable);
                match (&timetable.rotation, cycle_week) {
                    (_, None) => {}
                    (Rotation::WeekCycle { cycle }, Some(week)) => {
                        if !(1..=cycle.length.max(1)).contains(week) {
                            let code = IssueCode::CycleWeekOutOfRange;
                            self.error(code, me, "change.cycleWeek").value = Some(week.to_string());
                        }
                    }
                    (_, Some(week)) => {
                        self.wrong(Severity::Warning, me, "change.cycleWeek", week);
                    }
                }
            }
            OverrideChange::CancelDay { .. } | OverrideChange::Unknown(_) => {}
        }
    }

    fn check_task(&mut self, task: &TaskItem) {
        let me = owner(task);
        if let Some(id) = task.subject_id {
            self.subject(me, "subjectID", id, None);
        }
        if let Some(id) = task.timetable_id {
            self.timetable(me, id);
        }
        if let Some(link) = &task.linked_lesson {
            self.lesson(me, "linkedLesson", link.lesson_id, None);
        }
        if let Some(id) = task.exam_id {
            self.exam(me, id);
        }
        if let Some(minutes) = task.duration_minutes
            && !(5..=600).contains(&minutes)
        {
            self.wrong(Severity::Error, me, "durationMinutes", minutes);
        }
        if let Some(rule) = &task.repeat_rule
            && rule.interval < 1
        {
            self.wrong(Severity::Error, me, "repeatRule", rule.interval);
        }
        self.check_choices(me, task.reminder_override.as_ref());
    }

    fn check_exam(&mut self, exam: &Exam) {
        let me = owner(exam);
        if let Some(id) = exam.subject_id {
            self.subject(me, "subjectID", id, None);
        }
        if let Some(id) = exam.timetable_id {
            self.timetable(me, id);
        }
        if let (Some(start), Some(end)) = (exam.start, exam.end)
            && end <= start
        {
            self.error(IssueCode::InvalidTimeRange, me, "end");
        }
        self.check_choices(me, exam.reminder_override.as_ref());
    }

    fn check_rule(&mut self, rule: &ReminderRule) {
        let me = owner(rule);
        if rule.offsets.is_empty() {
            self.warn(IssueCode::InvalidValue, me, "offsets");
        }
        self.check_offsets(me, "offsets", &rule.offsets);
        if let Some(follow_up) = &rule.follow_up {
            self.check_follow_up(me, "followUp", follow_up);
        }
        let quiet = rule.quiet_hours.as_ref();
        if quiet.is_some_and(|quiet| quiet.start == quiet.end) {
            self.warn(IssueCode::InvalidTimeRange, me, "quietHours");
        }
        if rule.origin == RuleOrigin::Preset && rule.tier == DeliveryTier::Alarm {
            self.wrong(Severity::Warning, me, "tier", rule.tier.as_str());
        }
    }

    fn check_choices(&mut self, owner: Owner, choices: Option<&ReminderOverride>) {
        let Some(choices) = choices else { return };
        if let Some(offsets) = &choices.offsets {
            self.check_offsets(owner, "reminderOverride.offsets", offsets);
        }
        if let FollowUpOverride::Custom { follow_up } = &choices.follow_up {
            self.check_follow_up(owner, "reminderOverride.followUp", follow_up);
        }
    }

    fn check_follow_up(&mut self, owner: Owner, field: &'static str, follow_up: &FollowUp) {
        if let FollowUp::AfterMinutes { minutes } = follow_up
            && *minutes <= 0
        {
            self.wrong(Severity::Error, owner, field, minutes);
        }
    }

    fn check_offsets(&mut self, owner: Owner, field: &'static str, offsets: &[ReminderOffset]) {
        for offset in offsets {
            match offset {
                ReminderOffset::MinutesBefore { minutes: number }
                | ReminderOffset::DaysBefore { days: number, .. }
                    if *number < 0 =>
                {
                    self.wrong(Severity::Error, owner, field, number);
                }
                _ => {}
            }
        }
    }

    /// Records outlive their lesson and subject, so a deleted one is no problem.
    fn check_absence(&mut self, absence: &Absence) {
        let me = owner(absence);
        self.timetable(me, absence.timetable_id);
        let lesson = self.lessons.get(&absence.lesson_id);
        let lesson = lesson.map(|lesson| lesson.timetable_id);
        let subject = self.subjects.get(&absence.subject_id);
        let subject = subject.map(|subject| subject.timetable_id);
        let references = [
            ("lessonID", absence.lesson_id.uuid(), lesson),
            ("subjectID", absence.subject_id.uuid(), subject),
        ];
        for (field, id, timetable) in references {
            let code = match timetable {
                None => IssueCode::DanglingReference,
                Some(other) if other != absence.timetable_id => IssueCode::CrossTimetableReference,
                Some(_) => continue,
            };
            self.warn(code, me, field).related = Some(id);
        }
        if absence.id != absence_id(absence.lesson_id, absence.date) {
            self.error(IssueCode::InvalidValue, me, "id");
        }
    }

    fn check_grade(&mut self, grade: &Grade) {
        let me = owner(grade);
        self.timetable(me, grade.timetable_id);
        let subject = self.subjects.get(&grade.subject_id).copied();
        let own = subject.map(|subject| (grade.timetable_id, subject.timetable_id));
        let missing = Severity::Warning;
        self.refer(me, "subjectID", grade.subject_id, subject, missing, own);
        if let Some(id) = grade.exam_id {
            self.exam(me, id);
        }
        if !(0..=100_000).contains(&grade.value_hundredths) {
            self.wrong(
                Severity::Error,
                me,
                "valueHundredths",
                grade.value_hundredths,
            );
        }
        if !(1..=10_000).contains(&grade.weight_hundredths) {
            self.wrong(
                Severity::Error,
                me,
                "weightHundredths",
                grade.weight_hundredths,
            );
        }
    }
}

/// How often lessons and day changes of a timetable name each period.
pub(super) fn period_usage(
    database: &Database,
    timetable_id: Id<Timetable>,
) -> BTreeMap<Id<Period>, usize> {
    let lessons = live(&database.lessons).filter(|item| item.timetable_id == timetable_id);
    let changes = live(&database.overrides).filter(|item| item.timetable_id == timetable_id);
    let of_changes = changes.filter_map(|item| match &item.change {
        OverrideChange::AddLesson { lesson } => Some(&lesson.slot),
        OverrideChange::ModifyLesson { patch, .. } => patch.slot.as_ref(),
        _ => None,
    });
    let mut usage = BTreeMap::new();
    for slot in lessons.map(|lesson| &lesson.slot).chain(of_changes) {
        if let LessonSlot::Period { period_id, .. } = slot {
            *usage.entry(*period_id).or_insert(0) += 1;
        }
    }
    usage
}
