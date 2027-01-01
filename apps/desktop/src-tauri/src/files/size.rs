// SPDX-License-Identifier: AGPL-3.0-only
//! Width and height of a picture as its header says. Nothing is decoded, no size from the file is ever allocated, and
//! whatever is cut, wrong or unknown is simply no size.

use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};

type Size = Option<(u32, u32)>;

/// Before its picture data a JPEG has a few dozen segments, each below 64 KB.
const MAX_SEGMENTS: usize = 500;

/// For the record (`pixelWidth`, `pixelHeight`): the size as it is seen, so after the orientation of a photo. `None` for
/// AVIF, whose rotation is not read, for SVG, outside the range of the record, and for everything that is no picture.
/// Videos have none either: their size can stand at the end of gigabytes, inside boxes that would have to be parsed.
pub fn pixel_size(file: &mut File) -> Size {
    let head = super::head(file).ok()?;
    let mime = super::sniff(&head)?;
    if mime == "image/avif" {
        return None;
    }
    let is_side = |side: &u32| (1..=100_000).contains(side);
    shown_size(file, &head, mime).filter(|(width, height)| is_side(width) && is_side(height))
}

/// For the limit: AVIF too.
pub(super) fn shown_size(file: &mut File, head: &[u8], mime: &str) -> Size {
    let part = |at: usize, length: usize| head.get(at..at.checked_add(length)?);
    let u16_le = |at| Some(u32::from(u16::from_le_bytes(part(at, 2)?.try_into().ok()?)));
    let u24_le = |at| Some(u16_le(at)? | (u32::from(*head.get(at + 2)?) << 16));
    let u32_be = |at| Some(u32::from_be_bytes(part(at, 4)?.try_into().ok()?));
    let i32_le = |at| Some(i32::from_le_bytes(part(at, 4)?.try_into().ok()?).unsigned_abs());
    match mime {
        "image/png" if part(12, 4)? == b"IHDR" => Some((u32_be(16)?, u32_be(20)?)),
        "image/gif" => Some((u16_le(6)?, u16_le(8)?)),
        "image/bmp" if *head.get(14)? == 12 => Some((u16_le(18)?, u16_le(20)?)),
        // A negative height means "from top to bottom".
        "image/bmp" => Some((i32_le(18)?, i32_le(22)?)),
        "image/webp" => match part(12, 4)? {
            b"VP8X" => Some((u24_le(24)? + 1, u24_le(27)? + 1)),
            b"VP8L" => {
                let bits = u32::from_le_bytes(part(21, 4)?.try_into().ok()?);
                Some(((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1))
            }
            b"VP8 " => Some((u16_le(26)? & 0x3fff, u16_le(28)? & 0x3fff)),
            _ => None,
        },
        // One for the picture and one for each of its tiles and masks: the largest counts.
        "image/avif" => {
            let found = head.windows(4).enumerate();
            let found = found.filter(|(_, part)| *part == b"ispe");
            let sizes = found.filter_map(|(at, _)| Some((u32_be(at + 8)?, u32_be(at + 12)?)));
            sizes.max_by_key(|(width, height)| u64::from(*width) * u64::from(*height))
        }
        "image/jpeg" => jpeg(file).ok().flatten(),
        _ => None,
    }
}

/// Goes from segment to segment: the one with the size can stand behind long ones of the camera, which say how the
/// picture is turned.
fn jpeg(file: &mut File) -> io::Result<Size> {
    file.seek(SeekFrom::Start(2))?;
    let mut file = BufReader::new(file);
    let mut is_turned = false;
    let mut segment = Vec::new();
    for _ in 0..MAX_SEGMENTS {
        let mut marker = [0; 2];
        file.read_exact(&mut marker)?;
        if marker[0] != 0xff {
            return Ok(None);
        }
        while marker[1] == 0xff {
            file.read_exact(&mut marker[1..])?;
        }
        // The picture data or the end, and no size before it.
        if matches!(marker[1], 0xd0..=0xda | 0x00 | 0x01) {
            return Ok(None);
        }
        let mut length = [0; 2];
        file.read_exact(&mut length)?;
        let length = u64::from(u16::from_be_bytes(length)).saturating_sub(2);
        segment.clear();
        // At most 64 KB.
        (&mut file).take(length).read_to_end(&mut segment)?;
        match marker[1] {
            0xc4 | 0xc8 | 0xcc => {}
            0xc0..=0xcf => {
                let Some(&[h1, h2, w1, w2]) = segment.get(1..5) else {
                    return Ok(None);
                };
                let height = u32::from(u16::from_be_bytes([h1, h2]));
                let width = u32::from(u16::from_be_bytes([w1, w2]));
                return Ok(Some(if is_turned {
                    (height, width)
                } else {
                    (width, height)
                }));
            }
            0xe1 => {
                if let Some(orientation) = orientation(&segment) {
                    is_turned = (5..=8).contains(&orientation);
                }
            }
            _ => {}
        }
    }
    Ok(None)
}

/// The EXIF orientation, 1 to 8; from 5 on width and height are exchanged.
fn orientation(segment: &[u8]) -> Option<u16> {
    let tiff = segment.strip_prefix(b"Exif\0\0")?;
    let is_little = match tiff.get(..4)? {
        b"II*\0" => true,
        b"MM\0*" => false,
        _ => return None,
    };
    let u16_at = |at: usize| {
        let bytes = tiff.get(at..at.checked_add(2)?)?.try_into().ok()?;
        Some(if is_little {
            u16::from_le_bytes(bytes)
        } else {
            u16::from_be_bytes(bytes)
        })
    };
    let (first, second) = (u32::from(u16_at(4)?), u32::from(u16_at(6)?));
    let start = if is_little {
        first | (second << 16)
    } else {
        (first << 16) | second
    };
    let start = usize::try_from(start).ok()?;
    for entry in 0..usize::from(u16_at(start)?) {
        let at = start.checked_add(2 + entry * 12)?;
        // The tag, as one short number.
        if u16_at(at)? == 0x0112 && u16_at(at.checked_add(2)?)? == 3 {
            return u16_at(at.checked_add(8)?).filter(|value| (1..=8).contains(value));
        }
    }
    None
}
