//! Pattern for commands: a serialisable type deriving `TS`, a `#[tauri::command]`,
//! the name in `build.rs`, `allow-<name>` in a capability, and a wrapper in
//! `src/lib/commands.ts`.

use serde::Serialize;
use ts_rs::TS;

#[derive(Serialize, TS)]
pub struct AppInfo {
    version: &'static str,
    profile: &'static str,
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        profile: if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_info_reports_version_and_profile() {
        let info = app_info();
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
        let expected = if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        };
        assert_eq!(info.profile, expected);
    }

    /// The committed TypeScript type must match the Rust type.
    /// Regenerate with `UPDATE_BINDINGS=1 cargo test -p tabula-desktop`.
    #[test]
    fn typescript_bindings_are_current() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../src/lib/bindings/AppInfo.ts"
        );
        let cfg = ts_rs::Config::default();
        let generated = format!(
            "{}\n",
            AppInfo::export_to_string(&cfg).expect("export AppInfo")
        );
        if std::env::var_os("UPDATE_BINDINGS").is_some() {
            std::fs::write(path, &generated).expect("write binding");
        }
        assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), generated);
    }
}
