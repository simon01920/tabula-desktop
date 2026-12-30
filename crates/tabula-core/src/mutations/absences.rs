// SPDX-License-Identifier: MIT OR Apache-2.0
//! Marking missed lessons, and what is allowed.

use std::collections::{BTreeMap, BTreeSet};

use super::{EditError, Editing, Problem, no_meta};
use crate::absences::AbsenceSettings;
use crate::model::{
    Absence, AbsenceMode, AbsencePeriod, AppSettings, Id, Lesson, LessonType, LocalDate,
    OccurrenceId, Record, Subject, absence_id,
};
use crate::schedule::Resolver;

/// Marks a recurring lesson of a date as missed. It must have started and must not be cancelled. Marking twice changes
/// nothing; marking again after [`clear_absence`] restores the record, so that two devices share one.
pub fn mark_absence(
    edit: &mut Editing,
    lesson_id: Id<Lesson>,
    date: LocalDate,
) -> Result<(), EditError> {
    if !marks(edit, lesson_id, date).is_empty() {
        return Ok(());
    }
    let lesson = edit.get(lesson_id)?;
    let resolver = Resolver::new(&edit.database, lesson.timetable_id, edit.calendar);
    let day = resolver
        .ok_or(EditError::not_found(lesson.timetable_id))?
        .day(date);
    let id = OccurrenceId::Lesson { lesson_id, date };
    let Some(occurrence) = day.lessons.iter().find(|item| item.id == id) else {
        return Err(EditError::invalid(Problem::NotScheduled));
    };
    if occurrence.is_cancelled() {
        return Err(EditError::invalid(Problem::LessonCancelled));
    }
    if occurrence.start > edit.now {
        return Err(EditError::invalid(Problem::NotStarted));
    }
    edit.put(&Absence {
        id: absence_id(lesson_id, date),
        meta: no_meta(),
        timetable_id: lesson.timetable_id,
        lesson_id,
        date,
        subject_id: lesson.subject_id,
        lesson_type: lesson.lesson_type,
        extra: Default::default(),
    })
}

/// Takes the mark away. Always possible, also when the lesson is cancelled or gone.
pub fn clear_absence(
    edit: &mut Editing,
    lesson_id: Id<Lesson>,
    date: LocalDate,
) -> Result<(), EditError> {
    edit.whole(|edit| {
        for id in marks(edit, lesson_id, date) {
            edit.delete(id)?;
        }
        Ok(())
    })
}

fn marks(edit: &Editing, lesson_id: Id<Lesson>, date: LocalDate) -> Vec<Id<Absence>> {
    let absences = edit.database.absences.iter();
    let mut ids: Vec<_> = absences
        .filter(|item| !item.is_deleted() && item.lesson_id == lesson_id && item.date == date)
        .map(|item| item.id)
        .collect();
    ids.sort();
    ids
}

/// All settings of absences, as the form shows them.
#[derive(Clone, Debug, PartialEq)]
pub struct AbsenceSettingsForm {
    pub is_enabled: bool,
    pub mode: AbsenceMode,
    /// `None` = no limit.
    pub default_allowance: Option<i64>,
    pub period: AbsencePeriod,
    /// By lesson type; the empty key is "no type".
    pub type_allowances: BTreeMap<String, i64>,
    pub untracked_types: BTreeSet<String>,
}

impl AbsenceSettingsForm {
    pub fn of(settings: &AppSettings) -> Self {
        let own = AbsenceSettings::of(settings);
        let allowances = settings.absence_type_allowances.clone();
        let untracked = settings.absence_untracked_types.iter().flatten();
        // A mode of a newer version stays when the user does not change it.
        let is_own = settings.absence_settings_customized == Some(true);
        let mode = settings.absence_mode.clone().filter(|_| is_own);
        AbsenceSettingsForm {
            is_enabled: own.is_enabled,
            mode: mode.unwrap_or(own.mode),
            default_allowance: own.default_allowance,
            period: own.period,
            type_allowances: allowances.unwrap_or_default(),
            untracked_types: untracked.cloned().collect(),
        }
    }
}

/// Saves the settings as the user's own choice, all of them: from then on the school type does not decide any more.
/// Turning the tracking off keeps the records.
pub fn save_absence_settings(
    edit: &mut Editing,
    opened: &AbsenceSettingsForm,
    form: &AbsenceSettingsForm,
) -> Result<(), EditError> {
    edit.settings(|settings| {
        let stored = AbsenceSettingsForm::of(settings);
        let mut new = form.clone();
        // What the user did not change stays as it is by now.
        if opened.is_enabled == form.is_enabled {
            new.is_enabled = stored.is_enabled;
        }
        if opened.mode == form.mode {
            new.mode = stored.mode;
        }
        if opened.default_allowance == form.default_allowance {
            new.default_allowance = stored.default_allowance;
        }
        if opened.period == form.period {
            new.period = stored.period;
        }
        if opened.type_allowances == form.type_allowances {
            new.type_allowances = stored.type_allowances;
        }
        if opened.untracked_types == form.untracked_types {
            new.untracked_types = stored.untracked_types;
        }
        let types: Vec<String> = new.untracked_types.into_iter().collect();
        settings.absence_settings_customized = Some(true);
        settings.absence_tracking_enabled = Some(new.is_enabled);
        settings.absence_mode = Some(new.mode);
        settings.absence_default_allowance = new.default_allowance;
        settings.absence_period = Some(new.period);
        settings.absence_type_allowances =
            Some(new.type_allowances).filter(|allowances| !allowances.is_empty());
        settings.absence_untracked_types = Some(types).filter(|types| !types.is_empty());
    })
}

/// Sets how many lessons of this type a student may miss in this subject; `None` = as the settings say.
pub fn set_subject_allowance(
    edit: &mut Editing,
    id: Id<Subject>,
    lesson_type: Option<&LessonType>,
    allowance: Option<i64>,
) -> Result<(), EditError> {
    let mut subject = edit.get(id)?;
    let mut allowances = subject.absence_allowances.unwrap_or_default();
    let name = lesson_type.map_or("", LessonType::as_str).to_owned();
    match allowance {
        Some(allowance) => allowances.insert(name, allowance),
        None => allowances.remove(&name),
    };
    subject.absence_allowances = Some(allowances).filter(|allowances| !allowances.is_empty());
    edit.put(&subject)
}
