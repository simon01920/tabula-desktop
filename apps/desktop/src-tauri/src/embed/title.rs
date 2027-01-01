// SPDX-License-Identifier: AGPL-3.0-only
//! The title of a page, out of the first part of its HTML. Whatever is wrong with it: no title.

use std::cell::RefCell;
use std::time::{Duration, Instant};

use encoding_rs::{Encoding, UTF_8, UTF_16BE, UTF_16LE, WINDOWS_1252};
use html5ever::tendril::StrTendril;
use html5ever::tokenizer::states::RawKind;
use html5ever::tokenizer::{
    BufferQueue, CharacterTokens, StartTag, Tag, TagToken, Token, TokenSink, TokenSinkResult,
    Tokenizer,
};
use reqwest::header::{CONTENT_TYPE, HeaderMap};

/// UTF-16 units that the block may hold (EDITOR_SCHEMA §2).
const LONGEST: usize = 300;
/// For looking through a page. The parser compares each attribute of an element with all before it, so a hostile page could keep it busy
/// for many seconds.
pub const TIME: Duration = Duration::from_millis(400);
/// Bytes between two looks at the clock.
const PIECE: usize = 4096;
/// Where a page may name its character set.
const HEAD: usize = 1024;

pub fn of_page(body: &[u8], charset: Option<&str>) -> Option<String> {
    let encoding = match (charset, Encoding::for_bom(body)) {
        (Some(label), _) => Encoding::for_label(label.as_bytes())?,
        (None, Some((encoding, _))) => encoding,
        (None, None) => match look(&WINDOWS_1252.decode(&body[..body.len().min(HEAD)]).0).charset {
            Some(label) => match Encoding::for_label(label.as_bytes())? {
                // A page that says so in letters of one byte cannot be in it.
                encoding if encoding == UTF_16BE || encoding == UTF_16LE => UTF_8,
                encoding => encoding,
            },
            None => UTF_8,
        },
    };
    let found = look(&encoding.decode_with_bom_removal(body).0);
    found
        .og
        .and_then(|title| clean(&title))
        .or_else(|| clean(&found.title?))
}

/// Of a video site's answer about a video.
pub fn of_json(body: &[u8]) -> Option<String> {
    let value: serde_json::Value = serde_json::from_slice(body).ok()?;
    clean(value.get("title")?.as_str()?)
}

pub fn charset(headers: &HeaderMap) -> Option<String> {
    charset_in(headers.get(CONTENT_TYPE)?.to_str().ok()?)
}

fn charset_in(kind: &str) -> Option<String> {
    kind.split(';').skip(1).find_map(|part| {
        let (name, value) = part.split_once('=')?;
        let value = value.trim().trim_matches(['"', '\'']);
        (name.trim().eq_ignore_ascii_case("charset") && !value.is_empty()).then(|| value.to_owned())
    })
}

/// One line, without what is not seen or turns the direction of the text: a title must not dress up as an address.
fn clean(title: &str) -> Option<String> {
    if title.contains('\u{fffd}') {
        return None; // not its character set
    }
    let is_hidden = |c: char| {
        c.is_control()
            || matches!(c, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    };
    let words: Vec<_> = title
        .split(|c: char| c.is_whitespace() || is_hidden(c))
        .filter(|word| !word.is_empty())
        .collect();
    let mut room = LONGEST;
    let title: String = words
        .join(" ")
        .chars()
        .take_while(|c| {
            let fits = c.len_utf16() <= room;
            room = room.saturating_sub(c.len_utf16());
            fits
        })
        .collect();
    (!title.is_empty()).then_some(title)
}

#[derive(Default)]
struct Found {
    og: Option<String>,
    title: Option<String>,
    charset: Option<String>,
    is_in_title: bool,
}

#[derive(Default)]
struct Sink(RefCell<Found>);

fn look(mut text: &str) -> Found {
    let tokenizer = Tokenizer::new(Sink::default(), Default::default());
    let input = BufferQueue::default();
    let end = Instant::now() + TIME;
    while !text.is_empty() && Instant::now() < end {
        let (piece, rest) = text.split_at(text.floor_char_boundary(PIECE));
        input.push_back(StrTendril::from_slice(piece));
        let _ = tokenizer.feed(&input);
        text = rest;
    }
    tokenizer.end();
    tokenizer.sink.0.take()
}

impl TokenSink for Sink {
    type Handle = ();

    fn process_token(&self, token: Token, _: u64) -> TokenSinkResult<()> {
        let mut found = self.0.borrow_mut();
        match token {
            CharacterTokens(text) if found.is_in_title => {
                found.title.get_or_insert_default().push_str(&text);
            }
            TagToken(tag) => {
                found.is_in_title = false;
                if tag.kind == StartTag {
                    return found.start(&tag);
                }
            }
            _ => {}
        }
        TokenSinkResult::Continue
    }
}

impl Found {
    fn start(&mut self, tag: &Tag) -> TokenSinkResult<()> {
        let attribute = |name: &str| {
            let mut all = tag.attrs.iter();
            all.find(|attribute| &*attribute.name.local == name)
                .map(|attribute| attribute.value.trim())
        };
        let is = |name: &str, value: &str| {
            attribute(name).is_some_and(|found| found.eq_ignore_ascii_case(value))
        };
        match &*tag.name {
            "title" => {
                self.is_in_title = self.title.is_none();
                return TokenSinkResult::RawData(RawKind::Rcdata);
            }
            "textarea" => return TokenSinkResult::RawData(RawKind::Rcdata),
            "script" => return TokenSinkResult::RawData(RawKind::ScriptData),
            "style" | "xmp" | "iframe" | "noembed" | "noframes" => {
                return TokenSinkResult::RawData(RawKind::Rawtext);
            }
            "meta" => {
                let content = attribute("content");
                if self.og.is_none() && (is("property", "og:title") || is("name", "og:title")) {
                    self.og = content.map(str::to_owned);
                }
                if self.charset.is_none() {
                    let named = content.filter(|_| is("http-equiv", "content-type"));
                    self.charset = attribute("charset")
                        .map(str::to_owned)
                        .or_else(|| charset_in(named?));
                }
            }
            _ => {}
        }
        TokenSinkResult::Continue
    }
}
