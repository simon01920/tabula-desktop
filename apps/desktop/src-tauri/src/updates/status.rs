// SPDX-License-Identifier: AGPL-3.0-only
//! The contract with the interface, UPDATES §5.6. Times are milliseconds since 1970, sizes are bytes.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

macro_rules! contract {
    ($($(#[$meta:meta])* struct $name:ident { $($(#[$field_meta:meta])* $field:ident: $type:ty),* $(,)? })*) => {$(
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq, Serialize, TS)]
        #[serde(rename_all = "camelCase")]
        pub struct $name { $($(#[$field_meta])* pub $field: $type),* }
    )*};
}

macro_rules! words {
    ($($(#[$meta:meta])* enum $name:ident { $($(#[$variant_meta:meta])* $variant:ident),* $(,)? })*) => {$(
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
        #[serde(rename_all = "camelCase")]
        pub enum $name { $($(#[$variant_meta])* $variant),* }

        #[cfg(test)]
        impl $name {
            #[allow(dead_code, reason = "not every table needs every list")]
            pub const ALL: &[Self] = &[$(Self::$variant),*];
        }
    )*};
}

words! {
    enum Channel { Stable, Beta }
    enum UpdateState {
        /// Nothing known to be newer; also "up to date".
        Idle,
        Checking,
        Available,
        Downloading,
        /// Downloaded, the student has not answered.
        Ready,
        /// "Later": installs on the next occasion.
        Scheduled,
        /// Between "Restart to update" and the start of the installer.
        Preparing,
        Failed,
        /// This app cannot update itself.
        Manual,
        /// A development or test build, or one without keys.
        Disabled,
    }
    enum UpdateError {
        Offline,
        Server,
        /// Every manifest found is dated in the future: "Check the date of this computer".
        Clock,
        Download,
        Verification,
        DiskSpace,
        Unsaved,
        Busy,
        Backup,
        Installer,
        Blocked,
        Internal,
    }
    enum WaitReason {
        /// Automatic updates are off, or this version's file was refused before.
        AskFirst,
        /// The connection may cost money: it waits for another one, or for a click.
        Metered,
    }
    enum UpdateStep { Check, Download, Installation }
    enum ManualReason {
        NotWritable,
        RepeatedFailure,
        Keys,
        /// This Tabula runs with administrator rights.
        Administrator,
    }
    /// The answer to `update-prepare`.
    enum PreparedResult {
        Ready,
        Unsaved,
        Cancelled,
        /// The student is being asked: `deadline` no longer counts, one of the others follows within ten minutes. For
        /// `tray` it means `unsaved`: nobody is there to answer.
        Asking,
    }
    enum PrepareReason { Restart, Quit, Tray }
    enum UpdatePage { Download, Release }
}

contract! {
    struct UpdateBuild {
        version: String,
        /// The one chosen in the settings: a build does not know its channel.
        channel: Channel,
        commit: String,
    }
    struct UpdateOffer {
        version: String,
        channel: Channel,
        bytes: i64,
        /// Plain text. The popover shows the first three.
        lines: Vec<String>,
        /// Differs from the app language when not translated.
        lines_language: String,
        published_at: i64,
        security: bool,
    }
    struct UpdateProgress { done: i64, total: i64 }
    struct UpdateProblem {
        code: UpdateError,
        retry_at: Option<i64>,
        needed_bytes: Option<i64>,
        free_bytes: Option<i64>,
        /// What failed.
        during: UpdateStep,
        /// The student had asked for it.
        by_hand: bool,
    }
    struct UpdateSecurity { minimum: String, online_off: bool }
    struct UpdateOptions {
        /// Off while `dailyCheck` is off, whatever the student chose before.
        automatic: bool,
        daily_check: bool,
        channel: Channel,
    }
    struct UpdateStatus {
        /// Rises with every change; older records are dropped.
        revision: i64,
        state: UpdateState,
        current: UpdateBuild,
        offer: Option<UpdateOffer>,
        progress: Option<UpdateProgress>,
        /// The download started by itself: the foot shows nothing.
        quiet: bool,
        /// "Later" on `available`: no foot line for 3 days.
        hidden: bool,
        /// "Update now" on a security update: install as soon as downloaded.
        then_restart: bool,
        wait_reason: Option<WaitReason>,
        error: Option<UpdateProblem>,
        manual_reason: Option<ManualReason>,
        /// The last manifest with a valid signature.
        last_checked_at: Option<i64>,
        /// When the newest manifest seen was signed.
        newest_manifest_at: Option<i64>,
        checked_by_hand: bool,
        security: Option<UpdateSecurity>,
        /// The toast "Updated to …" still to be shown.
        updated_from: Option<String>,
        /// Installed from the tray: the other toast text.
        updated_while_closed: bool,
        options: UpdateOptions,
        /// False while `dailyCheck` is off: the switch is disabled.
        automatic_available: bool,
    }
    struct NotesEntry { version: String, published_at: i64, lines: Vec<String>, language: String }
    /// The event `update-prepare`: close what is open and answer with `update_prepared` before `deadline`.
    struct UpdatePrepare { token: i64, reason: PrepareReason, deadline: i64 }
}

impl UpdateProblem {
    pub fn new(code: UpdateError) -> Self {
        UpdateProblem {
            code,
            retry_at: None,
            needed_bytes: None,
            free_bytes: None,
            during: UpdateStep::Installation,
            by_hand: false,
        }
    }
}

impl UpdateStatus {
    pub fn new(version: String, state: UpdateState) -> Self {
        let channel = Channel::Stable;
        UpdateStatus {
            revision: 0,
            state,
            current: UpdateBuild {
                version,
                channel,
                commit: option_env!("GITHUB_SHA").unwrap_or("unknown").to_owned(),
            },
            offer: None,
            progress: None,
            quiet: false,
            hidden: false,
            then_restart: false,
            wait_reason: None,
            error: None,
            manual_reason: None,
            last_checked_at: None,
            newest_manifest_at: None,
            checked_by_hand: false,
            security: None,
            updated_from: None,
            updated_while_closed: false,
            options: UpdateOptions {
                automatic: true,
                daily_check: true,
                channel,
            },
            automatic_available: true,
        }
    }
}
