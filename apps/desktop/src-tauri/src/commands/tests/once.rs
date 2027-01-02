// SPDX-License-Identifier: AGPL-3.0-only
//! The same call arriving twice at the real handler, as `lib/channel.ts` and Tauri's own fallback send it (SECURITY §4.2).

use std::path::Path;
use std::sync::MutexGuard;

use serde_json::{Value, json};
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder};
use tauri::webview::InvokeRequest;
use tauri::{App, Manager, WebviewWindow};

use crate::state::{AppState, Dev};

struct Page {
    window: WebviewWindow<MockRuntime>,
}

/// What has to live as long as the page.
struct Kept {
    app: App<MockRuntime>,
    _alone: MutexGuard<'static, ()>,
}

impl Drop for Kept {
    fn drop(&mut self) {
        self.app.state::<AppState>().close();
    }
}

const OWN: &str = if cfg!(windows) {
    "http://tauri.localhost"
} else {
    "tauri://localhost"
};

impl Page {
    fn new() -> (Self, Kept) {
        let alone = super::one_at_a_time();
        let app = mock_builder()
            .register_uri_scheme_protocol(
                crate::files::protocol::SCHEME,
                |_, _| -> tauri::http::Response<Vec<u8>> { unreachable!("nobody asks") },
            )
            .invoke_handler(crate::commands::handler())
            .build(crate::context())
            .expect("app");
        let dev = Dev {
            fixture: Some("empty".into()),
            ..Dev::default()
        };
        app.manage(AppState::open(Path::new("unused"), dev));
        let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .expect("window");
        let kept = Kept { app, _alone: alone };
        (Page { window }, kept)
    }

    fn send(&self, from: &str, id: &str, command: &str, arguments: Value) -> Result<Value, Value> {
        let mut headers = tauri::http::HeaderMap::new();
        headers.insert("tabula-call", id.parse().expect("header"));
        let request = InvokeRequest {
            cmd: command.into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: from.parse().expect("address"),
            body: InvokeBody::Json(arguments),
            headers,
            invoke_key: INVOKE_KEY.into(),
        };
        get_ipc_response(&self.window, request).map(|body| body.deserialize().expect("JSON"))
    }

    fn call(&self, id: &str, command: &str, arguments: Value) -> Value {
        self.send(OWN, id, command, arguments).expect(command)
    }

    fn create(&self, id: &str) -> Value {
        let form = json!({ "title": "Page", "icon": null, "paper": null, "subjectId": null, "parentPageId": null, "spellLanguage": "en" });
        self.call(id, "create_page", json!({ "form": form }))
    }

    fn count(&self) -> usize {
        let list = self.call(
            &crate::commands::new_id().expect("ID").to_string(),
            "pages",
            json!({ "scope": { "kind": "library" } }),
        );
        list["pages"].as_array().expect("pages").len()
    }
}

#[test]
fn a_creation_sent_twice_is_done_once() {
    let (page, _kept) = Page::new();
    let first = page.create("a");
    assert!(first["id"].is_string(), "{first}");
    assert_eq!(page.create("a"), first);
    assert_eq!(page.count(), 1);
    assert_ne!(page.create("b"), first, "another call");
    assert_eq!(page.count(), 2);
}

#[test]
fn a_creation_sent_several_times_at_once_is_done_once() {
    let (page, _kept) = Page::new();
    for round in 1..=10 {
        let id = format!("round {round}");
        let answers: Vec<_> = std::thread::scope(|scope| {
            let calls: Vec<_> = (0..6).map(|_| scope.spawn(|| page.create(&id))).collect();
            calls
                .into_iter()
                .map(|call| call.join().expect("call"))
                .collect()
        });
        assert!(
            answers.iter().all(|answer| *answer == answers[0]),
            "{answers:?}"
        );
        assert_eq!(page.count(), round);
    }
}

#[test]
fn a_repeat_whose_answer_was_dropped_says_that_it_may_be_done() {
    let (page, kept) = Page::new();
    page.create("a");
    kept.app.state::<AppState>().once().forget("a");
    let form = json!({ "title": "Page", "icon": null, "paper": null, "subjectId": null, "parentPageId": null, "spellLanguage": "en" });
    let error = page
        .send(OWN, "a", "create_page", json!({ "form": form }))
        .expect_err("refused");
    assert_eq!(error["code"], "mayBeDone", "{error}");
    assert_eq!(page.count(), 1);
}

#[test]
fn undo_and_redo_sent_twice_take_one_step() {
    let (page, _kept) = Page::new();
    for id in ["a", "b", "c"] {
        page.create(id);
    }
    let undone = page.call("undo", "undo", json!({}));
    assert_eq!(page.call("undo", "undo", json!({})), undone);
    assert_eq!(page.count(), 2);
    page.call("undo again", "undo", json!({}));
    assert_eq!(page.count(), 1);
    let redone = page.call("redo", "redo", json!({}));
    assert_eq!(page.call("redo", "redo", json!({})), redone);
    assert_eq!(page.count(), 2);
}

#[test]
fn a_file_finished_twice_is_there_and_says_so_twice() {
    let (page, _kept) = Page::new();
    let id = page.create("a")["id"].clone();
    let begun = page.call(
        "begin",
        "begin_upload",
        json!({ "pageId": id, "fileName": "a.txt" }),
    );
    let upload = begun["upload"].clone();
    assert!(upload.is_string(), "{begun}");
    page.call(
        "piece",
        "upload_piece",
        json!({ "upload": upload, "at": 0, "piece": "YWJj" }),
    );
    let done = page.call("finish", "finish_upload", json!({ "upload": upload }));
    assert_eq!(
        page.call("finish", "finish_upload", json!({ "upload": upload })),
        done
    );
    let other = page.call("finish 2", "finish_upload", json!({ "upload": upload }));
    assert_ne!(other, done, "a second call finds no upload");
}

#[test]
fn a_website_that_knows_an_id_gets_no_answer_of_it() {
    let (page, _kept) = Page::new();
    page.create("a");
    for from in ["https://hostile.example", "http://tauri.localhost.example"] {
        let error = page
            .send(from, "a", "create_page", json!({}))
            .expect_err(from);
        assert!(error.to_string().contains("not allowed"), "{error}");
    }
}
