// SPDX-License-Identifier: AGPL-3.0-only
//! `tabula-file:` (SECURITY §4): pictures, sound and video of this profile, by the ID of their record. On Windows the page
//! asks for `http://tabula-file.localhost/<ID>`, elsewhere for `tabula-file://localhost/<ID>`.
//!
//! No path ever comes from the page. The type is told by the bytes. Everything that is not on the list is refused, HTML and
//! AI pages first of all, and the headers keep even a drawing from doing anything should a frame open it by itself. There is
//! no `Access-Control-Allow-Origin`: an embedded website that knows an ID cannot read the file or its pixels.

use std::io::{Read, Seek, SeekFrom};

use tauri::http::header::{
    ACCEPT_RANGES, ALLOW, CACHE_CONTROL, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_SECURITY_POLICY,
    CONTENT_TYPE, RANGE, X_CONTENT_TYPE_OPTIONS,
};
use tauri::http::response::Builder;
use tauri::http::{HeaderValue, Method, Request, Response, StatusCode};
use tauri::{Manager, Runtime, UriSchemeContext, UriSchemeResponder};
use tokio::sync::Semaphore;

use super::Show;
use crate::state::AppState;

pub const SCHEME: &str = "tabula-file";
const POLICY: &str = "default-src 'none'; style-src 'unsafe-inline'; sandbox";
/// One answer to a player; it asks for the next part by itself.
const PART: u64 = 1024 * 1024;
/// Answers made at the same time, because each picture is in memory as a whole.
static ANSWERS: Semaphore = Semaphore::const_new(4);

pub fn handle<R: Runtime>(
    context: UriSchemeContext<'_, R>,
    request: Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    let app = context.app_handle().clone();
    let label = context.webview_label().to_owned();
    // Reading must not hold up the main thread, which calls this.
    tauri::async_runtime::spawn(async move {
        let permit = ANSWERS.acquire().await;
        let answer = tauri::async_runtime::spawn_blocking(move || {
            let state = app.try_state::<AppState>();
            answer(state.as_deref(), &label, &request)
        });
        let failed = |_| refuse(StatusCode::INTERNAL_SERVER_ERROR);
        responder.respond(answer.await.unwrap_or_else(failed));
        drop(permit);
    });
}

fn finish(builder: Builder, body: Vec<u8>) -> Response<Vec<u8>> {
    let builder = builder
        .header(X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(CONTENT_SECURITY_POLICY, POLICY)
        // A purged file must not live on in the web view's cache.
        .header(CACHE_CONTROL, "no-store");
    // Every value is ours, so this cannot fail.
    builder.body(body).unwrap_or_default()
}

fn refuse(status: StatusCode) -> Response<Vec<u8>> {
    finish(Response::builder().status(status), Vec::new())
}

/// The first and last byte of `bytes=…`, one range of a file with `length` bytes. `None`: it cannot be given.
fn range(header: &HeaderValue, length: u64) -> Option<(u64, u64)> {
    let header = header.to_str().ok()?.strip_prefix("bytes=")?;
    let (first, last) = header.split_once('-')?;
    let number = |text: &str| {
        // `parse` would take a plus sign.
        let is_number = text.bytes().all(|byte| byte.is_ascii_digit());
        is_number.then(|| text.parse::<u64>().ok()).flatten()
    };
    let end = length.checked_sub(1)?;
    let (first, last) = match (first, last) {
        ("", count) => {
            let count = number(count).filter(|count| *count > 0)?;
            (length.saturating_sub(count), end)
        }
        (first, "") => (number(first)?, end),
        (first, last) => (number(first)?, number(last)?.min(end)),
    };
    (first <= last).then(|| (first, last.min(first.saturating_add(PART - 1))))
}

pub fn answer(
    state: Option<&AppState>,
    label: &str,
    request: &Request<Vec<u8>>,
) -> Response<Vec<u8>> {
    let Some(state) = state.filter(|_| label == crate::MAIN) else {
        return refuse(StatusCode::FORBIDDEN);
    };
    let is_head = request.method() == Method::HEAD;
    if !is_head && request.method() != Method::GET {
        let status = StatusCode::METHOD_NOT_ALLOWED;
        let builder = Response::builder().status(status);
        return finish(builder.header(ALLOW, "GET, HEAD"), Vec::new());
    }
    // Where the web view says what the answer is for: never as a page, a script or a style.
    let purpose = request.headers().get("sec-fetch-dest");
    let is_shown =
        |purpose: &HeaderValue| ["image", "audio", "video"].iter().any(|ok| purpose == ok);
    if !purpose.is_none_or(is_shown) {
        return refuse(StatusCode::FORBIDDEN);
    }
    let uri = request.uri();
    let id = uri.path().strip_prefix('/').and_then(|id| id.parse().ok());
    let Some(id) = id.filter(|_| uri.query().is_none()) else {
        return refuse(StatusCode::NOT_FOUND);
    };
    let (mut file, sha256) = match state.shown_file(id) {
        Ok(Some(found)) => found,
        Ok(None) => return refuse(StatusCode::NOT_FOUND),
        Err(_) => return refuse(StatusCode::INTERNAL_SERVER_ERROR),
    };
    let looked = file.metadata();
    let looked = looked.and_then(|data| Ok((data.len(), super::look(&mut file)?)));
    let Ok((length, (mime, show))) = looked else {
        return refuse(StatusCode::INTERNAL_SERVER_ERROR);
    };
    if !matches!(show, Show::Picture | Show::Sound | Show::Video) {
        return refuse(StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }
    let builder = Response::builder()
        .header(CONTENT_TYPE, mime)
        .header(ACCEPT_RANGES, "bytes");
    if is_head {
        return finish(builder.header(CONTENT_LENGTH, length), Vec::new());
    }
    let unsatisfiable = || {
        let builder = Response::builder().status(StatusCode::RANGE_NOT_SATISFIABLE);
        let builder = builder.header(CONTENT_RANGE, format!("bytes */{length}"));
        finish(builder, Vec::new())
    };
    let part = match request.headers().get(RANGE) {
        Some(header) => match range(header, length) {
            Some(part) => Some(part),
            None => return unsatisfiable(),
        },
        // Players ask for parts. A whole film would have to go through the memory.
        None if length > super::MAX_PICTURE_BYTES => return unsatisfiable(),
        None => None,
    };
    let (first, count) = part.map_or((0, length), |(first, last)| (first, last - first + 1));
    let mut body = Vec::new();
    let read = file.seek(SeekFrom::Start(first));
    let read = read.and_then(|_| file.take(count).read_to_end(&mut body));
    if read.ok().and_then(|read| u64::try_from(read).ok()) != Some(count) {
        return refuse(StatusCode::INTERNAL_SERVER_ERROR);
    }
    let builder = builder.header(CONTENT_LENGTH, count);
    if let Some((first, last)) = part {
        let range = format!("bytes {first}-{last}/{length}");
        let builder = builder.status(StatusCode::PARTIAL_CONTENT);
        return finish(builder.header(CONTENT_RANGE, range), body);
    }
    // Read as a whole, so it can be compared at little cost.
    if super::working::hash(&body) != sha256 {
        return refuse(StatusCode::INTERNAL_SERVER_ERROR);
    }
    finish(builder, body)
}
