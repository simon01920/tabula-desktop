// SPDX-License-Identifier: AGPL-3.0-only
//! What the system's web view does for us. The only place with `unsafe`.
#![allow(
    unsafe_code,
    reason = "COM and Objective-C have no safe interface; each block says why it is sound"
)]

use tauri::webview::PlatformWebview;

use crate::Paper;

#[cfg(windows)]
mod windows_ {
    use super::{Paper, PlatformWebview};
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_PRINT_DIALOG_KIND_SYSTEM, ICoreWebView2_16, ICoreWebView2Environment6,
    };
    use webview2_com::PrintToPdfStreamCompletedHandler;
    use windows::Win32::System::Com::{IStream, STATFLAG_NONAME, STATSTG, STREAM_SEEK_SET};
    use windows::core::{Interface, Result};

    /// As every export of the app.
    const LARGEST: u64 = 200 * 1024 * 1024;

    fn core(view: &PlatformWebview) -> Result<ICoreWebView2_16> {
        // SAFETY: a counted reference to a living controller, on the thread that made it (`with_webview`).
        unsafe { view.controller().CoreWebView2() }?.cast()
    }

    /// Opens the system's print dialog for what the page shows on paper. False: it did not open. The paper is the
    /// page's own `@page`; the student can still choose another in the dialog.
    pub fn dialog(view: &PlatformWebview, _paper: Paper) -> bool {
        // SAFETY: as in `core`; the call takes no memory of ours.
        core(view)
            .and_then(|core| unsafe { core.ShowPrintUI(COREWEBVIEW2_PRINT_DIALOG_KIND_SYSTEM) })
            .is_ok()
    }

    /// Hands the PDF to `done`, later and on the same thread. `None`: it is over 200 MB.
    /// `done` is dropped unused when there is none.
    pub fn pdf(view: &PlatformWebview, paper: Paper, done: impl FnOnce(Option<Vec<u8>>) + 'static) {
        let _ = begin(view, paper, done);
    }

    fn begin(
        view: &PlatformWebview,
        paper: Paper,
        done: impl FnOnce(Option<Vec<u8>>) + 'static,
    ) -> Result<()> {
        let core = core(view)?;
        let environment: ICoreWebView2Environment6 = view.environment().cast()?;
        let [width, height, margin] = paper.sides(1.0);
        let finished = PrintToPdfStreamCompletedHandler::create(Box::new(move |result, stream| {
            result?;
            if let Some(stream) = stream {
                done(read(&stream)?);
            }
            Ok(())
        }));
        // SAFETY: counted references on the thread of the web view, and plain numbers. WebView2 keeps the handler
        // until it has called it.
        unsafe {
            let settings = environment.CreatePrintSettings()?;
            settings.SetPageWidth(width)?;
            settings.SetPageHeight(height)?;
            settings.SetMarginTop(margin)?;
            settings.SetMarginRight(margin)?;
            settings.SetMarginBottom(margin)?;
            settings.SetMarginLeft(margin)?;
            settings.SetShouldPrintBackgrounds(true)?;
            settings.SetShouldPrintHeaderAndFooter(false)?;
            core.PrintToPdfStream(&settings, &finished)
        }
    }

    fn read(stream: &IStream) -> Result<Option<Vec<u8>>> {
        let mut facts = STATSTG::default();
        // SAFETY: the stream is ours to read while we hold it; every pointer is to memory of this function that is as
        // long as the call is told.
        unsafe {
            stream.Stat(&mut facts, STATFLAG_NONAME)?;
            stream.Seek(0, STREAM_SEEK_SET, None)?;
        }
        if facts.cbSize > LARGEST {
            return Ok(None);
        }
        let mut all = Vec::with_capacity(facts.cbSize as usize);
        let mut piece = vec![0_u8; 1 << 16];
        loop {
            let mut count = 0;
            // SAFETY: as above.
            unsafe {
                stream.Read(
                    piece.as_mut_ptr().cast(),
                    piece.len() as u32,
                    Some(&mut count),
                )
            }
            .ok()?;
            if count == 0 {
                return Ok(Some(all));
            }
            all.extend_from_slice(&piece[..count as usize]);
        }
    }
}
#[cfg(windows)]
pub use windows_::{dialog, pdf};

/// Opens the print panel as a sheet of the window. Written from the pinned sources (wry's `print` and the bindings of
/// objc2), **never run**: unlike wry's it sets the margins, which would be 0, and the paper.
#[cfg(target_os = "macos")]
pub fn dialog(view: &PlatformWebview, paper: Paper) -> bool {
    use objc2_app_kit::{NSPrintInfo, NSWindow};
    use objc2_foundation::{NSCopying, NSSize};
    use objc2_web_kit::WKWebView;

    // SAFETY: Tauri gives pointers to the living web view and its window, and calls this on the main thread, where both
    // stay alive until we return.
    let (view, window) = unsafe {
        (
            view.inner().cast::<WKWebView>().as_ref(),
            view.ns_window().cast::<NSWindow>().as_ref(),
        )
    };
    let (Some(view), Some(window)) = (view, window) else {
        return false;
    };
    let [width, height, margin] = paper.sides(72.0);
    // A copy: the shared one belongs to the whole app.
    let info = NSPrintInfo::sharedPrintInfo().copy();
    info.setPaperSize(NSSize::new(width, height));
    info.setTopMargin(margin);
    info.setRightMargin(margin);
    info.setBottomMargin(margin);
    info.setLeftMargin(margin);
    // SAFETY: both objects are alive; without a delegate nothing is called back, and the context is not used.
    unsafe {
        let job = view.printOperationWithPrintInfo(&info);
        // WebKit gives this view no size, and an empty one prints nothing.
        if let Some(page) = job.view() {
            page.setFrame(view.frame());
        }
        job.setCanSpawnSeparateThread(true);
        job.runOperationModalForWindow_delegate_didRunSelector_contextInfo(
            window,
            None,
            None,
            std::ptr::null_mut(),
        );
    }
    true
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn dialog(_view: &PlatformWebview, _paper: Paper) -> bool {
    false
}

/// Not on this system: `done` is dropped unused.
#[cfg(not(windows))]
pub fn pdf(_view: &PlatformWebview, _paper: Paper, _done: impl FnOnce(Option<Vec<u8>>) + 'static) {}
