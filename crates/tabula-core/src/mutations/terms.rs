// SPDX-License-Identifier: MIT OR Apache-2.0
//! Terms, holidays and exam periods of a timetable, edited as one form.

use super::{EditError, Editing, Problem, clean, no_meta, take_changes};
use crate::model::{
    BreakKind, CalendarBreak, Database, Entity, Id, Lesson, LessonValidity, LocalDateRange, Record,
    Term, Timetable,
};

#[derive(Clone, Debug, PartialEq)]
pub struct TermForm {
    pub id: Id<Term>,
    pub name: String,
    pub range: LocalDateRange,
}

/// Holidays, or an exam period.
#[derive(Clone, Debug, PartialEq)]
pub struct BreakForm {
    pub id: Id<CalendarBreak>,
    pub name: String,
    pub range: LocalDateRange,
    pub kind: BreakKind,
}

/// All terms and breaks of a timetable. Keep the form as it was opened for [`save_terms`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TermsForm {
    pub terms: Vec<TermForm>,
    pub breaks: Vec<BreakForm>,
}

impl TermsForm {
    /// Without the breaks of all timetables, which only a backup can bring.
    pub fn of(database: &Database, timetable: Id<Timetable>) -> Self {
        let terms = database.terms.iter();
        let terms = terms.filter(|term| !term.is_deleted() && term.timetable_id == timetable);
        let mut terms: Vec<_> = terms
            .map(|term| TermForm {
                id: term.id,
                name: term.name.clone(),
                range: term.range.clone(),
            })
            .collect();
        terms.sort_by_key(|term| (term.range.start, term.id));
        let breaks = database.breaks.iter();
        let breaks =
            breaks.filter(|item| !item.is_deleted() && item.timetable_id == Some(timetable));
        let mut breaks: Vec<_> = breaks
            .map(|item| BreakForm {
                id: item.id,
                name: item.name.clone(),
                range: item.range.clone(),
                kind: item.kind.clone(),
            })
            .collect();
        breaks.sort_by_key(|item| (item.range.start, item.id));
        TermsForm { terms, breaks }
    }
}

/// Saves the form: what is new in it is created, what is missing is deleted. A term that lessons are limited to cannot be
/// deleted, because they would silently disappear.
pub fn save_terms(
    edit: &mut Editing,
    timetable_id: Id<Timetable>,
    opened: &TermsForm,
    form: &TermsForm,
) -> Result<(), EditError> {
    edit.whole(|edit| {
    edit.get(timetable_id)?;
    let terms = form.terms.iter();
    let terms = terms.map(|item| (item.id.uuid(), &item.name, &item.range));
    let breaks = form.breaks.iter();
    let breaks = breaks.map(|item| (item.id.uuid(), &item.name, &item.range));
    let mut problems = Vec::new();
    for (id, name, range) in terms.chain(breaks) {
        if clean(name).is_none() {
            problems.push((id, Problem::NameMissing));
        }
        if range.is_empty() {
            problems.push((id, Problem::RangeEmpty));
        }
    }
    if !problems.is_empty() {
        return Err(EditError::InvalidItems(problems));
    }

    for item in &form.terms {
        let before = opened.terms.iter().find(|other| other.id == item.id);
        // Another device may have deleted what the user did not touch.
        if before == Some(item) {
            continue;
        }
        let new = Term {
            id: item.id,
            meta: no_meta(),
            timetable_id,
            name: String::new(),
            range: item.range.clone(),
            extra: Default::default(),
        };
        let mut term = edit.target(item.id, before.is_none(), new)?;
        take_changes!(item, before => term {
            name: clean(&item.name).unwrap_or_default(),
            range: item.range.clone(),
        });
        edit.put(&term)?;
    }
    for item in &form.breaks {
        let before = opened.breaks.iter().find(|other| other.id == item.id);
        if before == Some(item) {
            continue;
        }
        let new = CalendarBreak {
            id: item.id,
            meta: no_meta(),
            timetable_id: Some(timetable_id),
            name: String::new(),
            range: item.range.clone(),
            kind: item.kind.clone(),
            extra: Default::default(),
        };
        let mut stored = edit.target(item.id, before.is_none(), new)?;
        take_changes!(item, before => stored {
            name: clean(&item.name).unwrap_or_default(),
            range: item.range.clone(),
            kind: item.kind.clone(),
        });
        edit.put(&stored)?;
    }

    let terms = opened.terms.iter().map(|item| item.id);
    let kept = |id: &Id<Term>| form.terms.iter().any(|item| item.id == *id);
    let mut removed: Vec<_> = terms.filter(|id| !kept(id)).collect();
    removed.sort();
    for id in removed {
        if edit.get(id).is_err() {
            continue;
        }
        let is_limited = |lesson: &Lesson| {
            lesson.timetable_id == timetable_id
                && matches!(&lesson.validity, LessonValidity::Terms { term_ids } if term_ids.contains(&id))
        };
        let count = edit.live(is_limited).len();
        if count > 0 {
            let (entity, id) = (Term::TYPE, id.uuid());
            return Err(EditError::InUse { entity, id, count });
        }
        edit.delete(id)?;
    }
    let breaks = opened.breaks.iter().map(|item| item.id);
    let kept = |id: &Id<CalendarBreak>| form.breaks.iter().any(|item| item.id == *id);
    let mut removed: Vec<_> = breaks.filter(|id| !kept(id)).collect();
    removed.sort();
    for id in removed {
        edit.delete(id)?;
    }
    Ok(())
    })
}
