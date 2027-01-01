//! The faults of `spellbook` 0.4.2 that hold Hungarian back, as small as they get. REPORT.md §4 has the text for its tracker.
//! When one of these fails, `spellbook` was repaired: run the Hungarian trial again.
use spellbook::Dictionary;

#[test]
fn an_entry_of_ignored_letters_makes_suggest_panic() {
    let suggest = |aff, dic, word| {
        std::panic::catch_unwind(move || {
            let mut out = Vec::new();
            Dictionary::new(aff, dic).unwrap().suggest(word, &mut out);
            out
        })
    };
    assert!(suggest("IGNORE (\n", "1\n(\n", "X").is_err());
    // neither the entry nor the rule alone does it, nor a small letter, which gives an empty suggestion instead
    assert!(suggest("", "1\n(\n", "X").is_ok());
    assert!(suggest("IGNORE (\n", "1\nb\n", "X").is_ok());
    assert!(suggest("IGNORE (\n", "1\n(\n", "x").unwrap().contains(&String::new()));
}

#[test]
fn a_compound_whose_last_part_has_two_endings_is_refused() {
    let aff = "COMPOUNDFLAG C\nSFX A Y 1\nSFX A 0 er/BC .\nSFX B Y 1\nSFX B 0 s/C .\n";
    let d = Dictionary::new(aff, "2\nhand/C\nwork/AC\n").unwrap();
    for right in ["handwork", "workers", "handworker"] {
        assert!(d.check(right), "{right}");
    }
    assert!(!d.check("handworkers"));
}
