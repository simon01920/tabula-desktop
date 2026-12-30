// SPDX-License-Identifier: AGPL-3.0-only
//! Disposable: how can a reminder reach the student with the app closed? See REPORT.md.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod plan;
#[cfg(windows)]
mod win;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    #[cfg(windows)]
    if let Err(error) = win::run(&args) {
        win::log(&format!("ERROR {args:?}: {error:?}"));
        std::process::exit(1);
    }
    #[cfg(not(windows))]
    println!(
        "{} toasts {args:?}",
        plan::toasts(&plan::fixture(), "Europe/Bratislava", plan::SCRIPTED, 0).len()
    );
}
