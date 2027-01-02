// SPDX-License-Identifier: AGPL-3.0-only
//! The commands of files in pages (EDITOR §2.5). The page names a file by the ID of its record and never learns a path; what
//! needs one (choosing, saving, opening) is a dialog or a call of Rust.
//!
//! There is no command to rename or to remove: a record never changes (DATA_MODEL §3.6), and a file goes with its block, whose
//! history still has it.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::Serialize;
use tabula_core::Uuid;
use ts_rs::TS;

use super::notes::parse;
use super::{CommandError, ErrorCode};
use crate::files::Show;
use crate::state::AppState;
use crate::state::files::{FileError, Found, MAX_EXPORT, MAX_PIECE, Opening};

/// Blocks of one note with a file.
const MAX_IDS: usize = 2_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum FileRefusal {
    /// The page is gone for good.
    PageMissing,
    /// It is in "Recently deleted".
    PageDeleted,
    /// Not a page with a text.
    NotANote,
    Empty,
    /// More than 2 GB.
    TooLarge,
    /// A folder, or something else without content.
    NotAFile,
    /// It cannot be read: gone, forbidden, or held by another program.
    Unreadable,
    /// Another program wrote into it meanwhile. Try again.
    ChangedWhileCopied,
    DiskFull,
    /// Cancelled, finished already, forgotten for ten minutes, or the data was closed.
    UploadEnded,
    /// A piece that does not follow the ones before it.
    WrongPlace,
    /// Not base64, or a piece of more than 4 MB.
    Malformed,
    /// Sixteen at a time.
    TooManyUploads,
    /// No record with this ID, or its page is gone.
    NotFound,
    /// The record is here, the file is not.
    FileMissing,
    /// The file is not what it was when it was added.
    FileDamaged,
    /// Never for another program: "Update Tabula to open this", or an AI page.
    NotOpenable,
    /// The working copy was not changed.
    NothingNew,
    /// Another program has the working copy open.
    InUse,
    /// A dialog is open already.
    Busy,
    /// There is no window for a dialog.
    NotAvailable,
}

/// How the block shows it. A player that cannot play the file shows the card, too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum FileShow {
    Picture,
    Sound,
    Video,
    /// A picture above 100 megapixels or 200 MB: a card, and a place of that size until then.
    TooLarge,
    Card,
}

/// A file of a page. For picture, sound and video the address is `convertFileSrc(id, "tabula-file")`.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FileView {
    /// Of the page's own record. A block that names another one can be given this.
    pub id: String,
    /// With its real ending. Isolate the direction of the text.
    pub file_name: String,
    pub byte_count: u64,
    pub mime_type: String,
    pub show: FileShow,
    /// The size of a picture as it stands upright, for its place while it loads. Then the file itself counts.
    pub pixel_width: Option<u32>,
    pub pixel_height: Option<u32>,
    /// "This file is not on this computer."
    pub is_missing: bool,
    /// Another program has changed it: offer `keepNewVersion` and `discardNewVersion`.
    pub has_new_version: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PickedFile {
    /// For `finishUpload`, `uploadProgress` and `cancelUpload`.
    pub upload: String,
    pub file_name: String,
    /// For the progress.
    pub byte_count: u64,
}

macro_rules! answers {
    ($($(#[$meta:meta])* enum $name:ident { $($(#[$case_meta:meta])* $case:ident { $($(#[$field_meta:meta])* $field:ident: $type:ty),* $(,)? }),* $(,)? })*) => {$(
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq, Serialize, TS)]
        #[serde(tag = "status", rename_all = "camelCase", rename_all_fields = "camelCase")]
        pub enum $name {
            $($(#[$case_meta])* $case { $($(#[$field_meta])* $field: $type),* },)*
            /// Nothing has changed.
            Refused { reason: FileRefusal },
        }

        impl From<FileRefusal> for $name {
            fn from(reason: FileRefusal) -> Self {
                $name::Refused { reason }
            }
        }
    )*};
}

answers! {
    enum PickAnswer {
        /// Empty when it was cancelled. Finish them one after the other, in this order.
        Picked { files: Vec<PickedFile> },
    }

    enum BeginAnswer {
        Begun { upload: String },
    }

    enum PieceAnswer {
        /// The bytes so far, which is the place of the next piece.
        Copied { bytes: u64 },
    }

    enum AddFileAnswer {
        /// File and record are on the disk: now a block may name it.
        Added { file: FileView },
    }

    enum CopyFilesAnswer {
        /// In the order of the IDs. `null`: nobody has that file any more.
        Copied { files: Vec<Option<FileView>> },
    }

    enum OpenFileAnswer {
        Opened {},
        /// The student chose that instead, before a program, a script or a shortcut.
        ShownInFolder {},
        Cancelled {},
    }

    enum DiscardAnswer {
        /// The copy is gone. `beside`: other files that were saved in its folder and are still there. Name them: "Your changes
        /// were discarded. Other files you saved in the same folder are still there: essay.pdf", with "Show in folder"
        /// (`showFile`).
        Discarded { beside: Vec<String> },
    }

    enum FileAnswer {
        Done {},
        Cancelled {},
    }
}

/// A refusal is an answer, a failure is not.
fn answer<T, A: From<FileRefusal>>(
    result: Result<T, FileError>,
    done: impl FnOnce(T) -> A,
) -> Result<A, CommandError> {
    match result {
        Ok(result) => Ok(done(result)),
        Err(FileError::Refused(reason)) => Ok(reason.into()),
        Err(FileError::Failed(error)) => Err(error),
    }
}

fn view(found: Found) -> FileView {
    let record = found.record;
    FileView {
        id: record.id.to_string(),
        file_name: record.file_name,
        byte_count: record.byte_count,
        mime_type: record.mime_type,
        show: match found.show {
            Show::Picture => FileShow::Picture,
            Show::Sound => FileShow::Sound,
            Show::Video => FileShow::Video,
            Show::TooLarge => FileShow::TooLarge,
            Show::Card => FileShow::Card,
        },
        pixel_width: record.pixels.map(|(width, _)| width),
        pixel_height: record.pixels.map(|(_, height)| height),
        is_missing: found.is_missing,
        has_new_version: found.has_new_version,
    }
}

fn parse_all(ids: &[String]) -> Result<Vec<Uuid>, CommandError> {
    if ids.len() > MAX_IDS {
        let message = "Too many files in one call.";
        return Err(CommandError::new(ErrorCode::InvalidArgument, message));
    }
    ids.iter().map(|id| parse(id)).collect()
}

pub fn pick_files(
    state: &AppState,
    page: &str,
    only_pictures: bool,
) -> Result<PickAnswer, CommandError> {
    answer(state.pick_files(parse(page)?, only_pictures), |files| {
        let file = |(id, file_name, byte_count): (Uuid, String, u64)| PickedFile {
            upload: id.to_string(),
            file_name,
            byte_count,
        };
        PickAnswer::Picked {
            files: files.into_iter().map(file).collect(),
        }
    })
}

pub fn begin_upload(state: &AppState, page: &str, name: &str) -> Result<BeginAnswer, CommandError> {
    answer(state.begin_upload(parse(page)?, name), |id| {
        BeginAnswer::Begun {
            upload: id.to_string(),
        }
    })
}

// shortcut: base64 in JSON like the updates of a note, about a third more to move; take `tauri::ipc::Request` with raw bytes if
// large files dropped into a note turn out to be slow.
pub fn upload_piece(
    state: &AppState,
    upload: &str,
    at: u64,
    piece: &str,
) -> Result<PieceAnswer, CommandError> {
    let upload = parse(upload)?;
    let malformed = Ok(FileRefusal::Malformed.into());
    // Before the memory for it is taken.
    if piece.len() > MAX_PIECE.div_ceil(3) * 4 {
        return malformed;
    }
    let Ok(piece) = STANDARD.decode(piece) else {
        return malformed;
    };
    let copied = |bytes| PieceAnswer::Copied { bytes };
    answer(state.upload_piece(upload, at, &piece), copied)
}

pub fn upload_progress(state: &AppState, upload: &str) -> Result<PieceAnswer, CommandError> {
    let copied = |bytes| PieceAnswer::Copied { bytes };
    answer(state.upload_progress(parse(upload)?), copied)
}

fn added(found: Found) -> AddFileAnswer {
    AddFileAnswer::Added { file: view(found) }
}

pub fn finish_upload(state: &AppState, upload: &str) -> Result<AddFileAnswer, CommandError> {
    let stored = state.finish_upload(parse(upload)?);
    answer(stored, added)
}

pub fn page_files(
    state: &AppState,
    page: &str,
    ids: &[String],
) -> Result<Vec<Option<FileView>>, CommandError> {
    let found = state.files_in(parse(page)?, &parse_all(ids)?)?.into_iter();
    Ok(found.map(|found| found.map(view)).collect())
}

pub fn copy_files(
    state: &AppState,
    page: &str,
    ids: &[String],
) -> Result<CopyFilesAnswer, CommandError> {
    let copied = state.copy_files(parse(page)?, &parse_all(ids)?);
    answer(copied, |files| CopyFilesAnswer::Copied {
        files: files.into_iter().map(|found| found.map(view)).collect(),
    })
}

pub fn open_file(
    state: &AppState,
    page: &str,
    id: &str,
    language: &str,
) -> Result<OpenFileAnswer, CommandError> {
    let opened = state.open_file(parse(page)?, parse(id)?, language);
    answer(opened, |opened| match opened {
        Opening::Opened => OpenFileAnswer::Opened {},
        Opening::ShownInFolder => OpenFileAnswer::ShownInFolder {},
        Opening::Cancelled => OpenFileAnswer::Cancelled {},
    })
}

pub fn show_file(state: &AppState, page: &str, id: &str) -> Result<FileAnswer, CommandError> {
    answer(state.show_file(parse(page)?, parse(id)?), |()| {
        FileAnswer::Done {}
    })
}

pub fn save_file(state: &AppState, page: &str, id: &str) -> Result<FileAnswer, CommandError> {
    answer(state.save_file(parse(page)?, parse(id)?), |is_saved| {
        if is_saved {
            FileAnswer::Done {}
        } else {
            FileAnswer::Cancelled {}
        }
    })
}

/// A picture as a data address, by the rule of `tabula-file:` and of `attachment_in` (also of another page). The page may show it by `tabula-file:`, but may not read it there.
pub fn page_picture(
    state: &AppState,
    page: &str,
    id: &str,
) -> Result<Option<String>, CommandError> {
    // A picture that cannot be given is named in the export instead.
    let picture = state.picture(parse(page)?, parse(id)?).ok();
    Ok(picture.map(|(mime, bytes)| format!("data:{mime};base64,{}", STANDARD.encode(bytes))))
}

/// What an export writes: a text, or the bytes of a base64.
pub struct Export<'a> {
    pub file_name: &'a str,
    pub extension: &'a str,
    pub data: String,
    pub is_binary: bool,
}

/// An exported note, and the files that it links, by the names that the links use.
pub fn export_file(
    state: &AppState,
    page: &str,
    export: Export<'_>,
    folder: &str,
    ids: &[String],
    names: &[String],
) -> Result<FileAnswer, CommandError> {
    let ids = parse_all(ids)?;
    if ids.len() != names.len() {
        return Ok(FileRefusal::Malformed.into());
    }
    let files: Vec<(Uuid, &str)> = ids
        .into_iter()
        .zip(names.iter().map(String::as_str))
        .collect();
    // Before the memory for the bytes is taken: base64 has four letters for three.
    let most = if export.is_binary {
        MAX_EXPORT.div_ceil(3) * 4
    } else {
        MAX_EXPORT
    };
    if export.data.len() > most {
        return Ok(FileRefusal::TooLarge.into());
    }
    let data = if export.is_binary {
        match STANDARD.decode(&export.data) {
            Ok(bytes) => bytes,
            Err(_) => return Ok(FileRefusal::Malformed.into()),
        }
    } else {
        export.data.into_bytes()
    };
    let exported = state.export_file(
        parse(page)?,
        export.file_name,
        export.extension,
        data,
        parse(folder)?,
        &files,
    );
    answer(exported, |is_saved| {
        if is_saved {
            FileAnswer::Done {}
        } else {
            FileAnswer::Cancelled {}
        }
    })
}

pub fn keep_new_version(
    state: &AppState,
    page: &str,
    id: &str,
) -> Result<AddFileAnswer, CommandError> {
    let stored = state.keep_new_version(parse(page)?, parse(id)?);
    answer(stored, added)
}

pub fn discard_new_version(
    state: &AppState,
    page: &str,
    id: &str,
) -> Result<DiscardAnswer, CommandError> {
    let discarded = state.discard_new_version(parse(page)?, parse(id)?);
    answer(discarded, |beside| DiscardAnswer::Discarded { beside })
}
