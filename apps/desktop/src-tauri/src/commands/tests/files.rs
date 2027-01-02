// SPDX-License-Identifier: AGPL-3.0-only
//! Files through the commands and the protocol, with a student who answers the dialogs and a system that opens nothing.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use sha2::{Digest, Sha256};
use tauri::http::{Request, Response};
use yrs::{Doc, Transact, WriteTxn, Xml, XmlElementPrelim, XmlFragment, XmlOut};

use super::super::edits::{history, take_back};
use super::super::files::*;
use super::super::forms::new_id;
use super::super::notes::*;
use super::edits::Run;
use crate::commands::CommandError;
use crate::files::system::{Choice, Desktop, is_from_the_web, mark_as_from_the_web};
use crate::files::{Danger, protocol};
use crate::state::{AppState, Dev, Step};

#[derive(Default)]
struct Screen {
    picks: Vec<PathBuf>,
    save_as: Option<PathBuf>,
    /// The name that the last save dialog offered.
    offered: Option<String>,
    choice: Option<Choice>,
    asked: Vec<(String, Danger)>,
    opened: Vec<PathBuf>,
    shown: Vec<PathBuf>,
    /// The disk cannot keep the mark of the internet.
    has_no_marks: bool,
}

#[derive(Clone, Default)]
struct Student(Arc<Mutex<Screen>>);

impl Student {
    fn screen(&self) -> std::sync::MutexGuard<'_, Screen> {
        self.0.lock().expect("screen")
    }
}

impl Desktop for Student {
    fn pick(&self, _only_pictures: bool) -> Vec<PathBuf> {
        self.screen().picks.clone()
    }
    fn pick_calendar(&self) -> Option<PathBuf> {
        self.screen().picks.first().cloned()
    }
    fn save_as(&self, name: &str) -> Option<PathBuf> {
        self.screen().offered = Some(name.to_owned());
        self.screen().save_as.clone()
    }
    fn ask(&self, name: &str, danger: Danger, _language: &str) -> Choice {
        let mut screen = self.screen();
        screen.asked.push((name.to_owned(), danger));
        screen.choice.unwrap_or(Choice::Cancel)
    }
    fn open(&self, path: &Path) -> std::io::Result<()> {
        assert!(path.is_file());
        self.screen().opened.push(path.to_owned());
        Ok(())
    }
    fn show(&self, path: &Path) -> std::io::Result<()> {
        assert!(path.is_file());
        self.screen().shown.push(path.to_owned());
        Ok(())
    }
    fn mark(&self, path: &Path) -> std::io::Result<()> {
        if self.screen().has_no_marks {
            return Err(std::io::ErrorKind::Unsupported.into());
        }
        mark_as_from_the_web(path)
    }
}

/// A fixture run with a page, somebody at the screen, and a folder of their own.
struct Desk {
    run: Run,
    page: String,
    student: Student,
    own: tempfile::TempDir,
}

impl Desk {
    fn new() -> Self {
        let run = Run::new();
        let student = Student::default();
        run.set_desktop(Box::new(student.clone()));
        let page = new_page(&run);
        Desk {
            run,
            page,
            student,
            own: tempfile::tempdir().expect("directory"),
        }
    }

    fn add(&self, name: &str, bytes: &[u8]) -> FileView {
        upload(&self.run, &self.page, name, bytes)
    }

    /// Through the dialog.
    fn pick(&self, name: &str, bytes: &[u8]) -> FileView {
        let path = self.own.path().join(name);
        fs::write(&path, bytes).expect("file");
        self.student.screen().picks = vec![path];
        let upload = picked(&self.run, &self.page).remove(0).upload;
        added(finish_upload(&self.run, &upload))
    }

    fn stored(&self) -> Vec<PathBuf> {
        let entries = fs::read_dir(self.run.folder().join("attachments"));
        let entries = entries.into_iter().flatten();
        entries.map(|entry| entry.expect("entry").path()).collect()
    }

    fn view(&self, id: &str) -> Option<FileView> {
        let ids = [id.to_owned()];
        let files = page_files(&self.run, &self.page, &ids).expect("no failure");
        files.into_iter().next().expect("one answer")
    }

    fn open(&self, id: &str) -> OpenFileAnswer {
        open_file(&self.run, &self.page, id, "sk").expect("no failure")
    }

    fn get(&self, id: &str) -> Response<Vec<u8>> {
        get(&self.run, id, &[])
    }
}

/// Without changed files.
fn purge_page(state: &AppState, id: &str) -> Result<PageAnswer, super::CommandError> {
    Ok(match super::super::notes::purge_page(state, id, &[])? {
        PurgeAnswer::Saved(saved) => PageAnswer::Saved(saved),
        PurgeAnswer::Refused { reason } => PageAnswer::Refused { reason },
        unconfirmed => panic!("{unconfirmed:?}"),
    })
}

fn new_page(state: &AppState) -> String {
    let form = PageInput {
        title: "Vektory".to_owned(),
        icon: None,
        paper: None,
        subject_id: None,
        parent_page_id: None,
        spell_language: "sk".to_owned(),
    };
    match create_page(state, &form).expect("no failure") {
        PageAnswer::Saved(saved) => saved.id,
        refused => panic!("{refused:?}"),
    }
}

#[track_caller]
fn begun(state: &AppState, page: &str, name: &str) -> String {
    match begin_upload(state, page, name).expect("no failure") {
        BeginAnswer::Begun { upload } => upload,
        refused => panic!("{refused:?}"),
    }
}

#[track_caller]
fn added(answer: Result<AddFileAnswer, super::CommandError>) -> FileView {
    match answer.expect("no failure") {
        AddFileAnswer::Added { file, .. } => file,
        refused => panic!("{refused:?}"),
    }
}

#[track_caller]
fn picked(state: &AppState, page: &str) -> Vec<PickedFile> {
    match pick_files(state, page, false).expect("no failure") {
        PickAnswer::Picked { files } => files,
        refused => panic!("{refused:?}"),
    }
}

fn piece(state: &AppState, upload: &str, at: u64, bytes: &[u8]) -> PieceAnswer {
    upload_piece(state, upload, at, &STANDARD.encode(bytes)).expect("no failure")
}

#[track_caller]
fn upload(state: &AppState, page: &str, name: &str, bytes: &[u8]) -> FileView {
    let upload = begun(state, page, name);
    let mut at = 0;
    for part in bytes.chunks(1_000_000) {
        let answer = piece(state, &upload, at, part);
        at += part.len() as u64;
        assert_eq!(answer, PieceAnswer::Copied { bytes: at });
    }
    added(finish_upload(state, &upload))
}

fn get(state: &AppState, id: &str, headers: &[(&str, &str)]) -> Response<Vec<u8>> {
    let mut request = Request::builder().uri(format!("tabula-file://localhost/{id}"));
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let request = request.body(Vec::new()).expect("request");
    protocol::answer(Some(state), "main", &request)
}

fn header<'a>(response: &'a Response<Vec<u8>>, name: &str) -> Option<&'a str> {
    response.headers().get(name)?.to_str().ok()
}

fn png() -> Vec<u8> {
    let mut png = crate::files::tests::png(8, 6);
    png.extend((0..5_000_u32).map(|n| (n % 251) as u8));
    png
}

/// Puts a block with the file at the end of the note, as the editor does.
fn put_block(state: &AppState, page: &str, attachment: &str) -> WriteAnswer {
    let OpenedNote::Editor {
        session, updates, ..
    } = open_note(state, page).expect("opened")
    else {
        panic!("not an editor")
    };
    let doc = load(&updates);
    let update = {
        let mut txn = doc.transact_mut();
        let root = txn.get_or_insert_xml_fragment("default");
        let block = root.push_back(&mut txn, XmlElementPrelim::empty("image"));
        block.insert_attribute(&mut txn, "attachmentId", attachment);
        txn.encode_update_v1()
    };
    let operation = NoteOperationInput {
        id: new_id().expect("id").to_string(),
        update: STANDARD.encode(update),
        is_edit: true,
    };
    let answer = write_note(state, &session, 0, &[operation]).expect("no failure");
    close_note(state, &session).expect("closed");
    answer
}

fn load(updates: &[String]) -> Doc {
    use yrs::updates::decoder::Decode;
    let doc = Doc::new();
    for update in updates {
        let update = STANDARD.decode(update).expect("base64");
        let update = yrs::Update::decode_v1(&update).expect("update");
        doc.transact_mut().apply_update(update).expect("applied");
    }
    doc
}

/// The files that the blocks of a note name.
fn named(state: &AppState, page: &str) -> Vec<String> {
    let OpenedNote::Editor {
        updates, session, ..
    } = open_note(state, page).expect("opened")
    else {
        panic!("not an editor")
    };
    close_note(state, &session).expect("closed");
    let doc = load(&updates);
    let root = doc.get_or_insert_xml_fragment("default");
    let txn = doc.transact();
    let id = |node: XmlOut| match node {
        XmlOut::Element(block) => block.get_attribute(&txn, "attachmentId"),
        _ => None,
    };
    let ids = root.children(&txn).filter_map(id);
    ids.map(|id| id.to_string(&txn)).collect()
}

#[test]
fn a_file_of_each_way_in_is_stored_once_and_shown() {
    let desk = Desk::new();
    let dropped = desk.add("obrázok.png", &png());
    let picked = desk.pick("Ďalší obrázok, 2.png", &png());
    assert_eq!(desk.stored().len(), 1);
    let name = desk.stored()[0].file_name().expect("name").to_owned();
    let hash: String = Sha256::digest(png())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(name.to_str(), Some(&*hash));
    assert_eq!(
        dropped,
        FileView {
            id: dropped.id.clone(),
            file_name: "obrázok.png".to_owned(),
            byte_count: png().len() as u64,
            mime_type: "image/png".to_owned(),
            show: FileShow::Picture,
            pixel_width: Some(8),
            pixel_height: Some(6),
            is_missing: false,
            has_new_version: false,
        }
    );
    assert_eq!(picked.file_name, "Ďalší obrázok, 2.png");
    for file in [&dropped, &picked] {
        assert_eq!(desk.view(&file.id).as_ref(), Some(file));
        assert_eq!(desk.get(&file.id).body(), &png());
    }
    assert_eq!(
        put_block(&desk.run, &desk.page, &dropped.id),
        WriteAnswer::Stored { stored: 1 }
    );
    assert_eq!(named(&desk.run, &desk.page), [&*dropped.id]);

    // Taking the picture out is the editor's undo: the planner's goes past it.
    let undo = history(&desk.run).expect("history").undo;
    assert_eq!(undo.as_deref(), Some("page.create"));
}

#[test]
fn an_upload_is_refused_with_its_reason_and_leaves_nothing() {
    let desk = Desk::new();
    let (state, page) = (&*desk.run, &*desk.page);
    let no = |reason| PieceAnswer::Refused { reason };
    let id = begun(state, page, "a.txt");
    assert_eq!(piece(state, &id, 1, b"x"), no(FileRefusal::WrongPlace));
    assert_eq!(
        piece(state, &id, 0, b"abc"),
        PieceAnswer::Copied { bytes: 3 }
    );
    assert_eq!(
        piece(state, &id, 0, b"abc"),
        no(FileRefusal::WrongPlace),
        "sent twice"
    );
    assert_eq!(
        upload_progress(state, &id).expect("answer"),
        PieceAnswer::Copied { bytes: 3 }
    );
    let bad = upload_piece(state, &id, 3, "%%%").expect("answer");
    assert_eq!(bad, no(FileRefusal::Malformed));
    let large = "A".repeat(4 * 1024 * 1024 / 3 * 4 + 8);
    let large = upload_piece(state, &id, 3, &large).expect("answer");
    assert_eq!(large, no(FileRefusal::Malformed));
    // None of these ended it.
    assert_eq!(
        piece(state, &id, 3, &[7; 4 * 1024 * 1024]),
        PieceAnswer::Copied { bytes: 4_194_307 }
    );
    assert_eq!(added(finish_upload(state, &id)).byte_count, 4_194_307);
    assert_eq!(
        piece(state, &id, 4_194_307, b"x"),
        no(FileRefusal::UploadEnded)
    );
    let twice = finish_upload(state, &id).expect("answer");
    assert_eq!(twice, FileRefusal::UploadEnded.into());

    let empty = begun(state, page, "a.txt");
    assert_eq!(
        finish_upload(state, &empty).expect("answer"),
        FileRefusal::Empty.into()
    );
    let cancelled = begun(state, page, "a.txt");
    piece(state, &cancelled, 0, b"abc");
    state.cancel_upload(cancelled.parse().expect("id"));
    assert_eq!(
        finish_upload(state, &cancelled).expect("answer"),
        FileRefusal::UploadEnded.into()
    );
    assert_eq!(desk.stored().len(), 1);

    let many: Vec<_> = (0..16).map(|_| begun(state, page, "a.txt")).collect();
    let one_more = begin_upload(state, page, "a.txt").expect("answer");
    assert_eq!(one_more, FileRefusal::TooManyUploads.into());
    state.cancel_upload(many[0].parse().expect("id"));
    let last = begun(state, page, "a.txt");

    // The page goes while a file is on its way.
    piece(state, &last, 0, b"abc");
    delete_page(state, page).expect("deleted");
    assert_eq!(
        finish_upload(state, &last).expect("answer"),
        FileRefusal::PageDeleted.into()
    );
    assert_eq!(
        begin_upload(state, page, "a").expect("answer"),
        FileRefusal::PageDeleted.into()
    );
    purge_page(state, page).expect("purged");
    assert_eq!(
        begin_upload(state, page, "a").expect("answer"),
        FileRefusal::PageMissing.into()
    );
    assert_eq!(
        pick_files(state, page, true).expect("answer"),
        FileRefusal::PageMissing.into()
    );
    // Closing the data ends the others.
    state.pause();
    state.reopen().expect("opened");
    assert_eq!(
        piece(state, &many[1], 0, b"x"),
        no(FileRefusal::UploadEnded)
    );
    let left = desk.stored().into_iter();
    let is_partial = |path: &PathBuf| path.to_string_lossy().contains("partial");
    assert_eq!(left.filter(is_partial).count(), 0);
}

#[test]
fn the_dialog_gives_several_files_and_each_its_own_answer() {
    let desk = Desk::new();
    assert_eq!(picked(&desk.run, &desk.page), [], "cancelled");
    let own = desk.own.path();
    fs::write(own.join("a.txt"), "a").expect("file");
    fs::write(own.join("b.txt"), "").expect("file");
    fs::create_dir(own.join("c")).expect("folder");
    let paths = ["a.txt", "b.txt", "c", "gone.txt", "a.txt"].map(|name| own.join(name));
    desk.student.screen().picks = paths.to_vec();
    let files = picked(&desk.run, &desk.page);
    assert_eq!((&*files[0].file_name, files[0].byte_count), ("a.txt", 1));
    // Cancelled before its turn.
    desk.run.cancel_upload(files[4].upload.parse().expect("id"));
    let answers = files
        .iter()
        .map(|file| finish_upload(&desk.run, &file.upload));
    let answers: Vec<_> = answers
        .map(|answer| match answer.expect("no failure") {
            AddFileAnswer::Added { .. } => None,
            AddFileAnswer::Refused { reason } => Some(reason),
        })
        .collect();
    assert_eq!(
        answers,
        [
            None,
            Some(FileRefusal::Empty),
            Some(FileRefusal::NotAFile),
            Some(FileRefusal::Unreadable),
            Some(FileRefusal::UploadEnded),
        ]
    );
    assert_eq!(desk.stored().len(), 1);
    // Nobody is at the screen of a test run.
    let run = AppState::open(own, Dev::default());
    let page = new_page(&run);
    let answer = pick_files(&run, &page, false).expect("no failure");
    assert_eq!(answer, FileRefusal::NotAvailable.into());
    run.close();
}

const POLICY: &str = "default-src 'none'; style-src 'unsafe-inline'; sandbox";

#[test]
fn the_protocol_gives_pictures_sound_and_video_and_nothing_else() {
    let desk = Desk::new();
    let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\"><script>alert(1)</script></svg>";
    let picture = desk.add("a.png", &png());
    let drawing = desk.add("a.html", svg);
    for (file, mime) in [(&picture, "image/png"), (&drawing, "image/svg+xml")] {
        let response = desk.get(&file.id);
        assert_eq!(response.status(), 200);
        assert_eq!(header(&response, "content-type"), Some(mime));
        assert_eq!(header(&response, "x-content-type-options"), Some("nosniff"));
        assert_eq!(header(&response, "content-security-policy"), Some(POLICY));
        assert_eq!(header(&response, "cache-control"), Some("no-store"));
        assert_eq!(header(&response, "access-control-allow-origin"), None);
    }
    // The name does not matter, nor what the record says.
    for (name, bytes) in [
        ("a.png", &b"<!DOCTYPE html><script>alert(1)</script>"[..]),
        ("a.svg", b"<html><svg/></html>"),
        ("a.png", b"MZ\0\0"),
        ("a.pdf", b"%PDF-1.7"),
        ("a.mp4", b"text"),
        ("a.png", &crate::files::tests::png(60_000, 60_000)),
    ] {
        let file = desk.add(name, bytes);
        let response = desk.get(&file.id);
        assert_eq!(
            (response.status().as_u16(), response.body().len()),
            (415, 0),
            "{name}"
        );
        assert_eq!(header(&response, "content-security-policy"), Some(POLICY));
    }
    let huge = desk.add("a.png", &crate::files::tests::png(60_000, 60_000));
    assert_eq!(
        (huge.show, huge.pixel_width),
        (FileShow::TooLarge, Some(60_000))
    );

    let id = &*picture.id;
    // Only as a picture, only for the main window, only to read.
    for (purpose, status) in [
        ("image", 200),
        ("video", 200),
        ("document", 403),
        ("iframe", 403),
        ("script", 403),
        ("empty", 403),
    ] {
        let response = get(&desk.run, id, &[("sec-fetch-dest", purpose)]);
        assert_eq!(response.status(), status, "{purpose}");
    }
    let ask = |label: &str, method: &str, uri: &str| {
        let request = Request::builder().method(method).uri(uri);
        let request = request.body(Vec::new()).expect("request");
        protocol::answer(Some(&desk.run), label, &request)
    };
    let good = format!("tabula-file://localhost/{id}");
    assert_eq!(ask("main", "GET", &good).status(), 200);
    assert_eq!(ask("note-1", "GET", &good).status(), 403);
    for method in ["POST", "PUT", "DELETE", "OPTIONS"] {
        assert_eq!(ask("main", method, &good).status(), 405);
    }
    let head = ask("main", "HEAD", &good);
    assert_eq!((head.status().as_u16(), head.body().len()), (200, 0));
    assert_eq!(
        header(&head, "content-length"),
        Some(&*png().len().to_string())
    );
    let request = Request::builder()
        .uri(&good)
        .body(Vec::new())
        .expect("request");
    assert_eq!(
        protocol::answer(None, "main", &request).status(),
        403,
        "not open yet"
    );
    let unknown = new_id().expect("id").to_string();
    for path in [
        "",
        "/",
        "/x",
        &*format!("/{unknown}"),
        &*format!("/{id}/"),
        &*format!("//{id}"),
        &*format!("/{id}?x"),
        &*format!("/{id}/../../tabula.db"),
        "/..%2F..%2Ftabula.db",
        "/C:%5CWindows%5Cwin.ini",
        &*format!("/%7B{id}%7D"),
    ] {
        let uri = format!("tabula-file://localhost{path}");
        assert_eq!(ask("main", "GET", &uri).status(), 404, "{path}");
    }
}

/// What is no record of a live or deleted page, or a kind that is never shown.
#[test]
fn the_protocol_refuses_ai_pages_foreign_files_and_purged_ones() {
    let desk = Desk::new();
    let file = desk.add("a.png", &png());
    let sql = |sql: &str| {
        let conn = rusqlite::Connection::open(desk.run.folder().join("tabula.db")).expect("open");
        conn.busy_timeout(Duration::from_secs(5)).expect("wait");
        conn.execute_batch(sql).expect("done");
    };
    for (kind, status) in [
        ("aiPage", 404),
        ("hologram", 404),
        ("aiInfographic", 200),
        ("file", 200),
    ] {
        sql(&format!("UPDATE attachments SET kind = '{kind}'"));
        assert_eq!(desk.get(&file.id).status(), status, "{kind}");
        let view = desk.view(&file.id).expect("a record");
        assert_eq!(view.show == FileShow::Card, status == 404);
        if status == 404 {
            assert_eq!(
                desk.open(&file.id),
                FileRefusal::NotOpenable.into(),
                "{kind}"
            );
        }
    }
    // Another profile, with an ID from this one.
    let other = tempfile::tempdir().expect("directory");
    let theirs = AppState::open(other.path(), Dev::default());
    new_page(&theirs);
    assert_eq!(get(&theirs, &file.id, &[]).status(), 404);
    let ids = [file.id.clone()];
    assert_eq!(
        page_files(&theirs, &desk.page, &ids).expect("answer"),
        [None]
    );
    theirs.close();

    // The file is not what it was.
    let stored = desk.stored().remove(0);
    let good = fs::read(&stored).expect("file");
    let mut bad = good.clone();
    *bad.last_mut().expect("bytes") ^= 1;
    fs::write(&stored, bad).expect("changed");
    assert_eq!(desk.get(&file.id).status(), 500);
    assert_eq!(desk.open(&file.id), FileRefusal::FileDamaged.into());
    fs::remove_file(&stored).expect("gone");
    assert_eq!(desk.get(&file.id).status(), 404);
    let view = desk.view(&file.id).expect("a record");
    assert!(view.is_missing && view.show == FileShow::Card);
    assert_eq!(
        (view.pixel_width, view.pixel_height),
        (Some(8), Some(6)),
        "keeps its place"
    );
    assert_eq!(desk.open(&file.id), FileRefusal::FileMissing.into());
    // A record that lies about the size: the file wins.
    fs::write(&stored, good).expect("back");
    sql("UPDATE attachments SET pixel_width = 100000, pixel_height = 100000");
    assert_eq!(
        desk.view(&file.id).expect("a record").show,
        FileShow::Picture
    );
    sql("UPDATE attachments SET pixel_width = NULL");
    let view = desk.view(&file.id).expect("a record");
    assert_eq!((view.pixel_width, view.pixel_height), (None, None));

    // The trash still shows it, a purge does not.
    delete_page(&desk.run, &desk.page).expect("deleted");
    assert_eq!(desk.get(&file.id).status(), 200);
    purge_page(&desk.run, &desk.page).expect("purged");
    assert_eq!(desk.get(&file.id).status(), 404);
    assert_eq!(desk.view(&file.id), None);
    assert_eq!(desk.open(&file.id), FileRefusal::NotFound.into());
}

#[test]
fn a_player_gets_parts() {
    let desk = Desk::new();
    let mut film = b"\0\0\0\x14ftypisom\0\0\0\0isom".to_vec();
    film.extend((0..2_500_000_u32).map(|n| (n % 253) as u8));
    let length = film.len();
    let file = desk.add("a.mp4", &film);
    assert_eq!((file.show, file.pixel_width), (FileShow::Video, None));
    let part = |range: &str| get(&desk.run, &file.id, &[("range", range)]);
    for (range, first, last) in [
        ("bytes=0-", 0, 1_048_575),
        ("bytes=0-1", 0, 1),
        ("bytes=2000000-", 2_000_000, length - 1),
        ("bytes=-5", length - 5, length - 1),
        ("bytes=5-99999999999", 5, 5 + 1_048_575),
        ("bytes=-99999999999", 0, 1_048_575),
    ] {
        let response = part(range);
        assert_eq!(response.status(), 206, "{range}");
        assert_eq!(response.body(), &film[first..=last], "{range}");
        let expected = format!("bytes {first}-{last}/{length}");
        assert_eq!(header(&response, "content-range"), Some(&*expected));
        assert_eq!(
            header(&response, "content-length"),
            Some(&*(last - first + 1).to_string())
        );
        assert_eq!(header(&response, "content-type"), Some("video/mp4"));
        assert_eq!(header(&response, "accept-ranges"), Some("bytes"));
    }
    for range in [
        &*format!("bytes={length}-"),
        "bytes=5-4",
        "bytes=-0",
        "bytes=-",
        "bytes=",
        "bytes=0-1,5-6",
        "bytes=+1-2",
        "bytes= 0-1",
        "bytes=99999999999999999999999-",
        "items=0-1",
        "x",
    ] {
        let response = part(range);
        assert_eq!(
            (response.status().as_u16(), response.body().len()),
            (416, 0),
            "{range}"
        );
        assert_eq!(
            header(&response, "content-range"),
            Some(&*format!("bytes */{length}"))
        );
    }
    // Without a range only what may be in the memory.
    let grow = |bytes: u64| {
        let stored = fs::File::options()
            .write(true)
            .open(&desk.stored()[0])
            .expect("file");
        stored.set_len(bytes).expect("sparse");
        let conn = rusqlite::Connection::open(desk.run.folder().join("tabula.db")).expect("open");
        let sql = format!("UPDATE attachments SET byte_count = {bytes}");
        conn.execute_batch(&sql).expect("done");
    };
    assert_eq!(desk.get(&file.id).body(), &film);
    grow(2 << 30);
    assert_eq!(desk.get(&file.id).status(), 416);
    assert_eq!(part("bytes=2147483640-").body().len(), 8);
}

#[test]
fn a_program_is_asked_about_once_and_nothing_else_is() {
    let desk = Desk::new();
    let security = include_str!("../../../../../../docs/specs/SECURITY.md");
    let (_, part) = security.split_once("### 5.1 ").expect("the section");
    let system = if cfg!(windows) {
        "| Windows, "
    } else {
        "| macOS, "
    };
    let rows = part.lines().filter(|line| line.starts_with(system));
    let endings = rows.flat_map(|row| row.split('`').nth(1).expect("types").split(' '));
    let mut count = 0;
    for ending in endings {
        // The same bytes each time: the answer is for this file under this kind of name.
        let file = desk.add(&format!("Úloha{ending}"), b"same text");
        desk.student.screen().choice = Some(Choice::Cancel);
        assert_eq!(
            desk.open(&file.id),
            OpenFileAnswer::Cancelled {},
            "{ending}"
        );
        desk.student.screen().choice = Some(Choice::ShowInFolder);
        assert_eq!(desk.open(&file.id), OpenFileAnswer::ShownInFolder {});
        assert_eq!(desk.student.screen().shown.len(), 1);
        assert!(desk.student.screen().opened.is_empty(), "{ending}");
        desk.student.screen().choice = Some(Choice::Open);
        for _ in 0..3 {
            assert_eq!(desk.open(&file.id), OpenFileAnswer::Opened {});
        }
        let mut screen = desk.student.screen();
        assert_eq!(screen.asked.len(), 3, "{ending}: never again after the yes");
        assert_eq!(screen.asked[0].0, format!("Úloha{ending}"));
        assert_eq!(screen.opened.len(), 3);
        *screen = Screen::default();
        count += 1;
    }
    assert!(count > 20, "{count}");
    for name in ["a.docm", "a.html", "a.svg", "a.java", "a.xyz", "a", "a.iso"] {
        let file = desk.add(name, b"text");
        assert_eq!(desk.open(&file.id), OpenFileAnswer::Opened {}, "{name}");
    }
    assert!(desk.student.screen().asked.is_empty());
    // The name says one thing, the bytes another.
    let file = desk.add("photo\u{202E}gnp.txt", b"MZ\x90\0\x03\0\0\0");
    assert_eq!(desk.open(&file.id), OpenFileAnswer::Cancelled {});
    let asked = desk.student.screen().asked.clone();
    assert_eq!(asked, [("photognp.txt".to_owned(), Danger::Program)]);
    // Other bytes under a name that was allowed.
    let file = desk.add("Úloha.py", b"other text");
    desk.open(&file.id);
    assert_eq!(desk.student.screen().asked.len(), 2);
}

#[test]
fn another_program_gets_a_copy_and_its_changes_are_offered() {
    let desk = Desk::new();
    let first = desk.pick("Úloha č. 1, nová.txt", b"first");
    let stored = desk.stored().remove(0);
    let opened = || desk.student.screen().opened.last().expect("opened").clone();
    assert_eq!(desk.open(&first.id), OpenFileAnswer::Opened {});
    let copy = opened();
    assert_ne!(copy, stored);
    assert_eq!(copy.file_name().expect("name"), "Úloha č. 1, nová.txt");
    assert_eq!(fs::read(&copy).expect("copy"), b"first");
    assert!(!desk.view(&first.id).expect("record").has_new_version);
    let nothing = keep_new_version(&desk.run, &desk.page, &first.id).expect("answer");
    assert_eq!(nothing, FileRefusal::NothingNew.into());

    // The program saves. The stored file does not change, and opening again does not take the work away.
    fs::write(&copy, "second").expect("saved");
    assert_eq!(fs::read(&stored).expect("stored"), b"first");
    assert!(desk.view(&first.id).expect("record").has_new_version);
    desk.open(&first.id);
    assert_eq!(
        (opened(), fs::read(&copy).expect("copy")),
        (copy.clone(), b"second".to_vec())
    );

    let second = added(keep_new_version(&desk.run, &desk.page, &first.id));
    assert_ne!(second.id, first.id);
    assert_eq!(second.file_name, first.file_name);
    assert!(!desk.view(&second.id).expect("record").has_new_version);
    assert_eq!(desk.stored().len(), 2, "the old one stays for the history");
    // The program still has the old copy open and saves once more. That is a change of the new file.
    fs::write(&copy, "third, and longer").expect("saved");
    assert!(desk.view(&second.id).expect("record").has_new_version);
    let third = added(keep_new_version(&desk.run, &desk.page, &second.id));
    fs::write(&copy, "fourth").expect("saved");
    assert!(desk.view(&third.id).expect("record").has_new_version);
    // The same length and only another content.
    fs::write(&copy, "third, and LONGER").expect("saved");
    assert!(desk.view(&third.id).expect("record").has_new_version);

    let done = discard_new_version(&desk.run, &desk.page, &third.id).expect("answer");
    assert_eq!(done, DiscardAnswer::Discarded { beside: vec![] });
    assert!(!copy.exists());
    assert!(!desk.view(&third.id).expect("record").has_new_version);
    desk.open(&third.id);
    assert_eq!(fs::read(opened()).expect("copy"), b"third, and longer");

    // A purge takes the unchanged copies with it.
    delete_page(&desk.run, &desk.page).expect("deleted");
    purge_page(&desk.run, &desk.page).expect("purged");
    assert!(!opened().exists());
}

/// Same length, same time: only the hash tells.
#[test]
fn a_change_is_told_by_the_content_and_not_by_the_time() {
    let desk = Desk::new();
    let file = desk.add("a.txt", b"first");
    desk.open(&file.id);
    let copy = desk.student.screen().opened[0].clone();
    let time = fs::metadata(&copy)
        .and_then(|data| data.modified())
        .expect("time");
    fs::write(&copy, "FIRST").expect("saved");
    let set = fs::File::options().write(true).open(&copy).expect("open");
    set.set_modified(time).expect("set");
    drop(set);
    assert!(desk.view(&file.id).expect("record").has_new_version);
    // And a program that only touches it has changed nothing.
    fs::write(&copy, "first").expect("saved");
    assert!(!desk.view(&file.id).expect("record").has_new_version);
}

/// Each version has a copy of its own, and each can be changed, kept and discarded without the others.
#[test]
fn versions_do_not_share_their_copies() {
    let desk = Desk::new();
    let opened = || desk.student.screen().opened.last().expect("opened").clone();
    let first = desk.add("a.txt", b"first");
    desk.open(&first.id);
    let second_copy = opened();
    fs::write(&second_copy, "second").expect("saved");
    let second = added(keep_new_version(&desk.run, &desk.page, &first.id));
    desk.open(&first.id);
    let first_copy = opened();
    desk.open(&second.id);
    assert_eq!(opened(), second_copy);
    assert_ne!(first_copy, second_copy);
    fs::write(&first_copy, "another way").expect("saved");
    assert!(desk.view(&first.id).expect("record").has_new_version);
    assert!(!desk.view(&second.id).expect("record").has_new_version);
    let branch = added(keep_new_version(&desk.run, &desk.page, &first.id));
    fs::write(&second_copy, "second, later").expect("saved");
    discard_new_version(&desk.run, &desk.page, &branch.id).expect("answer");
    discard_new_version(&desk.run, &desk.page, &first.id).expect("answer");
    assert_eq!(fs::read(&second_copy).expect("copy"), b"second, later");
    assert!(desk.view(&second.id).expect("record").has_new_version);
}

#[test]
fn a_copy_is_saved_where_no_mark_can_be() {
    let desk = Desk::new();
    let file = desk.add("a.txt", b"dropped");
    let stick = desk.own.path().join("a.txt");
    // A file of the student with the name that the app once used for its own.
    let other = desk.own.path().join("a.txt.partial");
    fs::write(&other, "of the student").expect("file");
    {
        let mut screen = desk.student.screen();
        screen.has_no_marks = true;
        screen.save_as = Some(stick.clone());
    }
    let answer = save_file(&desk.run, &desk.page, &file.id).expect("answer");
    assert_eq!(answer, FileAnswer::Done {});
    assert_eq!(fs::read(&stick).expect("saved"), b"dropped");
    assert_eq!(fs::read(&other).expect("there"), b"of the student");
    assert_eq!(fs::read_dir(desk.own.path()).expect("folder").count(), 2);
    // Another program does not get it without the mark.
    assert!(open_file(&desk.run, &desk.page, &file.id, "sk").is_err());
    assert!(desk.student.screen().opened.is_empty());
}

#[test]
fn a_start_removes_unchanged_copies_and_never_a_changed_one() {
    let dir = tempfile::tempdir().expect("directory");
    let student = Student::default();
    let start = || {
        let state = AppState::open(dir.path(), Dev::default());
        state.set_desktop(Box::new(student.clone()));
        state
    };
    let state = start();
    let page = new_page(&state);
    let files = ["same", "changed", "kept", "beside"];
    let files = files.map(|text| upload(&state, &page, "a.txt", text.as_bytes()).id);
    for id in &files {
        open_file(&state, &page, id, "sk").expect("opened");
    }
    let copies = student.screen().opened.clone();
    fs::write(&copies[1], "new text").expect("saved");
    fs::write(&copies[2], "newer text").expect("saved");
    added(keep_new_version(&state, &page, &files[2]));
    let beside = copies[3].with_file_name("Notes of the student.txt");
    fs::write(&beside, "saved as").expect("saved");
    state.close();

    let state = start();
    // Before the first copy is opened, whatever comes first.
    open_file(&state, &page, &files[0], "sk").expect("opened");
    let is_there: Vec<bool> = copies.iter().map(|copy| copy.exists()).collect();
    assert_eq!(is_there, [true, true, false, false]);
    assert_eq!(fs::read(&copies[1]).expect("copy"), b"new text");
    assert!(beside.exists());
    let marks = fs::read_dir(dir.path().join("opened")).expect("folder");
    let marks = marks.filter(|entry| {
        let path = entry.as_ref().expect("entry").path();
        path.extension().is_some_and(|end| end == "owner")
    });
    assert_eq!(
        marks.count(),
        3,
        "opened again, changed, and with a file beside it"
    );
    state.close();
}

#[test]
fn a_file_from_the_internet_stays_marked() {
    let desk = Desk::new();
    let source = desk.own.path().join("a.docm");
    fs::write(&source, "text").expect("file");
    let add = || {
        desk.student.screen().picks = vec![source.clone()];
        let upload = picked(&desk.run, &desk.page).remove(0).upload;
        added(finish_upload(&desk.run, &upload))
    };
    let own = add();
    mark_as_from_the_web(&source).expect("marked");
    let foreign = add();
    // Nobody can say where these came from.
    let dropped = desk.add("b.docm", b"text");
    for (file, is_marked) in [(own, false), (foreign, true), (dropped, true)] {
        desk.open(&file.id);
        let copy = desk.student.screen().opened.last().expect("opened").clone();
        assert_eq!(is_from_the_web(&copy), is_marked);
        assert!(!desk.view(&file.id).expect("record").has_new_version);
        let saved = desk.own.path().join("saved.docm");
        desk.student.screen().save_as = Some(saved.clone());
        let answer = save_file(&desk.run, &desk.page, &file.id).expect("answer");
        assert_eq!(answer, FileAnswer::Done {});
        assert_eq!(is_from_the_web(&saved), is_marked);
        assert_eq!(fs::read(&saved).expect("saved"), b"text");
        fs::remove_file(&saved).expect("clear");
    }
    desk.student.screen().save_as = None;
    let file = desk.add("c.txt", b"text");
    let answer = save_file(&desk.run, &desk.page, &file.id).expect("answer");
    assert_eq!(answer, FileAnswer::Cancelled {});
}

#[test]
fn pasting_into_another_page_gives_it_records_of_its_own() {
    let desk = Desk::new();
    let file = desk.add("a.png", &png());
    let other = new_page(&desk.run);
    let gone = new_id().expect("id").to_string();
    let ids = [file.id.clone(), gone, file.id.clone()];
    let CopyFilesAnswer::Copied { files, .. } =
        copy_files(&desk.run, &other, &ids).expect("answer")
    else {
        panic!("refused")
    };
    let own = files[0].clone().expect("a record");
    assert_ne!(own.id, file.id);
    assert_eq!((&files[1], &files[2]), (&None, &files[0]));
    assert_eq!((own.pixel_width, own.show), (Some(8), FileShow::Picture));
    delete_page(&desk.run, &desk.page).expect("deleted");
    purge_page(&desk.run, &desk.page).expect("purged");
    assert_eq!(desk.get(&own.id).body(), &png());
    // A block that still names the first one means the page's own.
    let found = page_files(&desk.run, &other, &ids[..1]).expect("answer");
    assert_eq!(found[0].as_ref().expect("a record").id, own.id);
}

#[test]
fn the_policy_of_the_page_is_that_of_the_specification() {
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../../../tauri.conf.json")).expect("JSON");
    let security = &config["app"]["security"];
    let own = "'self' tabula-file: http://tabula-file.localhost";
    for policy in ["csp", "devCsp"] {
        let policy = security[policy].as_str().expect("a policy");
        let parts: Vec<_> = policy.split("; ").collect();
        assert!(
            parts.contains(&&*format!("img-src {own} data: blob:")),
            "{policy}"
        );
        assert!(parts.contains(&&*format!("media-src {own}")), "{policy}");
        assert_eq!(policy.matches("tabula-file:").count(), 2, "only there");
        assert!(!policy.contains("asset"), "{policy}");
        // Websites in a note, and no website around the app (SECURITY §4.2). Nothing else of the policy knows an outside address.
        assert!(parts.contains(&"frame-src https:"), "{policy}");
        assert!(parts.contains(&"frame-ancestors 'none'"), "{policy}");
        assert!(parts.contains(&"script-src 'self'"), "{policy}");
        assert_eq!(policy.matches("https:").count(), 1, "{policy}");
    }
    assert!(security.get("assetProtocol").is_none());
    // With it the app itself would be an address that a frame may show (SECURITY §4.2).
    assert!(!include_str!("../../../tauri.conf.json").contains("useHttpsScheme"));
}

/// `TABULA_FILE_REQUESTS` random requests (from `TABULA_FILE_SEED`) to the commands and the protocol, most of them nonsense.
/// None panics; whatever was added is there with its bytes until its page is purged; nothing unknown is ever given out.
#[test]
fn random_requests_never_panic_and_lose_no_file() {
    let number = |name: &str, usual: u32| {
        std::env::var(name).map_or(usual, |text| text.parse().expect("number"))
    };
    let requests = number("TABULA_FILE_REQUESTS", 2_000);
    let mut seed = number("TABULA_FILE_SEED", 0x9e37_79b9);
    let mut random = move |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize % n
    };
    let desk = Desk::new();
    let state = &*desk.run;
    let bad = [
        "",
        "x",
        "00000000-0000-0000-0000-000000000000",
        "\0",
        "..\\..\\tabula.db",
        "' OR 1=1 --",
        "🙂",
    ];
    let names = [
        "a.png",
        "CON",
        "..",
        "a.exe",
        "C:\\Windows\\win.ini",
        "\u{202E}gpj.scr",
        "Žltý kôň 🙂.txt",
        "a:b",
        "",
    ];
    let mut long = "ž".repeat(5_000);
    long.push_str(".svg");
    let contents: [Vec<u8>; 6] = [
        png(),
        b"<svg><a/></svg>".to_vec(),
        b"MZ\0\0".to_vec(),
        b"<html>".to_vec(),
        Vec::new(),
        crate::files::tests::png(u32::MAX, u32::MAX),
    ];
    let mut pages = vec![desk.page.clone(), new_page(state)];
    let mut ids: Vec<String> = bad.iter().map(|id| (*id).to_owned()).collect();
    // Upload, page, the bytes sent.
    let mut uploads: Vec<(String, String, Vec<u8>)> = Vec::new();
    // Record, page, content.
    let mut kept: Vec<(String, String, Vec<u8>)> = Vec::new();
    let mut counts = std::collections::BTreeMap::new();
    for _ in 0..requests {
        let some = |random: &mut dyn FnMut(usize) -> usize, all: &[String]| {
            if all.is_empty() || random(5) == 0 {
                bad[random(bad.len())].to_owned()
            } else {
                all[random(all.len())].clone()
            }
        };
        let page = some(&mut random, &pages);
        let id = some(&mut random, &ids);
        let name = match random(names.len() + 1) {
            at if at < names.len() => names[at],
            _ => &long,
        };
        *desk.student.screen() = Screen {
            choice: [None, Some(Choice::Open), Some(Choice::ShowInFolder)][random(3)],
            save_as: (random(2) == 0).then(|| desk.own.path().join("saved")),
            picks: match random(3) {
                0 => vec![desk.own.path().to_owned()],
                1 => vec![desk.own.path().join("gone"), PathBuf::from("..")],
                _ => Vec::new(),
            },
            ..Screen::default()
        };
        let what = match random(100) {
            0..12 => {
                if let Ok(BeginAnswer::Begun { upload }) = begin_upload(state, &page, name) {
                    uploads.push((upload, page, Vec::new()));
                }
                "begin"
            }
            12..32 if !uploads.is_empty() => {
                let at = random(uploads.len());
                let (upload, _, sent) = &mut uploads[at];
                let part = &contents[random(contents.len())];
                let place = if random(4) == 0 {
                    random(9_999)
                } else {
                    sent.len()
                };
                let piece = if random(9) == 0 {
                    "=!".to_owned()
                } else {
                    STANDARD.encode(part)
                };
                match upload_piece(state, upload, place as u64, &piece) {
                    Ok(PieceAnswer::Copied { bytes }) => {
                        assert_eq!(place, sent.len());
                        sent.extend(part);
                        assert_eq!(bytes, sent.len() as u64);
                    }
                    Ok(PieceAnswer::Refused { .. }) => {}
                    Err(error) => panic!("{error:?}"),
                }
                "piece"
            }
            32..46 if !uploads.is_empty() => {
                let (upload, page, sent) = uploads.swap_remove(random(uploads.len()));
                match finish_upload(state, &upload).expect("no failure") {
                    AddFileAnswer::Added { file, .. } => {
                        assert_eq!(file.byte_count, sent.len() as u64);
                        ids.push(file.id.clone());
                        kept.push((file.id, page, sent));
                    }
                    AddFileAnswer::Refused { .. } => {}
                }
                "finish"
            }
            46..48 => {
                if let Ok(upload) = id.parse() {
                    state.cancel_upload(upload);
                }
                if random(3) == 0 && !uploads.is_empty() {
                    let (upload, ..) = uploads.swap_remove(0);
                    state.cancel_upload(upload.parse().expect("id"));
                }
                "cancel"
            }
            48..52 => {
                if let Ok(PickAnswer::Picked { files }) = pick_files(state, &page, random(2) == 0) {
                    for file in files {
                        let answer = finish_upload(state, &file.upload).expect("no failure");
                        assert!(matches!(answer, AddFileAnswer::Refused { .. }));
                    }
                }
                "pick"
            }
            52..58 => {
                let _ = page_files(state, &page, &[id.clone(), some(&mut random, &ids)]);
                "look"
            }
            58..64 => {
                if let Ok(CopyFilesAnswer::Copied { files, .. }) = copy_files(state, &page, &[id]) {
                    ids.extend(files.into_iter().flatten().map(|file| file.id));
                }
                "copy"
            }
            64..70 => {
                let _ = open_file(state, &page, &id, name);
                let opened = desk.student.screen().opened.clone();
                if random(3) == 0
                    && let Some(copy) = opened.first()
                {
                    fs::write(copy, b"changed").expect("saved");
                }
                "open"
            }
            70..72 => (show_file(state, &page, &id).is_ok(), "show").1,
            72..74 => (save_file(state, &page, &id).is_ok(), "save").1,
            74..77 => {
                if let Ok(AddFileAnswer::Added { file, .. }) = keep_new_version(state, &page, &id) {
                    ids.push(file.id);
                }
                "keep"
            }
            77 => (discard_new_version(state, &page, &id).is_ok(), "discard").1,
            78 => (take_back(state, Step::Undo).is_ok(), "undo").1,
            79 => (take_back(state, Step::Redo).is_ok(), "redo").1,
            80 if random(4) == 0 => {
                let _ = delete_page(state, &page);
                let confirmed = match changed_files(state, &page) {
                    Ok(files) if random(2) == 0 => {
                        files.into_iter().filter_map(|file| file.change).collect()
                    }
                    _ => vec![id],
                };
                let purged = super::super::notes::purge_page(state, &page, &confirmed);
                if let Ok(PurgeAnswer::Saved(_)) = purged {
                    kept.retain(|(_, of, _)| *of != page);
                    pages.retain(|other| *other != page);
                }
                pages.push(new_page(state));
                "purge"
            }
            _ => {
                let range = [
                    "bytes=0-",
                    "bytes=-3",
                    "bytes=9-1",
                    "",
                    "bytes=0-0",
                    "\u{7f}",
                ];
                let range = range[random(range.len())];
                let mut request = Request::builder()
                    .method(["GET", "HEAD", "POST"][random(12).min(2) % 3])
                    .uri(format!(
                        "tabula-file://localhost/{}",
                        id.replace(|c: char| !c.is_ascii_graphic(), "%00")
                    ));
                if random(2) == 0 {
                    request = request.header("range", range);
                }
                // What is no address is refused by the web view.
                if let Ok(request) = request.body(Vec::new()) {
                    let response = protocol::answer(Some(state), "main", &request);
                    let is_known = ids[bad.len()..].contains(&id);
                    assert!(is_known || !response.status().is_success());
                    assert_eq!(header(&response, "x-content-type-options"), Some("nosniff"));
                }
                "protocol"
            }
        };
        *counts.entry(what).or_insert(0) += 1;
    }
    println!("{counts:?}, {} files kept", kept.len());
    state.maintain();
    assert!(kept.len() > 5);
    let hash = |bytes: &[u8]| -> String {
        Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    };
    for (id, page, content) in &kept {
        let found = page_files(state, page, std::slice::from_ref(id)).expect("answer");
        let found = found[0].as_ref().expect("the record");
        assert!(!found.is_missing);
        let stored = desk.run.folder().join("attachments").join(hash(content));
        assert_eq!(&fs::read(stored).expect("the file"), content);
    }
    // And every file is what its name says.
    for path in desk.stored() {
        let name = path
            .file_name()
            .expect("name")
            .to_string_lossy()
            .into_owned();
        if !name.starts_with("partial-") {
            assert_eq!(hash(&fs::read(&path).expect("file")), name);
        }
    }
}

const KILL_DIR: &str = "TABULA_FILE_KILL_DIR";

/// Not a test: the process that the next one kills. Adds files in both ways and puts each into the note.
#[test]
#[ignore = "helper process"]
fn endless_files() {
    let Some(dir) = std::env::var_os(KILL_DIR) else {
        return;
    };
    let dir = Path::new(&dir);
    let state = AppState::open(&dir.join("profile"), Dev::default());
    let student = Student::default();
    state.set_desktop(Box::new(student.clone()));
    let page = pages(&state, &PageScope::Library).expect("list").pages[0]
        .id
        .clone();
    let mut number = u64::from(std::process::id()) << 32;
    // Each line in one piece: killed between two pieces, it would name a file without its ID.
    let tell = |line: String| {
        let told = std::io::stderr().write_all(line.as_bytes());
        told.expect("told");
    };
    tell("\ngo\n".to_owned());
    loop {
        number += 1;
        // Up to 600 KB, every one different.
        let length = 100_000 + usize::try_from(number % 5).expect("small") * 125_000;
        let mut bytes = number.to_le_bytes().repeat(length / 8);
        bytes.push(1);
        let file = if number.is_multiple_of(2) {
            upload(&state, &page, "a.bin", &bytes)
        } else {
            let source = dir.join("source.bin");
            fs::write(&source, &bytes).expect("source");
            student.screen().picks = vec![source];
            let picked = picked(&state, &page).remove(0).upload;
            added(finish_upload(&state, &picked))
        };
        tell(format!("file {}\n", file.id));
        assert!(matches!(
            put_block(&state, &page, &file.id),
            WriteAnswer::Stored { .. }
        ));
        tell(format!("block {}\n", file.id));
    }
}

/// `TABULA_FILE_KILLS=200 cargo test -p tabula-desktop --lib killing_the_app_while -- --nocapture`
#[test]
fn killing_the_app_while_it_copies_leaves_no_record_without_its_file() {
    let kills: u32 =
        std::env::var("TABULA_FILE_KILLS").map_or(8, |text| text.parse().expect("number"));
    let (mut files, mut partial, mut nameless) = (0, 0, 0);
    let mut dir = tempfile::tempdir().expect("directory");
    let mut seed = std::process::id() | 1;
    for kill in 0..kills {
        if kill % 20 == 0 {
            dir = tempfile::tempdir().expect("directory");
            let state = AppState::open(&dir.path().join("profile"), Dev::default());
            new_page(&state);
            state.close();
        }
        let mut child = Command::new(std::env::current_exe().expect("program"))
            .args([
                "commands::tests::files::endless_files",
                "--exact",
                "--ignored",
                "--nocapture",
            ])
            .env(KILL_DIR, dir.path())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("started");
        let mut lines = BufReader::new(child.stderr.take().expect("pipe")).lines();
        let mut told: Vec<String> = Vec::new();
        for line in lines.by_ref() {
            told.push(line.expect("line"));
            if told.last().is_some_and(|line| line == "go") {
                break;
            }
        }
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        std::thread::sleep(Duration::from_micros(u64::from(seed % 250_000)));
        child.kill().expect("killed");
        child.wait().expect("ended");
        told.extend(lines.map_while(Result::ok));
        assert!(
            told.iter().any(|line| line == "go"),
            "kill {kill}: {told:?}"
        );
        assert!(
            !told.iter().any(|line| line.contains("panicked")),
            "{told:?}"
        );

        let folder = dir.path().join("profile/attachments");
        let list = || -> Vec<String> {
            let entries = fs::read_dir(&folder).into_iter().flatten().flatten();
            entries
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect()
        };
        partial += list()
            .iter()
            .filter(|name| name.starts_with("partial-"))
            .count();
        let state = AppState::open(&dir.path().join("profile"), Dev::default());
        let page = pages(&state, &PageScope::Library).expect("list").pages[0]
            .id
            .clone();
        assert!(
            !list().iter().any(|name| name.starts_with("partial-")),
            "kill {kill}"
        );
        for name in list() {
            let bytes = fs::read(folder.join(&name)).expect("file");
            let hash: String = Sha256::digest(bytes)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            assert_eq!(hash, name, "kill {kill}: half a file");
        }
        // Whatever was answered is there; whatever is named has a record, and every record its file.
        let of = |what: &str| -> Vec<String> {
            let ids = told.iter().filter_map(|line| line.strip_prefix(what));
            ids.map(str::to_owned).collect()
        };
        let blocks = named(&state, &page);
        for id in of("block ") {
            assert!(blocks.contains(&id), "kill {kill}: the block of {id}");
        }
        let ids: Vec<String> = of("file ").into_iter().chain(blocks).collect();
        for file in page_files(&state, &page, &ids).expect("answer") {
            assert!(!file.expect("the record").is_missing, "kill {kill}");
        }
        let conn = rusqlite::Connection::open(dir.path().join("profile/tabula.db")).expect("open");
        let query = "SELECT count(DISTINCT sha256) FROM attachments";
        let hashes: u32 = conn.query_row(query, [], |row| row.get(0)).expect("count");
        let hashes = hashes as usize;
        nameless += list().len() - hashes;
        let mut names = conn
            .prepare("SELECT lower(hex(sha256)) FROM attachments")
            .expect("query");
        let names = names
            .query_map([], |row| row.get::<_, String>(0))
            .expect("rows");
        for name in names {
            assert!(
                list().contains(&name.expect("hash")),
                "kill {kill}: a record without its file"
            );
        }
        files = files.max(hashes);
        state.close();
    }
    println!(
        "{kills} kills: {partial} in the middle of a file, {nameless} files (counted at each start) between the file and its \
         record, up to {files} files in one note; none without its record, no record without its file"
    );
}

// Review 2027-01-01 (docs/reviews/2027-01-01-attachments.md).

/// After "Keep the new version" the student takes the block back with undo, or looks at an older version of the note. That
/// block names the first file again.
#[test]
fn review_the_old_file_can_be_opened_after_a_new_version_was_kept() {
    let desk = Desk::new();
    let old = desk.pick("essay.txt", b"first");
    desk.open(&old.id);
    let copy = desk.student.screen().opened[0].clone();
    fs::write(&copy, "second").expect("saved");
    let new = added(keep_new_version(&desk.run, &desk.page, &old.id));
    assert!(!desk.view(&new.id).expect("record").has_new_version);
    desk.open(&old.id);
    let opened = desk.student.screen().opened.last().expect("opened").clone();
    assert_eq!(
        String::from_utf8_lossy(&fs::read(opened).expect("copy")),
        "first",
        "another file than the block names was opened"
    );
    assert!(!desk.view(&old.id).expect("record").has_new_version);
}

/// The same state: "discard" at the old block takes away work that belongs to the new one.
#[test]
fn review_discarding_at_the_old_file_leaves_the_work_on_the_new_one() {
    let desk = Desk::new();
    let old = desk.pick("essay.txt", b"first");
    desk.open(&old.id);
    let copy = desk.student.screen().opened[0].clone();
    fs::write(&copy, "second").expect("saved");
    let new = added(keep_new_version(&desk.run, &desk.page, &old.id));
    fs::write(&copy, "third, two hours later").expect("saved");
    assert!(desk.view(&new.id).expect("record").has_new_version);
    let _ = discard_new_version(&desk.run, &desk.page, &old.id);
    assert_eq!(
        fs::read(&copy).ok().as_deref(),
        Some(&b"third, two hours later"[..])
    );
}

/// Office saves a PDF beside the document by default. "Discard the new version" speaks of the document only.
#[test]
fn review_discarding_a_version_leaves_other_files_beside_it() {
    let desk = Desk::new();
    let file = desk.pick("essay.txt", b"first");
    desk.open(&file.id);
    let copy = desk.student.screen().opened[0].clone();
    fs::write(&copy, "second").expect("saved");
    let beside = copy.with_file_name("essay.pdf");
    fs::write(&beside, "exported").expect("saved");
    let done = discard_new_version(&desk.run, &desk.page, &file.id).expect("answer");
    assert!(!copy.exists());
    assert!(beside.exists(), "deleted without a word");
    let named = vec!["essay.pdf".to_owned()];
    assert_eq!(done, DiscardAnswer::Discarded { beside: named });
}

/// A changed copy is never deleted by itself, whatever its name.
#[test]
fn review_a_changed_copy_named_partial_survives_a_start() {
    let dir = tempfile::tempdir().expect("directory");
    let student = Student::default();
    let start = || {
        let state = AppState::open(dir.path(), Dev::default());
        state.set_desktop(Box::new(student.clone()));
        state
    };
    let state = start();
    let page = new_page(&state);
    let file = upload(&state, &page, "measurements.partial", b"first");
    open_file(&state, &page, &file.id, "sk").expect("opened");
    let copy = student.screen().opened[0].clone();
    fs::write(&copy, "changed by the student").expect("saved");
    state.close();
    let state = start();
    open_file(&state, &page, &file.id, "sk").expect("opened");
    let there = fs::read(&copy).expect("copy");
    state.close();
    assert_eq!(String::from_utf8_lossy(&there), "changed by the student");
}

/// The stored file is gone (a virus scanner, a disk fault). The copy that is still there is the last one.
#[test]
fn review_a_start_keeps_the_last_copy_of_a_missing_file() {
    let dir = tempfile::tempdir().expect("directory");
    let student = Student::default();
    let state = AppState::open(dir.path(), Dev::default());
    state.set_desktop(Box::new(student.clone()));
    let page = new_page(&state);
    let file = upload(&state, &page, "a.txt", b"the only one");
    open_file(&state, &page, &file.id, "sk").expect("opened");
    let copy = student.screen().opened[0].clone();
    state.close();
    for entry in fs::read_dir(dir.path().join("attachments")).expect("folder") {
        fs::remove_file(entry.expect("entry").path()).expect("gone");
    }
    let state = AppState::open(dir.path(), Dev::default());
    state.set_desktop(Box::new(student.clone()));
    let _ = open_file(&state, &page, &file.id, "sk");
    state.close();
    assert!(copy.exists());
}

/// The yes was for these bytes. Others under the same name are another program.
#[test]
fn review_a_changed_script_is_asked_about_again() {
    let desk = Desk::new();
    let file = desk.add("a.py", b"print(1)");
    desk.student.screen().choice = Some(Choice::Open);
    desk.open(&file.id);
    let copy = desk.student.screen().opened[0].clone();
    fs::write(&copy, "import os; os.remove('everything')").expect("written");
    desk.open(&file.id);
    assert_eq!(desk.student.screen().asked.len(), 2);
}

/// A page that sends an endless name must not stop the uploads of everybody.
#[test]
fn review_an_endless_name_is_cut_at_once() {
    let desk = Desk::new();
    let mut times = Vec::new();
    for length in [20_000, 40_000, 80_000] {
        let start = std::time::Instant::now();
        begun(&desk.run, &desk.page, &"a".repeat(length));
        times.push(start.elapsed());
    }
    println!("{times:?}");
    assert!(times[2] < Duration::from_millis(200), "{times:?}");
}

/// Eight uploads of the same bytes at once and 20,000 small pieces, beside readers: stored once and
/// whole.
#[test]
fn review_uploads_side_by_side_with_readers() {
    let desk = Desk::new();
    let (state, page) = (&*desk.run, &*desk.page);
    let first = desk.add("a.png", &png());
    let is_over = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|scope| {
        let writers: Vec<_> = (0..8)
            .map(|_| {
                scope.spawn(|| {
                    (0..15)
                        .map(|_| upload(state, page, "a.png", &png()).id)
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        for _ in 0..3 {
            scope.spawn(|| {
                while !is_over.load(std::sync::atomic::Ordering::Relaxed) {
                    let response = get(state, &first.id, &[]);
                    assert_eq!((response.status().as_u16(), response.body()), (200, &png()));
                }
            });
        }
        let flood = begun(state, page, "flood.bin");
        for at in 0..20_000 {
            assert_eq!(
                piece(state, &flood, at, b"x"),
                PieceAnswer::Copied { bytes: at + 1 }
            );
        }
        assert_eq!(added(finish_upload(state, &flood)).byte_count, 20_000);
        let done: Vec<String> = writers
            .into_iter()
            .flat_map(|writer| writer.join().expect("no panic"))
            .collect();
        is_over.store(true, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(done.len(), 120);
        for file in page_files(state, page, &done).expect("answer") {
            assert!(!file.expect("the record").is_missing);
        }
    });
    assert_eq!(desk.stored().len(), 2);
}

/// Re-review: three versions, each with its own copy, over a restart. Unchanged ones go, changed ones stay with their owner, also
/// when the page is deleted for good.
#[test]
fn review_three_versions_keep_their_copies_over_a_restart_and_a_purge() {
    let dir = tempfile::tempdir().expect("directory");
    let student = Student::default();
    let start = || {
        let state = AppState::open(dir.path(), Dev::default());
        state.set_desktop(Box::new(student.clone()));
        state
    };
    let open = |state: &AppState, page: &str, id: &str| {
        open_file(state, page, id, "sk").expect("opened");
        student.screen().opened.last().expect("opened").clone()
    };
    let mut state = start();
    let page = new_page(&state);
    let mut ids = vec![upload(&state, &page, "essay.txt", b"version 0").id];
    for number in 1..3 {
        let last = ids.last().expect("one").clone();
        let copy = open(&state, &page, &last);
        fs::write(copy, format!("version {number}")).expect("saved");
        ids.push(added(keep_new_version(&state, &page, &last)).id);
    }
    for (number, id) in ids.iter().enumerate() {
        let copy = open(&state, &page, id);
        assert_eq!(
            fs::read(copy).expect("copy"),
            format!("version {number}").as_bytes()
        );
    }
    let (first, last) = (open(&state, &page, &ids[0]), open(&state, &page, &ids[2]));
    assert_ne!(first, last);
    fs::write(&first, "work A").expect("saved");
    fs::write(&last, "work C").expect("saved");
    state.close();
    state = start();
    assert_eq!(open(&state, &page, &ids[0]), first);
    assert_eq!(open(&state, &page, &ids[2]), last);
    let changed: Vec<bool> = page_files(&state, &page, &ids)
        .expect("answer")
        .into_iter()
        .map(|file| file.expect("record").has_new_version)
        .collect();
    assert_eq!(changed, [true, false, true]);
    delete_page(&state, &page).expect("deleted");
    // Since the rule of the re-review a purge is refused until the student confirms both.
    let PurgeAnswer::Unconfirmed { files } = purge(&state, &page, &[]) else {
        panic!("purged")
    };
    assert_eq!(files.len(), 2);
    state.close();
    drop(start());
    assert_eq!(fs::read(first).expect("kept"), b"work A");
    assert_eq!(fs::read(last).expect("kept"), b"work C");
}

fn purge(state: &AppState, page: &str, confirmed: &[String]) -> PurgeAnswer {
    super::super::notes::purge_page(state, page, confirmed).expect("no failure")
}

/// A page and its subpage, each with a file that was changed, and one that was only opened.
struct Changed {
    desk: Desk,
    below: String,
    /// "essay.docx" of the page, "plan.txt" of the subpage, "same.txt".
    copies: [PathBuf; 3],
}

impl Changed {
    fn new() -> Self {
        let desk = Desk::new();
        let form = PageInput {
            title: "Below".to_owned(),
            icon: None,
            paper: None,
            subject_id: None,
            parent_page_id: Some(desk.page.clone()),
            spell_language: "sk".to_owned(),
        };
        let PageAnswer::Saved(below) = create_page(&desk.run, &form).expect("no failure") else {
            panic!("refused")
        };
        let below = below.id;
        let copies = [
            ("essay.docx", &desk.page),
            ("plan.txt", &below),
            ("same.txt", &below),
        ]
        .map(|(name, page)| {
            let file = upload(&desk.run, page, name, name.as_bytes());
            open_file(&desk.run, page, &file.id, "sk").expect("opened");
            desk.student.screen().opened.last().expect("opened").clone()
        });
        for copy in &copies[..2] {
            fs::write(copy, "my work").expect("saved");
        }
        delete_page(&desk.run, &desk.page).expect("deleted");
        Changed {
            desk,
            below,
            copies,
        }
    }

    fn list(&self) -> Vec<ChangedFileView> {
        changed_files(&self.desk.run, &self.desk.page).expect("answer")
    }

    fn is_there(&self, page: &str) -> bool {
        let data = self.desk.run.data().expect("data");
        data.notebook().page(page.parse().expect("id")).is_some()
    }
}

#[test]
fn a_page_with_changed_files_goes_only_when_exactly_these_are_confirmed() {
    let it = Changed::new();
    let (run, page) = (&*it.desk.run, &*it.desk.page);
    let files = it.list();
    let names: Vec<_> = files
        .iter()
        .map(|file| (&*file.file_name, &*file.page_id))
        .collect();
    assert_eq!(names, [("essay.docx", page), ("plan.txt", &*it.below)]);
    let changes: Vec<String> = files
        .iter()
        .map(|file| file.change.clone().expect("free"))
        .collect();
    // Nothing, one of them, and something else: refused with the whole list, and nothing has changed.
    for confirmed in [
        vec![],
        changes[..1].to_vec(),
        vec!["x".to_owned(), files[0].id.clone()],
    ] {
        assert_eq!(
            purge(run, page, &confirmed),
            PurgeAnswer::Unconfirmed {
                files: files.clone()
            }
        );
        assert!(it.is_there(page) && it.is_there(&it.below));
        assert!(it.copies.iter().all(|copy| copy.exists()));
    }
    // Saved once more since the question: that is not what was confirmed.
    fs::write(&it.copies[1], "my later work").expect("saved");
    let PurgeAnswer::Unconfirmed { files } = purge(run, page, &changes) else {
        panic!("purged")
    };
    assert_ne!(files[1].change.as_ref(), Some(&changes[1]));
    assert_eq!(fs::read(&it.copies[1]).expect("kept"), b"my later work");

    let beside = it.copies[0].with_file_name("essay.pdf");
    fs::write(&beside, "exported").expect("saved");
    let changes: Vec<String> = files.into_iter().filter_map(|file| file.change).collect();
    assert!(matches!(purge(run, page, &changes), PurgeAnswer::Saved(_)));
    assert!(!it.is_there(page) && !it.is_there(&it.below));
    assert!(!it.copies.iter().any(|copy| copy.exists()));
    assert!(beside.exists(), "another file of the student");
    assert_eq!(it.list(), []);
}

/// The app ends between the purge and the deletion of the copy, or another program holds the copy: the next start goes on.
#[test]
fn a_start_finishes_what_was_confirmed() {
    use crate::files::working;
    let root = tempfile::tempdir().expect("directory");
    let source = root.path().join("source");
    fs::write(&source, "first").expect("file");
    let id = new_id().expect("id");
    let original = || working::Original {
        id,
        name: "a.txt".to_owned(),
        sha256: working::hash(b"first"),
        file: fs::File::open(&source).expect("file"),
    };
    let opened = root.path().join("opened");
    let copy = working::make(&opened, original(), &|_| Ok(())).expect("copy");
    fs::write(&copy, "mine").expect("saved");
    let content = working::changed(&opened, id)
        .expect("changed")
        .content
        .expect("free");
    working::give_up(&opened, id, content).expect("written");
    // Not while the record is there: the purge did not happen.
    working::tidy(&opened, |_| true, |_| false).expect("tidied");
    assert_eq!(fs::read(&copy).expect("kept"), b"mine");
    assert!(working::changed(&opened, id).is_some());
    // Nor what was saved after the yes.
    fs::write(&copy, "more").expect("saved");
    working::tidy(&opened, |_| true, |_| true).expect("tidied");
    assert_eq!(fs::read(&copy).expect("kept"), b"more");
    fs::write(&copy, "mine").expect("saved");
    working::tidy(&opened, |_| false, |_| true).expect("tidied");
    assert!(!copy.exists());
}

/// Re-review 2: another program holds the changed file and lets nobody read it. The page stays, with the whole family, until
/// the file is free; no confirmation counts before.
#[cfg(windows)]
#[test]
fn review_a_held_file_stops_the_purge_until_it_is_free() {
    use std::os::windows::fs::OpenOptionsExt;
    let it = Changed::new();
    let (run, page) = (&*it.desk.run, &*it.desk.page);
    let confirmed: Vec<String> = it
        .list()
        .into_iter()
        .filter_map(|file| file.change)
        .collect();
    let held = fs::File::options()
        .read(true)
        .write(true)
        .share_mode(0)
        .open(&it.copies[0])
        .expect("held");
    let PurgeAnswer::Unconfirmed { files } = purge(run, page, &confirmed) else {
        panic!("purged")
    };
    assert_eq!((files.len(), files[0].change.as_ref()), (2, None));
    assert!(it.is_there(page) && it.is_there(&it.below));
    drop(held);
    assert!(matches!(
        purge(run, page, &confirmed),
        PurgeAnswer::Saved(_)
    ));
    assert!(!it.copies.iter().any(|copy| copy.exists()));
}

/// Re-review 2: after the yes and before the next start the program saves again. The page is gone, the later work is not.
#[test]
fn review_a_start_keeps_what_was_saved_after_the_purge() {
    use crate::files::working;
    let root = tempfile::tempdir().expect("directory");
    let source = root.path().join("source");
    fs::write(&source, "first").expect("file");
    let id = new_id().expect("id");
    let original = working::Original {
        id,
        name: "a.txt".to_owned(),
        sha256: working::hash(b"first"),
        file: fs::File::open(&source).expect("file"),
    };
    let opened = root.path().join("opened");
    let copy = working::make(&opened, original, &|_| Ok(())).expect("copy");
    fs::write(&copy, "mine").expect("saved");
    let content = working::changed(&opened, id).expect("changed").content;
    working::give_up(&opened, id, content.expect("free")).expect("written");
    fs::write(&copy, "later work").expect("saved");
    working::forget(&opened, id).expect("no failure");
    for _ in 0..3 {
        working::tidy(&opened, |_| false, |_| true).expect("tidied");
        assert_eq!(fs::read(&copy).expect("kept"), b"later work");
    }
}

fn export(
    desk: &Desk,
    name: &str,
    extension: &str,
    text: &str,
    folder: &str,
    ids: &[String],
    names: &[String],
) -> Result<FileAnswer, CommandError> {
    let export = Export {
        file_name: name,
        extension,
        data: text.to_owned(),
        is_binary: false,
    };
    export_file(&desk.run, &desk.page, export, folder, ids, names)
}

#[test]
fn bytes_are_written_whole_under_a_name_made_safe() {
    let desk = Desk::new();
    let folder = new_id().expect("id").to_string();
    let run = |name: &str, extension: &str, data: &str| {
        let export = Export {
            file_name: name,
            extension,
            data: data.to_owned(),
            is_binary: true,
        };
        export_file(&desk.run, &desk.page, export, &folder, &[], &[]).expect("answer")
    };
    let to = desk.own.path().join("Note.docx");
    // Cancelled: nothing is written.
    assert_eq!(run("Note", "docx", "AP8="), FileAnswer::Cancelled {});
    assert_eq!(fs::read_dir(desk.own.path()).expect("folder").count(), 0);
    desk.student.screen().save_as = Some(to.clone());
    for (extension, data) in [("exe", "AP8="), ("docx", "not base64")] {
        let answer = run("Note", extension, data);
        assert!(matches!(answer, FileAnswer::Refused { .. }), "{extension}");
    }
    assert_eq!(run("..\\a/b: CON?*", "docx", "AP8="), FileAnswer::Done {});
    assert_eq!(fs::read(&to).expect("bytes"), [0, 255]);
    let offered = desk.student.screen().offered.clone().expect("a name");
    assert!(
        offered.ends_with(".docx") && !offered.contains(['/', '\\', ':', '?', '*']),
        "{offered}"
    );
    desk.student.screen().save_as = Some(desk.own.path().join("Note.pdf"));
    assert_eq!(run("Note", "pdf", "AP8="), FileAnswer::Done {});
}

#[test]
fn a_failed_export_says_why() {
    let desk = Desk::new();
    let folder = new_id().expect("id").to_string();
    let run =
        |data: String| export(&desk, "Note", "txt", &data, &folder, &[], &[]).expect("answer");
    let refused = |reason| FileAnswer::Refused { reason };
    let to = desk.own.path().join("Note.txt");
    desk.student.screen().save_as = Some(to.clone());
    let large = "x".repeat(crate::state::files::MAX_EXPORT + 1);
    assert_eq!(run(large), refused(FileRefusal::TooLarge));
    assert!(!to.exists(), "refused before anything is written");
    desk.student.screen().save_as = Some(desk.own.path().join("gone").join("Note.txt"));
    assert_eq!(run("x".into()), refused(FileRefusal::DiskFull));
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        fs::write(&to, "open elsewhere").expect("file");
        // As a program that holds the file open and shares it with nobody.
        let held = fs::OpenOptions::new().read(true).share_mode(0).open(&to);
        desk.student.screen().save_as = Some(to.clone());
        assert_eq!(run("x".into()), refused(FileRefusal::InUse));
        drop(held);
        assert_eq!(fs::read(&to).expect("kept"), b"open elsewhere");
    }
}

#[test]
fn a_picture_is_given_as_data_and_nothing_else_is() {
    let desk = Desk::new();
    let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
    let picture = desk.add("a.png", &STANDARD.decode(png).expect("png"));
    let text = desk.add("a.txt", b"words");
    let given = |id: &str| page_picture(&desk.run, &desk.page, id).expect("answer");
    assert!(given(&picture.id).is_some_and(|url| url.starts_with("data:image/png;base64,iVBOR")));
    assert_eq!(given(&text.id), None);
    assert_eq!(given(&new_id().expect("id").to_string()), None);
}

#[test]
fn markdown_is_written_with_its_files_beside_it() {
    let desk = Desk::new();
    let file = desk.add("a.txt", b"attached");
    let to = desk.own.path().join("High tides.md");
    let folder = new_id().expect("id").to_string();
    let export = |names: &[&str]| {
        let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
        let ids = vec![file.id.clone(); names.len()];
        let text = format!("[a](<{folder}/1-a.txt>)\n");
        export(&desk, "Tides: 1/2", "md", &text, &folder, &ids, &names).expect("answer")
    };
    // A name that would leave the folder, and a cancelled dialog: nothing is written.
    desk.student.screen().save_as = Some(to.clone());
    for name in ["../a.txt", "..", "a\\b", "C:x", "CON", ""] {
        assert!(
            matches!(export(&[name]), FileAnswer::Refused { .. }),
            "{name}"
        );
    }
    desk.student.screen().save_as = None;
    assert_eq!(export(&["1-a.txt"]), FileAnswer::Cancelled {});
    assert_eq!(fs::read_dir(desk.own.path()).expect("folder").count(), 0);
    // A file of the student where an earlier export could have put one: it stays, and the export gets a folder of its own.
    let theirs = desk.own.path().join("High tides assets");
    fs::create_dir(&theirs).expect("folder");
    fs::write(theirs.join("1-a.txt"), "edited since").expect("file");
    desk.student.screen().save_as = Some(to.clone());
    assert_eq!(export(&["1-a.txt"]), FileAnswer::Done {});
    assert_eq!(
        fs::read(theirs.join("1-a.txt")).expect("theirs"),
        b"edited since"
    );
    assert_eq!(
        fs::read_to_string(&to).expect("text"),
        "[a](<High%20tides%20assets%202/1-a.txt>)\n"
    );
    let beside = desk.own.path().join("High tides assets 2").join("1-a.txt");
    assert_eq!(fs::read(beside).expect("file"), b"attached");
}

#[test]
fn an_exported_file_from_the_internet_stays_marked() {
    let desk = Desk::new();
    let source = desk.own.path().join("a.docm");
    fs::write(&source, "text").expect("file");
    mark_as_from_the_web(&source).expect("marked");
    desk.student.screen().picks = vec![source];
    let upload = picked(&desk.run, &desk.page).remove(0).upload;
    let file = added(finish_upload(&desk.run, &upload));
    desk.student.screen().save_as = Some(desk.own.path().join("Note.md"));
    let folder = new_id().expect("id").to_string();
    let ids = [file.id];
    let names = ["b.docm".to_owned()];
    let answer = export(&desk, "Note", "md", "x", &folder, &ids, &names);
    assert_eq!(answer.expect("answer"), FileAnswer::Done {});
    assert!(is_from_the_web(
        &desk.own.path().join("Note assets").join("b.docm")
    ));
}
