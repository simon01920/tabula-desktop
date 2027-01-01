// SPDX-License-Identifier: AGPL-3.0-only
use std::io::Write;

use tempfile::TempDir;

use super::*;
use crate::backup::{Reason, restore};
use crate::notes::pages::{NewPage, NotebookEdit, RecordType};
use crate::notes::{Engine, MAIN, NOTE_ENGINE, NewOperation, Seen};
use crate::store::{Device, Outcome};

const NOW: i64 = 1_800_000_000_000;
const DEVICE: Device = Device {
    id: Uuid::from_bytes([1; 16]),
    hlc_node: 7,
};

fn id(n: u8) -> Uuid {
    Uuid::from_random([n; 16])
}

fn uuid(text: &str) -> Uuid {
    text.parse().unwrap()
}

/// A store with the pages 1, 2 and 3.
struct Book {
    dir: TempDir,
    store: Store,
    session: Session,
}

impl Book {
    fn new() -> Self {
        Book::with_pages(&[id(1), id(2), id(3)])
    }

    fn with_pages(pages: &[Uuid]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path(), DEVICE, NOW).unwrap();
        let session = store.session().unwrap();
        let mut book = Book {
            dir,
            store,
            session,
        };
        for page in pages {
            let new = NewPage {
                id: *page,
                title: "Vektory".to_owned(),
                icon: None,
                paper: None,
                subject_id: None,
                parent_page_id: None,
                spell_language: "sk".to_owned(),
            };
            book.edit(NOW, |edit| edit.create_page(&new).map(|_| ()));
        }
        book
    }

    fn edit(&mut self, now: i64, change: impl FnOnce(&mut NotebookEdit) -> Result<(), PageError>) {
        let edit = self.session.edit_notebook(now, change).unwrap();
        self.session = self.store.save_notebook(edit, Some("page"), now).unwrap();
    }

    fn incoming(&self, bytes: &[u8]) -> IncomingFile {
        let mut file = Incoming::begin(self.dir.path()).unwrap();
        for piece in bytes.chunks(7) {
            file.write(piece).unwrap();
        }
        file.finish().unwrap()
    }

    fn try_add(&mut self, page: Uuid, attachment: Uuid, bytes: &[u8]) -> Result<()> {
        let new = NewAttachment {
            id: attachment,
            page,
            file: self.incoming(bytes),
            mime_type: "application/octet-stream".to_owned(),
            file_name: "Zadanie.pdf".to_owned(),
            web_mark: true,
            pixels: Some((4_000, 3_000)),
        };
        self.session = self.store.add_attachment(&self.session, new, NOW)?;
        Ok(())
    }

    fn add(&mut self, page: Uuid, attachment: Uuid, bytes: &[u8]) {
        self.try_add(page, attachment, bytes).unwrap();
    }

    fn copy(&mut self, page: Uuid, ids: &[Uuid]) -> (Vec<Option<Attachment>>, Vec<Uuid>) {
        let done = self.store.copy_attachments(&self.session, page, ids, NOW);
        let (session, new) = done.unwrap();
        self.session = session;
        let reader = self.reader();
        let own = ids
            .iter()
            .map(|id| reader.attachment_in(page, *id).unwrap());
        (own.collect(), new)
    }

    /// An operation that names the attachment as the editor's updates do: the ID as plain text among other bytes.
    fn name_it(&mut self, page: Uuid, attachment: Uuid) {
        let mut bytes = vec![1, 0, 119, 36];
        bytes.extend(attachment.to_string().as_bytes());
        bytes.push(0);
        self.write_op(page, bytes);
    }

    fn write_op(&mut self, page: Uuid, bytes: Vec<u8>) {
        let mut op = [0; 16];
        op.copy_from_slice(
            &sha2::Digest::finalize(sha2::Digest::chain_update(
                <sha2::Sha256 as sha2::Digest>::new(),
                [page.as_bytes(), &*bytes].concat(),
            ))[..16],
        );
        let operation = NewOperation {
            op_id: Uuid::from_random(op),
            seen: Seen::new(),
            bytes,
        };
        self.store
            .append_note(page, MAIN, NOTE_ENGINE, &[operation], NOW)
            .unwrap();
    }

    fn delete(&mut self, page: Uuid, now: i64) {
        self.edit(now, |edit| edit.delete_page(page));
    }

    fn purge(&mut self, page: Uuid) -> Vec<(RecordType, Uuid)> {
        self.delete(page, NOW);
        let (session, gone) = self.store.purge_page(&self.session, page, NOW).unwrap();
        self.session = session;
        gone
    }

    fn reader(&self) -> Reader {
        self.store.reader().unwrap()
    }

    fn record(&self, attachment: Uuid) -> Option<Attachment> {
        self.reader().attachment(attachment).unwrap()
    }

    fn state(&self, attachment: Uuid) -> String {
        let query = "SELECT state FROM attachments WHERE id = ?1";
        let id = attachment.to_string();
        let state = self.store.conn.query_row(query, [id], |row| row.get(0));
        state.unwrap()
    }

    fn content(&self, attachment: Uuid) -> Vec<u8> {
        let record = self.record(attachment).unwrap();
        let mut bytes = Vec::new();
        let mut file = self.reader().attachment_file(&record).unwrap();
        std::io::Read::read_to_end(&mut file, &mut bytes).unwrap();
        bytes
    }

    fn files(&self) -> usize {
        entries(self.dir.path()).unwrap().len()
    }

    fn clean(&mut self, now: i64) -> usize {
        self.store.clean_attachments(now).unwrap()
    }

    /// Looks as the app does, once in a while, until `days` have gone by.
    fn clean_until(&mut self, days: i64) -> usize {
        let looks = (1..=days / 10)
            .map(|n| n * 10)
            .filter(|day| *day < days)
            .chain([days]);
        looks.map(|day| self.clean(NOW + day * DAY_MS)).sum()
    }
}

#[track_caller]
fn refusal<T>(result: Result<T>) -> AttachmentError {
    match result {
        Err(StoreError::Attachment(error)) => error,
        Err(error) => panic!("{error:?}"),
        Ok(_) => panic!("done"),
    }
}

#[test]
fn a_file_is_stored_once_and_is_there_after_a_restart() {
    let mut book = Book::new();
    book.add(id(1), id(10), b"the same bytes");
    book.add(id(1), id(11), b"the same bytes");
    book.add(id(2), id(12), b"other bytes");
    assert_eq!(book.files(), 2);
    let Book { dir, store, .. } = book;
    drop(store);
    let store = Store::open(dir.path(), DEVICE, NOW).unwrap();
    let reader = store.reader().unwrap();
    let record = reader.attachment(id(11)).unwrap().unwrap();
    assert_eq!(
        record,
        Attachment {
            id: id(11),
            kind: "file".to_owned(),
            sha256: record.sha256,
            byte_count: 14,
            mime_type: "application/octet-stream".to_owned(),
            file_name: "Zadanie.pdf".to_owned(),
            owner: id(1),
            copy_of: None,
            web_mark: true,
            pixels: Some((4_000, 3_000)),
        }
    );
    // `printf 'the same bytes' | sha256sum`, so the name is the hash and nothing else.
    let name = path(dir.path(), &record.sha256);
    assert_eq!(fs::read(&name).unwrap(), b"the same bytes");
    let name = name.file_name().unwrap().to_str().unwrap().to_owned();
    assert_eq!(name.len(), 64);
    assert!(name.starts_with("7d95d9eeb9c191ad"), "{name}");
}

#[test]
fn only_a_live_note_takes_files_and_a_refused_one_leaves_nothing() {
    let mut book = Book::new();
    book.delete(id(2), NOW);
    let deleted = book.try_add(id(2), id(10), b"x");
    assert!(matches!(deleted, Err(StoreError::Page(PageError::Deleted))));
    let missing = book.try_add(id(9), id(10), b"x");
    assert!(matches!(
        missing,
        Err(StoreError::Page(PageError::NotFound))
    ));
    assert_eq!(book.files(), 0);
    // A session of before another write.
    let old = book.session.clone();
    book.add(id(1), id(10), b"x");
    let new = NewAttachment {
        id: id(11),
        page: id(1),
        file: book.incoming(b"y"),
        mime_type: String::new(),
        file_name: String::new(),
        web_mark: false,
        pixels: None,
    };
    let stale = book.store.add_attachment(&old, new, NOW);
    assert!(matches!(stale, Err(StoreError::Changed)));
    assert_eq!(book.files(), 1);
    // An ID is used once.
    assert!(book.try_add(id(1), id(10), b"z").is_err());
    assert_eq!(book.content(id(10)), b"x");
}

/// The example of DATA_MODEL §3.7c, with its IDs.
#[test]
fn a_copy_of_a_copy_names_the_first_original_and_outlives_both() {
    let p = uuid("55555555-5555-4555-8555-555555555555");
    let q = uuid("B6D13A43-6FFE-85C0-A32E-60F5B95F4360");
    let r = uuid("88888888-8888-4888-8888-888888888888");
    let x = uuid("77777777-7777-4777-8777-777777777777");
    let in_q = uuid("0108C897-5A38-839E-ACD8-3B28D78ADEDA");
    let in_r = uuid("48EA17D0-FE14-8DB6-BC6F-10A4944F92EB");
    let mut book = Book::with_pages(&[p, q, r]);
    book.add(p, x, b"%PDF-1.7");

    let (own, new) = book.copy(q, &[x]);
    assert_eq!(own[0].as_ref().unwrap().id, in_q);
    assert_eq!(new, [in_q]);
    // From the copy, as a student does who copies the page Q.
    let (own, _) = book.copy(r, &[in_q, x, in_q]);
    assert!(own.iter().all(|own| own.as_ref().unwrap().id == in_r));
    for (copy, page) in [(in_q, q), (in_r, r)] {
        let record = book.record(copy).unwrap();
        assert_eq!((record.owner, record.copy_of), (page, Some(x)));
        assert_eq!(record.file_name, "Zadanie.pdf");
        assert!(record.web_mark);
        assert_eq!(record.pixels, Some((4_000, 3_000)));
    }
    // Pasting again, or back into the first page, makes nothing new.
    for (page, own) in [(r, in_r), (q, in_q), (p, x)] {
        for from in [x, in_q, in_r] {
            let (found, new) = book.copy(page, &[from]);
            assert_eq!((found[0].as_ref().unwrap().id, new), (own, vec![]));
        }
    }
    assert_eq!(book.files(), 1);

    assert_eq!(
        book.purge(p),
        [(RecordType::Page, p), (RecordType::Attachment, x)]
    );
    book.purge(q);
    assert_eq!(book.clean(NOW), 0);
    assert_eq!((book.record(x), book.record(in_q)), (None, None));
    assert_eq!(book.content(in_r), b"%PDF-1.7");
    // R looks up X, whose record is gone, and finds its own.
    let found = book.reader().attachment_in(r, x).unwrap().unwrap();
    assert_eq!(found.id, in_r);
    // A page without one gets nothing for what is gone.
    assert_eq!(book.reader().attachment_in(p, id(99)).unwrap(), None);

    book.purge(r);
    assert_eq!((book.clean(NOW), book.files()), (1, 0));
}

#[test]
fn pixels_are_both_there_or_neither() {
    let mut book = Book::new();
    for (n, pixels, is_kept) in [
        (10, Some((1, 100_000)), true),
        (11, Some((0, 5)), false),
        (12, Some((5, 100_001)), false),
        (13, None, false),
    ] {
        let new = NewAttachment {
            id: id(n),
            page: id(1),
            file: book.incoming(&[n]),
            mime_type: String::new(),
            file_name: "a.png".to_owned(),
            web_mark: false,
            pixels,
        };
        let session = book.store.add_attachment(&book.session, new, NOW);
        if pixels.is_some() && !is_kept {
            assert_eq!(refusal(session), AttachmentError::BadPixels);
            assert_eq!(book.record(id(n)), None);
            continue;
        }
        book.session = session.unwrap();
        let query = "SELECT pixel_width IS NOT NULL, pixel_height IS NOT NULL FROM attachments WHERE id = ?1";
        let stored: (bool, bool) = book
            .store
            .conn
            .query_row(query, [id(n).to_string()], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .unwrap();
        assert_eq!(stored, (is_kept, is_kept), "{pixels:?}");
        assert_eq!(book.record(id(n)).unwrap().pixels.is_some(), is_kept);
    }
    // From another device: one alone, and one that is no size. The stored value stays.
    for sql in [
        "pixel_width = NULL",
        "pixel_width = -5",
        "pixel_height = 9000000000",
    ] {
        let sql = format!(
            "UPDATE attachments SET pixel_width = 7, pixel_height = 7; UPDATE attachments SET {sql}"
        );
        book.store.conn.execute_batch(&sql).unwrap();
        assert_eq!(book.record(id(10)).unwrap().pixels, None, "{sql}");
    }
}

#[test]
fn a_block_of_another_page_without_a_copy_still_finds_the_file() {
    let mut book = Book::new();
    book.add(id(1), id(10), b"x");
    let found = book.reader().attachment_in(id(2), id(10)).unwrap().unwrap();
    assert_eq!(found.owner, id(1));
}

/// Lead, 2027-01-01: taking a picture out is the undo of the editor. The planner's keeps what it had, its redo too.
#[test]
fn adding_a_file_is_no_step_of_undo() {
    let mut book = Book::new();
    book.edit(NOW, |edit| edit.star_page(id(2), true));
    let undone = book.store.undo(&book.session, NOW).unwrap().unwrap();
    book.session = undone.session;
    let labels = book.store.undo_labels().unwrap();
    assert!(labels.0.is_some() && labels.1.is_some());
    book.add(id(1), id(10), b"x");
    book.copy(id(2), &[id(10)]);
    assert_eq!(book.store.undo_labels().unwrap(), labels);
    let redone = book.store.redo(&book.session, NOW).unwrap().unwrap();
    assert_eq!(redone.outcome, Outcome::Done);
    assert_eq!(book.content(id(10)), b"x");
}

#[test]
fn a_file_whose_block_never_came_goes_after_thirty_days() {
    let mut book = Book::new();
    book.add(id(1), id(10), b"never named");
    book.add(id(1), id(11), b"named elsewhere");
    // The copy step was forgotten: another page names the record itself.
    book.name_it(id(2), id(11));
    assert_eq!((book.clean_until(29), book.files()), (0, 2));
    assert_eq!(book.clean(NOW + 31 * DAY_MS), 1);
    assert_eq!(book.record(id(10)), None);
    assert_eq!(book.content(id(11)), b"named elsewhere");
}

/// The editor forgot to put the new ID into the block that was pasted. The page names its file by the old one.
#[test]
fn a_copy_that_its_page_names_by_the_first_id_stays() {
    let mut book = Book::new();
    book.add(id(1), id(10), b"x");
    let (own, _) = book.copy(id(2), &[id(10)]);
    let own = own[0].as_ref().unwrap().id;
    book.name_it(id(2), id(10));
    assert_eq!(book.clean_until(100), 0);
    book.purge(id(1));
    assert_eq!(book.clean(NOW + 200 * DAY_MS), 0);
    assert_eq!(book.content(own), b"x");
}

/// Page 2 names the copy that belongs to page 3, and both pages with records go.
#[test]
fn a_page_that_names_a_foreign_record_gets_its_own_at_the_purge() {
    let mut book = Book::new();
    book.add(id(1), id(10), b"x");
    let (own, _) = book.copy(id(3), &[id(10)]);
    let in_3 = own[0].as_ref().unwrap().id;
    book.name_it(id(3), in_3);
    book.name_it(id(2), in_3);
    book.purge(id(1));
    book.purge(id(3));
    let found = book.reader().attachment_in(id(2), in_3).unwrap().unwrap();
    assert_eq!((found.owner, found.copy_of), (id(2), Some(id(10))));
    assert_eq!(found.id, copy_id(id(2), id(10)));
    assert_eq!(book.clean_until(100), 0);
    assert_eq!(book.content(found.id), b"x");
    // What is left of the one in between shows nothing and holds nothing.
    assert_eq!(book.record(in_3), None);
    book.purge(id(2));
    assert_eq!((book.clean(NOW), book.files()), (1, 0));
}

/// Each holder alone keeps the file, and its end lets it go.
#[test]
fn a_file_stays_as_long_as_anybody_needs_it() {
    let long = 500;
    // A page, although the block was deleted: every older version of the note still has it.
    let mut book = Book::new();
    book.add(id(1), id(10), b"x");
    book.name_it(id(1), id(10));
    book.write_op(id(1), b"the block is deleted".to_vec());
    assert_eq!(book.clean_until(long), 0);
    // The trash.
    book.delete(id(1), NOW + long * DAY_MS);
    assert_eq!(book.clean(NOW + (long + 1) * DAY_MS), 0);
    assert_eq!(book.content(id(10)), b"x");
    let now = NOW + (long + 2) * DAY_MS;
    book.edit(now, |edit| edit.restore_page(id(1)));
    assert_eq!(book.content(id(10)), b"x");
    // A purge is the end.
    book.purge(id(1));
    assert_eq!(book.clean(now), 1);

    // A snapshot alone, as after pruning.
    let mut book = Book::new();
    book.add(id(1), id(10), b"x");
    let engine = Engine { ..NOTE_ENGINE };
    let bytes = id(10).to_string().into_bytes();
    let made = book
        .store
        .put_note_snapshot(id(1), MAIN, engine, &Seen::new(), &bytes, NOW);
    made.unwrap();
    book.store
        .expire_journals(NOW + 31 * DAY_MS)
        .map(|_| ())
        .unwrap();
    assert_eq!(book.clean_until(long), 0);

    // A backup, after the page is gone.
    let mut book = Book::new();
    book.add(id(1), id(10), b"x");
    let backup = book.store.backup(Reason::Manual, NOW).unwrap();
    book.purge(id(1));
    assert_eq!(book.clean(NOW), 0);
    // One that cannot be read could name anything.
    let good = fs::read(&backup.path).unwrap();
    fs::write(&backup.path, b"no database").unwrap();
    assert!(book.store.clean_attachments(NOW).is_err());
    assert_eq!(book.files(), 1);
    fs::write(&backup.path, good).unwrap();
    assert_eq!(book.clean(NOW), 0);
    fs::remove_file(&backup.path).unwrap();
    assert_eq!(book.clean(NOW), 1);

    // A database that was set aside, but not a damaged one.
    let mut book = Book::new();
    book.add(id(1), id(10), b"x");
    let aside = book.dir.path().join(SET_ASIDE).join("5");
    fs::create_dir_all(&aside).unwrap();
    let copy = book.store.backup(Reason::Manual, NOW).unwrap();
    fs::rename(copy.path, aside.join(FILE)).unwrap();
    book.purge(id(1));
    assert_eq!(book.clean(NOW), 0);
    fs::write(aside.join(FILE), b"no database").unwrap();
    assert_eq!(book.clean(NOW), 1);
}

#[test]
fn what_the_server_knows_or_this_build_does_not_is_not_forgotten_by_a_purge() {
    let mut book = Book::new();
    for (attachment, bytes) in [(10, "sent"), (11, "unknown"), (12, "ours")] {
        book.add(id(1), id(attachment), bytes.as_bytes());
    }
    let sql = format!(
        "UPDATE attachments SET server_seq = 5, state = 'ready' WHERE id = '{}';
         UPDATE attachments SET kind = 'hologram' WHERE id = '{}'",
        id(10),
        id(11)
    );
    book.store.conn.execute_batch(&sql).unwrap();
    book.purge(id(1));
    // Its hash is needed only to tell the server; the file goes.
    assert_eq!(book.state(id(10)), "released");
    assert_eq!(book.state(id(11)), "pending");
    assert_eq!(book.clean(NOW), 2);
    // Nobody gets to see either of them.
    assert_eq!((book.record(id(10)), book.record(id(11))), (None, None));
    let hash = Uuid::from_random([0; 16]); // any other ID
    assert_eq!(book.record(hash), None);
    assert_eq!(book.files(), 1);
}

#[test]
fn a_purged_page_leaves_no_name_of_a_file() {
    let mut book = Book::new();
    book.add(id(1), id(10), b"x");
    book.store.allow_run(&[9; 32], "exe").unwrap();
    book.purge(id(1));
    book.store.expire_journals(NOW).map(|_| ()).unwrap();
    let Book { dir, store, .. } = book;
    drop(store);
    let bytes = fs::read(dir.path().join(FILE)).unwrap();
    let name = b"Zadanie";
    assert!(!bytes.windows(name.len()).any(|part| part == name));
}

#[test]
fn copying_refuses_what_is_no_file_and_what_changes() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Ťažké slovo & \u{1F642}.txt");
    let copy = |from: &Path, go_on: &mut dyn FnMut(u64) -> bool| {
        let mut file = Incoming::begin(dir.path())?;
        file.copy(from, go_on)?;
        file.finish()
    };
    let mut always = |_| true;
    assert_eq!(
        refusal(copy(&source, &mut always)),
        AttachmentError::Unreadable
    );
    fs::write(&source, "").unwrap();
    assert_eq!(refusal(copy(&source, &mut always)), AttachmentError::Empty);
    assert_eq!(
        refusal(copy(dir.path(), &mut always)),
        AttachmentError::NotAFile
    );
    // Two and a half buffers.
    let bytes: Vec<u8> = (0..2_621_440_u32).map(|n| (n % 251) as u8).collect();
    fs::write(&source, &bytes).unwrap();
    let mut told = Vec::new();
    let done = copy(&source, &mut |bytes| {
        told.push(bytes);
        true
    });
    let done = done.unwrap();
    assert_eq!(told, [1_048_576, 2_097_152, 2_621_440]);
    assert_eq!(done.head(), &bytes[..8192]);
    assert_eq!(done.bytes(), 2_621_440);
    drop(done);
    assert_eq!(
        refusal(copy(&source, &mut |_| false)),
        AttachmentError::Stopped
    );
    // Longer, shorter, and rewritten in the same length.
    for change in ["longer", "shorter", "other"] {
        fs::write(&source, &bytes).unwrap();
        let mut is_first = true;
        let result = copy(&source, &mut |_| {
            if std::mem::replace(&mut is_first, false) {
                let mut file = File::options().append(true).open(&source).unwrap();
                match change {
                    "longer" => file.write_all(b"more").unwrap(),
                    "shorter" => fs::write(&source, &bytes[..1_500_000]).unwrap(),
                    _ => {
                        std::thread::sleep(std::time::Duration::from_millis(30));
                        fs::write(&source, vec![7; bytes.len()]).unwrap();
                    }
                }
            }
            true
        });
        assert_eq!(refusal(result), AttachmentError::Changed, "{change}");
    }
    assert_eq!(entries(dir.path()).unwrap().len(), 0, "nothing is left");
}

#[test]
fn a_link_gives_the_file_at_its_end_and_a_junction_is_a_folder() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().join("real");
    fs::create_dir(&real).unwrap();
    fs::write(real.join("a.txt"), "content").unwrap();
    let link = dir.path().join("link");
    #[cfg(windows)]
    {
        let done = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .args([&link, &real])
            .output();
        assert!(done.unwrap().status.success());
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let copy = |from: &Path| {
        let mut file = Incoming::begin(dir.path())?;
        file.copy(from, |_| true)?;
        file.finish()
    };
    assert_eq!(copy(&link.join("a.txt")).unwrap().bytes(), 7);
    assert_eq!(refusal(copy(&link)), AttachmentError::NotAFile);
    // To the file itself; Windows allows it only to some.
    let file_link = dir.path().join("file-link");
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(real.join("a.txt"), &file_link);
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(real.join("a.txt"), &file_link);
    if made.is_ok() {
        assert_eq!(copy(&file_link).unwrap().bytes(), 7);
        fs::remove_file(real.join("a.txt")).unwrap();
        assert_eq!(refusal(copy(&file_link)), AttachmentError::Unreadable);
    }
}

#[test]
fn a_full_disk_and_a_limit_leave_nothing_behind() {
    let dir = tempfile::tempdir().unwrap();
    let mut file = Incoming::begin(dir.path()).unwrap();
    file.room = 10;
    file.write(&[1; 10]).unwrap();
    assert!(matches!(file.write(&[1; 4]), Err(StoreError::DiskFull)));
    drop(file);
    let mut file = Incoming::begin(dir.path()).unwrap();
    // As after two gigabytes less one byte.
    file.bytes = MAX_FILE_BYTES - 1;
    file.write(&[1]).unwrap();
    assert_eq!(refusal(file.write(&[1])), AttachmentError::TooLarge);
    drop(file);
    let big = dir.path().join("big");
    let sparse = File::create(&big).unwrap();
    sparse.set_len(MAX_FILE_BYTES + 1).unwrap();
    let mut file = Incoming::begin(dir.path()).unwrap();
    let mut told = 0;
    let result = file.copy(&big, |_| {
        told += 1;
        true
    });
    assert_eq!(refusal(result), AttachmentError::TooLarge);
    assert_eq!(told, 0, "before a byte is read");
    drop(file);
    assert_eq!(entries(dir.path()).unwrap().len(), 0);
}

#[test]
fn a_start_clears_what_an_interrupted_copy_left() {
    let book = Book::new();
    let mut file = Incoming::begin(book.dir.path()).unwrap();
    file.write(b"half").unwrap();
    // As after a kill: nobody drops it.
    std::mem::forget(file);
    assert_eq!(book.files(), 1);
    let Book { dir, store, .. } = book;
    drop(store);
    drop(Store::open(dir.path(), DEVICE, NOW).unwrap());
    assert_eq!(entries(dir.path()).unwrap().len(), 0);
}

#[test]
fn a_damaged_or_missing_file_is_said_and_mended_by_adding_it_again() {
    let mut book = Book::new();
    book.add(id(1), id(10), b"content");
    let record = book.record(id(10)).unwrap();
    let stored = path(book.dir.path(), &record.sha256);
    fs::write(&stored, "cut").unwrap();
    let file = |book: &Book| book.reader().attachment_file(&record);
    assert_eq!(refusal(file(&book)), AttachmentError::FileDamaged);
    assert_eq!(
        book.reader().missing_attachments().unwrap(),
        std::slice::from_ref(&record)
    );
    fs::remove_file(&stored).unwrap();
    assert_eq!(refusal(file(&book)), AttachmentError::FileMissing);
    book.add(id(2), id(11), b"content");
    assert_eq!(book.content(id(10)), b"content");
    assert!(book.reader().missing_attachments().unwrap().is_empty());
}

#[test]
fn a_restore_brings_records_and_files_back_or_says_what_is_missing() {
    let mut book = Book::new();
    book.add(id(1), id(10), b"kept");
    book.name_it(id(1), id(10));
    book.add(id(2), id(11), b"lost");
    book.add(id(3), id(12), b"not placed");
    let hash = book.record(id(10)).unwrap().sha256;
    book.store.allow_run(&hash, "py").unwrap();
    assert!(book.reader().may_run(&hash, "py").unwrap());
    assert!(!book.reader().may_run(&hash, "exe").unwrap());
    let lost = book.record(id(11)).unwrap().sha256;
    let lost = path(book.dir.path(), &lost);
    let backup = book.store.backup(Reason::Manual, NOW).unwrap();
    book.purge(id(1));
    assert_eq!(book.clean_until(200), 0, "the backup names all three");
    fs::remove_file(lost).unwrap();
    let Book { dir, store, .. } = book;
    drop(store);

    let other = Device {
        id: id(77),
        hlc_node: 8,
    };
    let later = NOW + 200 * DAY_MS;
    let store = restore(dir.path(), &backup.path, other, later).unwrap();
    let session = store.session().unwrap();
    let mut book = Book {
        dir,
        store,
        session,
    };
    assert_eq!(book.content(id(10)), b"kept");
    let missing = book.reader().missing_attachments().unwrap();
    assert_eq!(missing.iter().map(|a| a.id).collect::<Vec<_>>(), [id(11)]);
    assert!(
        !book.reader().may_run(&hash, "py").unwrap(),
        "that was said on another computer, perhaps"
    );
    // The backup is gone at last. The page's note has not been checked by anybody (KI-41), and holds its file all the
    // same; the thirty days of the other one begin with the restore.
    fs::remove_file(&backup.path).unwrap();
    fs::remove_dir_all(book.dir.path().join(SET_ASIDE)).unwrap();
    book.delete(id(1), later);
    for day in [1, 14, 28] {
        let now = later + day * DAY_MS;
        assert_eq!(book.store.expired_pages(now, now).unwrap(), []);
        assert_eq!(book.clean(now), 0, "day {day}");
    }
    let now = later + 40 * DAY_MS;
    assert_eq!(book.store.expired_pages(now, now).unwrap(), []);
    assert_eq!(book.clean(now), 1);
    assert_eq!(book.record(id(12)), None);
    assert_eq!(book.content(id(10)), b"kept");
}

#[test]
fn two_profiles_never_see_each_others_files() {
    let (mut one, two) = (Book::new(), Book::new());
    one.add(id(1), id(10), b"x");
    let record = one.record(id(10)).unwrap();
    assert_eq!(two.record(id(10)), None);
    assert_eq!(two.reader().attachment_in(id(1), id(10)).unwrap(), None);
    // Not even with a record from there.
    assert_eq!(
        refusal(two.reader().attachment_file(&record)),
        AttachmentError::FileMissing
    );
}

/// 2 GB through one small buffer. `cargo test -p tabula-store --release two_gigabytes -- --ignored --nocapture`, with a look
/// at the memory of the process.
#[test]
#[ignore = "a measurement, not a check"]
fn two_gigabytes() {
    let mut book = Book::new();
    let big = book.dir.path().join("big");
    File::create(&big).unwrap().set_len(MAX_FILE_BYTES).unwrap();
    let start = std::time::Instant::now();
    let mut file = Incoming::begin(book.dir.path()).unwrap();
    file.copy(&big, |_| true).unwrap();
    let new = NewAttachment {
        id: id(10),
        page: id(1),
        file: file.finish().unwrap(),
        mime_type: String::new(),
        file_name: "big".to_owned(),
        web_mark: false,
        pixels: None,
    };
    book.store.add_attachment(&book.session, new, NOW).unwrap();
    println!("2 GB in {:?}", start.elapsed());
    assert_eq!(book.record(id(10)).unwrap().byte_count, MAX_FILE_BYTES);
    std::thread::sleep(std::time::Duration::from_secs(2));
}

/// Like `only_these_places_write_notes`.
#[test]
fn only_this_file_writes_attachments() {
    fn look(folder: &Path, found: &mut Vec<String>) {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                look(&path, found);
                continue;
            }
            if path.ends_with("tests.rs") {
                continue;
            }
            let text = fs::read_to_string(&path).unwrap();
            let text = text.split("#[cfg(test)]\nmod tests").next().unwrap();
            let place = path
                .parent()
                .unwrap()
                .file_name()
                .unwrap()
                .to_string_lossy();
            for verb in ["INTO ", "UPDATE ", "DELETE FROM "] {
                for table in ["attachments", "unplaced_attachments", "run_allowed"] {
                    let count = text.matches(&format!("{verb}{table}")).count();
                    found.extend((count > 0).then(|| format!("{place}: {verb}{table} {count}")));
                }
            }
        }
    }
    let mut found = Vec::new();
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    look(&sources, &mut found);
    found.sort();
    assert_eq!(
        found,
        [
            "attachments: DELETE FROM attachments 2",
            "attachments: DELETE FROM run_allowed 1",
            "attachments: DELETE FROM unplaced_attachments 3",
            "attachments: INTO attachments 2",
            "attachments: INTO run_allowed 1",
            "attachments: INTO unplaced_attachments 1",
            "attachments: UPDATE attachments 2",
            "attachments: UPDATE unplaced_attachments 2",
        ]
    );
}

// Review 2027-01-01 (docs/reviews/2027-01-01-attachments.md).

fn restored(book: Book, backup: &Path, now: i64) -> Book {
    let Book { dir, store, .. } = book;
    drop(store);
    let other = Device {
        id: id(77),
        hlc_node: 8,
    };
    let store = restore(dir.path(), backup, other, now).unwrap();
    let session = store.session().unwrap();
    Book {
        dir,
        store,
        session,
    }
}

/// The day's picture is named only by the database that was damaged. It is kept aside to be rescued from; the first
/// clean-up after the restore must not take the picture away from it.
#[test]
#[ignore = "fails: S5 in docs/reviews/2027-01-01-attachments.md"]
fn review_a_damaged_database_set_aside_today_still_holds_its_files() {
    let mut book = Book::new();
    let backup = book.store.backup(Reason::Manual, NOW).unwrap();
    book.add(id(1), id(10), b"a photo of the blackboard");
    book.name_it(id(1), id(10));
    let mut book = restored(book, &backup.path, NOW + 1);
    assert_eq!(book.clean(NOW + 1), 0, "readable: it is held");
    let aside = fs::read_dir(book.dir.path().join(SET_ASIDE)).unwrap();
    let aside = aside.map(|entry| entry.unwrap().path().join(FILE)).next();
    fs::write(aside.unwrap(), b"damaged").unwrap();
    let _ = book.store.clean_attachments(NOW + DAY_MS);
    assert_eq!(book.files(), 1, "deleted one day after the damage");
}

/// Held although the newest rows were never moved from the WAL into the database that was set aside.
#[test]
fn review_the_wal_of_a_database_set_aside_counts() {
    let mut book = Book::new();
    let backup = book.store.backup(Reason::Manual, NOW).unwrap();
    book.add(id(1), id(10), b"only in the wal");
    let aside = book.dir.path().join(SET_ASIDE).join("5");
    fs::create_dir_all(&aside).unwrap();
    for name in [FILE.to_owned(), format!("{FILE}-wal")] {
        fs::copy(book.dir.path().join(&name), aside.join(&name)).unwrap();
    }
    assert!(
        fs::metadata(aside.join(format!("{FILE}-wal")))
            .unwrap()
            .len()
            > 0
    );
    let mut book = restored(book, &backup.path, NOW + 1);
    for entry in fs::read_dir(book.dir.path().join(SET_ASIDE)).unwrap() {
        let path = entry.unwrap().path();
        if path != aside {
            fs::remove_dir_all(path).unwrap();
        }
    }
    assert_eq!(book.clean(NOW + 1), 0);
    assert_eq!(book.files(), 1);
}

/// A block that was moved to another page without `copy_attachments`: the page shows the file, until the first page is
/// purged.
#[test]
fn review_a_purge_takes_the_file_of_a_block_in_another_page() {
    let mut book = Book::new();
    book.add(id(1), id(10), b"moved by hand");
    book.name_it(id(2), id(10));
    book.purge(id(1));
    book.store.expire_journals(NOW).map(|_| ()).unwrap();
    assert_eq!(book.clean(NOW), 0, "a live page still names it");
    assert_eq!(book.files(), 1);
}

/// The clock of the computer jumps ten years ahead and back, once: each look adds at most fourteen days.
#[test]
fn review_a_jumping_clock_deletes_nothing_early() {
    let mut book = Book::new();
    book.add(id(1), id(10), b"pasted, not placed yet");
    book.store.clear_undo().map(|_| ()).unwrap();
    assert_eq!(book.clean(NOW + 3_650 * DAY_MS), 0);
    assert_eq!(book.clean(NOW - 3_650 * DAY_MS), 0);
    assert_eq!(book.files(), 1);
}

/// Re-review: a page and its subpage name each other's files, and a third page names both. The family is purged at once.
#[test]
fn review_a_family_goes_and_the_page_that_names_its_files_keeps_them() {
    let mut book = Book::new();
    book.edit(NOW, |edit| edit.move_page(id(2), None, Some(id(1)), None));
    book.add(id(1), id(10), b"of the parent");
    book.add(id(2), id(11), b"of the child");
    book.name_it(id(1), id(11));
    book.name_it(id(2), id(10));
    book.name_it(id(3), id(10));
    book.name_it(id(3), id(11));
    assert!(book.purge(id(1)).len() >= 4, "two pages, two files");
    assert_eq!(book.clean_until(100), 0);
    for (attachment, bytes) in [(10, "of the parent"), (11, "of the child")] {
        let own = book.reader().attachment_in(id(3), id(attachment)).unwrap();
        let own = own.expect("a record of its own");
        assert_eq!(own.owner, id(3));
        assert_eq!(book.content(own.id), bytes.as_bytes());
    }
    book.purge(id(3));
    assert_eq!(book.clean(NOW + 101 * DAY_MS), 2);
    assert_eq!(book.files(), 0);
}
