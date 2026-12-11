mod status;

use status::{StatusRequest, StatusResponse};

#[tauri::command]
fn foundation_status(
    window: tauri::WebviewWindow,
    request: StatusRequest,
) -> Result<StatusResponse, &'static str> {
    status::read_status(window.label(), request)
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![foundation_status])
        .run(tauri::generate_context!())
        .expect("unable to start Atriveo");
}
