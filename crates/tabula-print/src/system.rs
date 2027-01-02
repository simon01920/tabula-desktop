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
    use crate::menu::Target;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_SEPARATOR, COREWEBVIEW2_PRINT_DIALOG_KIND_SYSTEM,
        ICoreWebView2_16, ICoreWebView2ContextMenuItem, ICoreWebView2ContextMenuItemCollection,
        ICoreWebView2ContextMenuRequestedEventArgs, ICoreWebView2Environment6,
    };
    use webview2_com::{
        ContextMenuRequestedEventHandler, PrintToPdfStreamCompletedHandler, take_pwstr,
    };
    use windows::Win32::System::Com::{IStream, STATFLAG_NONAME, STATSTG, STREAM_SEEK_SET};
    use windows::core::{BOOL, Interface, PWSTR, Result};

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

    /// From now on the web view's own menu has only the rows of `menu.rs`, and does not open when there are none.
    /// With `told`, for a test run, it never opens: what would be in it is told instead. Without a filter no menu opens
    /// at all, and the error says so for the log.
    pub fn filter_menus(
        view: &PlatformWebview,
        told: Option<fn(&str)>,
    ) -> std::result::Result<(), String> {
        let asked = ContextMenuRequestedEventHandler::create(Box::new(move |_, menu| {
            let Some(menu) = menu else { return Ok(()) };
            // SAFETY: a counted reference, on the thread of the web view. First of all: an error below opens nothing.
            unsafe { menu.SetHandled(true) }?;
            let is_empty = filter(&menu, told)?;
            // SAFETY: as above.
            unsafe { menu.SetHandled(is_empty || told.is_some()) }
        }));
        let mut token = 0;
        // SAFETY: as in `core`. WebView2 keeps the handler as long as the web view lives; `token` outlives the call.
        core(view)
            .and_then(|core| unsafe { core.add_ContextMenuRequested(&asked, &mut token) })
            .map_err(|error| match no_menus(view) {
                Ok(()) => format!("no filter ({}), so all are off", error.code()),
                Err(second) => format!(
                    "no filter ({}), and NOT off ({})",
                    error.code(),
                    second.code()
                ),
            })
    }

    /// Not through `core`, which an old runtime may not have. The setting counts from the next page on, which is the
    /// app's own: it has not begun yet (seen 2027-01-02; a `Reload` here leaves the window empty).
    fn no_menus(view: &PlatformWebview) -> Result<()> {
        // SAFETY: as in `core`; a plain value.
        unsafe {
            let settings = view.controller().CoreWebView2()?.Settings()?;
            settings.SetAreDefaultContextMenusEnabled(false)
        }
    }

    /// True: no row is left.
    fn filter(
        menu: &ICoreWebView2ContextMenuRequestedEventArgs,
        told: Option<fn(&str)>,
    ) -> Result<bool> {
        let [mut is_editable, mut has_selection] = [BOOL(0); 2];
        let [mut page, mut frame] = [PWSTR::null(); 2];
        // Not `IsRequestedForMainFrame`: it says false for the app's own page too (seen 2027-01-02).
        // SAFETY: counted references on the thread of the web view; the pointers are to variables of this function.
        let items = unsafe {
            let target = menu.ContextMenuTarget()?;
            target.IsEditable(&mut is_editable)?;
            target.HasSelection(&mut has_selection)?;
            target.PageUri(&mut page)?;
            target.FrameUri(&mut frame)?;
            menu.MenuItems()?
        };
        // The texts are ours, and `take_pwstr` frees them.
        let target = Target::of(
            &take_pwstr(page),
            &take_pwstr(frame),
            is_editable.as_bool(),
            has_selection.as_bool(),
        );
        let all = rows(&items)?;
        let kept = target.kept(&all);
        // From the end, so that the places before stay true.
        for index in (0..all.len()).rev().filter(|index| !kept.contains(index)) {
            // SAFETY: as above; the place is below the count.
            unsafe { items.RemoveValueAtIndex(index as u32) }?;
        }
        if let Some(told) = told {
            told(&format!("menu: {target:?} {:?} of {all:?}", rows(&items)?));
        }
        Ok(kept.is_empty())
    }

    /// The names of the rows; `None` is a separator.
    fn rows(items: &ICoreWebView2ContextMenuItemCollection) -> Result<Vec<Option<String>>> {
        let mut count = 0;
        // SAFETY: a counted reference on the thread of the web view; the pointer is to a variable of this function.
        unsafe { items.Count(&mut count) }?;
        // SAFETY: as above; the place is below the count.
        (0..count)
            .map(|index| name(&unsafe { items.GetValueAtIndex(index) }?))
            .collect()
    }

    fn name(item: &ICoreWebView2ContextMenuItem) -> Result<Option<String>> {
        let mut kind = COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_SEPARATOR;
        let mut name = PWSTR::null();
        // SAFETY: as in `rows`. The text becomes ours, and `take_pwstr` frees it.
        unsafe {
            item.Kind(&mut kind)?;
            item.Name(&mut name)?;
        }
        let name = take_pwstr(name);
        Ok((kind != COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_SEPARATOR).then_some(name))
    }
}
#[cfg(windows)]
pub use windows_::{dialog, filter_menus, pdf};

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

/// Not on this system: its web view has no such event, and what it shows in a frame was never looked at (KI-56).
#[cfg(not(windows))]
pub fn filter_menus(_view: &PlatformWebview, _told: Option<fn(&str)>) -> Result<(), String> {
    Ok(())
}
