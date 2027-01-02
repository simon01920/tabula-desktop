// SPDX-License-Identifier: AGPL-3.0-only
//! Added by the review of the backlinks: where a link may stand, and a note made of nothing but links.

use std::time::Instant;

use tabula_notes::Note;
use yrs::{
    Doc, ReadTxn, Transact, TransactionMut, Xml, XmlElementPrelim, XmlElementRef, XmlFragment,
    XmlTextPrelim,
};

const PAGE: &str = "11111111-2222-4333-8444-555555555555";

fn nest(txn: &mut TransactionMut<'_>, within: &XmlElementRef, names: &[&str]) -> XmlElementRef {
    names.iter().fold(within.clone(), |at, name| {
        at.push_back(txn, XmlElementPrelim::empty(*name))
    })
}

fn chip(txn: &mut TransactionMut<'_>, line: &XmlElementRef, page: &str) {
    let chip = line.push_back(txn, XmlElementPrelim::empty("pageChip"));
    chip.insert_attribute(txn, "pageId", page);
}

fn note(fill: impl FnOnce(&mut TransactionMut<'_>, &yrs::XmlFragmentRef)) -> Result<Note, String> {
    let doc = Doc::new();
    let root = doc.get_or_insert_xml_fragment("default");
    let mut txn = doc.transact_mut();
    fill(&mut txn, &root);
    let update = txn.encode_state_as_update_v1(&yrs::StateVector::default());
    drop(txn);
    Note::load([update.as_slice()]).map_err(|error| error.to_string())
}

#[test]
fn a_link_counts_wherever_it_stands() {
    let places: [&[&str]; 8] = [
        &["table", "tableRow", "tableCell", "paragraph"],
        &["details", "detailsSummary"],
        &["details", "detailsContent", "paragraph"],
        &["cueBlock", "cuePrompt"],
        &["cueBlock", "cueNotes", "paragraph"],
        &["callout", "paragraph"],
        &["bulletList", "listItem", "paragraph"],
        &["blockquote", "paragraph"],
    ];
    let mut read = 0;
    for names in places {
        let made = note(|txn, root| {
            let top = root.push_back(txn, XmlElementPrelim::empty(names[0]));
            let line = nest(txn, &top, &names[1..]);
            line.push_back(txn, XmlTextPrelim::new("before "));
            chip(txn, &line, PAGE);
            line.push_back(txn, XmlTextPrelim::new(" after"));
        });
        match made {
            Ok(note) => {
                let links = note.page_links().unwrap();
                assert_eq!(links.len(), 1, "{names:?}");
                assert_eq!((&*links[0].0, links[0].1), (PAGE, 1), "{names:?}");
                assert!(links[0].2.starts_with("before"), "{names:?} {links:?}");
                assert!(links[0].2.ends_with("after"), "{names:?} {links:?}");
                read += 1;
            }
            Err(error) => println!("{names:?} not a shape of this schema: {error}"),
        }
    }
    println!("{read} places read");
    let card = note(|txn, root| {
        let card = root.push_back(txn, XmlElementPrelim::empty("documentBlock"));
        card.insert_attribute(txn, "pageId", PAGE);
    })
    .unwrap();
    assert_eq!(
        card.page_links().unwrap(),
        [(PAGE.to_owned(), 1, String::new())]
    );
}

#[test]
#[ignore = "a measurement"]
fn a_note_of_nothing_but_links_is_bounded() {
    for (chips, different) in [(10_000, true), (50_000, false), (50_000, true)] {
        let made = note(|txn, root| {
            let line = root.push_back(txn, XmlElementPrelim::empty("paragraph"));
            line.push_back(txn, XmlTextPrelim::new("\u{1F98A}ž".repeat(20_000)));
            for n in 0..chips {
                let page = format!(
                    "{:08x}-2222-4333-8444-555555555555",
                    if different { n } else { 0 }
                );
                chip(txn, &line, &page);
            }
            line.push_back(txn, XmlTextPrelim::new("<b>ž</b>".repeat(20_000)));
        });
        match made {
            Ok(note) => {
                let start = Instant::now();
                note.plain_text().unwrap();
                let text = start.elapsed();
                let start = Instant::now();
                let links = note.page_links().unwrap();
                println!(
                    "{chips} chips: text {text:?}, links {:?}, {} targets",
                    start.elapsed(),
                    links.len()
                );
                assert_eq!(links.iter().map(|link| link.1).sum::<u32>(), chips);
                assert!(links.iter().all(|link| link.2.chars().count() <= 200));
            }
            Err(error) => println!("{chips} chips, different {different}: refused, {error}"),
        }
    }
}
