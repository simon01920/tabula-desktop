// SPDX-License-Identifier: AGPL-3.0-only
use std::io::Write;

use super::*;

fn file(bytes: &[u8]) -> File {
    let mut file = tempfile::tempfile().expect("file");
    file.write_all(bytes).expect("written");
    file
}

fn shown(bytes: &[u8]) -> (&'static str, Show) {
    look(&mut file(bytes)).expect("read")
}

pub fn png(width: u32, height: u32) -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    png.extend(width.to_be_bytes());
    png.extend(height.to_be_bytes());
    png.extend(b"\x08\x06\0\0\0");
    png
}

/// With a long segment of the camera before the size, and EXIF if an orientation is given.
fn jpeg(width: u16, height: u16, orientation: Option<(u16, bool)>) -> Vec<u8> {
    let mut jpeg = b"\xff\xd8".to_vec();
    let mut add = |marker: u8, body: &[u8]| {
        jpeg.extend([0xff, marker]);
        jpeg.extend(u16::try_from(body.len() + 2).expect("short").to_be_bytes());
        jpeg.extend(body);
    };
    add(0xe0, b"JFIF\0");
    if let Some((orientation, is_little)) = orientation {
        let mut exif = b"Exif\0\0".to_vec();
        let mut number = |value: u32, bytes: usize| {
            let all = value.to_le_bytes();
            let mut part = all[..bytes].to_vec();
            if !is_little {
                part.reverse();
            }
            exif.extend(part);
        };
        number(if is_little { 0x4949 } else { 0x4d4d }, 2);
        for (value, bytes) in [
            (42, 2),
            (8, 4),
            (2, 2),
            (0x010f, 2),
            (2, 2),
            (1, 4),
            (0, 4),
            (0x0112, 2),
            (3, 2),
            (1, 4),
            (orientation.into(), 2),
            (0, 2),
        ] {
            number(value, bytes);
        }
        add(0xe1, &exif);
    }
    add(0xe2, &[7; 65_000]);
    add(0xc4, &[0; 20]);
    let mut frame = vec![8];
    frame.extend(height.to_be_bytes());
    frame.extend(width.to_be_bytes());
    frame.extend([3, 0, 0, 0]);
    add(0xc2, &frame);
    jpeg.extend(b"\xff\xda");
    jpeg
}

fn webp(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut webp = b"RIFF\0\0\0\0WEBP".to_vec();
    webp.extend(kind);
    webp.extend([0; 4]);
    webp.extend(body);
    webp
}

/// Every picture that tells its size, with the size.
fn pictures() -> Vec<(&'static str, Vec<u8>, (u32, u32))> {
    let mut gif = b"GIF89a".to_vec();
    gif.extend([0x20, 0x03, 0x58, 0x02, 0, 0, 0]);
    let mut bmp = b"BM\0\0\0\0\0\0\0\0\x36\0\0\0\x28\0\0\0".to_vec();
    bmp.extend(800_i32.to_le_bytes());
    bmp.extend((-600_i32).to_le_bytes());
    let lossless = 799_u32 | (599 << 14);
    let mut lossless_body = vec![0x2f];
    lossless_body.extend(lossless.to_le_bytes());
    vec![
        ("image/png", png(800, 600), (800, 600)),
        ("image/jpeg", jpeg(800, 600, None), (800, 600)),
        ("image/gif", gif, (800, 600)),
        ("image/bmp", bmp, (800, 600)),
        (
            "image/webp",
            webp(b"VP8X", &[0, 0, 0, 0, 0x1f, 3, 0, 0x57, 2, 0]),
            (800, 600),
        ),
        ("image/webp", webp(b"VP8L", &lossless_body), (800, 600)),
        (
            "image/webp",
            webp(b"VP8 ", &[0, 0, 0, 0x9d, 1, 0x2a, 0x20, 0x03, 0x58, 0x02]),
            (800, 600),
        ),
    ]
}

fn avif(sizes: &[(u32, u32)]) -> Vec<u8> {
    let mut avif = b"\0\0\0\x18ftypmif1\0\0\0\0mif1avif".to_vec();
    for (width, height) in sizes {
        avif.extend(b"\0\0\0\x14ispe\0\0\0\0");
        avif.extend(width.to_be_bytes());
        avif.extend(height.to_be_bytes());
    }
    avif
}

#[test]
fn a_type_is_told_by_the_bytes_only() {
    for (mime, bytes, _) in pictures() {
        assert_eq!(shown(&bytes), (mime, Show::Picture));
    }
    assert_eq!(
        shown(&avif(&[(512, 512), (800, 600)])),
        ("image/avif", Show::Picture)
    );
    let ftyp = |brand: &str| format!("\0\0\0\x14ftyp{brand}\0\0\0\0{brand}").into_bytes();
    for (bytes, mime, show) in [
        (ftyp("isom"), "video/mp4", Show::Video),
        (ftyp("M4A "), "audio/mp4", Show::Sound),
        (ftyp("qt  "), "video/quicktime", Show::Video),
        (ftyp("heic"), "image/heic", Show::Card),
        (
            b"\x1a\x45\xdf\xa3....\x42\x82webm".to_vec(),
            "video/webm",
            Show::Video,
        ),
        (
            b"\x1a\x45\xdf\xa3....\x42\x82matroska".to_vec(),
            "video/x-matroska",
            Show::Card,
        ),
        (b"RIFF....WAVEfmt ".to_vec(), "audio/wav", Show::Sound),
        (b"fLaC....".to_vec(), "audio/flac", Show::Sound),
        (b"OggS....OpusHead".to_vec(), "audio/ogg", Show::Sound),
        (b"ID3\x04....".to_vec(), "audio/mpeg", Show::Sound),
        (b"\xff\xfb\x90\x64....".to_vec(), "audio/mpeg", Show::Sound),
        (b"%PDF-1.7".to_vec(), "application/pdf", Show::Card),
        (b"II*\0....".to_vec(), "image/tiff", Show::Card),
    ] {
        assert_eq!(shown(&bytes), (mime, show));
    }
    let unknown = "application/octet-stream";
    for bytes in [
        &b""[..],
        b"x",
        b"BM is a car",
        b"MZ\0\0",
        b"PK\x03\x04",
        b"\0\0\0\x14ftypwhat",
        b"RIFF....AVI ",
        b"\x89PNG",
    ] {
        assert_eq!(shown(bytes), (unknown, Show::Card), "{bytes:?}");
    }
    // The name decides only what the bytes leave open.
    assert_eq!(mime(&png(1, 1), "a.html"), "image/png");
    assert_eq!(mime(b"<p>", "a.HTML"), "text/html");
    assert_eq!(mime(b"PK\x03\x04", "a.b.docx").matches("word").count(), 1);
    assert_eq!(mime(b"\x01\x02", "a.png"), unknown);
}

#[test]
fn a_drawing_is_one_and_a_web_page_never() {
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\"/>";
    for text in [
        svg.to_owned(),
        format!("\u{FEFF}\n <?xml version=\"1.0\"?>\n<!-- a > b -->\n{svg}"),
        format!("<!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\" \"x.dtd\">{svg}"),
        format!("<!DOCTYPE svg [<!ENTITY a \"b\">\n]>{svg}"),
        "<svg>".to_owned(),
    ] {
        assert_eq!(
            shown(text.as_bytes()),
            ("image/svg+xml", Show::Picture),
            "{text}"
        );
    }
    for text in [
        format!("<!DOCTYPE html>{svg}"),
        format!("<html>{svg}</html>"),
        format!("<?xml version=\"1.0\"?><html xmlns=\"http://www.w3.org/1999/xhtml\">{svg}</html>"),
        format!("text {svg}"),
        "<svgx>".to_owned(),
        "<!-- <svg>".to_owned(),
        "<!DOCTYPE svg [".to_owned(),
        "<?xml".to_owned(),
        "<script>alert(1)</script>".to_owned(),
    ] {
        assert_eq!(shown(text.as_bytes()).1, Show::Card, "{text}");
    }
    let mut big = svg.as_bytes().to_vec();
    big.resize(usize::try_from(MAX_SVG_BYTES).expect("size") + 1, b' ');
    assert_eq!(shown(&big), ("image/svg+xml", Show::TooLarge));
}

/// A few bytes can stand for a picture of terabytes. It is recorded and never reaches the web view.
#[test]
fn an_enormous_picture_is_not_shown() {
    let size = |bytes: &[u8]| pixel_size(&mut file(bytes));
    assert_eq!(shown(&png(10_000, 10_000)).1, Show::Picture);
    assert_eq!(shown(&png(10_000, 10_001)).1, Show::TooLarge);
    assert_eq!(size(&png(10_000, 10_001)), Some((10_000, 10_001)));
    assert_eq!(size(&png(100_000, 1)), Some((100_000, 1)));
    // Nor has it a size that no record may have.
    for (width, height) in [(100_001, 1), (1, u32::MAX), (u32::MAX, u32::MAX)] {
        assert_eq!(size(&png(width, height)), None);
        assert_ne!(shown(&png(width, height)).1, Show::Card);
    }
    assert_eq!(shown(&png(u32::MAX, u32::MAX)).1, Show::TooLarge);
    assert_eq!(shown(&png(0, 5)).1, Show::Card);
    assert_eq!(size(&png(0, 5)), None);
    assert_eq!(shown(&avif(&[(20_000, 20_000)])).1, Show::TooLarge);
    let sparse = file(&png(10, 10));
    sparse.set_len(MAX_PICTURE_BYTES + 1).expect("sparse");
    let mut sparse = sparse;
    assert_eq!(look(&mut sparse).expect("read").1, Show::TooLarge);
}

#[test]
fn the_size_is_that_of_the_picture_as_it_stands_upright() {
    let size = |bytes: &[u8]| pixel_size(&mut file(bytes));
    for (mime, bytes, expected) in pictures() {
        assert_eq!(size(&bytes), Some(expected), "{mime}");
    }
    for is_little in [true, false] {
        for orientation in 0..=9 {
            let expected = if (5..=8).contains(&orientation) {
                (600, 800)
            } else {
                (800, 600)
            };
            let bytes = jpeg(800, 600, Some((orientation, is_little)));
            assert_eq!(size(&bytes), Some(expected), "{orientation} {is_little}");
        }
    }
    // Not known, so absent: the rotation of AVIF, what a drawing or a film has, and what is no picture.
    let film = b"\0\0\0\x14ftypisom\0\0\0\0isom".to_vec();
    for bytes in [avif(&[(8, 6)]), b"<svg>".to_vec(), film, b"text".to_vec()] {
        assert_eq!(size(&bytes), None);
    }
}

/// Every header cut at every length, and with every byte replaced by three others.
#[test]
fn a_broken_header_is_only_no_size() {
    let mut all: Vec<Vec<u8>> = pictures().into_iter().map(|(_, bytes, _)| bytes).collect();
    all.push(avif(&[(8, 6), (u32::MAX, u32::MAX)]));
    all.push(b"\0\0\0\x14ftypisom\0\0\0\0isom".to_vec());
    let mut camera = jpeg(8, 6, Some((6, true)));
    // Without the 65,000 bytes in its middle, so that all of it can be tried.
    let long = camera.windows(4).position(|part| part == [7; 4]);
    let long = long.expect("the long segment") - 4;
    camera.drain(long..long + 65_004);
    assert_eq!(pixel_size(&mut file(&camera)), Some((6, 8)));
    all.push(camera);
    let try_it = |bytes: &[u8]| {
        let mut file = file(bytes);
        let size = pixel_size(&mut file);
        assert!(size.is_none_or(|(w, h)| (1..=100_000).contains(&w) && (1..=100_000).contains(&h)));
        look(&mut file).expect("read");
    };
    for whole in all {
        let short = whole.len().min(300);
        for length in 0..short {
            try_it(&whole[..length]);
        }
        for at in 0..short {
            for value in [0, 0x7f, 0xff] {
                let mut bytes = whole.clone();
                bytes[at] = value;
                try_it(&bytes);
            }
        }
    }
    // Endless segments, and a directory of EXIF that says it has more than there is.
    try_it(&[&b"\xff\xd8"[..], &b"\xff\xe0\0\x02".repeat(10_000)].concat());
    try_it(&[&b"\xff\xd8"[..], &[0xff; 50_000]].concat());
    try_it(b"\xff\xd8\xff\xe1\xff\xffExif\0\0II*\0\xff\xff\xff\xff");
    try_it(b"\xff\xd8\xff\xe1\0\x12Exif\0\0II*\0\x08\0\0\0\xff\xff");
}

#[test]
fn a_name_shows_what_the_system_sees() {
    let clean = |name: &str| clean_name(name, MAX_NAME);
    for (name, expected) in [
        ("Zadanie č. 1 (nové).pdf", "Zadanie č. 1 (nové).pdf"),
        ("photo\u{202E}gnp.exe", "photognp.exe"),
        ("\u{2066}a\u{2069}\u{200E}.txt\u{200B}", "a.txt"),
        ("setup.exe\u{200B}", "setup.exe"),
        (
            "invoice.pdf                                .exe",
            "invoice.pdf .exe",
        ),
        ("invoice.pdf.exe", "invoice.pdf.exe"),
        ("..\\..\\Windows\\a.dll", "a.dll"),
        ("/etc/passwd", "passwd"),
        ("C:\\", "file"),
        ("a:b.exe", "a_b.exe"),
        ("a.txt::$DATA", "a.txt__$DATA"),
        ("what?*<>|\".txt", "what______.txt"),
        ("setup.exe. . .", "setup.exe"),
        ("..", "file"),
        ("", "file"),
        ("\0\n\t", "file"),
        ("a\nb\tc", "a b c"),
        (".gitignore", ".gitignore"),
        ("con", "_con"),
        ("NUL.txt", "_NUL.txt"),
        ("nul .tar.gz", "_nul .tar.gz"),
        ("COM1.log", "_COM1.log"),
        ("lpt\u{b9}", "_lpt\u{b9}"),
        ("COM10.log", "COM10.log"),
        ("console.log", "console.log"),
        ("👩‍🎓 plán.md", "👩‍🎓 plán.md"),
    ] {
        assert_eq!(clean(name), expected, "{name:?}");
        assert_eq!(clean(&clean(name)), clean(name), "twice {name:?}");
    }
    for (name, longest) in [
        (format!("{}.docx", "ž".repeat(400)), 255),
        (format!("{}.docx", "🙂".repeat(400)), 100),
        (format!("a.{}", "x".repeat(400)), 100),
        (format!("{}.{}", " .".repeat(300), "x".repeat(60)), 100),
    ] {
        let cut = clean_name(&name, longest);
        assert!(cut.encode_utf16().count() <= longest, "{cut}");
        assert_eq!(clean_name(&cut, longest), cut);
        assert!(!cut.ends_with(['.', ' ']));
        assert!(name.ends_with("x") && !name.ends_with(".docx") || cut.ends_with(".docx"));
    }
}

/// The table of SECURITY §5.1, as (system, kind, endings).
fn specified() -> Vec<(bool, Danger, Vec<String>)> {
    let text = include_str!("../../../../../docs/specs/SECURITY.md");
    let (_, part) = text.split_once("### 5.1 ").expect("the section");
    let (part, _) = part.split_once("\n## ").expect("its end");
    let rows = part.lines().filter_map(|line| {
        let mut cells = line.strip_prefix("| ")?.split(" | ");
        let (system, types) = (cells.next()?, cells.next()?);
        let danger = match system.split_once(", ")?.1 {
            "programs and installers" => Danger::Program,
            "scripts" => Danger::Script,
            "shortcuts" => Danger::Shortcut,
            other => panic!("{other}"),
        };
        let types = types.split('`').nth(1)?.split(' ').map(str::to_owned);
        Some((system.starts_with("Windows"), danger, types.collect()))
    });
    rows.collect()
}

#[test]
fn the_question_comes_before_the_types_of_the_specification_and_no_others() {
    let specified = specified();
    assert_eq!(specified.len(), 6);
    for (is_windows, danger, types) in &specified {
        let list = if *is_windows { &WINDOWS } else { &MACOS };
        let ours = list.iter().find(|(own, _)| own == danger).expect("a row").1;
        assert_eq!(ours.split(' ').collect::<Vec<_>>(), *types);
        for ending in types {
            for name in [
                format!("a{ending}"),
                format!("Úloha.pdf{}", ending.to_uppercase()),
                clean_name(&format!("a{ending} . "), MAX_NAME),
            ] {
                assert_eq!(danger_on(list, &name, b"text"), Some(*danger), "{name}");
            }
        }
    }
    let without = [
        "docm", "xlsm", "html", "svg", "c", "java", "ts", "css", "pdf", "png", "iso", "unknown", "",
    ];
    for ending in without {
        for list in [&WINDOWS, &MACOS] {
            assert_eq!(danger_on(list, &format!("a.{ending}"), b"text"), None);
            assert_eq!(danger_on(list, ending, b"text"), None);
        }
    }
}

#[test]
fn a_content_that_runs_counts_whatever_the_name_says() {
    let shortcut = b"\x4c\0\0\0\x01\x14\x02\0\0\0";
    for (head, expected) in [
        (&b"MZ\x90\0\x03\0"[..], Some(Danger::Program)),
        (b"\x7fELF\x02\x01\x01\0", Some(Danger::Program)),
        (b"#!/bin/sh\nrm", Some(Danger::Script)),
        (shortcut, Some(Danger::Shortcut)),
        (b"MZ is an abbreviation", None),
        (b"", None),
    ] {
        assert_eq!(danger("notes.txt", head), expected, "{head:?}");
    }
}
