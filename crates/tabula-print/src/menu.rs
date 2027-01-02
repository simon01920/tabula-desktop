// SPDX-License-Identifier: AGPL-3.0-only
//! Which rows of the web view's own menu stay (SECURITY §4.2, DESIGN_SYSTEM §8.11).
#![cfg_attr(not(windows), allow(dead_code))]

/// What was clicked.
#[derive(Clone, Copy, Debug)]
pub enum Target {
    /// A field for words in the app's own page.
    Field,
    /// Selected words in a frame, which is an embedded website.
    WordsInFrame,
    Other,
}

impl Target {
    /// `page` and `frame` are the addresses of the window's page and of the frame that was clicked, which is the page
    /// itself outside of any frame. A website's frame can have the app's address, but never a field there: the app's
    /// `frame-ancestors 'none'` leaves an error page in it (SECURITY §4.2).
    pub fn of(page: &str, frame: &str, is_editable: bool, has_selection: bool) -> Self {
        let (Some(page), Some(frame)) = (origin(page), origin(frame)) else {
            return Target::Other;
        };
        match (page == frame, is_editable, has_selection) {
            (true, true, _) => Target::Field,
            (false, _, true) => Target::WordsInFrame,
            _ => Target::Other,
        }
    }

    /// By the names that WebView2 gives, which are not translated. What is not known here goes, and so does `spellcheck`:
    /// its rows cannot be told from "Add to dictionary", and the app has its own spell-check (EDITOR §2.2).
    fn keeps(self, row: &str) -> bool {
        match self {
            Target::Field => matches!(
                row,
                "undo" | "redo" | "cut" | "copy" | "paste" | "pasteAndMatchStyle" | "selectAll"
            ),
            Target::WordsInFrame => row == "copy",
            Target::Other => false,
        }
    }

    /// The places of the rows that stay. `None` is a separator: it stays only between two rows that do.
    pub fn kept(self, rows: &[Option<String>]) -> Vec<usize> {
        let mut kept = Vec::new();
        let mut separator = None;
        for (index, row) in rows.iter().enumerate() {
            match row {
                None => separator = Some(index),
                Some(row) if self.keeps(row) => {
                    let separator = separator.take().filter(|_| !kept.is_empty());
                    kept.extend(separator);
                    kept.push(index);
                }
                Some(_) => {}
            }
        }
        kept
    }
}

/// Scheme and host: what comes before the third slash.
fn origin(address: &str) -> Option<&str> {
    let (at, _) = address.match_indices('/').nth(2)?;
    Some(&address[..at])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn left(target: Target, rows: &str) -> String {
        let rows: Vec<_> = rows
            .split(' ')
            .map(|row| (row != "-").then(|| row.to_owned()))
            .collect();
        let kept = target.kept(&rows);
        let names = kept.iter().map(|&at| rows[at].as_deref().unwrap_or("-"));
        names.collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn only_a_field_of_the_app_and_words_in_a_frame_have_a_menu() {
        const PAGE: &str = "http://tauri.localhost/page/1";
        let of = |is_own, editable, selection| {
            let frame = if is_own {
                "http://tauri.localhost/"
            } else {
                "https://lab.example/lab"
            };
            format!("{:?}", Target::of(PAGE, frame, editable, selection))
        };
        assert_eq!(of(true, true, false), "Field");
        assert_eq!(of(true, true, true), "Field");
        assert_eq!(of(true, false, true), "Other");
        assert_eq!(of(true, false, false), "Other");
        assert_eq!(of(false, true, false), "Other");
        assert_eq!(of(false, false, false), "Other");
        assert_eq!(of(false, true, true), "WordsInFrame");
        assert_eq!(of(false, false, true), "WordsInFrame");
        for frame in [
            "",
            "about:blank",
            "about:srcdoc",
            "blob:http://tauri.localhost/1",
            "http://tauri.localhost.evil.example/",
            "https://tauri.localhost/",
            "http://tabula-page.localhost/1",
        ] {
            assert!(
                matches!(Target::of(PAGE, frame, true, false), Target::Other),
                "{frame}"
            );
        }
        for (page, frame) in [
            ("about:blank", "about:blank"),
            ("", ""),
            (PAGE, "about:srcdoc"),
        ] {
            for is_editable in [true, false] {
                let target = Target::of(page, frame, is_editable, true);
                assert!(matches!(target, Target::Other), "{page} {frame}");
            }
        }
    }

    #[test]
    fn a_field_keeps_its_edit_commands() {
        let rows = "spellcheck spellCheck - emoji - undo redo - cut copy paste pasteAndMatchStyle selectAll - writingDirection - share someNewRow inspectElement";
        assert_eq!(
            left(Target::Field, rows),
            "undo redo - cut copy paste pasteAndMatchStyle selectAll"
        );
        assert_eq!(left(Target::WordsInFrame, rows), "copy");
        assert_eq!(left(Target::Other, rows), "");
    }

    #[test]
    fn a_frame_keeps_nothing_of_the_browser() {
        let rows = "back forward reload - saveAs print - copyLinkLocation copyImage inspectElement";
        for target in [Target::WordsInFrame, Target::Other, Target::Field] {
            assert_eq!(left(target, rows), "");
        }
    }
}
