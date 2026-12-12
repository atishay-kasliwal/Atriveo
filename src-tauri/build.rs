fn main() {
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "foundation_status",
            "read_settings",
            "save_settings",
            "history_status",
            "delete_all_history",
            "set_aside_history",
            "capture_status",
            "set_capture",
            "list_history",
            "read_item_text",
            "copy_item",
            "delete_item",
            "list_exclusions",
            "set_exclusion",
            "list_private",
            "read_private_text",
            "copy_private",
            "retention",
            "set_pinned",
            "item_thumbnail",
            "update_item",
        ]),
    ))
    .expect("unable to validate the Atriveo desktop configuration");
}
