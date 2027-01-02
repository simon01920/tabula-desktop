// SPDX-License-Identifier: AGPL-3.0-only
//! Paper (docs/specs/EDITOR.md §6): the window's own page, which puts the note beside itself and hides the rest while it is printed.
//! No other window and no other page is ever made for it.

use std::time::Duration;

use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Serialize;
use tabula_print::Paper;
use tauri::WebviewWindow;
use tokio::{sync::oneshot, time::timeout};
use ts_rs::TS;

/// For one that never answers. A note of 10,000 blocks takes seconds.
const LONGEST: Duration = Duration::from_secs(180);

#[derive(Serialize, TS)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum PdfAnswer {
    /// In base64.
    Made { data: String },
    /// Over the limit of every export.
    TooLarge,
    /// There is none, or not in time.
    Failed,
}

pub struct Printer {
    pub window: WebviewWindow,
    /// Not in an automated run: it must not open a dialog.
    pub may_ask: bool,
}

impl Printer {
    /// Opens the system's print dialog. False: it did not open.
    pub async fn dialog(&self, paper: Paper) -> bool {
        let (opened, is_open) = oneshot::channel();
        self.may_ask
            && self
                .window
                .with_webview(move |view| {
                    let _ = opened.send(tabula_print::dialog(&view, paper));
                })
                .is_ok()
            && is_open.await.unwrap_or(false)
    }

    pub async fn pdf(&self, paper: Paper) -> PdfAnswer {
        let (done, made) = oneshot::channel();
        let begin = move |view| {
            tabula_print::pdf(&view, paper, move |pdf| {
                let _ = done.send(pdf);
            });
        };
        if self.window.with_webview(begin).is_err() {
            return PdfAnswer::Failed;
        }
        match timeout(LONGEST, made).await {
            Ok(Ok(Some(pdf))) => PdfAnswer::Made {
                data: STANDARD.encode(pdf),
            },
            Ok(Ok(None)) => PdfAnswer::TooLarge,
            _ => PdfAnswer::Failed,
        }
    }
}
