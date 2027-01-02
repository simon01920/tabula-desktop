// SPDX-License-Identifier: MIT OR Apache-2.0
//! The text of a calendar file: lines, components and the properties that an import needs.

use std::collections::BTreeMap;

use super::{ImportError, MAX_BYTES, MAX_LINES};
use crate::model::{LocalDate, LocalTime};
use crate::text_fold::is_blank;

/// Components nest at most this deep; a reminder of an event of a calendar is at 3.
const MAX_DEPTH: usize = 8;
const MAX_PROPERTY_NAME: usize = 40;

/// A date or a time, to the minute (RFC 5545 §3.3.4, §3.3.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Value {
    Day(LocalDate),
    /// With the zone that the property names; `None` = none.
    Local(LocalDate, LocalTime, Option<String>),
    /// In world time.
    Utc(LocalDate, LocalTime),
}

impl Value {
    pub fn read(text: &str, zone: Option<&str>) -> Option<Value> {
        let bytes = text.as_bytes();
        let number = |from: usize, to: usize| {
            bytes[from..to].iter().try_fold(0u16, |value, byte| {
                byte.is_ascii_digit()
                    .then(|| value * 10 + u16::from(byte - b'0'))
            })
        };
        if bytes.len() < 8 {
            return None;
        }
        let (month, day) = (number(4, 6)? as u8, number(6, 8)? as u8);
        let date = LocalDate::new(number(0, 4)?, month, day)?;
        if bytes.len() == 8 {
            return Some(Value::Day(date));
        }
        let is_utc = bytes.len() == 16 && bytes[15].eq_ignore_ascii_case(&b'Z');
        if !(bytes.len() == 15 || is_utc) || !bytes[8].eq_ignore_ascii_case(&b'T') {
            return None;
        }
        let (hour, minute, second) = (number(9, 11)?, number(11, 13)?, number(13, 15)?);
        if hour > 23 || minute > 59 || second > 60 {
            return None;
        }
        let time = LocalTime::from_minute_of_day(hour * 60 + minute)?;
        Some(if is_utc {
            Value::Utc(date, time)
        } else {
            Value::Local(date, time, zone.map(str::to_owned))
        })
    }
}

/// An event as it is written.
#[derive(Default)]
pub struct Event {
    pub uid: String,
    pub summary: String,
    pub location: String,
    /// As written, with commas.
    pub categories: String,
    pub is_cancelled: bool,
    pub sequence: i64,
    pub start: Option<Value>,
    pub end: Option<Value>,
    /// Minutes.
    pub duration: Option<i64>,
    pub rules: Vec<String>,
    /// Further dates; a period has an end or a duration of its own.
    pub extra: Vec<(Value, Option<Value>, Option<i64>)>,
    pub excluded: Vec<Value>,
    pub replaces: Option<Value>,
    /// EXRULE, or a change "for this and the following": not worked out.
    pub has_unsupported: bool,
}

/// What a calendar file says.
#[derive(Default)]
pub struct File {
    pub name: Option<String>,
    pub events: Vec<Event>,
    /// Name of a zone in the file, and the place that the file gives for it.
    pub zone_places: BTreeMap<String, String>,
}

#[derive(Default)]
struct Reader {
    file: File,
    open: Vec<String>,
    has_calendar: bool,
    event: Event,
    zone: String,
    place: String,
}

/// Reads untrusted bytes, without working out a repetition.
pub fn read(bytes: &[u8]) -> Result<File, ImportError> {
    if bytes.len() > MAX_BYTES {
        return Err(ImportError::TooLarge);
    }
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let mut reader = Reader::default();
    // Lines are joined as bytes (§3.1): a break may cut a character.
    let mut logical: Vec<u8> = Vec::new();
    let text = bytes.strip_suffix(b"\n").unwrap_or(bytes);
    for (index, line) in text.split(|byte| *byte == b'\n').enumerate() {
        if index >= MAX_LINES {
            return Err(ImportError::TooLarge);
        }
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        match line {
            [b' ' | b'\t', rest @ ..] => logical.extend_from_slice(rest),
            _ => {
                reader.line(&logical)?;
                logical.clear();
                logical.extend_from_slice(line);
            }
        }
    }
    reader.line(&logical)?;
    if !reader.has_calendar {
        return Err(ImportError::NotACalendar);
    }
    if !reader.open.is_empty() {
        return Err(ImportError::Damaged);
    }
    Ok(reader.file)
}

impl Reader {
    fn line(&mut self, line: &[u8]) -> Result<(), ImportError> {
        let end = line.iter().position(|byte| matches!(byte, b':' | b';'));
        let Some(end) = end.filter(|end| *end <= MAX_PROPERTY_NAME) else {
            return Ok(());
        };
        let name = String::from_utf8_lossy(&line[..end]).to_uppercase();
        let component = || {
            let (_, value) = split(&line[end..]);
            value.trim_matches(is_blank).to_uppercase()
        };
        match &*name {
            "BEGIN" => {
                let component = component();
                let inside = self.open.last().map(String::as_str);
                let is_event = component == "VEVENT";
                if self.open.len() >= MAX_DEPTH || is_event && inside != Some("VCALENDAR") {
                    return Err(ImportError::Damaged);
                }
                self.has_calendar |= component == "VCALENDAR";
                if is_event {
                    self.event = Event::default();
                }
                if component == "VTIMEZONE" {
                    self.zone.clear();
                    self.place.clear();
                }
                self.open.push(component);
            }
            "END" => {
                let open = self.open.pop().filter(|open| *open == component());
                match open.as_deref() {
                    Some("VEVENT") => self.file.events.push(std::mem::take(&mut self.event)),
                    Some("VTIMEZONE") if !self.place.is_empty() => {
                        let (zone, place) = (self.zone.clone(), self.place.clone());
                        self.file.zone_places.insert(zone, place);
                    }
                    Some(_) => {}
                    None if self.has_calendar => return Err(ImportError::Damaged),
                    None => return Err(ImportError::NotACalendar),
                }
            }
            _ => match (self.open.last().map(String::as_str), &*name) {
                (Some("VEVENT"), _) => set(&mut self.event, &name, &line[end..]),
                (Some("VTIMEZONE"), "TZID") => self.zone = split(&line[end..]).1,
                (Some("VTIMEZONE"), "X-LIC-LOCATION") => self.place = split(&line[end..]).1,
                (Some("VCALENDAR"), "X-WR-CALNAME" | "NAME") => {
                    self.file.name = Some(unescaped(&split(&line[end..]).1));
                }
                _ => {}
            },
        }
        Ok(())
    }
}

/// The parameters, names in upper case and values without quotes, and the raw value of `;PARAM="x":value` (§3.1).
fn split(rest: &[u8]) -> (BTreeMap<String, String>, String) {
    let mut parameters = BTreeMap::new();
    let mut index = 0;
    while rest.get(index) == Some(&b';') {
        let mut is_quoted = false;
        let mut end = index + 1;
        while let Some(byte) = rest.get(end) {
            match byte {
                b'"' => is_quoted = !is_quoted,
                b':' | b';' if !is_quoted => break,
                _ => {}
            }
            end += 1;
        }
        let pair = String::from_utf8_lossy(&rest[index + 1..end]);
        if let Some((name, value)) = pair_at(&pair, '=') {
            let value = value.trim_matches(['"', ' ']).to_owned();
            parameters.insert(name.to_uppercase(), value);
        }
        index = end;
    }
    let value = rest.get(index + 1..).unwrap_or_default();
    (parameters, String::from_utf8_lossy(value).into_owned())
}

/// Both sides of the first separator after the first character that is none; `None` when a side is empty.
pub(super) fn pair_at(text: &str, separator: char) -> Option<(&str, &str)> {
    let pair = text.trim_start_matches(separator).split_once(separator);
    pair.filter(|(_, value)| !value.is_empty())
}

fn set(event: &mut Event, name: &str, rest: &[u8]) {
    const KNOWN: [&str; 14] = [
        "UID",
        "SUMMARY",
        "CATEGORIES",
        "LOCATION",
        "STATUS",
        "SEQUENCE",
        "DTSTART",
        "DTEND",
        "DURATION",
        "RRULE",
        "RDATE",
        "EXDATE",
        "EXRULE",
        "RECURRENCE-ID",
    ];
    if !KNOWN.contains(&name) {
        return;
    }
    let (parameters, value) = split(rest);
    let zone = parameters.get("TZID").map(String::as_str);
    let date = |text: &str| Value::read(text.trim_matches(is_blank), zone);
    let items = || value.split(',').filter(|item| !item.is_empty());
    match name {
        "UID" => event.uid = value,
        "SUMMARY" => event.summary = unescaped(&value),
        "LOCATION" => event.location = unescaped(&value),
        "CATEGORIES" => {
            if !event.categories.is_empty() {
                event.categories.push(',');
            }
            event.categories.push_str(&unescaped(&value));
        }
        "STATUS" => {
            event.is_cancelled = value.trim_matches(is_blank).to_uppercase() == "CANCELLED";
        }
        "SEQUENCE" => event.sequence = value.parse().unwrap_or(0),
        "DTSTART" => event.start = date(&value),
        "DTEND" => event.end = date(&value),
        "DURATION" => event.duration = duration(&value),
        "RRULE" => event.rules.push(value),
        "EXDATE" => event.excluded.extend(items().filter_map(date)),
        "RDATE" => {
            for item in items() {
                let (start, rest) = match pair_at(item, '/') {
                    Some((start, rest)) => (start, Some(rest)),
                    None => (item.trim_matches('/'), None),
                };
                if let Some(start) = date(start) {
                    let length = rest.and_then(duration);
                    event.extra.push((start, rest.and_then(date), length));
                }
            }
        }
        "EXRULE" => event.has_unsupported = true,
        _ => {
            event.replaces = date(&value);
            event.has_unsupported |= parameters.contains_key("RANGE");
        }
    }
}

/// Minutes of "PT1H30M" or "P1W" (§3.3.6); `None` when it is malformed or negative.
fn duration(text: &str) -> Option<i64> {
    let text = text.to_uppercase();
    let text = text.strip_prefix('+').unwrap_or(&text).strip_prefix('P')?;
    let (mut minutes, mut number) = (0i64, None);
    for character in text.chars() {
        if let Some(digit) = character.to_digit(10) {
            let value = number.unwrap_or(0) * 10 + i64::from(digit);
            number = Some(value).filter(|value| *value < 1_000_000);
            number?;
            continue;
        }
        let unit = match character {
            'T' if number.is_none() => continue,
            'W' => 7 * 1440,
            'D' => 1440,
            'H' => 60,
            'M' => 1,
            'S' => 0,
            _ => return None,
        };
        // A line of 5 MB can hold many units.
        minutes = minutes.saturating_add(number.take()? * unit);
    }
    Some(minutes)
}

/// Text without its escapes (§3.3.11).
fn unescaped(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut characters = text.chars();
    while let Some(character) = characters.next() {
        match character {
            '\\' => match characters.next() {
                Some('n' | 'N') => result.push('\n'),
                other => result.extend(other),
            },
            other => result.push(other),
        }
    }
    result
}
