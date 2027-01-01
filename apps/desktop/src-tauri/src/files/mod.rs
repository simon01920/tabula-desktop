// SPDX-License-Identifier: AGPL-3.0-only
//! What the app decides about files in pages: their name ([`clean_name`]), their type by the bytes ([`look`]), whether to ask
//! before opening them ([`danger`]), the copies that other programs open ([`working`]) and how pictures, sound and video get
//! into the page ([`protocol`]). Nothing here knows the store: [`AppState`](crate::state::AppState) has the records.

pub mod protocol;
mod size;
pub mod system;
pub mod working;

use std::fs::File;
use std::io::{self, Read, Seek};

pub use size::pixel_size;

/// How a block shows a file. Everything that is not one of the first three never reaches the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Show {
    Picture,
    Sound,
    Video,
    /// A picture of a known kind that is too large to be shown: a card, or a place of the size of one.
    TooLarge,
    Card,
}

/// EDITOR §2.5: a picture above this many pixels is a card.
const MAX_PIXELS: u64 = 100_000_000;
/// A picture is read into memory as a whole.
pub const MAX_PICTURE_BYTES: u64 = 200 << 20;
/// A drawing of this size takes the web view longer than anybody waits.
const MAX_SVG_BYTES: u64 = 10 << 20;
/// How much of the beginning tells the type; as much as the store hands over.
const HEAD: u64 = 8 * 1024;

const SVG: &str = "image/svg+xml";
/// The only types that ever reach the page (EDITOR §2.5, SECURITY §4).
const SHOWN: &[(&str, Show)] = &[
    ("image/png", Show::Picture),
    ("image/jpeg", Show::Picture),
    ("image/webp", Show::Picture),
    ("image/gif", Show::Picture),
    ("image/avif", Show::Picture),
    ("image/bmp", Show::Picture),
    (SVG, Show::Picture),
    ("audio/mpeg", Show::Sound),
    ("audio/mp4", Show::Sound),
    ("audio/wav", Show::Sound),
    ("audio/flac", Show::Sound),
    ("audio/ogg", Show::Sound),
    ("video/mp4", Show::Video),
    ("video/webm", Show::Video),
    ("video/quicktime", Show::Video),
];

const OFFICE: &str = "application/vnd.openxmlformats-officedocument";
/// Types that the first bytes do not tell apart, by the ending. For icons and later viewers; nothing is shown because of it.
const BY_ENDING: &[(&str, &str)] = &[
    ("csv", "text/csv"),
    ("epub", "application/epub+zip"),
    ("htm", "text/html"),
    ("html", "text/html"),
    ("md", "text/markdown"),
    ("odp", "application/vnd.oasis.opendocument.presentation"),
    ("ods", "application/vnd.oasis.opendocument.spreadsheet"),
    ("odt", "application/vnd.oasis.opendocument.text"),
    ("txt", "text/plain"),
    ("zip", "application/zip"),
];

/// The type for the record: by the bytes, else by a known ending, else unknown.
pub fn mime(head: &[u8], name: &str) -> String {
    if let Some(mime) = sniff(head) {
        return mime.to_owned();
    }
    let ending = ending(name);
    match &*ending {
        "docx" => return format!("{OFFICE}.wordprocessingml.document"),
        "pptx" => return format!("{OFFICE}.presentationml.presentation"),
        "xlsx" => return format!("{OFFICE}.spreadsheetml.sheet"),
        _ => {}
    }
    let known = BY_ENDING.iter().find(|(known, _)| *known == ending);
    known
        .map_or("application/octet-stream", |(_, mime)| mime)
        .to_owned()
}

/// The type by the first bytes. `None`: text, or something that is not looked for.
fn sniff(head: &[u8]) -> Option<&'static str> {
    let at = |from: usize, text: &[u8]| {
        let rest = head.get(from..);
        rest.is_some_and(|rest| rest.starts_with(text))
    };
    let has = |text: &[u8]| head.windows(text.len()).any(|part| part == text);
    let starts = |texts: &[&[u8]]| texts.iter().any(|text| at(0, text));
    if at(0, b"RIFF") {
        return match head.get(8..12)? {
            b"WEBP" => Some("image/webp"),
            b"WAVE" => Some("audio/wav"),
            _ => None,
        };
    }
    if at(4, b"ftyp") {
        return iso_media(head);
    }
    if at(0, b"\x1a\x45\xdf\xa3") {
        let start = &head[..head.len().min(64)];
        let is_webm = start.windows(4).any(|part| part == b"webm");
        return Some(if is_webm {
            "video/webm"
        } else {
            "video/x-matroska"
        });
    }
    // Two letters are not enough for BMP: the size of its second header, too.
    let is_bmp =
        at(0, b"BM") && at(15, &[0; 3]) && [12, 40, 52, 56, 64, 108, 124].contains(&head[14]);
    let known: &[(bool, &str)] = &[
        (at(0, b"\x89PNG\r\n\x1a\n"), "image/png"),
        (at(0, b"\xff\xd8\xff"), "image/jpeg"),
        (starts(&[b"GIF87a", b"GIF89a"]), "image/gif"),
        (is_bmp, "image/bmp"),
        (starts(&[b"II*\0", b"MM\0*"]), "image/tiff"),
        (at(0, b"fLaC"), "audio/flac"),
        (at(0, b"OggS") && !has(b"theora"), "audio/ogg"),
        (
            starts(&[b"ID3", b"\xff\xfb", b"\xff\xf3", b"\xff\xf2"]),
            "audio/mpeg",
        ),
        (at(0, b"%PDF-"), "application/pdf"),
        (is_svg(head), SVG),
    ];
    let found = known.iter().find(|(is_it, _)| *is_it);
    found.map(|(_, mime)| *mime)
}

/// MP4 and its relatives say in their first box what they are.
fn iso_media(head: &[u8]) -> Option<&'static str> {
    let length = u32::from_be_bytes(head.get(..4)?.try_into().ok()?);
    let end = usize::try_from(length).ok()?.min(head.len());
    let brands = head.get(8..end)?;
    let is = |brand: &[u8]| brands.chunks(4).any(|other| other == brand);
    if is(b"avif") || is(b"avis") {
        return Some("image/avif");
    }
    Some(match brands.get(..4)? {
        b"heic" | b"heix" | b"hevc" | b"heim" | b"heis" | b"mif1" | b"msf1" => "image/heic",
        b"M4A " | b"M4B " => "audio/mp4",
        b"qt  " => "video/quicktime",
        b"isom" | b"iso2" | b"iso4" | b"iso5" | b"iso6" | b"mp41" | b"mp42" | b"avc1" | b"M4V "
        | b"MSNV" | b"dash" | b"3gp4" | b"3gp5" => "video/mp4",
        _ => return None,
    })
}

/// Whether the first element is `svg`. Before it only what XML allows there, so no page of HTML gets through.
fn is_svg(head: &[u8]) -> bool {
    // A cut character at the end does not matter.
    let text = String::from_utf8_lossy(head);
    let mut rest = text.trim_start_matches('\u{FEFF}').trim_start();
    loop {
        let after = if rest.starts_with("<?") {
            rest.split_once("?>")
        } else if rest.starts_with("<!--") {
            rest.split_once("-->")
        } else if rest.starts_with("<!DOCTYPE svg") {
            let has_entities = rest
                .find('[')
                .is_some_and(|at| rest.find('>').is_none_or(|end| at < end));
            rest.split_once(if has_entities { "]>" } else { ">" })
        } else {
            let after = rest.strip_prefix("<svg");
            return after.is_some_and(|after| after.starts_with([' ', '\t', '\r', '\n', '>', '/']));
        };
        let Some((_, after)) = after else {
            return false;
        };
        rest = after.trim_start();
    }
}

/// What a stored file is, by its bytes alone, and how it is shown. Leaves the file at some place in it.
pub fn look(file: &mut File) -> io::Result<(&'static str, Show)> {
    let bytes = file.metadata()?.len();
    let head = head(file)?;
    let Some(mime) = sniff(&head) else {
        return Ok(("application/octet-stream", Show::Card));
    };
    let show = SHOWN.iter().find(|(shown, _)| *shown == mime);
    let show = show.map_or(Show::Card, |(_, show)| *show);
    if show != Show::Picture {
        return Ok((mime, show));
    }
    // From the file and not from the record: a small file can unfold to an enormous picture. One that does not tell its size
    // is not shown at all.
    let (most, pixels) = match mime {
        SVG => (MAX_SVG_BYTES, Some(1)),
        _ => {
            let size = size::shown_size(file, &head, mime);
            let pixels = size.map(|(width, height)| u64::from(width) * u64::from(height));
            (MAX_PICTURE_BYTES, pixels)
        }
    };
    let show = match pixels {
        None | Some(0) => Show::Card,
        Some(pixels) if bytes > most || pixels > MAX_PIXELS => Show::TooLarge,
        Some(_) => show,
    };
    Ok((mime, show))
}

/// The first bytes.
pub fn head(file: &mut File) -> io::Result<Vec<u8>> {
    file.rewind()?;
    let mut head = Vec::new();
    file.take(HEAD).read_to_end(&mut head)?;
    Ok(head)
}

/// The longest name of a record, in characters (DATA_MODEL §3.6).
pub const MAX_NAME: usize = 255;
/// And on the disk, where the whole path has to stay below what old programs open.
pub const MAX_DISK_NAME: usize = 100;

fn is_hidden(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}' | '\u{200e}' | '\u{200f}'
            | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}')
}

/// A name as it is shown, stored and used on the disk: what can be seen is what the system sees. No folder, no control or
/// direction character, nothing that Windows forbids or strips. At most `longest` UTF-16 units; the ending survives a cut.
pub fn clean_name(name: &str, longest: usize) -> String {
    let name = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let visible: String = name
        .chars()
        .filter(|c| c.is_whitespace() || !is_hidden(*c))
        .map(|c| if "<>:\"|?*".contains(c) { '_' } else { c })
        .collect();
    // A row of spaces would push the ending out of sight.
    let name = visible.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut name = name.trim_end_matches(['.', ' ']).to_owned();
    let units = |text: &str| text.encode_utf16().count();
    // In one go, whatever the length: a page can send any name.
    let cut = |text: &mut String, most: usize| {
        let mut count = 0;
        let is_over = |(_, c): &(usize, char)| {
            count += c.len_utf16();
            count > most
        };
        if let Some((at, _)) = text.char_indices().find(is_over) {
            text.truncate(at);
        }
    };
    // Room for the underscore below.
    let longest = longest - 1;
    if units(&name) > longest {
        let ending = match name.rfind('.') {
            Some(at) if units(&name[at..]) <= longest / 2 => name.split_off(at),
            _ => String::new(),
        };
        cut(&mut name, longest - units(&ending));
        name.push_str(&ending);
        name.truncate(name.trim_end_matches(['.', ' ']).len());
    }
    if name.is_empty() {
        return "file".to_owned();
    }
    let stem = name.split('.').next().unwrap_or_default().trim_end();
    let stem = stem.to_ascii_uppercase();
    let has_number = |prefix: &str| {
        let rest = stem.strip_prefix(prefix).unwrap_or_default();
        let is_number = |c: char| c.is_ascii_digit() || "¹²³".contains(c);
        rest.chars().count() == 1 && rest.contains(is_number)
    };
    let is_device = ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].contains(&&*stem);
    if is_device || has_number("COM") || has_number("LPT") {
        return format!("_{name}");
    }
    name
}

/// What stands behind the last dot, in lower case.
pub fn ending(name: &str) -> String {
    let ending = name.rsplit_once('.').map_or("", |(_, ending)| ending);
    ending.to_lowercase()
}

/// What the system would run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Danger {
    Program,
    Script,
    Shortcut,
}

type List = [(Danger, &'static str); 3];
/// The lists of SECURITY §5.1; a test compares them. The question is asked before these and no others.
const WINDOWS: List = [
    (
        Danger::Program,
        ".exe .com .scr .pif .cpl .xll .msi .msp .mst .msix .msixbundle .appx .appxbundle .application .appref-ms .msu .jar",
    ),
    (
        Danger::Script,
        ".bat .cmd .ps1 .vbs .vbe .js .jse .wsf .wsh .hta .wsc .sct .reg .inf .msc .chm .sh .py .pyw .pyz .pyc .pl .rb .rbw .tcl .lua .ahk .au3",
    ),
    (
        Danger::Shortcut,
        ".lnk .url .scf .library-ms .search-ms .settingcontent-ms .diagcab .rdp",
    ),
];
/// A file "marked executable" cannot come up: copies are made without that mark.
const MACOS: List = [
    (Danger::Program, ".app .pkg .mpkg .jar"),
    (
        Danger::Script,
        ".command .tool .terminal .workflow .action .scpt .scptd .applescript .sh .py .pyw .pyz .pyc .pl .rb .tcl .lua",
    ),
    (Danger::Shortcut, ".webloc .inetloc"),
];

/// Whether to ask before the system opens a file with this name and beginning. The name is the one on the disk, after
/// [`clean_name`]. If the content is something that runs and the name says otherwise, the content counts.
pub fn danger(name: &str, head: &[u8]) -> Option<Danger> {
    danger_on(if cfg!(windows) { &WINDOWS } else { &MACOS }, name, head)
}

fn danger_on(system: &List, name: &str, head: &[u8]) -> Option<Danger> {
    let ending = format!(".{}", ending(name));
    let is_listed = |endings: &str| endings.split(' ').any(|known| known == ending);
    if let Some((danger, _)) = system.iter().find(|(_, endings)| is_listed(endings)) {
        return Some(*danger);
    }
    // A text may begin with the same letters.
    let is_binary = head.iter().take(64).any(|byte| *byte == 0);
    let programs: [&[u8]; 7] = [
        b"MZ",
        b"\x7fELF",
        b"\xfe\xed\xfa\xce",
        b"\xfe\xed\xfa\xcf",
        b"\xce\xfa\xed\xfe",
        b"\xcf\xfa\xed\xfe",
        b"\xca\xfe\xba\xbe",
    ];
    if is_binary && programs.iter().any(|start| head.starts_with(start)) {
        return Some(Danger::Program);
    }
    if head.starts_with(b"#!") {
        return Some(Danger::Script);
    }
    let link = b"\x4c\0\0\0\x01\x14\x02\0";
    head.starts_with(link).then_some(Danger::Shortcut)
}

#[cfg(test)]
pub mod tests;
