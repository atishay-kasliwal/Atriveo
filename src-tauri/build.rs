fn main() {
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "foundation_status",
            "read_settings",
            "save_settings",
            "history_status",
            "delete_all_history",
            "set_aside_history",
        ]),
    ))
    .expect("unable to validate the Atriveo desktop configuration");
}
