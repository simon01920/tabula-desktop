// SPDX-License-Identifier: AGPL-3.0-only
//! Pages and notes through the commands, with a small editor that writes real updates.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use yrs::Xml;
use yrs::updates::decoder::Decode;
use yrs::{
    Any, Doc, Options, ReadTxn, Text, Transact, Update, XmlElementPrelim, XmlFragment, XmlOut,
    XmlTextPrelim,
};

use super::super::edits::{EditAnswer, UndoOutcome, history, take_back};
use super::super::forms::*;
use super::super::notes::*;
use super::edits::Run;
use crate::commands::ErrorCode;
use crate::state::notes::{NewPage, NotebookEdit};
use crate::state::{AppState, Dev, Step};

fn editor() -> Doc {
    Doc::with_options(Options {
        skip_gc: true,
        ..Options::default()
    })
}

/// A paragraph at the end, as an update.
fn paragraph(doc: &Doc, text: &str) -> Vec<u8> {
    let root = doc.get_or_insert_xml_fragment("default");
    let mut txn = doc.transact_mut();
    let block = root.push_back(&mut txn, XmlElementPrelim::empty("paragraph"));
    block.push_back(&mut txn, XmlTextPrelim::new(text));
    txn.encode_update_v1()
}

fn typed(doc: &Doc, block: u32, text: &str) -> Vec<u8> {
    let root = doc.get_or_insert_xml_fragment("default");
    let mut txn = doc.transact_mut();
    let Some(XmlOut::Element(block)) = root.get(&txn, block) else {
        panic!("no block")
    };
    let Some(XmlOut::Text(node)) = block.get(&txn, 0) else {
        panic!("no text")
    };
    let end = node.len(&txn);
    node.insert(&mut txn, end, text);
    txn.encode_update_v1()
}

fn input(update: &[u8]) -> NoteOperationInput {
    NoteOperationInput {
        id: new_id().expect("id").to_string(),
        update: STANDARD.encode(update),
        is_edit: true,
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

fn some_id() -> String {
    new_id().expect("id").to_string()
}

fn page(title: &str) -> PageInput {
    PageInput {
        title: title.to_owned(),
        icon: None,
        paper: None,
        subject_id: None,
        parent_page_id: None,
        spell_language: "sk".to_owned(),
    }
}

#[track_caller]
fn saved(answer: Result<PageAnswer, super::CommandError>) -> String {
    match answer.expect("no failure") {
        PageAnswer::Saved(saved) => saved.id,
        refused => panic!("{refused:?}"),
    }
}

#[track_caller]
fn refused(answer: Result<PageAnswer, super::CommandError>) -> PageRefusal {
    match answer.expect("no failure") {
        PageAnswer::Refused { reason } => reason,
        saved => panic!("{saved:?}"),
    }
}

/// The session and the editor's document.
#[track_caller]
fn open(state: &AppState, page: &str) -> (String, Doc) {
    match open_note(state, page).expect("no failure") {
        OpenedNote::Editor {
            session, updates, ..
        } => {
            let doc = editor();
            for update in updates {
                let update = STANDARD.decode(update).expect("base64");
                let update = Update::decode_v1(&update).expect("update");
                doc.transact_mut().apply_update(update).expect("applied");
            }
            (session, doc)
        }
        other => panic!("{other:?}"),
    }
}

fn write(state: &AppState, session: &str, first: u32, ops: &[NoteOperationInput]) -> WriteAnswer {
    write_note(state, session, first, ops).expect("no failure")
}

fn stored(stored: u32) -> WriteAnswer {
    WriteAnswer::Stored { stored }
}

fn no(reason: WriteRefusal) -> WriteAnswer {
    WriteAnswer::Refused { reason }
}

fn text(doc: &Doc) -> Vec<String> {
    let root = doc.get_or_insert_xml_fragment("default");
    let txn = doc.transact();
    let text = |node: XmlOut| match node {
        XmlOut::Element(block) => match block.get(&txn, 0) {
            Some(XmlOut::Text(text)) => yrs::GetString::get_string(&text, &txn),
            _ => String::new(),
        },
        _ => String::new(),
    };
    root.children(&txn).map(text).collect()
}

fn sql(run: &Run, sql: &str) {
    let path = run.folder().join("tabula.db");
    let conn = rusqlite::Connection::open(path).expect("open");
    conn.busy_timeout(Duration::from_secs(5)).expect("wait");
    conn.execute_batch(sql).expect("done");
    assert!(run.data().is_ok());
}

fn tend(state: &AppState) {
    assert!(state.tend_notes(Duration::ZERO));
}

#[test]
fn a_note_is_written_closed_and_opened_again() {
    let run = Run::new();
    let id = saved(create_page(&run, &page("Vektory")));
    let (session, doc) = open(&run, &id);
    let ops = [
        input(&paragraph(&doc, "Skalárny súčin")),
        input(&typed(&doc, 0, " je číslo")),
    ];
    assert_eq!(write(&run, &session, 0, &ops), stored(2));
    // The answer got lost: the same again, then with more.
    assert_eq!(write(&run, &session, 0, &ops), stored(2));
    let third = input(&paragraph(&doc, "🙂"));
    let more = [ops[1].clone(), third.clone()];
    assert_eq!(write(&run, &session, 1, &more), stored(3));
    assert_eq!(write(&run, &session, 0, &ops), stored(3));

    let later = [input(&typed(&doc, 1, "x"))];
    assert_eq!(write(&run, &session, 4, &later), no(WriteRefusal::Gap));
    let reused = NoteOperationInput {
        id: third.id.clone(),
        ..later[0].clone()
    };
    assert_eq!(
        write(&run, &session, 3, &[reused]),
        no(WriteRefusal::IdReused)
    );
    let wrong = |id: &str, update: &str| NoteOperationInput {
        id: id.to_owned(),
        update: update.to_owned(),
        is_edit: true,
    };
    for bad in [
        wrong("x", &later[0].update),
        wrong(&third.id, "%%"),
        wrong(&third.id, "////"),
        wrong(&third.id, &STANDARD.encode([9, 9, 9])),
    ] {
        assert_eq!(
            write(&run, &session, 3, &[bad]),
            no(WriteRefusal::Malformed)
        );
    }
    let many: Vec<_> = (0..33).map(|_| input(&[0, 0])).collect();
    assert_eq!(write(&run, &session, 3, &many), no(WriteRefusal::TooLarge));

    close_note(&run, &session).expect("closed");
    assert_eq!(
        write(&run, &session, 3, &later),
        no(WriteRefusal::SessionEnded)
    );
    let (_, again) = open(&run, &id);
    assert_eq!(text(&again), ["Skalárny súčin je číslo", "🙂"]);
}

#[test]
fn writing_marks_the_page_as_edited_and_is_no_step_of_undo() {
    let run = Run::new();
    let id = saved(create_page(&run, &page("Vektory")));
    let edited = |run: &Run| pages(run, &PageScope::Recent).expect("list").pages[0].clone();
    assert_eq!(edited(&run).last_edited_at, None);
    let (session, doc) = open(&run, &id);
    let before = run
        .reminders()
        .told
        .load(std::sync::atomic::Ordering::Relaxed);
    for n in 0..5 {
        write(&run, &session, n, &[input(&paragraph(&doc, "x"))]);
    }
    let told = run
        .reminders()
        .told
        .load(std::sync::atomic::Ordering::Relaxed);
    assert_eq!(told, before + 1, "one write of the record, not five");
    assert_eq!(
        (edited(&run).id, edited(&run).last_edited_at),
        (id, Some(super::NOW))
    );
    assert_eq!(
        history(&run).expect("history").undo.as_deref(),
        Some("page.create")
    );
}

#[test]
fn notes_are_found_and_get_a_snapshot_that_changes_nothing() {
    let run = Run::new();
    let id = saved(create_page(&run, &page("Vektory")));
    let (session, doc) = open(&run, &id);
    paragraph(&doc, "nothing");
    let (session, doc) = {
        close_note(&run, &session).expect("closed");
        open(&run, &id)
    };
    write(&run, &session, 0, &[input(&paragraph(&doc, "Šťastie"))]);
    for n in 0..220 {
        let op = input(&typed(&doc, 0, &format!(" {n}")));
        assert_eq!(write(&run, &session, n + 1, &[op]), stored(n + 2));
    }
    // Somebody is writing: not now.
    assert!(!run.tend_notes(Duration::from_secs(60)));
    assert!(!run.search("stastie", 5).expect("search").is_complete);
    tend(&run);
    let found = run.search("stastie", 5).expect("search");
    assert!(found.is_complete);
    assert_eq!(found.hits[0].id, id);
    let OpenedNote::Editor { updates, .. } = open_note(&run, &id).expect("opened") else {
        panic!("not an editor")
    };
    assert_eq!(updates.len(), 1, "the snapshot alone");
    let (session, again) = open(&run, &id);
    assert_eq!(text(&again), text(&doc));
    write(&run, &session, 0, &[input(&typed(&again, 0, " koniec"))]);
    assert_eq!(text(&open(&run, &id).1), text(&again));
    // A snapshot that is damaged, with a hash that agrees: the operations give the same note.
    sql(
        &run,
        "UPDATE note_snapshots SET bytes = x'00', sha256 = x'6e340b9cffb37a989ca544e6bb780a2c78901d3fb33738768511a30617afa01d'",
    );
    assert_eq!(text(&open(&run, &id).1), text(&again));
}

#[test]
fn an_operation_that_cannot_be_read_closes_the_note_and_offers_its_text() {
    let run = Run::new();
    let id = saved(create_page(&run, &page("Vektory")));
    let (session, doc) = open(&run, &id);
    // Well-formed for the library, not for our check: that is how a fault of the editor would look.
    let mut bad = paragraph(&doc, "nečitateľné");
    bad.push(0xFF);
    let ops = [
        input(&paragraph(&doc, "dobré")),
        input(&bad),
        input(&paragraph(&doc, "po ňom")),
    ];
    let first = input(&paragraph(&editor(), "prvé"));
    assert_eq!(write(&run, &session, 0, &[first]), stored(1));
    assert_eq!(write(&run, &session, 1, &ops[1..]), stored(3));
    let read = |run: &Run| match open_note(run, &id).expect("opened") {
        OpenedNote::ReadOnly {
            reason,
            note,
            recovered,
        } => (reason, note.expect("readable").text, recovered),
        other => panic!("{other:?}"),
    };
    let expected = (ReadOnlyReason::Damaged, "prvé".to_owned(), 1);
    assert_eq!(read(&run), expected);
    assert_eq!(read(&run), expected, "offered once");
    // What lies in the bad bytes cannot be read at all; what came after it can.
    let texts = recovered_texts(&run, &id).expect("texts").texts;
    assert_eq!(texts[0].text, "po ňom");
    assert!(texts[0].is_incomplete);
    let late = write(&run, &session, 3, &[input(&paragraph(&doc, "x"))]);
    assert_eq!(late, no(WriteRefusal::ReadOnly));
    assert!(
        run.settle_recovered(id.parse().expect("id"), texts[0].number, true)
            .expect("settled")
    );
    assert_eq!(read(&run).2, 0);
    // The rest is still found.
    tend(&run);
    assert_eq!(run.search("prvé", 5).expect("search").hits.len(), 1);
}

#[test]
fn a_note_of_a_newer_app_is_shown_and_nothing_is_written() {
    let run = Run::new();
    let id = saved(create_page(&run, &page("Vektory")));
    let (session, doc) = open(&run, &id);
    write(
        &run,
        &session,
        0,
        &[input(&paragraph(&doc, "z budúcnosti"))],
    );
    let hologram = {
        let root = doc.get_or_insert_xml_fragment("default");
        let mut txn = doc.transact_mut();
        root.push_back(&mut txn, XmlElementPrelim::empty("hologram"));
        txn.encode_update_v1()
    };
    // Our own editor cannot write this; if it does, the note stays open and is only not checked.
    assert_eq!(write(&run, &session, 1, &[input(&hologram)]), stored(2));
    assert_eq!(text(&open(&run, &id).1).len(), 2);
    tend(&run);
    assert_eq!(run.search("buducnosti", 5).expect("search").hits.len(), 1);

    sql(
        &run,
        "UPDATE note_ops SET block_schema = 2 WHERE device_seq = 2",
    );
    let answer = open_note(&run, &id).expect("opened");
    let OpenedNote::ReadOnly { reason, note, .. } = answer else {
        panic!("{answer:?}")
    };
    assert_eq!(reason, ReadOnlyReason::Newer);
    let note = note.expect("readable");
    assert!(note.content.to_string().contains("hologram") && note.text == "z budúcnosti");
    let late = write(&run, &session, 2, &[input(&paragraph(&doc, "x"))]);
    assert_eq!(late, no(WriteRefusal::ReadOnly));

    sql(&run, "UPDATE note_ops SET engine = 'yjs-doc'");
    assert_eq!(open_note(&run, &id).expect("opened"), OpenedNote::Closed);
}

#[test]
fn a_former_device_is_told_as_seen_once() {
    let run = Run::new();
    let id = saved(create_page(&run, &page("Vektory")));
    let (session, doc) = open(&run, &id);
    write(&run, &session, 0, &[input(&paragraph(&doc, "a"))]);
    // As after a restore: what is there was written under another identity.
    let former = "55555555-5555-4555-8555-555555555555";
    sql(&run, &format!("UPDATE note_ops SET device_id = '{former}'"));
    let (session, doc) = open(&run, &id);
    let ops = [input(&paragraph(&doc, "b")), input(&paragraph(&doc, "c"))];
    assert_eq!(write(&run, &session, 0, &ops), stored(2));
    assert_eq!(write(&run, &session, 0, &ops), stored(2), "a retry");
    let (session, doc) = open(&run, &id);
    write(&run, &session, 0, &[input(&paragraph(&doc, "d"))]);
    assert_eq!(text(&open(&run, &id).1), ["a", "b", "c", "d"]);
    let points = note_history(&run, &id).expect("history").points;
    // One of the former device; one operation that only says what was seen, and three edits.
    assert_eq!(
        points.iter().map(|point| point.edits).collect::<Vec<_>>(),
        [4, 1]
    );
    assert!(points[0].is_this_device && !points[1].is_this_device);
}

#[test]
fn history_shows_what_was_there() {
    let run = Run::new();
    let id = saved(create_page(&run, &page("Vektory")));
    let (session, doc) = open(&run, &id);
    for (n, text) in ["prvý", "druhý", "tretí"].iter().enumerate() {
        write(&run, &session, n as u32, &[input(&paragraph(&doc, text))]);
    }
    sql(
        &run,
        "UPDATE note_ops SET stored_at_ms = stored_at_ms + 3600000 WHERE device_seq > 2",
    );
    let points = note_history(&run, &id).expect("history").points;
    let edits: Vec<_> = points.iter().map(|point| point.edits).collect();
    assert_eq!(edits, [1, 2]);
    let version = |point: usize| note_version(&run, &id, points[point].number).expect("version");
    assert_eq!(version(1).text, "prvý\ndruhý");
    assert_eq!(version(0).text, "prvý\ndruhý\ntretí");
    assert!(note_version(&run, &id, 0).is_err());
}

#[test]
fn homework_written_in_a_note_is_stored_with_its_block() {
    let run = Run::new();
    let id = saved(create_page(&run, &page("Vektory")));
    let (session, doc) = open(&run, &id);
    let block_id = new_id().expect("id").to_string();
    let block = {
        let root = doc.get_or_insert_xml_fragment("default");
        let mut txn = doc.transact_mut();
        let block = root.push_back(&mut txn, XmlElementPrelim::empty("homeworkBlock"));
        yrs::Xml::insert_attribute(&block, &mut txn, "blockId", Any::from(&*block_id));
        input(&txn.encode_update_v1())
    };
    let tasks = |run: &Run| run.data().expect("data").tasks.len();
    let before = tasks(&run);
    let mut form = super::edits::task("");
    let task_id = some_id();
    let create = |form: &TaskInput, first| {
        create_note_task(
            &run,
            &session,
            first,
            &block,
            (&task_id, &id, &block_id),
            form,
        )
        .expect("answer")
    };
    let NoteTaskAnswer::TaskRefused { answer } = create(&form, 0) else {
        panic!("saved")
    };
    assert!(matches!(answer, EditAnswer::Refused(_)));
    form.title = "Príklad 4".to_owned();
    let NoteTaskAnswer::Refused { reason } = create(&form, 1) else {
        panic!("saved")
    };
    assert_eq!((reason, tasks(&run)), (WriteRefusal::Gap, before));
    let NoteTaskAnswer::Stored { stored: 1, task } = create(&form, 0) else {
        panic!("not saved")
    };
    let data = run.data().expect("data");
    let found = data
        .tasks
        .iter()
        .find(|item| item.id.to_string() == task.id);
    let source = found.expect("task").source_note.clone().expect("a source");
    assert_eq!(
        (source.page_id.to_string(), source.block_id),
        (id.clone(), block_id)
    );
    assert_eq!(
        write(&run, &session, 1, &[input(&paragraph(&doc, "x"))]),
        stored(2)
    );
    assert_eq!(text(&open(&run, &id).1).len(), 2);
}

#[test]
fn pages_are_listed_moved_deleted_and_brought_back() {
    let run = Run::new();
    let subject = run.data().expect("data").subjects[0].id.to_string();
    let top = PageInput {
        subject_id: Some(subject.clone()),
        ..page("Matematika")
    };
    let top = saved(create_page(&run, &top));
    let below = PageInput {
        parent_page_id: Some(top.clone()),
        ..page("Vektory")
    };
    let below = saved(create_page(&run, &below));
    let loose = saved(create_page(&run, &page("Nápady")));
    let list = |scope: PageScope| -> Vec<(u32, String)> {
        let list = pages(&run, &scope).expect("list").pages;
        list.into_iter()
            .map(|page| (page.level, page.title))
            .collect()
    };
    let of_subject = || PageScope::Subject {
        subject_id: subject.clone(),
    };
    let item = |level, title: &str| (level, title.to_owned());
    assert_eq!(
        list(of_subject()),
        [item(0, "Matematika"), item(1, "Vektory")]
    );
    assert_eq!(list(PageScope::NoSubject), [item(0, "Nápady")]);
    assert_eq!(list(PageScope::Library).len(), 3);
    saved(star_page(&run, &below, true));
    assert_eq!(list(PageScope::Starred), [item(0, "Vektory")]);
    saved(move_page(&run, &loose, None, Some(&top), Some(&below)));
    assert_eq!(list(of_subject())[1], item(1, "Nápady"));
    let circle = move_page(&run, &top, None, Some(&below), None);
    assert_eq!(refused(circle), PageRefusal::Circle);
    assert!(move_page(&run, "x", None, None, None).is_err());

    saved(delete_page(&run, &top));
    saved(delete_page(&run, &top));
    assert!(list(PageScope::Library).is_empty());
    let trash = deleted_pages(&run).expect("trash").pages;
    assert_eq!((trash.len(), trash[0].subpages), (1, 2));
    let answer = open_note(&run, &below).expect("opened");
    let OpenedNote::ReadOnly { reason, .. } = answer else {
        panic!("{answer:?}")
    };
    assert_eq!(reason, ReadOnlyReason::Deleted);
    let undone = take_back(&run, Step::Undo).expect("undone");
    assert_eq!(
        (undone.outcome, undone.label.as_deref()),
        (UndoOutcome::Done, Some("page.delete"))
    );
    assert_eq!(undone.changed[0].entity, "page");
    assert_eq!(list(of_subject()).len(), 3);

    assert_eq!(refused(purge_page(&run, &loose)), PageRefusal::NotDeleted);
    let (session, doc) = open(&run, &loose);
    write(&run, &session, 0, &[input(&paragraph(&doc, "preč"))]);
    saved(delete_page(&run, &loose));
    let late = input(&paragraph(&doc, "neskoro"));
    assert_eq!(
        write(&run, &session, 1, std::slice::from_ref(&late)),
        no(WriteRefusal::PageDeleted)
    );
    saved(purge_page(&run, &loose));
    assert_eq!(
        write(&run, &session, 1, &[late]),
        no(WriteRefusal::PageMissing)
    );
    assert_eq!(
        open_note(&run, &loose).expect("opened"),
        OpenedNote::NotFound
    );
    assert_eq!(refused(restore_page(&run, &loose)), PageRefusal::NotFound);
    assert!(deleted_pages(&run).expect("trash").pages.is_empty());
}

#[test]
fn lists_show_how_a_page_begins() {
    let run = Run::new();
    let id = saved(create_page(&run, &page("Bunka")));
    assert!(page_excerpts(&run).expect("excerpts").pages.is_empty());
    let (session, doc) = open(&run, &id);
    let first = input(&paragraph(&doc, "Membrána obaluje bunku."));
    assert_eq!(write(&run, &session, 0, &[first]), stored(1));
    tend(&run);
    let found = page_excerpts(&run).expect("excerpts").pages;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, id);
    assert!(found[0].text.starts_with("Membrána obaluje bunku."));
    // A card has room for about 600 characters.
    let long = input(&paragraph(&doc, &"slovo ".repeat(150)));
    assert_eq!(write(&run, &session, 1, &[long]), stored(2));
    tend(&run);
    let found = page_excerpts(&run).expect("excerpts").pages;
    assert_eq!(found[0].text.chars().count(), 600);
    saved(delete_page(&run, &id));
    assert!(page_excerpts(&run).expect("excerpts").pages.is_empty());
}

#[test]
fn own_words() {
    let run = Run::new();
    let id = saved(add_dictionary_word(&run, " fyzikárka ", "sk"));
    assert_eq!(
        refused(add_dictionary_word(&run, "two words", "sk")),
        PageRefusal::NotAWord
    );
    assert_eq!(
        refused(add_dictionary_word(&run, "x", "none")),
        PageRefusal::UnknownLanguage
    );
    let words = dictionary_words(&run).expect("words").words;
    assert_eq!(
        (words.len(), &*words[0].word, &*words[0].id),
        (1, "fyzikárka", &*id)
    );
    saved(remove_dictionary_word(&run, &id));
    assert!(dictionary_words(&run).expect("words").words.is_empty());
}

const KILL_DIR: &str = "TABULA_NOTE_KILL_DIR";

/// Not a test: the process that `killing_the_app_loses_no_acknowledged_edit` kills. It writes one paragraph after the
/// other into one note, and makes snapshots beside it as fast as it can.
#[test]
#[ignore = "helper process"]
fn endless_note() {
    let Ok(dir) = std::env::var(KILL_DIR) else {
        return;
    };
    let state = AppState::open(Path::new(&dir), Dev::default());
    let id = pages(&state, &PageScope::Library).expect("list").pages[0]
        .id
        .clone();
    let (session, doc) = open(&state, &id);
    let next = text(&doc).len();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            loop {
                eprintln!("tend");
                state.tend_notes(Duration::ZERO);
                eprintln!("tended");
            }
        });
        for n in 0..u32::MAX {
            let op = input(&paragraph(&doc, &(next + n as usize).to_string()));
            assert_eq!(write(&state, &session, n, &[op]), stored(n + 1));
            // Past the capture of the test harness.
            eprintln!("stored {}", next + n as usize + 1);
        }
    });
}

/// `TABULA_NOTE_KILLS=2000 cargo test -p tabula-desktop --lib killing -- --nocapture`
#[test]
fn killing_the_app_loses_no_acknowledged_edit() {
    let kills: u32 =
        std::env::var("TABULA_NOTE_KILLS").map_or(12, |text| text.parse().expect("number"));
    let (mut stored, mut unanswered, mut in_tending, mut from_snapshot) = (0, 0, 0, 0);
    let mut dir = tempfile::tempdir().expect("directory");
    let mut seed = std::process::id() | 1;
    for kill in 0..kills {
        if kill % 40 == 0 {
            dir = tempfile::tempdir().expect("directory");
            let state = AppState::open(dir.path(), Dev::default());
            saved(create_page(&state, &page("Vektory")));
            state.close();
        }
        let mut child = Command::new(std::env::current_exe().expect("program"))
            .args([
                "commands::tests::notes::endless_note",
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
        let mut told = Vec::new();
        for line in lines.by_ref() {
            told.push(line.expect("line"));
            if told.last().is_some_and(|line| line.starts_with("stored")) {
                break;
            }
        }
        // xorshift: 0 to 40 ms, in steps far shorter than one write.
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let (start, delay) = (
            Instant::now(),
            Duration::from_micros(u64::from(seed % 40_000)),
        );
        while start.elapsed() < delay {
            std::hint::spin_loop();
        }
        child.kill().expect("killed");
        child.wait().expect("ended");
        told.extend(lines.map_while(Result::ok));

        let count = |line: &String| line.strip_prefix("stored ")?.parse().ok();
        let answered = told.iter().rev().find_map(count);
        let answered: usize =
            answered.unwrap_or_else(|| panic!("kill {kill}: the helper ended by itself: {told:?}"));
        in_tending += u32::from(
            told.iter()
                .rfind(|line| line.starts_with("tend"))
                .is_some_and(|line| line == "tend"),
        );
        let state = AppState::open(dir.path(), Dev::default());
        let id = pages(&state, &PageScope::Library).expect("list").pages[0]
            .id
            .clone();
        let OpenedNote::Editor { updates, .. } = open_note(&state, &id).expect("opened") else {
            panic!("kill {kill}: not writable")
        };
        let found = text(&open(&state, &id).1);
        let whole: Vec<_> = (0..found.len()).map(|n| n.to_string()).collect();
        assert_eq!(found, whole, "kill {kill}");
        assert!(
            (answered..=answered + 1).contains(&found.len()),
            "kill {kill}: {answered} answered, {} there",
            found.len()
        );
        // The log alone gives the same.
        let last = note_history(&state, &id).expect("history").points[0].number;
        let log = note_version(&state, &id, last).expect("version").text;
        assert_eq!(log, whole.join("\n"), "kill {kill}");
        state.close();
        stored = stored.max(found.len());
        unanswered += u32::from(found.len() > answered);
        from_snapshot += u32::from(updates.len() < found.len());
    }
    println!(
        "{kills} kills, none lost an answered edit or left the note unreadable: {in_tending} while texts and snapshots were \
         made, {unanswered} between the commit and the answer; {from_snapshot} notes opened from a snapshot; longest note \
         {stored} edits"
    );
}

/// `cargo test -p tabula-desktop --lib --release -- --ignored --nocapture ten_thousand_blocks`
#[test]
#[ignore = "a measurement, not a check"]
fn ten_thousand_blocks() {
    let dir = tempfile::tempdir().expect("directory");
    let state = AppState::open(dir.path(), Dev::default());
    let id = saved(create_page(&state, &page("Vektory")));
    let (session, doc) = open(&state, &id);
    let sentence = "Skalárny súčin dvoch vektorov je číslo, nie vektor; pozri príklad ";
    let mut next = 0;
    let mut send = |ops: &[Vec<u8>]| {
        let ops: Vec<_> = ops.iter().map(|op| input(op)).collect();
        let start = Instant::now();
        assert!(matches!(
            write(&state, &session, next, &ops),
            WriteAnswer::Stored { .. }
        ));
        next += ops.len() as u32;
        start.elapsed()
    };
    let blocks: Vec<_> = (0..10_000)
        .map(|n| paragraph(&doc, &format!("{sentence}{n}")))
        .collect();
    for batch in blocks.chunks(32) {
        send(batch);
    }
    let timed = |name: &str, times: &mut Vec<Duration>| {
        times.sort();
        let at = |share: usize| times[(times.len() - 1) * share / 100].as_secs_f64() * 1e3;
        println!(
            "{name}: median {:.1} ms, p95 {:.1} ms, longest {:.1} ms",
            at(50),
            at(95),
            at(100)
        );
    };
    let opened = |name: &str| {
        let mut times: Vec<_> = (0..7)
            .map(|_| {
                let start = Instant::now();
                let answer = open_note(&state, &id).expect("opened");
                let time = start.elapsed();
                assert!(matches!(answer, OpenedNote::Editor { .. }));
                time
            })
            .collect();
        timed(name, &mut times);
    };
    opened("open, 10,000 operations and no snapshot");
    let start = Instant::now();
    state.tend_notes(Duration::ZERO);
    println!(
        "text and snapshot in the background: {:.1} ms",
        start.elapsed().as_secs_f64() * 1e3
    );
    opened("open, from the snapshot");
    let mut keys: Vec<_> = (0..500)
        .map(|n| send(&[typed(&doc, 5_000 + n % 100, "x")]))
        .collect();
    timed("append one key press, acknowledged", &mut keys);
    opened("open, snapshot and 500 key presses");
    let search = Instant::now();
    assert_eq!(
        state
            .search("skalarny sucin", 5)
            .expect("search")
            .hits
            .len(),
        1
    );
    println!("search: {:.1} ms", search.elapsed().as_secs_f64() * 1e3);
}

/// Review 2026-12-31, T7: with the thread that runs in the app, not with `tend_notes` called by hand.
#[test]
fn a_page_back_from_the_trash_is_found_by_its_text() {
    let run = Run::new();
    let id = saved(create_page(&run, &page("Vektory")));
    let (session, doc) = open(&run, &id);
    write(&run, &session, 0, &[input(&paragraph(&doc, "jedinečné"))]);
    close_note(&run, &session).expect("closed");
    let finds = |seconds: u64| {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(seconds) {
            if !run.search("jedinecne", 5).expect("search").hits.is_empty() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        false
    };
    std::thread::scope(|scope| {
        scope.spawn(|| run.keep_notes());
        let at_first = finds(25);
        saved(delete_page(&run, &id));
        saved(restore_page(&run, &id));
        let again = finds(25);
        // Ends `keep_notes`, also when the test fails.
        run.close();
        assert!(at_first, "not found after it was written");
        assert!(again, "not found after it was restored");
    });
}

/// Review 2026-12-31, T8.
#[test]
fn a_task_names_the_page_that_has_its_block() {
    let run = Run::new();
    let here = saved(create_page(&run, &page("Vektory")));
    let other = saved(create_page(&run, &page("Matice")));
    let (session, doc) = open(&run, &here);
    let block = input(&paragraph(&doc, "block"));
    let block_id = new_id().expect("id").to_string();
    let form = super::edits::task("Príklad 4");
    let done = create_note_task(
        &run,
        &session,
        0,
        &block,
        (&some_id(), &other, &block_id),
        &form,
    );
    assert!(
        !matches!(done, Ok(NoteTaskAnswer::Stored { .. })),
        "the block is in one page and the task leads to another"
    );
    assert_eq!(done.unwrap_err().code, ErrorCode::InvalidArgument);
    assert!(
        note_history(&run, &here)
            .expect("history")
            .points
            .is_empty()
    );
    // The session goes on, and its number was not used.
    let done = create_note_task(
        &run,
        &session,
        0,
        &block,
        (&some_id(), &here, &block_id),
        &form,
    );
    assert!(matches!(done, Ok(NoteTaskAnswer::Stored { stored: 1, .. })));
}

/// Review 2026-12-31, T9: what was typed after a damaged operation is offered in full, not letter by letter with
/// repeated letters left out.
#[test]
fn text_typed_after_damage_is_offered_whole() {
    let run = Run::new();
    let id = saved(create_page(&run, &page("Vektory")));
    let (session, doc) = open(&run, &id);
    let first = input(&paragraph(&doc, "a"));
    let second = input(&paragraph(&doc, "b"));
    let third = input(&paragraph(&doc, ">"));
    write(&run, &session, 0, &[first, second, third]);
    let sentence = "Anna nesie banány na matematiku";
    for (n, letter) in sentence.chars().enumerate() {
        let op = input(&typed(&doc, 2, &letter.to_string()));
        assert_eq!(
            write(&run, &session, n as u32 + 3, &[op]),
            stored(n as u32 + 4)
        );
    }
    sql(
        &run,
        "UPDATE note_ops SET bytes = x'FF' WHERE device_seq = 2",
    );
    let answer = open_note(&run, &id).expect("opened");
    assert!(matches!(answer, OpenedNote::ReadOnly { .. }));
    let texts = recovered_texts(&run, &id).expect("texts").texts;
    let all: Vec<_> = texts.iter().map(|item| &*item.text).collect();
    assert!(
        all.concat().contains(sentence),
        "{} pieces: {all:?}",
        all.len()
    );
}

/// Review 2026-12-31, T10: `TABULA_NOTE_REQUESTS` random requests (from `TABULA_NOTE_SEED`) to the commands of notes, half of them nonsense. None
/// panics, whatever was answered with `Stored` is there afterwards, and memory and file agree.
#[test]
fn random_requests_never_panic_and_lose_nothing_acknowledged() {
    let requests: u32 =
        std::env::var("TABULA_NOTE_REQUESTS").map_or(1_500, |text| text.parse().expect("number"));
    let run = Run::new();
    let mut seed: u32 =
        std::env::var("TABULA_NOTE_SEED").map_or(0x9e37_79b9, |text| text.parse().expect("number"));
    let mut random = move |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize % n
    };
    struct Open {
        page: String,
        session: String,
        doc: Doc,
        next: u32,
    }
    let bad = [
        "",
        "x",
        "00000000-0000-0000-0000-000000000000",
        "\0",
        "🙂",
        "' OR 1=1 --",
    ];
    let subject = run.data().expect("data").subjects[0].id.to_string();
    let mut ids: Vec<String> = bad.iter().map(|id| (*id).to_owned()).collect();
    ids.push(subject);
    let mut editors: Vec<Open> = Vec::new();
    let mut kept: std::collections::BTreeMap<String, (String, Vec<u8>)> = Default::default();
    let mut counts: std::collections::BTreeMap<&str, u32> = Default::default();
    for n in 0..requests {
        let id = ids[random(ids.len())].clone();
        let other = ids[random(ids.len())].clone();
        let text = match random(6) {
            0 => String::new(),
            1 => "ž".repeat(random(400)),
            2 => bad[random(bad.len())].to_owned(),
            3 => "\u{202E}\u{200B}\n\t".to_owned(),
            _ => format!("Strana {n}"),
        };
        let (some, more) = (
            (random(2) == 0).then_some(&*id),
            (random(3) == 0).then_some(&*other),
        );
        let what = random(100);
        let name = match what {
            0..6 => {
                let form = PageInput {
                    subject_id: some.map(str::to_owned),
                    parent_page_id: more.map(str::to_owned),
                    icon: (random(4) == 0).then(|| text.clone()),
                    paper: (random(4) == 0).then(|| ["dark", "gold"][random(2)].to_owned()),
                    spell_language: ["sk", "none", "xx", ""][random(4)].to_owned(),
                    ..page(&text)
                };
                if let Ok(PageAnswer::Saved(done)) = create_page(&run, &form) {
                    ids.push(done.id);
                }
                if let Ok(PageAnswer::Saved(done)) = create_page(&run, &page("Dobrá")) {
                    ids.push(done.id);
                }
                "create"
            }
            6..9 => (rename_page(&run, &id, &text).is_ok(), "rename").1,
            9..13 => {
                (
                    move_page(&run, &id, some, more, Some(&other)).is_ok(),
                    "move",
                )
                    .1
            }
            13..15 => (star_page(&run, &id, random(2) == 0).is_ok(), "star").1,
            15..17 => {
                let _ = decorate_page(&run, &id, Some(&text), more);
                "decorate"
            }
            17..19 => {
                let _ = set_page_languages(&run, &id, ["sk", "none", "?"][random(3)], more);
                "languages"
            }
            19..22 => (delete_page(&run, &id).is_ok(), "delete").1,
            22..26 => (restore_page(&run, &id).is_ok(), "restore").1,
            26 => {
                if let Ok(PageAnswer::Saved(_)) = purge_page(&run, &id) {
                    let data = run.data().expect("data");
                    let is_there =
                        |page: &str| data.notebook().page(page.parse().expect("id")).is_some();
                    kept.retain(|_, (page, _)| is_there(page));
                }
                "purge"
            }
            27..37 => {
                if let Ok(OpenedNote::Editor {
                    session, updates, ..
                }) = open_note(&run, &id)
                {
                    let doc = editor();
                    let mut is_good = true;
                    for update in updates {
                        let update = STANDARD.decode(update).expect("base64");
                        let update = Update::decode_v1(&update).expect("update");
                        is_good &= doc.transact_mut().apply_update(update).is_ok();
                    }
                    if is_good {
                        editors.push(Open {
                            page: id.clone(),
                            session,
                            doc,
                            next: 0,
                        });
                    }
                }
                "open"
            }
            37..75 if !editors.is_empty() => {
                let at = random(editors.len());
                let open = &mut editors[at];
                let mut ops = Vec::new();
                for _ in 0..=random(4) {
                    let mut bytes = paragraph(&open.doc, &text);
                    if random(40) == 0 {
                        for _ in 0..=random(3) {
                            let place = random(bytes.len());
                            bytes[place] = random(256) as u8;
                        }
                    }
                    ops.push((input(&bytes), bytes));
                }
                // A sequence that is right, repeated, or ahead.
                let first = match random(12) {
                    0 => open.next + 1 + random(5) as u32,
                    1 => u32::MAX - random(3) as u32,
                    _ => open.next,
                };
                if random(20) == 0 {
                    // The same ID twice in one call.
                    ops.push(ops[0].clone());
                }
                let inputs: Vec<_> = ops.iter().map(|(input, _)| input.clone()).collect();
                let answer = write_note(&run, &open.session, first, &inputs);
                if let Ok(WriteAnswer::Stored { stored }) = answer {
                    if random(3) == 0 {
                        // Out of order: an old number with old IDs.
                        let again = write_note(&run, &open.session, first, &inputs);
                        assert_eq!(again.expect("no failure"), WriteAnswer::Stored { stored });
                    }
                    open.next = stored;
                    for (input, bytes) in ops {
                        kept.insert(input.id, (open.page.clone(), bytes));
                    }
                } else {
                    // The editor would open the note again.
                    editors.swap_remove(at);
                }
                "write"
            }
            75..78 if !editors.is_empty() => {
                let open = &mut editors[0];
                let bytes = paragraph(&open.doc, "úloha");
                let op = input(&bytes);
                let form = super::edits::task(&text);
                let source = (&*some_id(), &*open.page, &*some_id());
                let done = create_note_task(&run, &open.session, open.next, &op, source, &form);
                if let Ok(NoteTaskAnswer::Stored { stored, .. }) = done {
                    open.next = stored;
                    kept.insert(op.id, (open.page.clone(), bytes));
                } else {
                    editors.swap_remove(0);
                }
                "task"
            }
            78..80 if !editors.is_empty() => {
                let open = editors.swap_remove(random(editors.len()));
                close_note(&run, &open.session).expect("closed");
                let _ = close_note(&run, &text);
                "close"
            }
            80..83 => {
                let points = note_history(&run, &id).map(|history| history.points);
                let number = match points.as_deref() {
                    Ok([first, ..]) => first.number,
                    _ => [i64::MIN, -1, 0, i64::MAX][random(4)],
                };
                let _ = note_version(&run, &id, number);
                "history"
            }
            83..86 => {
                let found = recovered_texts(&run, &id).map(|found| found.texts);
                if let (Ok([first, ..]), Ok(id)) = (found.as_deref(), id.parse()) {
                    let _ = run.settle_recovered(id, first.number, true);
                }
                "recovered"
            }
            86..89 => {
                if let Ok(PageAnswer::Saved(done)) = add_dictionary_word(&run, &text, "sk") {
                    let _ = remove_dictionary_word(&run, &done.id);
                }
                let _ = remove_dictionary_word(&run, &id);
                "word"
            }
            89..93 => (take_back(&run, Step::Undo).is_ok(), "undo").1,
            93..95 => (take_back(&run, Step::Redo).is_ok(), "redo").1,
            95 => (run.tend_notes(Duration::ZERO), "tend").1,
            96 => (run.search(&text, random(200)).is_ok(), "search").1,
            _ => {
                let scope = PageScope::Subject { subject_id: id };
                let _ = pages(&run, &scope);
                let _ = pages(&run, &PageScope::Library).expect("list");
                let _ = deleted_pages(&run).expect("trash");
                "list"
            }
        };
        *counts.entry(name).or_default() += 1;
    }
    println!(
        "{requests} requests, {counts:?}, {} operations acknowledged",
        kept.len()
    );
    assert_eq!(run.data().expect("data").encode(), {
        let mut stored = run.stored();
        stored.extra.remove("pages");
        stored.extra.remove("dictionaryWords");
        stored.encode()
    });
    let path = run.folder().join("tabula.db");
    let conn = rusqlite::Connection::open(path).expect("open");
    let mut read = conn
        .prepare("SELECT page_id, bytes FROM note_ops WHERE op_id = ?1")
        .expect("query");
    for (id, (page, bytes)) in &kept {
        let found: (String, Vec<u8>) = read
            .query_row([id], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap_or_else(|error| panic!("acknowledged and gone: {id} {error}"));
        assert_eq!(&found, &(page.clone(), bytes.clone()));
    }
    let gaps: i64 = conn
        .query_row(
            "SELECT count(*) FROM (SELECT max(device_seq) AS last, count(*) AS n FROM note_ops
             GROUP BY page_id, part, device_id) WHERE last <> n",
            [],
            |row| row.get(0),
        )
        .expect("count");
    assert_eq!(gaps, 0, "a hole in the numbers");
}

/// Equal paragraphs after damage are all offered, and once.
#[test]
fn repeated_paragraphs_after_damage_are_all_offered() {
    let run = Run::new();
    let id = saved(create_page(&run, &page("Vektory")));
    let (session, doc) = open(&run, &id);
    let texts = ["preč", "áno", "áno", "nie", "áno", "nie"];
    let ops: Vec<_> = texts.map(|text| input(&paragraph(&doc, text))).into();
    write(&run, &session, 0, &ops);
    sql(
        &run,
        "UPDATE note_ops SET bytes = x'FF' WHERE device_seq = 1",
    );
    for _ in 0..2 {
        open_note(&run, &id).expect("opened");
        let found = recovered_texts(&run, &id).expect("texts").texts;
        let lines: Vec<_> = found.iter().flat_map(|item| item.text.lines()).collect();
        assert_eq!(lines, texts[1..]);
    }
}

/// KI-9 and KI-23: until the helper process exists, nothing reads content from outside. Here it is a piece that the library
/// would need very long for, or that nobody can read; both are never looked at. `nothing_but_change_writes` looks at the
/// source: no command restores a file, merges operations, or imports into a profile.
#[test]
fn what_nobody_has_checked_is_never_read() {
    let run = Run::new();
    let id = saved(create_page(&run, &page("Vektory")));
    let (session, doc) = open(&run, &id);
    let ops: Vec<_> = (0..25)
        .map(|n| input(&paragraph(&doc, &format!("vonku{n}"))))
        .collect();
    write(&run, &session, 0, &ops);
    tend(&run);
    let looks = |what: &str| {
        let answer = open_note(&run, &id).expect("opened");
        let OpenedNote::ReadOnly {
            reason,
            note,
            recovered,
        } = answer
        else {
            panic!("{what}: {answer:?}")
        };
        assert_eq!(
            (reason, recovered),
            (ReadOnlyReason::Unchecked, 0),
            "{what}"
        );
        assert_eq!(note.map(|note| note.text).unwrap_or_default(), "", "{what}");
        tend(&run);
        assert!(run.search("vonku1", 5).expect("search").hits.is_empty());
        let points = note_history(&run, &id).expect("history").points;
        for point in points {
            assert!(note_version(&run, &id, point.number).is_err(), "{what}");
        }
        let late = write(&run, &session, 25, &[input(&paragraph(&doc, "x"))]);
        assert_eq!(late, no(WriteRefusal::ReadOnly), "{what}");
    };
    // As a restore leaves it, with the search emptied.
    sql(
        &run,
        "UPDATE note_ops SET checked_at_ms = NULL; UPDATE note_snapshots SET checked_at_ms = NULL;
         INSERT OR IGNORE INTO search_pending SELECT 'note', page_id FROM note_ops",
    );
    looks("unchecked");
    sql(&run, "UPDATE note_ops SET bytes = x'FF'");
    looks("unreadable");
    sql(
        &run,
        "UPDATE note_ops SET quarantine_reason = 'x', quarantined_at_ms = 1",
    );
    looks("set aside before");
    // Pruned: nothing but the snapshot.
    sql(&run, "DELETE FROM note_ops");
    looks("only a snapshot");
}

#[test]
fn too_large_is_said_the_same_way_everywhere() {
    let run = Run::new();
    let id = saved(create_page(&run, &page("Vektory")));
    let (session, _) = open(&run, &id);
    let form = super::edits::task("Príklad 4");
    let block = new_id().expect("id").to_string();
    let limit = tabula_notes::MAX_OPERATION_BYTES;
    for (bytes, reason) in [
        (limit + 1, WriteRefusal::TooLarge),
        (limit * 2, WriteRefusal::TooLarge),
        // As large as is allowed, and no update.
        (limit, WriteRefusal::Malformed),
    ] {
        let op = input(&vec![0xFF; bytes]);
        assert_eq!(
            write(&run, &session, 0, std::slice::from_ref(&op)),
            no(reason)
        );
        let task = create_note_task(&run, &session, 0, &op, (&some_id(), &id, &block), &form);
        assert_eq!(task.expect("answer"), NoteTaskAnswer::Refused { reason });
    }
}

#[test]
fn the_editor_chooses_the_id_of_a_task_once() {
    let run = Run::new();
    let id = saved(create_page(&run, &page("Vektory")));
    let (session, doc) = open(&run, &id);
    let form = super::edits::task("Príklad 4");
    let block = input(&paragraph(&doc, "blok"));
    let (task, place) = (some_id(), some_id());
    let create = |task: &str, first, block: &NoteOperationInput| {
        create_note_task(&run, &session, first, block, (task, &id, &place), &form)
    };
    let tasks = || run.data().expect("data").tasks.len();
    let before = tasks();
    // Not random (the next occurrence of a repeated task has version 8), not in the form of this app, no ID.
    let next = tabula_core::next_task_id(tabula_core::Id::new(task.parse().expect("id")));
    for bad in [&*next.to_string(), &*task.to_lowercase(), "x", ""] {
        let error = create(bad, 0, &block).unwrap_err();
        assert_eq!(error.code, ErrorCode::InvalidArgument, "{bad}");
    }
    let first = create(&task, 0, &block).expect("answer");
    let NoteTaskAnswer::Stored {
        stored: 1,
        task: made,
    } = first
    else {
        panic!("{first:?}")
    };
    assert_eq!((made.id, tasks()), (task.clone(), before + 1));
    // The answer got lost.
    let again = create(&task, 0, &block).expect("answer");
    assert!(matches!(again, NoteTaskAnswer::Stored { stored: 1, .. }));
    // Another block with this task, the same block with another task, and an ID of a task from elsewhere.
    let reason = WriteRefusal::IdReused;
    let other = input(&paragraph(&doc, "iný"));
    let old = run.data().expect("data").tasks[0].id.to_string();
    for (task, first, block) in [
        (&*task, 1, &other),
        (&*some_id(), 0, &block),
        (&*old, 1, &other),
    ] {
        let taken = create(task, first, block).expect("answer");
        assert_eq!(taken, NoteTaskAnswer::Refused { reason }, "{task}");
    }
    // Also of a deleted one.
    take_back(&run, Step::Undo).expect("undone");
    let taken = create(&task, 1, &other).expect("answer");
    assert_eq!(taken, NoteTaskAnswer::Refused { reason });
    assert_eq!(tasks(), before + 1);
    // Nothing of the refused ones is in the note.
    assert_eq!(write(&run, &session, 1, &[other]), stored(2));
    assert_eq!(note_history(&run, &id).expect("history").points[0].edits, 2);
    // What the note refuses is said as `write_note` says it.
    saved(delete_page(&run, &id));
    let late = create(&some_id(), 2, &input(&paragraph(&doc, "x"))).expect("answer");
    let reason = WriteRefusal::PageDeleted;
    assert_eq!(late, NoteTaskAnswer::Refused { reason });
}

#[test]
fn an_empty_paragraph_for_the_caret_is_no_edit() {
    // With the clock of the system: a time that stands still would hide a change.
    let dir = tempfile::tempdir().expect("directory");
    let run = AppState::open(dir.path(), Dev::default());
    let id = saved(create_page(&run, &page("Vektory")));
    let (session, doc) = open(&run, &id);
    let edited = || {
        super::super::notes::page(&run, &id)
            .expect("page")
            .page
            .last_edited_at
    };
    let [cell, mut filler] = {
        // The cell itself comes from an earlier edit.
        let root = doc.get_or_insert_xml_fragment("default");
        let mut txn = doc.transact_mut();
        root.push_back(&mut txn, XmlElementPrelim::empty("detailsContent"));
        let cell = input(&txn.encode_update_v1());
        drop(txn);
        let mut txn = doc.transact_mut();
        let Some(XmlOut::Element(cell_node)) = root.get(&txn, 0) else {
            panic!("no block")
        };
        cell_node.push_back(&mut txn, XmlElementPrelim::empty("paragraph"));
        [cell, input(&txn.encode_update_v1())]
    };
    filler.is_edit = false;
    // The first write of a session would set the time.
    assert_eq!(write(&run, &session, 0, &[cell]), stored(1));
    let first = edited();
    assert!(first.is_some());
    close_note(&run, &session).expect("closed");
    let (session, _) = open(&run, &id);
    // With the clocks of its fields.
    let changed = || {
        let data = run.data().expect("data");
        let page = data.notebook().page(id.parse().expect("id"));
        page.expect("page").clone()
    };
    let before = changed();
    std::thread::sleep(Duration::from_millis(5));
    assert_eq!(write(&run, &session, 0, &[filler]), stored(1));
    close_note(&run, &session).expect("closed");
    assert_eq!((edited(), changed()), (first, before.clone()));
    // It is in the history like everything else.
    assert_eq!(note_history(&run, &id).expect("history").points[0].edits, 2);
    // Text is an edit whatever the editor calls it.
    let (session, doc) = open(&run, &id);
    let mut hidden = input(&paragraph(&doc, "skryté"));
    hidden.is_edit = false;
    assert_eq!(write(&run, &session, 0, &[hidden]), stored(1));
    assert_ne!(changed(), before);
}

#[test]
fn one_page_is_read() {
    let run = Run::new();
    let parent = saved(create_page(&run, &page("Vektory")));
    let form = PageInput {
        parent_page_id: Some(parent.clone()),
        ..page("Súčin")
    };
    let id = saved(create_page(&run, &form));
    let read = |id: &str| super::super::notes::page(&run, id);
    let found = read(&id).expect("page");
    let listed = pages(&run, &PageScope::Library).expect("pages").pages;
    let listed = listed
        .into_iter()
        .find(|page| page.id == id)
        .expect("listed");
    assert_eq!(found.page, PageView { level: 0, ..listed });
    assert!(!found.is_deleted && found.page.is_note);
    assert_eq!(found.page.parent_page_id.as_ref(), Some(&parent));
    saved(delete_page(&run, &id));
    assert!(read(&id).expect("page").is_deleted);
    saved(purge_page(&run, &id));
    assert_eq!(read(&id).unwrap_err().code, ErrorCode::NotFound);
    assert_eq!(read("x").unwrap_err().code, ErrorCode::InvalidArgument);
}

/// What the editor does when undo takes a new homework out of the note, redo puts it back, and undo takes it out again.
#[test]
fn the_task_of_a_homework_goes_and_comes_with_its_block() {
    use super::super::edits::delete_task_command;
    let run = Run::new();
    let id = saved(create_page(&run, &page("Vektory")));
    let (session, doc) = open(&run, &id);
    let block_id = new_id().expect("id").to_string();
    let block = {
        let root = doc.get_or_insert_xml_fragment("default");
        let mut txn = doc.transact_mut();
        let block = root.push_back(&mut txn, XmlElementPrelim::empty("homeworkBlock"));
        yrs::Xml::insert_attribute(&block, &mut txn, "blockId", Any::from(&*block_id));
        input(&txn.encode_update_v1())
    };
    let task_id = some_id();
    let form = super::edits::task("Príklad 4");
    let source = (&*task_id, &*id, &*block_id);
    let done = create_note_task(&run, &session, 0, &block, source, &form).expect("answer");
    assert!(matches!(done, NoteTaskAnswer::Stored { stored: 1, .. }));
    let is_there = || {
        let data = run.data().expect("data");
        data.tasks
            .iter()
            .any(|task| task.id.to_string() == task_id && !tabula_core::Record::is_deleted(task))
    };
    let next = || history(&run).expect("history").undo;
    let delete = || delete_task_command(&run, &task_id).expect("answer");
    assert_eq!((is_there(), next().as_deref()), (true, Some("task.create")));
    assert!(matches!(delete(), EditAnswer::Saved(_)));
    assert_eq!(
        (is_there(), next().as_deref()),
        (false, Some("task.delete"))
    );
    take_back(&run, Step::Undo).expect("undone");
    assert_eq!((is_there(), next().as_deref()), (true, Some("task.create")));
    assert!(matches!(delete(), EditAnswer::Saved(_)));
    assert_eq!(
        (is_there(), next().as_deref()),
        (false, Some("task.delete"))
    );
}

/// Not a test: storage for `apps/desktop/tests/kill-check.ts`, which kills this process while the real editor writes.
/// A request is a line `{"command", …}`, an answer a line that begins with `@`.
#[test]
#[ignore = "helper process"]
fn storage_over_a_pipe() {
    use serde_json::{Value, json};
    let Ok(dir) = std::env::var(KILL_DIR) else {
        return;
    };
    let state = AppState::open(Path::new(&dir), Dev::default());
    let answer = |request: &Value| -> Result<Value, crate::commands::CommandError> {
        let text = |key: &str| request[key].as_str().expect("text").to_owned();
        let first = || request["first"].as_u64().expect("number") as u32;
        let take = |key: &str| request[key].clone();
        Ok(match &*text("command") {
            "create" => json!(saved(create_page(&state, &page("Vektory")))),
            "open" => json!(open_note(&state, &text("page"))?),
            "write" => {
                let operations: Vec<NoteOperationInput> =
                    serde_json::from_value(take("operations")).expect("operations");
                json!(write_note(&state, &text("session"), first(), &operations)?)
            }
            "task" => {
                let operation = serde_json::from_value(take("operation")).expect("operation");
                let form = serde_json::from_value(take("form")).expect("form");
                let source = (&*text("taskId"), &*text("pageId"), &*text("blockId"));
                let session = text("session");
                json!(create_note_task(
                    &state,
                    &session,
                    first(),
                    &operation,
                    source,
                    &form
                )?)
            }
            "tasks" => {
                let data = state.data()?;
                let ids = data.tasks.iter().map(|task| task.id.to_string());
                json!(ids.collect::<Vec<_>>())
            }
            _ => json!(null),
        })
    };
    println!("\n@ready");
    for line in std::io::stdin().lines() {
        let request = serde_json::from_str(&line.expect("line")).expect("JSON");
        match answer(&request) {
            Ok(value) => println!("\n@{}", json!({ "ok": value })),
            Err(error) => println!("\n@{}", json!({ "error": error })),
        }
    }
}

#[test]
fn a_note_is_found_by_an_embed_and_by_a_caption() {
    let run = Run::new();
    let id = saved(create_page(&run, &page("Vektory")));
    let (session, doc) = open(&run, &id);
    let block = {
        let root = doc.get_or_insert_xml_fragment("default");
        let mut txn = doc.transact_mut();
        for (kind, name, value) in [
            ("embedBlock", "title", "Skalárny súčin"),
            ("embedBlock", "url", "https://videa.example.org/trojuholnik"),
            ("image", "caption", "Rovnobežník síl"),
        ] {
            let block = root.push_back(&mut txn, XmlElementPrelim::empty(kind));
            yrs::Xml::insert_attribute(&block, &mut txn, name, Any::from(value));
        }
        input(&txn.encode_update_v1())
    };
    assert_eq!(write(&run, &session, 0, &[block]), stored(1));
    tend(&run);
    for query in [
        "skalarny",
        "videa.example.org",
        "trojuholnik",
        "rovnobeznik",
    ] {
        let hits = run.search(query, 5).expect("search").hits;
        assert_eq!(hits.len(), 1, "{query}");
        assert_eq!(hits[0].id, id);
    }
}

/// A paragraph at the end with a chip for each page: `before`, then the chips.
fn linking(doc: &Doc, before: &str, pages: &[&str]) -> Vec<u8> {
    let root = doc.get_or_insert_xml_fragment("default");
    let mut txn = doc.transact_mut();
    let block = root.push_back(&mut txn, XmlElementPrelim::empty("paragraph"));
    block.push_back(&mut txn, XmlTextPrelim::new(before));
    for page in pages {
        let chip = block.push_back(&mut txn, XmlElementPrelim::empty("pageChip"));
        chip.insert_attribute(&mut txn, "pageId", *page);
        // To a block of the page: a link to the page all the same.
        chip.insert_attribute(&mut txn, "targetBlockId", some_id());
    }
    txn.encode_update_v1()
}

/// Title, count and excerpt, by title.
fn linked(state: &AppState, id: &str) -> Vec<(String, u32, String)> {
    let found = page_backlinks(state, id).expect("links").pages;
    let mut found: Vec<_> = found
        .into_iter()
        .map(|link| (link.page.title, link.count, link.excerpt))
        .collect();
    found.sort();
    found
}

fn row(title: &str, count: u32, excerpt: &str) -> (String, u32, String) {
    (title.to_owned(), count, excerpt.to_owned())
}

#[test]
fn pages_that_link_here_stay_right() {
    let run = Run::new();
    let target = saved(create_page(&run, &page("Cieľ")));
    let first = saved(create_page(&run, &page("A")));
    let second = saved(create_page(&run, &page("B")));
    let write_all = |id: &str, text: &str, links: &[&str]| {
        let (session, doc) = open(&run, id);
        let op = input(&linking(&doc, text, links));
        assert_eq!(write(&run, &session, 0, &[op]), stored(1));
        close_note(&run, &session).expect("closed");
        tend(&run);
    };
    // A link to itself and one that is no ID are not listed.
    write_all(&first, "pozri sem", &[&target, &target, &first, "x"]);
    write_all(&second, "aj tu", &[&target]);
    write_all(&target, "cieľ", &[]);
    let both = vec![row("A", 2, "pozri sem"), row("B", 1, "aj tu")];
    assert_eq!(linked(&run, &target), both);
    assert!(linked(&run, &first).is_empty());

    saved(rename_page(&run, &first, "A2"));
    tend(&run);
    assert_eq!(linked(&run, &target)[0].0, "A2");
    saved(rename_page(&run, &first, "A"));
    saved(move_page(&run, &first, None, Some(&second), None));
    tend(&run);
    assert_eq!(linked(&run, &target), both);

    // In the trash, with the page below it: not named, also before the index has heard of it.
    saved(delete_page(&run, &second));
    assert!(linked(&run, &target).is_empty());
    tend(&run);
    saved(restore_page(&run, &second));
    tend(&run);
    assert_eq!(linked(&run, &target), both);
    // The target goes and comes back.
    saved(delete_page(&run, &target));
    tend(&run);
    saved(restore_page(&run, &target));
    tend(&run);
    assert_eq!(linked(&run, &target), both);

    // After a restart, and after the index was built again, as at an update of the app.
    run.state.pause();
    run.state.reopen().expect("opened");
    assert_eq!(linked(&run, &target), both);
    sql(&run, "UPDATE search_state SET version = 0");
    run.state.pause();
    {
        // What the app does in the background after it was opened.
        let device = tabula_store::Device {
            id: new_id().expect("id"),
            hlc_node: 1,
        };
        let mut store = tabula_store::Store::open(run.folder(), device, 0).expect("store");
        while !store.catch_up_search().expect("indexed") {}
    }
    run.state.reopen().expect("opened");
    assert!(linked(&run, &target).is_empty());
    tend(&run);
    assert_eq!(linked(&run, &target), both);

    // The link is edited away.
    let (session, doc) = open(&run, &second);
    let removed = {
        let root = doc.get_or_insert_xml_fragment("default");
        let mut txn = doc.transact_mut();
        let blocks = root.len(&txn);
        root.remove_range(&mut txn, 0, blocks);
        txn.encode_update_v1()
    };
    assert_eq!(write(&run, &session, 0, &[input(&removed)]), stored(1));
    close_note(&run, &session).expect("closed");
    tend(&run);
    assert_eq!(linked(&run, &target), [row("A", 2, "pozri sem")]);

    // For good: no excerpt of the note is left.
    saved(delete_page(&run, &first));
    saved(purge_page(&run, &first));
    tend(&run);
    assert!(linked(&run, &target).is_empty());
    let path = run.folder().join("tabula.db");
    let conn = rusqlite::Connection::open(path).expect("open");
    let left: i64 = conn
        .query_row("SELECT count(*) FROM search_links", [], |row| row.get(0))
        .expect("counted");
    assert_eq!(left, 0);
}

/// `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release -p tabula-desktop backlinks_of_5000 -- --ignored --nocapture`
/// (debug assertions: a fixture run exists only with them).
#[test]
#[ignore = "a measurement"]
fn backlinks_of_5000_pages() {
    let run = Run::new();
    let target = saved(create_page(&run, &page("Cieľ")));
    let new: Vec<NewPage> = (1..5000)
        .map(|n| NewPage {
            id: new_id().expect("id"),
            title: format!("Strana {n}"),
            icon: None,
            paper: None,
            subject_id: None,
            parent_page_id: None,
            spell_language: "sk".to_owned(),
        })
        .collect();
    let all = |edit: &mut NotebookEdit| {
        new.iter()
            .try_for_each(|new| edit.create_page(new).map(|_| ()))
    };
    run.change(Step::Notebook(None, &all)).expect("created");
    for links in [200, 4999] {
        sql(
            &run,
            &format!(
                "DELETE FROM search_links;
                 INSERT INTO search_links SELECT id, '{target}', 1, 'pozri aj túto stránku o vektoroch'
                 FROM entities WHERE type = 'page' AND id <> '{target}' LIMIT {links}"
            ),
        );
        let mut times: Vec<Duration> = (0..21)
            .map(|_| {
                let start = Instant::now();
                let found = page_backlinks(&run, &target).expect("links");
                let bytes = serde_json::to_vec(&found).expect("json");
                assert_eq!(found.pages.len(), links);
                assert!(!bytes.is_empty());
                start.elapsed()
            })
            .collect();
        times.sort();
        println!(
            "{links} backlinks of 5,000 pages: median {:?}, worst {:?}",
            times[10], times[20]
        );
    }
}

/// Added by the review of the backlinks: IDs as others may write them, and pages that are not of this profile.
#[test]
fn review_links_that_point_nowhere() {
    let run = Run::new();
    let target = saved(create_page(&run, &page("Target")));
    let source = saved(create_page(&run, &page("Source")));
    let other = some_id();
    let (session, doc) = open(&run, &source);
    let lower = target.to_lowercase();
    let odd = [&*target, &lower, "", "x", &other, "' OR 1=1 --"];
    let op = input(&linking(&doc, "<b>x</b>", &odd));
    assert_eq!(write(&run, &session, 0, &[op]), stored(1));
    close_note(&run, &session).expect("closed");
    tend(&run);
    println!("{target} in two spellings: {:?}", linked(&run, &target));
    assert_eq!(linked(&run, &target).len(), 1);
    // Of a page that is not here the command names who links to it: pages of this profile only.
    println!("a page of nobody: {:?}", linked(&run, &other));
    saved(delete_page(&run, &target));
    saved(purge_page(&run, &target));
    tend(&run);
    println!("a purged target: {:?}", linked(&run, &target));
    assert!(page_backlinks(&run, "x").is_err());
}

/// Added by the review: a profile of the build before this one, one that this build and then the older one opened, and an
/// end in the middle of the rebuild.
#[test]
fn review_the_index_of_another_build() {
    let run = Run::new();
    let target = saved(create_page(&run, &page("Target")));
    for n in 0..30 {
        let source = saved(create_page(&run, &page(&format!("S{n}"))));
        let (session, doc) = open(&run, &source);
        let op = input(&linking(&doc, "see", &[&target]));
        assert_eq!(write(&run, &session, 0, &[op]), stored(1));
        close_note(&run, &session).expect("closed");
    }
    while !run.tend_notes(Duration::ZERO) {}
    assert_eq!(linked(&run, &target).len(), 30);
    let device = || tabula_store::Device {
        id: new_id().expect("id"),
        hlc_node: 1,
    };
    let before = run.stored().encode();
    for older in [
        "DROP TABLE search_links; UPDATE search_state SET version = 2",
        "UPDATE search_links SET excerpt = 'old', count = 9; UPDATE search_state SET version = 2",
    ] {
        sql(&run, older);
        run.state.pause();
        {
            let mut store = tabula_store::Store::open(run.folder(), device(), 0).expect("store");
            assert!(!store.search_is_complete().expect("asked"));
            // Ends here, with the rest undone.
            let _ = store.catch_up_search().expect("indexed");
        }
        {
            let mut store = tabula_store::Store::open(run.folder(), device(), 0).expect("store");
            while !store.catch_up_search().expect("indexed") {}
        }
        run.state.reopen().expect("opened");
        assert!(
            !run.tend_notes(Duration::ZERO),
            "one round of 16 is not all"
        );
        let partly = linked(&run, &target).len();
        run.state.pause();
        run.state.reopen().expect("opened");
        assert_eq!(linked(&run, &target).len(), partly, "kept over a restart");
        while !run.tend_notes(Duration::ZERO) {}
        let found = linked(&run, &target);
        assert_eq!((found.len(), found[0].1, &*found[0].2), (30, 1, "see"));
        println!("{partly} of 30 after the first round");
        assert_eq!(
            run.stored().encode(),
            before,
            "the records are as they were"
        );
    }
}

/// Added by the review: what the links add to the rebuild, and how long a note of nothing but links holds the store.
#[test]
#[ignore = "a measurement"]
fn review_the_rebuild_of_500_notes() {
    let run = Run::new();
    let target = saved(create_page(&run, &page("Target")));
    let other = some_id();
    for n in 0..500 {
        let source = saved(create_page(&run, &page(&format!("S{n}"))));
        let (session, doc) = open(&run, &source);
        for _ in 0..30 {
            paragraph(
                &doc,
                "Veta o vektoroch a ich skalárnom súčine, ktorá je dosť dlhá.",
            );
        }
        linking(&doc, "see", &[&target, &other, &target]);
        let all = doc
            .transact()
            .encode_state_as_update_v1(&yrs::StateVector::default());
        assert_eq!(write(&run, &session, 0, &[input(&all)]), stored(1));
        close_note(&run, &session).expect("closed");
    }
    while !run.tend_notes(Duration::ZERO) {}
    sql(
        &run,
        "INSERT OR IGNORE INTO search_pending SELECT 'note', id FROM entities WHERE type = 'page'",
    );
    let start = Instant::now();
    let mut rounds = 0;
    while !run.tend_notes(Duration::ZERO) {
        rounds += 1;
    }
    println!(
        "500 notes: {:?} of work in {rounds} rounds",
        start.elapsed()
    );
    let (session, doc) = open(&run, &target);
    for _ in 0..30 {
        paragraph(
            &doc,
            "Veta o vektoroch a ich skalárnom súčine, ktorá je dosť dlhá.",
        );
    }
    linking(&doc, "see", &[&other]);
    let all = doc
        .transact()
        .encode_state_as_update_v1(&yrs::StateVector::default());
    close_note(&run, &session).expect("closed");
    let note = tabula_notes::Note::load([all.as_slice()]).expect("note");
    let time = |run: &dyn Fn()| {
        let start = Instant::now();
        (0..500).for_each(|_| run());
        start.elapsed()
    };
    println!(
        "the text of 500: {:?}",
        time(&|| drop(note.plain_text().expect("text")))
    );
    println!(
        "the links of 500: {:?}",
        time(&|| drop(note.page_links().expect("links")))
    );

    for chips in [10_000, 50_000] {
        let source = saved(create_page(&run, &page("Hostile")));
        let (session, doc) = open(&run, &source);
        let pages: Vec<String> = (0..chips).map(|_| some_id()).collect();
        let pages: Vec<&str> = pages.iter().map(String::as_str).collect();
        let op = input(&linking(&doc, &"x".repeat(300), &pages));
        let answer = write(&run, &session, 0, &[op]);
        println!("{chips} chips written: {answer:?}");
        close_note(&run, &session).expect("closed");
        let (start, mut longest) = (Instant::now(), Duration::ZERO);
        std::thread::scope(|scope| {
            let tending = scope.spawn(|| while !run.tend_notes(Duration::ZERO) {});
            while !tending.is_finished() {
                let asked = Instant::now();
                linked(&run, &target);
                longest = longest.max(asked.elapsed());
            }
        });
        println!(
            "{chips} chips: indexed in {:?}, a command waited at most {longest:?}",
            start.elapsed()
        );
    }
}
