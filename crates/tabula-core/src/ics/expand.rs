// SPDX-License-Identifier: MIT OR Apache-2.0
//! From the events of a file to lessons on their dates, in the time of the timetable.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use super::read::{Event, File, Value, pair_at};
use super::singles::{Choice, Single};
use super::{ImportError, MAX_OCCURRENCES, MAX_STEPS, Notice, Occurrence, Options, period};
use super::{vocabulary, windows};
use crate::calendar::Calendar;
use crate::model::{ExamKind, LessonType, LocalDate, LocalDateRange, LocalTime, Weekday};
use crate::text_fold::{characters, clean_line, is_blank};

/// The lessons of a file on their dates.
pub struct Found {
    pub occurrences: BTreeSet<Occurrence>,
    /// Lessons whose event names an exam: the kind that the first such event names, and on how many dates this event takes
    /// place. An exam at the time of a weekly lesson has 1, a weekly "Test Driven Development" 13.
    pub exam_kinds: BTreeMap<Occurrence, (ExamKind, usize)>,
    /// Days that name an exam and no time.
    pub exam_days: Vec<Single>,
    pub notices: Vec<Notice>,
}

/// The name and the kind of lesson of a title, where the caller knows better than the words of the title.
pub type Titles<'a> = BTreeMap<&'a str, (String, Option<LessonType>)>;

/// Works out every date in the period. `finds_exams`: look for the names of exams, for a student who then chooses.
pub fn expand<'a>(
    file: &'a File,
    options: &'a Options,
    titles: Titles<'a>,
    finds_exams: bool,
) -> Result<Found, ImportError> {
    let mut expansion = Expansion {
        file,
        options,
        period: period(options.today),
        utc: Calendar::new(|_| 0, Weekday::Monday),
        found: Found {
            occurrences: BTreeSet::new(),
            exam_kinds: BTreeMap::new(),
            exam_days: Vec::new(),
            notices: Vec::new(),
        },
        all_day: 0,
        over_midnight: 0,
        unreadable: 0,
        unsupported: 0,
        has_unknown_zone: false,
        is_cut: false,
        converted_zone: None,
        steps: 0,
        zones: BTreeMap::new(),
        titles,
        finds_exams,
    };
    expansion.run()?;
    Ok(expansion.finish())
}

struct Expansion<'a> {
    file: &'a File,
    options: &'a Options<'a>,
    period: LocalDateRange,
    utc: Calendar,
    found: Found,
    all_day: usize,
    over_midnight: usize,
    unreadable: usize,
    unsupported: usize,
    has_unknown_zone: bool,
    is_cut: bool,
    converted_zone: Option<String>,
    steps: usize,
    zones: BTreeMap<&'a str, Option<(Calendar, String)>>,
    titles: Titles<'a>,
    finds_exams: bool,
}

impl<'a> Expansion<'a> {
    fn finish(self) -> Found {
        let mut notices = Vec::new();
        if self.is_cut {
            notices.push(Notice::OnlyPeriod(self.period));
        }
        if self.has_unknown_zone {
            notices.push(Notice::UnknownTimeZone);
        }
        notices.extend(self.converted_zone.map(Notice::ConvertedTimeZone));
        for (count, notice) in [
            (
                self.unsupported,
                Notice::UnsupportedRepeat as fn(usize) -> Notice,
            ),
            (self.all_day, Notice::AllDay),
            (self.over_midnight, Notice::OverMidnight),
            (self.unreadable, Notice::Unreadable),
        ] {
            notices.extend((count > 0).then(|| notice(count)));
        }
        Found {
            notices,
            ..self.found
        }
    }

    fn run(&mut self) -> Result<(), ImportError> {
        let events = &self.file.events;
        // An event that replaces one date of a series takes its place. Of several for one date the newest counts.
        let mut replaced: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
        let mut newest: BTreeMap<(&str, &Value), usize> = BTreeMap::new();
        for (index, event) in events.iter().enumerate() {
            let Some(value) = &event.replaces else {
                continue;
            };
            let other = newest.get(&(&*event.uid, value));
            if other.is_none() {
                replaced.entry(&event.uid).or_default().push(value);
            }
            if other.is_none_or(|other| events[*other].sequence <= event.sequence) {
                newest.insert((&event.uid, value), index);
            }
        }
        for (index, event) in events.iter().enumerate() {
            let replaced = match &event.replaces {
                Some(value) if newest.get(&(&*event.uid, value)) != Some(&index) => continue,
                Some(_) => None,
                None => replaced.get(&*event.uid),
            };
            if !event.is_cancelled {
                self.add(event, replaced.map_or(&[], Vec::as_slice))?;
            }
        }
        Ok(())
    }

    fn count_steps(&mut self, count: usize) -> Result<(), ImportError> {
        self.steps += count;
        let fits = self.steps <= MAX_STEPS;
        fits.then_some(()).ok_or(ImportError::TooLarge)
    }

    fn add(&mut self, event: &'a Event, replaced: &[&'a Value]) -> Result<(), ImportError> {
        let Some(start) = &event.start else {
            self.unreadable += 1;
            return Ok(());
        };
        let exam = [&event.summary, &event.categories];
        let exam = exam.into_iter().filter(|_| self.finds_exams);
        let exam = exam
            .map(|text| vocabulary::exam_kind(text))
            .find_map(|kind| kind);
        let (date, time, zone) = match start {
            Value::Day(day) => {
                let single = exam.and_then(|kind| self.exam_day(event, *day, kind));
                match single {
                    Some(single) => self.found.exam_days.push(single),
                    None => self.all_day += 1,
                }
                return Ok(());
            }
            Value::Utc(date, time) => (*date, *time, self.utc.clone()),
            Value::Local(date, time, None) => (*date, *time, self.options.calendar.clone()),
            Value::Local(date, time, Some(zone)) => (*date, *time, self.zone(zone)),
        };
        let (subject, lesson_type) = self.title(&event.summary);
        let first = zone.instant(date, time);
        let length = self.length(first, event.end.as_ref(), event.duration, &zone);
        let Some(length) = length.filter(|length| *length > 0 && !subject.is_empty()) else {
            self.unreadable += 1;
            return Ok(());
        };
        if let Value::Local(_, _, Some(name)) = start
            && self.converted_zone.is_none()
            && zone.offset(first) != self.options.calendar.offset(first)
        {
            let known = self.zones.get(&**name).and_then(Option::as_ref);
            self.converted_zone = known.map(|(_, id)| id.clone());
        }

        // Each exclusion and replacement is work too: thousands of events may share one UID.
        self.count_steps(event.excluded.len() + replaced.len() + 1)?;
        // One without a zone means the zone of the event, one without a time the whole day.
        let (mut excluded, mut excluded_days) = (HashSet::new(), HashSet::new());
        for value in event.excluded.iter().chain(replaced.iter().copied()) {
            match value {
                Value::Day(day) => excluded_days.insert(*day),
                _ => self
                    .instant(value, &zone)
                    .is_some_and(|at| excluded.insert(at)),
            };
        }

        let rule = match &event.rules[..] {
            [rule] if !event.has_unsupported => Rule::read(rule, date),
            _ => None,
        };
        if event.has_unsupported || !event.rules.is_empty() && rule.is_none() {
            self.unsupported += 1;
        }
        let dates = match rule {
            Some(rule) => self.dates(&rule, date, time, &zone)?,
            None => vec![date],
        };
        let dates = dates
            .into_iter()
            .filter(|date| !excluded_days.contains(date));
        let mut instances: Vec<_> = dates
            .map(|date| (zone.instant(date, time), length))
            .collect();
        for (start, end, duration) in &event.extra {
            if let Some(at) = self.instant(start, &zone) {
                let own = self.length(at, end.as_ref(), *duration, &zone);
                instances.push((at, own.unwrap_or(length)));
            }
        }

        let room = Some(clean_line(&event.location)).filter(|room| !room.is_empty());
        let mut crosses_midnight = false;
        let mut produced = BTreeSet::new();
        for (at, length) in instances {
            if excluded.contains(&at) {
                continue;
            }
            let (date, start) = self.options.calendar.local(at);
            let (last, end) = self.options.calendar.local(at.saturating_add(length));
            if !self.period.contains(date) {
                self.is_cut = true;
                continue;
            }
            if date != last || start >= end {
                crosses_midnight = true;
                continue;
            }
            let occurrence = Occurrence {
                date,
                start,
                end,
                subject: subject.clone(),
                lesson_type: lesson_type.clone(),
                room: room.clone(),
            };
            if exam.is_some() {
                produced.insert(occurrence.clone());
            }
            self.found.occurrences.insert(occurrence);
            if self.found.occurrences.len() > MAX_OCCURRENCES {
                return Err(ImportError::TooLarge);
            }
        }
        if let Some(kind) = exam {
            let dates = produced.len();
            for occurrence in produced {
                let kinds = &mut self.found.exam_kinds;
                kinds
                    .entry(occurrence)
                    .or_insert_with(|| (kind.clone(), dates));
            }
        }
        self.over_midnight += usize::from(crosses_midnight);
        Ok(())
    }

    /// An event without a time that is offered as an exam: one day, no repetition, with a name, in the period.
    fn exam_day(&mut self, event: &'a Event, day: LocalDate, kind: ExamKind) -> Option<Single> {
        let is_one_day = match &event.end {
            None => event.duration.is_none_or(|minutes| minutes == 1440),
            Some(Value::Day(end)) => *end == day.add_days(1),
            Some(_) => false,
        };
        let repeats = !event.rules.is_empty() || !event.extra.is_empty() || event.has_unsupported;
        let (title, lesson_type) = self.title(&event.summary);
        let is_offered = is_one_day && !repeats && !title.is_empty() && self.period.contains(day);
        is_offered.then(|| Single {
            date: day,
            start: None,
            end: None,
            title,
            lesson_type,
            room: Some(clean_line(&event.location)).filter(|room| !room.is_empty()),
            exam_kind: Some(kind),
            suggestion: Choice::Exam,
        })
    }

    /// Milliseconds. The same exact length counts for every date (§3.8.5.3).
    fn length(
        &mut self,
        start: i64,
        end: Option<&'a Value>,
        minutes: Option<i64>,
        zone: &Calendar,
    ) -> Option<i64> {
        let end = end.and_then(|end| self.instant(end, zone));
        end.map(|end| end - start)
            .or_else(|| minutes.map(|minutes| minutes.saturating_mul(60_000)))
    }

    /// `zone` counts for a time without one of its own.
    fn instant(&mut self, value: &'a Value, zone: &Calendar) -> Option<i64> {
        match value {
            Value::Day(_) => None,
            Value::Utc(date, time) => Some(self.utc.instant(*date, *time)),
            Value::Local(date, time, None) => Some(zone.instant(*date, *time)),
            Value::Local(date, time, Some(name)) => Some(self.zone(name).instant(*date, *time)),
        }
    }

    /// The dates of a rule near the period, ascending. The start is always the first (§3.8.5.3).
    fn dates(
        &mut self,
        rule: &Rule,
        start: LocalDate,
        time: LocalTime,
        zone: &Calendar,
    ) -> Result<Vec<LocalDate>, ImportError> {
        // The zone of the file can be a day off.
        let (from, to) = (self.period.start.add_days(-1), self.period.end.add_days(1));
        let is_near = |date: LocalDate| from <= date && date <= to;
        let until = match &rule.until {
            Some(Value::Day(day)) => Some((Some(*day), i64::MAX)),
            Some(Value::Utc(date, time)) => Some((None, self.utc.instant(*date, *time))),
            Some(Value::Local(date, time, _)) => Some((None, zone.instant(*date, *time))),
            None => None,
        };
        let is_over = |date: LocalDate| {
            until.is_some_and(|(day, instant)| match day {
                Some(day) => date > day,
                None => date >= from && zone.instant(date, time) > instant,
            })
        };
        let mut result = Vec::from_iter(is_near(start).then_some(start));
        self.is_cut |= start < self.period.start;
        let offset = |day: Weekday| rule.week_start.days_until(day);
        let (offsets, mut base) = if rule.is_weekly {
            let mut offsets: Vec<_> = rule.days.iter().map(|day| offset(*day)).collect();
            offsets.sort_unstable();
            (offsets, start.add_days(-offset(start.weekday())))
        } else {
            (vec![0], start)
        };
        let mut count = 1;
        loop {
            for offset in &offsets {
                self.count_steps(1)?;
                let date = base.add_days(*offset);
                if date <= start || !rule.days.contains(&date.weekday()) {
                    continue;
                }
                if rule.count.is_some_and(|limit| count >= limit) || is_over(date) {
                    return Ok(result);
                }
                if date > to {
                    self.is_cut = true;
                    return Ok(result);
                }
                count += 1;
                if is_near(date) {
                    result.push(date);
                }
            }
            // A rule whose day never comes, every seventh day from a Monday but only on Tuesdays, ends here.
            if base > to {
                return Ok(result);
            }
            base = base.add_days(rule.interval * if rule.is_weekly { 7 } else { 1 });
        }
    }

    /// The zone of this name; that of the timetable, with a notice, when nobody knows it.
    fn zone(&mut self, name: &'a str) -> Calendar {
        let (file, options) = (self.file, self.options);
        let found = self.zones.entry(name).or_insert_with(|| {
            let place = file.zone_places.get(name).map(String::as_str);
            time_zone(name, options.zones)
                .or_else(|| time_zone(place.filter(|place| *place != name)?, options.zones))
        });
        match found {
            Some((calendar, _)) => calendar.clone(),
            None => {
                self.has_unknown_zone = true;
                options.calendar.clone()
            }
        }
    }

    fn title(&mut self, summary: &'a str) -> (String, Option<LessonType>) {
        let languages = self.options.languages;
        let title = || split_title(&clean_line(summary), languages);
        self.titles.entry(summary).or_insert_with(title).clone()
    }
}

/// A daily or weekly repetition (§3.3.10).
struct Rule {
    is_weekly: bool,
    interval: i64,
    count: Option<i64>,
    until: Option<Value>,
    days: BTreeSet<Weekday>,
    week_start: Weekday,
}

impl Rule {
    /// `None` for everything else, also for "the first Monday of a month".
    fn read(text: &str, start: LocalDate) -> Option<Rule> {
        let weekday = |name: &str| {
            let names = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"];
            Some(Weekday::ALL[names.iter().position(|known| *known == name)?])
        };
        let mut frequency = String::new();
        let mut rule = Rule {
            is_weekly: false,
            interval: 1,
            count: None,
            until: None,
            days: BTreeSet::new(),
            week_start: Weekday::Monday,
        };
        let text = text.to_uppercase();
        for part in text.split(';').filter(|part| !part.is_empty()) {
            let (name, value) = pair_at(part, '=')?;
            let value = value.trim_matches(is_blank);
            let number = || value.parse::<i64>().ok().filter(|number| *number > 0);
            match name.trim_matches(is_blank) {
                "FREQ" => frequency = value.to_owned(),
                "INTERVAL" => rule.interval = number().filter(|number| *number <= 1000)?,
                "COUNT" => rule.count = Some(number()?),
                "UNTIL" => rule.until = Some(Value::read(value, None)?),
                "WKST" => rule.week_start = weekday(value)?,
                "BYDAY" => {
                    for name in value.split(',').filter(|name| !name.is_empty()) {
                        rule.days.insert(weekday(name)?);
                    }
                }
                _ => return None,
            }
        }
        rule.is_weekly = match &*frequency {
            "WEEKLY" => true,
            "DAILY" => false,
            _ => return None,
        };
        if rule.days.is_empty() {
            rule.days = if rule.is_weekly {
                BTreeSet::from([start.weekday()])
            } else {
                BTreeSet::from(Weekday::ALL)
            };
        }
        Some(rule)
    }
}

/// Short names that are no IANA identifiers, as the mobile apps read them.
const ABBREVIATIONS: [(&str, &str); 6] = [
    ("EST", "America/Panama"),
    ("MST", "America/Phoenix"),
    ("HST", "Pacific/Honolulu"),
    ("PST", "America/Los_Angeles"),
    ("CST", "America/Chicago"),
    ("IST", "Asia/Kolkata"),
];

type Zones<'z> = &'z dyn Fn(&str) -> Option<Calendar>;

/// The zone that a name means, and the name to show.
fn time_zone(name: &str, zones: Zones) -> Option<(Calendar, String)> {
    let known = |name: &str| Some((zones(name)?, name.to_owned()));
    if let Some(name) = windows::identifier(name) {
        return known(name);
    }
    if let Some((_, place)) = ABBREVIATIONS.iter().find(|(short, _)| *short == name) {
        return Some((zones(place)?, name.to_owned()));
    }
    if let Some(found) = fixed_offset(name) {
        return Some(found);
    }
    // "/mozilla.org/20050126_1/America/Argentina/Ushuaia"
    let name: String = name.chars().take(200).collect();
    let parts: Vec<_> = name.split('/').filter(|part| !part.is_empty()).collect();
    [parts.len(), 3, 2].into_iter().find_map(|length| {
        let is_possible = (1..=parts.len().clamp(1, 3)).contains(&length);
        let first = parts.len().checked_sub(length).filter(|_| is_possible)?;
        known(&parts[first..].join("/"))
    })
}

/// "GMT+2", "UTC+01:00", "GMT-0330".
fn fixed_offset(name: &str) -> Option<(Calendar, String)> {
    let rest = ["GMT", "UTC"]
        .iter()
        .find_map(|zone| name.strip_prefix(zone))?;
    let sign = match rest.chars().next()? {
        '+' => 1,
        '-' => -1,
        _ => return None,
    };
    let digits = &rest[1..];
    let (hours, minutes) = match (digits.split_once(':'), digits.len()) {
        (Some(pair), 4..=5) => pair,
        (None, 1..=2) => (digits, "0"),
        (None, 3..=4) => digits.split_at_checked(digits.len() - 2)?,
        _ => return None,
    };
    let number = |text: &str| {
        let is_number = text.bytes().all(|byte| byte.is_ascii_digit());
        text.parse::<i32>().ok().filter(|_| is_number)
    };
    let (hours, minutes) = (number(hours)?, number(minutes)?);
    if hours > 18 || minutes > 59 {
        return None;
    }
    let seconds = sign * (hours * 3600 + minutes * 60);
    let id = format!("GMT{}{hours:02}{minutes:02}", &rest[..1]);
    Some((Calendar::new(move |_| seconds, Weekday::Monday), id))
}

/// Takes the kind of lesson out of a title: "Physics (Lecture)", "Lecture: Physics", "Fyzika - cvičenie", "VL Analysis",
/// "Physics Lab". A word that merely starts a name ("Labor Economics") stays.
fn split_title(title: &str, languages: &[&str]) -> (String, Option<LessonType>) {
    let kind = |text: &str, is_bracketed| {
        vocabulary::lesson_type(text.trim_matches(is_blank), is_bracketed, languages)
    };
    let without = |from: usize, to: usize, kind: LessonType| {
        let rest = [&title[..from], &title[to..]].concat();
        let words: Vec<_> = rest.split(' ').filter(|word| !word.is_empty()).collect();
        let rest = words.join(" ");
        let rest = rest.trim_matches(|character| " -–—:,;|/•·_".contains(character));
        let rest = if rest.is_empty() { title } else { rest };
        (rest.to_owned(), Some(kind))
    };

    let mut open = None;
    for (index, character) in title.char_indices() {
        match character {
            '(' | '[' => open = Some(index),
            ')' | ']' => {
                if let Some(from) = open.take()
                    && from + 1 < index
                    && let Some(found) = kind(&title[from + 1..index], true)
                {
                    return without(from, index + 1, found);
                }
            }
            _ => {}
        }
    }

    // Parts between separators; a hyphen separates only beside a space: "E-Lab" is one word.
    let mut start = 0;
    for (index, character) in title.char_indices() {
        let next = index + character.len_utf8();
        let is_beside_space = || title[..index].ends_with(' ') || title[next..].starts_with(' ');
        if ":,;|/•·_–—".contains(character) || character == '-' && is_beside_space() {
            if let Some(found) = kind(&title[start..index], false) {
                return without(start, next, found);
            }
            start = next;
        }
    }
    if start > 0
        && let Some(found) = kind(&title[start..], false)
    {
        return without(start, title.len(), found);
    }

    let words: Vec<_> = title.split(' ').filter(|word| !word.is_empty()).collect();
    if let [first, .., last] = words[..] {
        let is_upper = |character: &&str| character.chars().next().is_some_and(char::is_uppercase);
        let is_code = |word: &str| {
            let characters = characters(word);
            characters.len() <= 4 && characters.iter().all(is_upper)
        };
        // The title is trimmed, so these words are its ends.
        if (characters(last).len() > 2 || is_code(last))
            && let Some(found) = kind(last, false)
        {
            return without(title.len() - last.len(), title.len(), found);
        }
        if is_code(first)
            && let Some(found) = kind(first, false)
        {
            return without(0, first.len(), found);
        }
    }
    (title.to_owned(), kind(title, false))
}
