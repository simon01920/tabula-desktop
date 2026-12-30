fn main() {
    // Every app command is listed here so that no window may call it unless a
    // capability grants `allow-<command>`.
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "app_info",
            "today",
            "timetable_week",
            "lesson_detail",
            "tasks",
            "exams",
            "absences",
            "library",
            "search",
        ]),
    ))
    .expect("tauri build script failed");
}
