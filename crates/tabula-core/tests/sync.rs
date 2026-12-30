// SPDX-License-Identifier: MIT OR Apache-2.0
//! Stamping, merge and clean-ups, by example and by property.

use proptest::prelude::*;
use sha2::{Digest, Sha256};
use tabula_core::sync::{
    HybridLogicalClock, MergeError, StampError, clean_up_after_merge, delete, merge_databases,
    merge_entities, merge_records, orphaned_absences, restore, stamp, stamp_record,
};
use tabula_core::*;

fn hlc(millis: u64, node: u64) -> Hlc {
    Hlc::new(millis, 0, node).unwrap()
}

fn clock(node: u64) -> HybridLogicalClock {
    HybridLogicalClock::new(node, Hlc::ZERO)
}

fn uuid(number: u8) -> String {
    format!("00000000-0000-4000-8000-0000000000{number:02X}")
}

const META: &str = r#""meta":{"createdAt":"000000000000000-0000000000-0000000000000000","fieldClocks":{},"isDeleted":false,"updatedAt":"000000000000000-0000000000-0000000000000000"}"#;

/// A record that was never stamped, from the members besides `id` and `meta`.
fn draft<R: Record>(number: u8, members: &str) -> R {
    R::decode(format!(r#"{{"id":"{}",{META},{members}}}"#, uuid(number)).as_bytes()).unwrap()
}

fn task(number: u8, title: &str) -> TaskItem {
    draft(
        number,
        &format!(
            r#""title":"{title}","kind":"homework","priority":"normal","subtasks":[],"attachments":[]"#
        ),
    )
}

fn subtask(number: u8, title: &str) -> Subtask {
    draft(
        number,
        &format!(r#""title":"{title}","sortIndex":{number}"#),
    )
}

fn attachment(number: u8) -> AttachmentRef {
    draft(number, r#""kind":"photo","sortIndex":0"#)
}

/// Edits `old` on the device of `clock`.
fn edit<E: Entity>(
    old: &E,
    clock: &mut HybridLogicalClock,
    now: i64,
    change: impl FnOnce(&mut E),
) -> E {
    let mut new = old.clone();
    change(&mut new);
    stamp(Some(old), &new, clock, now).unwrap()
}

fn merge_both_ways<E: Entity + std::fmt::Debug>(a: &E, b: &E) -> E {
    let merged = merge_entities(a, b).unwrap();
    assert_eq!(merged, merge_entities(b, a).unwrap());
    merged
}

/// A task created by device 1, with the clocks of two devices that know it.
fn shared(subtasks: Vec<Subtask>) -> (TaskItem, HybridLogicalClock, HybridLogicalClock) {
    let (mut a, mut b) = (clock(1), clock(2));
    let base = stamp(
        None,
        &TaskItem {
            subtasks,
            ..task(1, "Base")
        },
        &mut a,
        10,
    )
    .unwrap();
    b.receive(base.meta.updated_at, 10);
    (base, a, b)
}

// Stamping

#[test]
fn creation_stamps_the_record_and_its_children() {
    let (base, a, _) = shared(vec![subtask(1, "one")]);
    assert_eq!(base.meta, EntityMeta::created(hlc(10, 1)));
    assert_eq!(base.subtasks[0].meta, base.meta);
    assert_eq!(a.last(), hlc(10, 1));
}

#[test]
fn an_edit_gives_one_timestamp_to_the_changed_fields_only() {
    let (base, mut a, _) = shared(vec![]);
    let first = edit(&base, &mut a, 100, |task| task.title = "New".to_owned());
    assert_eq!(
        (first.meta.created_at, first.meta.updated_at),
        (hlc(10, 1), hlc(100, 1))
    );
    assert_eq!(
        first.meta.field_clocks,
        [("title".to_owned(), hlc(100, 1))].into()
    );
    let second = edit(&first, &mut a, 200, |task| {
        task.notes = Some("p. 12".to_owned());
        task.priority = TaskPriority::Urgent;
        task.meta = EntityMeta::created(Hlc::ZERO); // metadata of the edit does not count
    });
    let clocks = [("notes", 200), ("priority", 200), ("title", 100)]
        .map(|(key, at)| (key.to_owned(), hlc(at, 1)));
    assert_eq!(second.meta.field_clocks, clocks.into());
}

#[test]
fn no_change_moves_nothing() {
    let (base, mut a, _) = shared(vec![subtask(1, "one")]);
    let before = a.clone();
    assert_eq!(
        edit(&base, &mut a, 500, |task| task.meta =
            EntityMeta::created(Hlc::ZERO)),
        base
    );
    assert_eq!(a, before);
}

#[test]
fn another_id_is_refused() {
    let mut a = clock(1);
    assert_eq!(
        stamp(Some(&task(1, "x")), &task(2, "x"), &mut a, 1),
        Err(StampError::DifferentIds)
    );
}

#[test]
fn the_timestamp_is_newer_than_the_old_record_even_on_a_slow_clock() {
    let mut fast = clock(9);
    let base = stamp(
        None,
        &TaskItem {
            subtasks: vec![subtask(1, "one")],
            ..task(1, "x")
        },
        &mut fast,
        10,
    )
    .unwrap();
    let base = edit(&base, &mut fast, 60_000, |task| {
        task.subtasks[0].title = "later".to_owned()
    });
    let edited = edit(&base, &mut clock(1), 0, |task| task.title = "y".to_owned());
    assert!(edited.meta.updated_at > base.subtasks[0].meta.updated_at);
}

#[test]
fn children_are_created_edited_and_buried() {
    let (base, mut a, _) = shared(vec![subtask(1, "one"), subtask(2, "two")]);
    let edited = edit(&base, &mut a, 100, |task| {
        task.subtasks.remove(1);
        task.subtasks[0].title = "first".to_owned();
        task.subtasks.push(subtask(3, "three"));
    });
    let child = |task: &TaskItem, index: i64| {
        task.subtasks
            .iter()
            .find(|child| child.sort_index == index)
            .unwrap()
            .clone()
    };
    assert_eq!(
        edited.meta.field_clocks,
        [("subtasks".to_owned(), hlc(100, 1))].into()
    );
    assert_eq!(
        child(&edited, 1).meta.field_clocks,
        [("title".to_owned(), hlc(100, 1))].into()
    );
    assert!(child(&edited, 2).meta.is_deleted && child(&edited, 2).meta.updated_at == hlc(100, 1));
    assert_eq!(child(&edited, 3).meta, EntityMeta::created(hlc(100, 1)));

    // A form that hides tombstones changes nothing by leaving them out.
    let same = edit(&edited, &mut a, 200, |task| {
        task.subtasks.retain(|child| !child.is_deleted())
    });
    assert_eq!(same, edited);
    let revive = |task: &mut TaskItem| {
        task.subtasks
            .iter_mut()
            .for_each(|child| child.meta.is_deleted = false)
    };
    let restored = edit(&edited, &mut a, 300, revive);
    assert!(
        !child(&restored, 2).is_deleted() && child(&restored, 2).meta.updated_at == hlc(300, 1)
    );
}

#[test]
fn unknown_keys_survive_a_form_that_never_saw_them() {
    let (mut base, mut a, _) = shared(vec![subtask(1, "one")]);
    base.extra.insert("future".to_owned(), Json::Int(1));
    base.subtasks[0]
        .extra
        .insert("estimate".to_owned(), Json::Int(25));
    let forget = |task: &mut TaskItem| {
        task.extra.clear();
        task.subtasks[0].extra.clear();
    };
    assert_eq!(edit(&base, &mut a, 100, forget), base);
    let edited = edit(&base, &mut a, 100, |task| {
        forget(task);
        task.title = "New".to_owned();
        task.subtasks[0].title = "New".to_owned();
    });
    assert_eq!(
        (&edited.extra, &edited.subtasks[0].extra),
        (&base.extra, &base.subtasks[0].extra)
    );
    assert!(!edited.meta.field_clocks.contains_key("future"));
    let changed = edit(&base, &mut a, 200, |task| {
        _ = task.extra.insert("future".to_owned(), Json::Int(2))
    });
    assert_eq!(changed.meta.clock("future"), hlc(200, 1));
}

#[test]
fn settings_are_edits_of_the_untouched_defaults() {
    let mut a = clock(7);
    let untouched = stamp(None, &AppSettings::untouched(), &mut a, 50).unwrap();
    assert_eq!((untouched, a.last()), (AppSettings::untouched(), Hlc::ZERO));
    let chosen = AppSettings {
        hour_cycle: HourCycle::H24,
        ..AppSettings::untouched()
    };
    let chosen = stamp(None, &chosen, &mut a, 60).unwrap();
    assert_eq!(chosen.meta.created_at, Hlc::ZERO);
    assert_eq!(
        chosen.meta.field_clocks,
        [("hourCycle".to_owned(), hlc(60, 7))].into()
    );
}

/// The child is newer than everything else in the task, so its clock alone decides.
#[test]
fn clocks_of_children_push_the_timestamp() {
    let (mut base, ..) = shared(vec![subtask(1, "one")]);
    base.attachments = vec![attachment(2)];
    base.subtasks[0]
        .meta
        .field_clocks
        .insert("title".to_owned(), hlc(70_000, 9));
    let edited = edit(&base, &mut clock(1), 0, |task| task.title = "x".to_owned());
    assert!(edited.meta.updated_at > hlc(70_000, 9));
    base.attachments[0].meta.updated_at = hlc(80_000, 9);
    let edited = edit(&base, &mut clock(1), 0, |task| task.title = "x".to_owned());
    assert!(edited.meta.updated_at > hlc(80_000, 9));

    let mut database = Database::new(AppSettings::untouched());
    database.tasks = vec![base];
    assert_eq!(database.latest_timestamp(), hlc(80_000, 9));
}

/// The fields that only the desktop uses are ordinary fields: they can be set, changed and removed.
#[test]
fn reserved_fields_are_set_and_cleared() {
    let (base, mut a, _) = shared(vec![]);
    let place = SourceNote {
        page_id: uuid(5).parse().unwrap(),
        block_id: "b1".to_owned(),
    };
    let set = edit(&base, &mut a, 100, |task| task.source_note = Some(place));
    assert!(set.encode().contains(&format!(
        r#""sourceNote":{{"blockID":"b1","pageID":"{}"}}"#,
        uuid(5)
    )));
    assert_eq!(TaskItem::decode(set.encode().as_bytes()), Ok(set.clone()));
    let cleared = edit(&set, &mut a, 200, |task| task.source_note = None);
    assert!(!cleared.to_object().contains_key("sourceNote"));
    assert_eq!(cleared.meta.clock("sourceNote"), hlc(200, 1));
    assert_eq!(merge_both_ways(&set, &cleared), cleared, "the removal wins");

    let timetable: Timetable = draft(
        1,
        r#""name":"T","enabledDays":[1],"rotation":{"kind":"none"},"timeStructure":{"kind":"freeForm","defaultDurationMinutes":45},"fieldVisibility":[],"defaultView":"grid","density":"compact","sortIndex":0,"archivedAt":5,"school":"North","schoolYear":{"end":"2027-08-31","start":"2026-09-01"}"#,
    );
    assert!(timetable.extra.is_empty() && timetable.archived_at == Millis::new(5));
    let restored = edit(&timetable, &mut a, 300, |timetable| {
        timetable.archived_at = None
    });
    assert_eq!(
        restored.meta.field_clocks,
        [("archivedAt".to_owned(), hlc(300, 1))].into()
    );
    assert!(
        !restored.encode().contains("archivedAt\":5")
            && restored.school.as_deref() == Some("North")
    );
    let subject: Subject = draft(
        1,
        &format!(
            r##""timetableID":"{0}","name":"S","color":"#000000","continuesSubjectID":"{0}""##,
            uuid(1)
        ),
    );
    assert_eq!(subject.continues_subject_id.unwrap().to_string(), uuid(1));
}

/// Records of types this crate does not know, as the desktop's pages and cards.
#[test]
fn records_in_json_form_are_stamped() {
    let record = |text: &str| match Json::parse(text.as_bytes()).unwrap() {
        Json::Object(record) => record,
        _ => panic!(),
    };
    let mut a = clock(1);
    let made = stamp_record(
        None,
        &record(r#"{"id":"P","title":"Page","icon":"x"}"#),
        &[],
        &mut a,
        10,
    )
    .unwrap();
    assert_eq!(made["meta"], EntityMeta::created(hlc(10, 1)).to_json());

    assert_eq!(
        stamp_record(Some(&made), &made, &[], &mut a, 20).unwrap(),
        made
    );
    assert_eq!(a.last(), hlc(10, 1), "no change, no tick");

    // Here a missing key is a removal, and `meta` may be left out.
    let edited = stamp_record(
        Some(&made),
        &record(r#"{"id":"P","title":"New"}"#),
        &[],
        &mut a,
        30,
    )
    .unwrap();
    assert!(!edited.contains_key("icon"));
    let meta = EntityMeta::from_json(&edited["meta"]).unwrap();
    assert_eq!(
        meta.field_clocks,
        [
            ("icon".to_owned(), hlc(30, 1)),
            ("title".to_owned(), hlc(30, 1))
        ]
        .into()
    );
    assert_eq!(merge_records(&made, &edited, &[]).unwrap(), edited);

    let mut gone = edited.clone();
    gone.insert(
        "meta".to_owned(),
        record(r#"{"m":{"isDeleted":true}}"#)["m"].clone(),
    );
    let gone = stamp_record(Some(&edited), &gone, &[], &mut a, 40).unwrap();
    assert!(EntityMeta::from_json(&gone["meta"]).unwrap().is_deleted);

    let items = |text: &str| record(&format!(r#"{{"id":"P","items":{text}}}"#));
    let made = stamp_record(
        None,
        &items(r#"[{"id":"1"},{"id":"2"}]"#),
        &["items"],
        &mut a,
        50,
    )
    .unwrap();
    let edited = stamp_record(
        Some(&made),
        &items(r#"[{"id":"1","n":1}]"#),
        &["items"],
        &mut a,
        60,
    )
    .unwrap();
    let Json::Array(children) = &edited["items"] else {
        panic!()
    };
    let metas: Vec<_> = children
        .iter()
        .map(|child| EntityMeta::from_json(child.get("meta").unwrap()).unwrap())
        .collect();
    assert_eq!(
        (
            metas[0].clock("n"),
            metas[0].is_deleted,
            metas[1].is_deleted
        ),
        (hlc(60, 1), false, true)
    );

    assert_eq!(
        stamp_record(Some(&made), &record(r#"{"id":"Q"}"#), &[], &mut a, 70),
        Err(StampError::DifferentIds)
    );
    let bad = [r#"{"title":"no id"}"#, r#"{"id":"P"}"#].map(record);
    assert!(matches!(
        stamp_record(None, &bad[0], &[], &mut a, 70),
        Err(StampError::Malformed(_))
    ));
    assert!(matches!(
        stamp_record(Some(&bad[1]), &made, &[], &mut a, 70),
        Err(StampError::Malformed(_))
    ));
}

#[test]
fn an_absent_child_collection_stays_absent() {
    let mut a = clock(1);
    let record =
        |title: &str| Object::from([("id".into(), "P".into()), ("title".into(), title.into())]);
    let made = stamp_record(None, &record("a"), &["items"], &mut a, 10).unwrap();
    let edited = stamp_record(Some(&made), &record("b"), &["items"], &mut a, 20).unwrap();
    for record in [made, edited] {
        let keys: Vec<_> = record.keys().map(String::as_str).collect();
        assert_eq!(keys, ["id", "meta", "title"]);
    }
}

/// A new version without `meta` says "not deleted". With the old `meta` a deleted record stays deleted.
#[test]
fn an_edit_without_meta_revives_a_deleted_record() {
    let mut a = clock(1);
    let record =
        |title: &str| Object::from([("id".into(), "P".into()), ("title".into(), title.into())]);
    let is_deleted = |record: &Object| EntityMeta::from_json(&record["meta"]).unwrap().is_deleted;
    let made = stamp_record(None, &record("a"), &[], &mut a, 10).unwrap();
    let mut gone = made.clone();
    let meta = EntityMeta {
        is_deleted: true,
        ..EntityMeta::created(hlc(10, 1))
    };
    gone.insert("meta".into(), meta.to_json());
    let gone = stamp_record(Some(&made), &gone, &[], &mut a, 20).unwrap();
    assert!(is_deleted(&gone));

    let revived = stamp_record(Some(&gone), &record("b"), &[], &mut a, 30).unwrap();
    assert!(!is_deleted(&revived));
    let mut edited = record("b");
    edited.insert("meta".into(), gone["meta"].clone());
    let edited = stamp_record(Some(&gone), &edited, &[], &mut a, 30).unwrap();
    assert!(is_deleted(&edited));
}

/// A clock that starts from the data must be ahead of its children too.
#[test]
fn the_latest_timestamp_can_be_that_of_a_child() {
    let mut database = Database::new(AppSettings::untouched());
    let mut parent = task(1, "x");
    parent.subtasks = vec![subtask(2, "y")];
    parent.attachments = vec![attachment(3)];
    database.tasks.push(parent);
    let base = database.latest_timestamp();
    let later = hlc(base.millis() + 5, 1);
    database.tasks[0].subtasks[0]
        .meta
        .field_clocks
        .insert("title".into(), later);
    assert_eq!(database.latest_timestamp(), later);
    let last = hlc(base.millis() + 9, 1);
    database.tasks[0].attachments[0].meta.updated_at = last;
    assert_eq!(database.latest_timestamp(), last);
}

/// Text is compared by bytes. Mobile treats both forms of an accented letter as equal; see the README.
#[test]
fn composed_and_decomposed_text_differ() {
    let (composed, decomposed) = ("caf\u{e9}", "cafe\u{301}");
    let (base, mut a, _) = shared(vec![]);
    let one = edit(&base, &mut a, 100, |task| task.title = composed.to_owned());
    let two = edit(&one, &mut a, 200, |task| task.title = decomposed.to_owned());
    assert_eq!(
        two.meta.clock("title"),
        hlc(200, 1),
        "changing only the form is an edit"
    );
    assert_eq!(merge_both_ways(&one, &two).title, decomposed);
    // The same clock on both, as a phone may leave behind: the greater bytes win in both directions.
    let tie = TaskItem {
        title: decomposed.to_owned(),
        ..one.clone()
    };
    assert_eq!(merge_both_ways(&one, &tie).title, composed);

    let subject: Subject = draft(
        1,
        &format!(
            r##""timetableID":"{}","name":"S","color":"#000000","absenceAllowances":{{"{decomposed}":1,"{composed}":2}}"##,
            uuid(1)
        ),
    );
    assert_eq!(
        subject.absence_allowances.as_ref().unwrap().len(),
        2,
        "two keys, both kept"
    );
    assert_eq!(Subject::decode(subject.encode().as_bytes()), Ok(subject));
}

// Merge

#[test]
fn edits_of_different_fields_both_stay_and_the_later_of_one_field_wins() {
    let (base, mut a, mut b) = shared(vec![]);
    let on_a = edit(&base, &mut a, 100, |task| {
        task.title = "A".to_owned();
        task.priority = TaskPriority::High;
    });
    let on_b = edit(&base, &mut b, 200, |task| {
        task.title = "B".to_owned();
        task.notes = Some("n".to_owned());
    });
    let merged = merge_both_ways(&on_a, &on_b);
    assert_eq!(
        (
            merged.title.as_str(),
            merged.priority,
            merged.notes.as_deref()
        ),
        ("B", TaskPriority::High, Some("n"))
    );
    // Removing a value is a write too.
    let cleared = edit(&merged, &mut b, 400, |task| task.notes = None);
    let older = edit(&merged, &mut a, 300, |task| {
        task.notes = Some("older".to_owned())
    });
    assert_eq!(merge_both_ways(&cleared, &older).notes, None);
}

#[test]
fn ties_are_decided_by_node_then_by_bytes() {
    let (base, mut a, mut b) = shared(vec![]);
    let on_a = edit(&base, &mut a, 100, |task| task.title = "zebra".to_owned());
    let on_b = edit(&base, &mut b, 100, |task| task.title = "ant".to_owned());
    assert_eq!(
        merge_both_ways(&on_a, &on_b).title,
        "ant",
        "node 2 is greater"
    );
    let same_clock = TaskItem {
        title: "zebra".to_owned(),
        notes: Some("x".to_owned()),
        ..on_b.clone()
    };
    let merged = merge_both_ways(&on_b, &same_clock);
    assert_eq!(
        (merged.title.as_str(), merged.notes.as_deref()),
        ("zebra", Some("x")),
        "an absent value loses"
    );
}

#[test]
fn delete_against_edit() {
    let (base, mut a, mut b) = shared(vec![]);
    let deleted = delete(&base, &mut a, 300).unwrap();
    let title = |task: &mut TaskItem| task.title = "edited".to_owned();
    let earlier = merge_both_ways(&deleted, &edit(&base, &mut b.clone(), 200, title));
    assert!(
        earlier.is_deleted() && earlier.title == "edited",
        "fields merge while deleted"
    );
    assert!(
        !merge_both_ways(&deleted, &edit(&base, &mut b, 400, title)).is_deleted(),
        "a later edit revives"
    );
    let restored = restore(&deleted, &mut a, 500).unwrap();
    assert!(!merge_both_ways(&deleted, &restored).is_deleted());
    let mut tie = deleted.clone();
    tie.meta.is_deleted = false;
    assert!(
        merge_both_ways(&deleted, &tie).is_deleted(),
        "a delete wins an exact tie"
    );
}

#[test]
fn children_merge_one_by_one() {
    let (base, mut a, mut b) = shared(vec![subtask(1, "one"), subtask(2, "two")]);
    let on_a = edit(&base, &mut a, 300, |task| {
        task.subtasks = vec![subtask(3, "from A")]
    });
    let on_b = edit(&base, &mut b, 400, |task| {
        task.subtasks[1].title = "two, later".to_owned();
        task.subtasks.push(subtask(4, "from B"));
    });
    let merged = merge_both_ways(&on_a, &on_b);
    let children: Vec<_> = merged
        .subtasks
        .iter()
        .map(|child| (child.title.as_str(), child.is_deleted()))
        .collect();
    assert_eq!(
        children,
        [
            ("one", true),
            ("two, later", false),
            ("from A", false),
            ("from B", false)
        ]
    );
}

#[test]
fn the_later_creation_carries_the_fields_without_clocks() {
    let (base, mut a, mut b) = shared(vec![]);
    let edited = edit(&base, &mut a, 100, |task| {
        task.notes = Some("old".to_owned())
    });
    let created_again = stamp(None, &task(1, "Again"), &mut b, 200).unwrap();
    let merged = merge_both_ways(&edited, &created_again);
    assert_eq!((merged.title.as_str(), merged.notes), ("Again", None));
    // `notes` was written at 100, below the new `createdAt`, so its clock is the later creation.
    assert_eq!(merged.meta, EntityMeta::created(hlc(200, 2)));
}

/// The worked example of docs/specs/SYNC_CONTRACT.md §4.4 with its published checksums.
#[test]
fn worked_example_of_the_sync_contract() {
    let on_a = r#"{"attachments":[],"due":{"date":"2027-01-18","kind":"date"},"id":"11111111-1111-4111-8111-111111111111","kind":"homework","meta":{"createdAt":"001799676300000-0000000000-00000000000a11ce","fieldClocks":{"due":"001799775000000-0000000000-00000000000a11ce"},"isDeleted":false,"updatedAt":"001799775000000-0000000000-00000000000a11ce"},"priority":"normal","subjectID":"22222222-2222-4222-8222-222222222222","subtasks":[],"timetableID":"33333333-3333-4333-8333-333333333333","title":"Worksheet 12"}"#;
    let on_a = TaskItem::decode(on_a.as_bytes()).unwrap();
    let base = TaskItem {
        due: Some(TaskDue::Date {
            date: "2027-01-14".parse().unwrap(),
        }),
        meta: EntityMeta::created(on_a.meta.created_at),
        ..on_a.clone()
    };
    let done = |task: &mut TaskItem| task.completed_at = Millis::new(1_799_777_400_000);
    let on_b = edit(&base, &mut clock(0xb0b), 1_799_777_400_000, done);
    let digest = |text: &str| {
        Sha256::digest(text)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    assert_eq!(
        digest(&on_a.encode()),
        "5bbe9b64897f72a7c2d6e36429722a0e8f510bf61035cb4ee16a154c6faf1af2"
    );
    let merged = merge_both_ways(&on_a, &on_b).encode();
    assert_eq!(
        digest(&merged),
        "b6850c736927af6fffc82a07ab14b45300bff05d9797cbbb3bd746ec5d0a6256"
    );
}

#[test]
fn records_of_unknown_types_merge_in_json_form() {
    let page = |title: &str, extra: &str, at: u64| {
        let (created, now) = (hlc(1, 1), hlc(at, 1));
        let meta = format!(
            r#"{{"createdAt":"{created}","updatedAt":"{now}","fieldClocks":{{"title":"{now}"}}}}"#
        );
        let text = format!(r#"{{"id":"P","meta":{meta},"title":"{title}"{extra}}}"#);
        let Json::Object(record) = Json::parse(text.as_bytes()).unwrap() else {
            panic!()
        };
        record
    };
    let merged =
        merge_records(&page("old", r#","icon":"x""#, 5), &page("new", "", 6), &[]).unwrap();
    assert_eq!(
        (merged["title"].as_str(), merged["icon"].as_str()),
        (Some("new"), Some("x"))
    );

    let mut other = page("x", "", 5);
    other.insert("id".to_owned(), Json::from("Q"));
    assert_eq!(
        merge_records(&page("x", "", 5), &other, &[]),
        Err(MergeError::DifferentIds)
    );
    for (key, value) in [
        ("id", "5"),
        ("meta", "{}"),
        ("meta", "7"),
        ("meta", r#"{"createdAt":"x","updatedAt":"x"}"#),
    ] {
        let mut bad = page("x", "", 5);
        bad.insert(key.to_owned(), Json::parse(value.as_bytes()).unwrap());
        assert!(
            matches!(
                merge_records(&bad, &page("x", "", 5), &[]),
                Err(MergeError::Malformed(_))
            ),
            "{key} {value}"
        );
    }
}

#[test]
fn databases_unite_and_unknown_arrays_merge_by_id() {
    let (mut a, mut b) = (
        Database::new(AppSettings::untouched()),
        Database::new(AppSettings::untouched()),
    );
    a.tasks = vec![task(2, "A"), task(1, "A")];
    b.tasks = vec![task(3, "B")];
    let pages = |items: &[(&str, u64)]| {
        let item = |(id, at): &(&str, u64)| {
            format!(
                r#"{{"id":"{id}","meta":{{"createdAt":"{0}","updatedAt":"{0}"}},"at":{at}}}"#,
                hlc(*at, 1)
            )
        };
        let items = items.iter().map(item).collect::<Vec<_>>().join(",");
        Json::parse(format!("[{items}]").as_bytes()).unwrap()
    };
    a.extra
        .insert("pages".to_owned(), pages(&[("P1", 5), ("P2", 1)]));
    b.extra.insert("pages".to_owned(), pages(&[("P1", 6)]));
    b.extra.insert("generation".to_owned(), Json::Int(4));
    let merged = merge_databases(&a, &b).unwrap();
    assert_eq!(merged, merge_databases(&b, &a).unwrap());
    assert_eq!(
        merged
            .tasks
            .iter()
            .map(|task| task.id.to_string())
            .collect::<Vec<_>>(),
        [1, 2, 3].map(uuid)
    );
    let Json::Array(items) = &merged.extra["pages"] else {
        panic!()
    };
    let at: Vec<_> = items.iter().map(|page| page.get("at").cloned()).collect();
    assert_eq!(at, [Some(Json::Int(6)), Some(Json::Int(1))]);
    assert_eq!(merged.extra["generation"], Json::Int(4));
    assert_eq!(
        merged.latest_timestamp(),
        hlc(6, 1),
        "record arrays of newer versions count"
    );
}

#[test]
fn databases_of_different_schema_versions_do_not_merge() {
    let a = Database::new(AppSettings::untouched());
    let b = Database {
        schema_version: 2,
        ..a.clone()
    };
    assert_eq!(
        merge_databases(&a, &b),
        Err(MergeError::DifferentSchemaVersions)
    );
    assert_eq!(
        merge_databases(&b, &a),
        Err(MergeError::DifferentSchemaVersions)
    );
    assert_eq!(
        merge_databases(&b, &b),
        Ok(b),
        "equal versions are the caller's responsibility"
    );
}

#[test]
fn settings_with_another_id_join_the_known_one() {
    let with_id = |id: Id<AppSettings>, at: u64, hour_cycle: HourCycle| {
        let mut settings = AppSettings {
            id,
            hour_cycle,
            ..AppSettings::untouched()
        };
        settings
            .meta
            .field_clocks
            .insert("hourCycle".to_owned(), hlc(at, 1));
        Database::new(settings)
    };
    let [low, high]: [Id<AppSettings>; 2] = [1, 2].map(|number| uuid(number).parse().unwrap());
    let known = with_id(SETTINGS_ID, 5, HourCycle::H12);
    for (a, b, id) in [
        (&known, &with_id(low, 6, HourCycle::H24), SETTINGS_ID),
        (
            &with_id(high, 5, HourCycle::H12),
            &with_id(low, 6, HourCycle::H24),
            low,
        ),
    ] {
        let merged = merge_databases(a, b).unwrap();
        assert_eq!(merged, merge_databases(b, a).unwrap());
        assert_eq!(
            (merged.settings.id, merged.settings.hour_cycle),
            (id, HourCycle::H24)
        );
    }
}

/// A caller could put a known key into `extra`. It never reaches a merge result or the file.
#[test]
fn known_keys_among_the_unknown_are_dropped() {
    let clean = Database::new(AppSettings::untouched());
    let mut dirty = clean.clone();
    dirty.extra.insert("tasks".to_owned(), Json::Int(1));
    dirty.extra.insert("grades".to_owned(), Json::Int(1));
    assert_eq!(dirty.encode(), clean.encode());
    assert_eq!(merge_databases(&dirty, &clean), Ok(clean.clone()));
    assert_eq!(merge_databases(&clean, &dirty), Ok(clean));
    let mut task = task(1, "x");
    task.extra.insert("notes".to_owned(), Json::from("shadow"));
    assert!(!task.encode().contains("shadow"));
}

// Clean-ups

#[test]
fn clean_ups_delete_only_orphans() {
    let mut a = clock(1);
    let mut database = Database::new(AppSettings::untouched());
    let timetable = |number| {
        draft::<Timetable>(
            number,
            r#""name":"T","enabledDays":[1],"rotation":{"kind":"none"},"timeStructure":{"kind":"freeForm","defaultDurationMinutes":45},"fieldVisibility":[],"defaultView":"grid","density":"compact","sortIndex":0"#,
        )
    };
    let subject = |number| {
        draft::<Subject>(
            number,
            &format!(
                r##""timetableID":"{}","name":"S","color":"#000000""##,
                uuid(1)
            ),
        )
    };
    database.timetables = vec![timetable(1), delete(&timetable(2), &mut a, 5).unwrap()];
    database.subjects = vec![subject(3), delete(&subject(4), &mut a, 5).unwrap()];
    let absence = |number, timetable| {
        draft::<Absence>(
            number,
            &format!(
                r#""timetableID":"{}","lessonID":"{1}","subjectID":"{1}","date":"2026-10-12""#,
                uuid(timetable),
                uuid(3)
            ),
        )
    };
    // Timetable 9 is unknown here, which is not the same as deleted.
    database.absences = vec![absence(10, 1), absence(11, 2), absence(12, 9)];
    let grade = |number, timetable, subject| {
        draft::<Grade>(
            number,
            &format!(
                r#""timetableID":"{}","subjectID":"{}","title":"","valueHundredths":100,"weightHundredths":100,"date":"2026-10-12""#,
                uuid(timetable),
                uuid(subject)
            ),
        )
    };
    database.grades = vec![grade(20, 1, 3), grade(21, 2, 3), grade(22, 1, 4)];
    let exam = |number, date: &str, completed: bool| {
        let completed = if completed { r#","completedAt":5"# } else { "" };
        draft::<Exam>(
            number,
            &format!(r#""title":"E","kind":"test","date":"{date}","topics":[]{completed}"#),
        )
    };
    database.exams = vec![
        delete(&exam(30, "2026-10-20", false), &mut a, 5).unwrap(),
        exam(31, "2026-10-12", true),
        exam(32, "2026-10-13", true),
        exam(33, "2026-10-01", false),
    ];
    let session = |number, exam, kind: &str, completed: bool| TaskItem {
        kind: kind.into(),
        exam_id: Some(uuid(exam).parse().unwrap()),
        completed_at: Millis::new(5).filter(|_| completed),
        ..task(number, "Revise")
    };
    database.tasks = vec![
        session(40, 30, "study", false),
        session(41, 31, "study", false),
        session(42, 32, "study", false),
        session(43, 33, "study", false),
        session(44, 30, "study", true),
        session(45, 30, "homework", false),
    ];
    let before = database.clone();
    let today = "2026-10-12".parse().unwrap();
    let done = clean_up_after_merge(&mut database, today, &mut a, 1000).unwrap();
    let expected = [
        (EntityType::Absence, 11),
        (EntityType::Grade, 21),
        (EntityType::Grade, 22),
        (EntityType::Task, 40),
        (EntityType::Task, 41),
    ];
    assert_eq!(
        done,
        expected.map(|(entity, number)| (entity, uuid(number).parse().unwrap()))
    );
    let deleted: Vec<_> = database.absences.iter().map(Record::is_deleted).collect();
    assert_eq!(deleted, [false, true, false]);
    assert_eq!(database.tasks[2..], before.tasks[2..]);
    assert_eq!(
        (&database.timetables, &database.exams),
        (&before.timetables, &before.exams)
    );
    assert_eq!(
        clean_up_after_merge(&mut database, today, &mut a, 2000),
        Ok(vec![]),
        "a second run finds nothing"
    );
}

#[test]
fn a_timetable_that_is_also_live_has_no_orphans() {
    let mut database = Database::new(AppSettings::untouched());
    let timetable: Timetable = draft(
        1,
        r#""name":"T","enabledDays":[1],"rotation":{"kind":"none"},"timeStructure":{"kind":"freeForm","defaultDurationMinutes":45},"fieldVisibility":[],"defaultView":"grid","density":"compact","sortIndex":0"#,
    );
    let deleted = delete(&timetable, &mut clock(1), 5).unwrap();
    let id = uuid(1);
    database.absences = vec![draft(
        2,
        &format!(
            r#""timetableID":"{id}","lessonID":"{id}","subjectID":"{id}","date":"2026-10-12""#
        ),
    )];
    database.timetables = vec![deleted.clone(), timetable];
    assert_eq!(orphaned_absences(&database), []);
    database.timetables = vec![deleted];
    assert_eq!(orphaned_absences(&database).len(), 1);
}

// Properties

/// Few different clocks, so that ties are common.
fn any_hlc() -> impl Strategy<Value = Hlc> {
    (1..5u64, 0..2u32, 1..3u64)
        .prop_map(|(millis, counter, node)| Hlc::new(millis, counter, node).unwrap())
}

/// Canonical metadata: no field clock repeats `createdAt`. Otherwise free, also beyond what stamping writes.
fn any_meta(keys: &'static [&'static str]) -> impl Strategy<Value = EntityMeta> {
    let clocks = prop::collection::btree_map(
        prop::sample::select(keys).prop_map(str::to_owned),
        any_hlc(),
        0..4,
    );
    (any_hlc(), any_hlc(), any::<bool>(), clocks).prop_map(
        |(created_at, updated_at, is_deleted, mut field_clocks)| {
            field_clocks.retain(|_, clock| *clock != created_at);
            EntityMeta {
                created_at,
                updated_at,
                is_deleted,
                field_clocks,
            }
        },
    )
}

fn any_text() -> impl Strategy<Value = String> {
    prop::sample::select(vec!["", "a", "b", "é", "\"\\\n"]).prop_map(str::to_owned)
}

fn any_extra() -> impl Strategy<Value = Object> {
    let value = prop_oneof![
        Just(Json::Null),
        Just(Json::parse(b"1.50").unwrap()),
        any_text().prop_map(Json::String),
        Just(Json::Array(vec![]))
    ];
    prop::option::of(value).prop_map(|value| {
        value
            .map(|value| ("future".to_owned(), value))
            .into_iter()
            .collect()
    })
}

fn any_subtask() -> impl Strategy<Value = Subtask> {
    let meta = any_meta(&["title", "completedAt", "sortIndex", "future"]);
    (1..4u8, meta, any_text(), 0..2i64, any_extra()).prop_map(
        |(number, meta, title, sort_index, extra)| Subtask {
            meta,
            title,
            sort_index,
            extra,
            ..subtask(number, "")
        },
    )
}

fn any_attachment() -> impl Strategy<Value = AttachmentRef> {
    let meta = any_meta(&["title", "kind", "sortIndex", "future"]);
    (1..4u8, meta, any_text(), 0..2i64, any_extra()).prop_map(
        |(number, meta, title, sort_index, extra)| {
            let draft = attachment(number);
            AttachmentRef {
                meta,
                title: Some(title),
                sort_index,
                extra,
                ..draft
            }
        },
    )
}

/// With `copies` a child ID may occur more than once: damaged data.
fn any_task(copies: bool) -> impl Strategy<Value = TaskItem> {
    let meta = any_meta(&["title", "notes", "subtasks", "attachments", "future", "due"]);
    let children = (
        prop::collection::vec(any_subtask(), 0..4),
        prop::collection::vec(any_attachment(), 0..3),
    );
    (
        1..4u8,
        meta,
        any_text(),
        prop::option::of(any_text()),
        children,
        any_extra(),
    )
        .prop_map(
            move |(number, meta, title, notes, (mut subtasks, mut attachments), extra)| {
                if !copies {
                    subtasks.sort_by_key(|child| child.id);
                    subtasks.dedup_by_key(|child| child.id);
                    attachments.sort_by_key(|child| child.id);
                    attachments.dedup_by_key(|child| child.id);
                }
                TaskItem {
                    meta,
                    title,
                    notes,
                    subtasks,
                    attachments,
                    extra,
                    ..task(number, "")
                }
            },
        )
}

fn any_database() -> impl Strategy<Value = Database> {
    let settings = (
        any_meta(&["hourCycle", "gridLayout"]),
        any_text(),
        prop::option::of(any_text()),
    );
    let pages = prop::collection::btree_map(1..4u8, any_subtask(), 0..3);
    // Several tasks may share an ID: damaged data must converge too.
    let tasks = prop::collection::vec(any_task(true), 0..5);
    (settings, tasks, pages, any_extra()).prop_map(
        |((meta, cycle, layout), tasks, pages, extra)| {
            let mut database = Database::new(AppSettings {
                meta,
                hour_cycle: cycle.as_str().into(),
                grid_layout: layout.map(|layout| layout.as_str().into()),
                ..AppSettings::untouched()
            });
            database.tasks = tasks;
            database.extra = extra;
            let pages = pages.into_iter().map(|(number, page)| Subtask {
                id: uuid(number).parse().unwrap(),
                ..page
            });
            database
                .extra
                .insert("pages".to_owned(), pages.collect::<Vec<_>>().to_json());
            database
        },
    )
}

fn merged(a: &Database, b: &Database) -> Database {
    merge_databases(a, b).unwrap()
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::with_cases(1000) })]

    #[test]
    fn entity_merge_is_a_join(a in any_task(false), b in any_task(false), c in any_task(false)) {
        let id = a.id;
        let [b, c] = [b, c].map(|task| TaskItem { id, ..task });
        let join = |a: &TaskItem, b: &TaskItem| merge_entities(a, b).unwrap();
        prop_assert_eq!(join(&a, &b).encode(), join(&b, &a).encode());
        prop_assert_eq!(join(&join(&a, &b), &c).encode(), join(&a, &join(&b, &c)).encode());
        prop_assert_eq!(join(&a, &a).encode(), a.encode());
    }

    #[test]
    fn database_merge_is_a_join(a in any_database(), b in any_database(), c in any_database()) {
        let ab = merged(&a, &b);
        prop_assert_eq!(ab.encode(), merged(&b, &a).encode());
        prop_assert_eq!(merged(&ab, &c).encode(), merged(&a, &merged(&b, &c)).encode());
        prop_assert_eq!(merged(&ab, &a).encode(), ab.encode());
        prop_assert_eq!(merged(&ab, &ab).encode(), ab.encode());
        let mut shuffled = a.clone();
        shuffled.tasks.reverse();
        prop_assert_eq!(merged(&shuffled, &b).encode(), ab.encode());
    }

    #[test]
    fn databases_round_trip(database in any_database()) {
        let text = database.encode();
        let read = Database::open(text.as_bytes()).unwrap();
        prop_assert_eq!(read.encode(), text);
        prop_assert_eq!(Database::open(database.encode_pretty().as_bytes()).unwrap(), read);
    }

    /// Three devices edit, delete and restore one task and exchange states at random: they end equal.
    #[test]
    fn devices_converge(steps in prop::collection::vec((0..3usize, 0..6u8, 0..3usize, 0..50i64), 1..40)) {
        let (base, ..) = shared(vec![subtask(1, "one"), subtask(2, "two")]);
        let mut devices = [1, 2, 3].map(|node| (base.clone(), HybridLogicalClock::new(node, base.meta.updated_at)));
        for (step, (device, action, other, now)) in steps.into_iter().enumerate() {
            let received = devices[other].0.clone();
            let (state, clock) = &mut devices[device];
            let before = clock.last();
            *state = match action {
                0 => edit(state, clock, now, |task| task.title = format!("{step}")),
                1 => edit(state, clock, now, |task| task.notes = task.notes.is_none().then(|| format!("{step}"))),
                2 => edit(state, clock, now, |task| { task.subtasks.pop(); }),
                3 => edit(state, clock, now, |task| task.subtasks[0].title = format!("{step}")),
                4 if state.is_deleted() => restore(state, clock, now).unwrap(),
                4 => delete(state, clock, now).unwrap(),
                _ => {
                    clock.receive(received.meta.latest(), now);
                    merge_entities(state, &received).unwrap()
                }
            };
            prop_assert!(clock.last() >= before);
            // Everything a device writes is canonical: merging it with itself changes nothing.
            prop_assert_eq!(merge_entities(state, state).unwrap().encode(), state.encode());
        }
        let [a, b, c] = devices.map(|(state, _)| state);
        let one = merge_entities(&merge_entities(&a, &b).unwrap(), &c).unwrap();
        let two = merge_entities(&c, &merge_entities(&b, &a).unwrap()).unwrap();
        prop_assert_eq!(one.encode(), two.encode());
    }

    #[test]
    fn arbitrary_bytes_never_panic(
        bytes in prop::collection::vec(any::<u8>(), 0..200),
        text in prop::collection::vec(prop::sample::select(b"[]{}\":,0129eE.+-aeflnrstu \\".to_vec()), 0..40),
    ) {
        for input in [&bytes, &text] {
            let _ = TaskItem::decode(input);
            let _ = tabula_core::backup::Backup::read(input);
            if let Ok(json) = Json::parse(input) {
                // Whatever is accepted is stable from the first writing on.
                let canonical = json.to_canonical();
                prop_assert_eq!(Json::parse(canonical.as_bytes()).unwrap().to_canonical(), canonical);
            }
        }
    }

    #[test]
    fn number_texts_survive(text in "-?(0|[1-9][0-9]{0,25})(\\.[0-9]{1,20})?([eE][+-]?[0-9]{1,2})?") {
        prop_assert_eq!(Json::parse(text.as_bytes()).unwrap().to_canonical(), text);
    }
}
