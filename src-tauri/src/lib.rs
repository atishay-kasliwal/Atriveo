pub mod capture;
mod lifecycle;
mod settings;
mod status;
pub mod storage;

use capture::runtime::{CaptureRuntime, CaptureStatus};
use lifecycle::InstanceGuard;
use serde::{Deserialize, Serialize};
use settings::{Settings, SettingsStore, StorageState};
use status::{StatusRequest, StatusResponse};
use std::sync::Arc;
use storage::history::{Category, ItemSummary};
use storage::service::HistoryService;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, State, WindowEvent};

#[tauri::command]
fn foundation_status(
    window: tauri::WebviewWindow,
    request: StatusRequest,
) -> Result<StatusResponse, &'static str> {
    status::read_status(window.label(), request)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct HistoryStatusRequest {
    protocol_version: u16,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct HistoryActionRequest {
    protocol_version: u16,
    /// Must equal the action's fixed confirmation phrase, so a stray or
    /// replayed call cannot trigger a destructive action.
    confirmation: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct HistoryStatusResponse {
    protocol_version: u16,
    #[serde(flatten)]
    status: storage::service::Status,
}

impl From<storage::service::Status> for HistoryStatusResponse {
    fn from(status: storage::service::Status) -> Self {
        Self {
            protocol_version: status::PROTOCOL_VERSION,
            status,
        }
    }
}

#[tauri::command]
fn history_status(
    window: tauri::WebviewWindow,
    history: State<'_, Arc<HistoryService>>,
    request: HistoryStatusRequest,
) -> Result<HistoryStatusResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    Ok(history.status().into())
}

#[tauri::command]
fn delete_all_history(
    window: tauri::WebviewWindow,
    history: State<'_, Arc<HistoryService>>,
    request: HistoryActionRequest,
) -> Result<HistoryStatusResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    if request.confirmation != "delete-all-history" {
        return Err("confirmation required");
    }
    history
        .delete_all()
        .map(Into::into)
        .map_err(|_| "history could not be deleted")
}

#[tauri::command]
fn set_aside_history(
    window: tauri::WebviewWindow,
    history: State<'_, Arc<HistoryService>>,
    request: HistoryActionRequest,
) -> Result<HistoryStatusResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    if request.confirmation != "set-aside-history" {
        return Err("confirmation required");
    }
    history
        .set_aside_and_restart()
        .map(Into::into)
        .map_err(|_| "history could not be set aside")
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ProtocolOnly {
    protocol_version: u16,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SetCaptureRequest {
    protocol_version: u16,
    enabled: Option<bool>,
    paused: Option<bool>,
    private: Option<bool>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CaptureStatusResponse {
    protocol_version: u16,
    #[serde(flatten)]
    status: CaptureStatus,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    platform: &'static str,
}

fn capture_response(status: CaptureStatus) -> CaptureStatusResponse {
    CaptureStatusResponse {
        protocol_version: status::PROTOCOL_VERSION,
        status,
        platform: std::env::consts::OS,
    }
}

#[tauri::command]
fn capture_status(
    window: tauri::WebviewWindow,
    runtime: State<'_, Arc<CaptureRuntime>>,
    request: ProtocolOnly,
) -> Result<CaptureStatusResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    Ok(capture_response(runtime.status()))
}

/// Turn capture on or off (saved as a preference), or pause/resume it for
/// this session.
#[tauri::command]
fn set_capture(
    window: tauri::WebviewWindow,
    runtime: State<'_, Arc<CaptureRuntime>>,
    settings: State<'_, SettingsStore>,
    request: SetCaptureRequest,
) -> Result<CaptureStatusResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    if let Some(enabled) = request.enabled {
        let mut next = settings.snapshot().0;
        next.capture_enabled = enabled;
        settings.update(next)?;
        runtime.set_enabled(enabled);
    }
    if let Some(paused) = request.paused {
        runtime.set_paused(paused);
    }
    if let Some(private) = request.private {
        runtime.set_private(private);
    }
    Ok(capture_response(runtime.status()))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ListHistoryRequest {
    protocol_version: u16,
    category: Option<String>,
    query: Option<String>,
    limit: Option<u16>,
}

/// Item summary for display: a short text preview only, never full payloads.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ItemView {
    id: String,
    category: &'static str,
    preview: Option<String>,
    formats: Vec<String>,
    updated_at: i64,
    pinned: bool,
}

impl From<ItemSummary> for ItemView {
    fn from(item: ItemSummary) -> Self {
        Self {
            id: item.id,
            category: item.category.as_str(),
            preview: item.preview,
            formats: item.formats,
            updated_at: item.updated_at,
            pinned: item.pinned,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ListHistoryResponse {
    protocol_version: u16,
    items: Vec<ItemView>,
}

#[tauri::command]
fn list_history(
    window: tauri::WebviewWindow,
    history: State<'_, Arc<HistoryService>>,
    request: ListHistoryRequest,
) -> Result<ListHistoryResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    let category = match request.category.as_deref() {
        None => None,
        Some(value) => Some(Category::from_name(value).ok_or("unknown category")?),
    };
    if request.query.as_ref().is_some_and(|q| q.len() > 1_000) {
        return Err("query too long");
    }
    let limit = usize::from(request.limit.unwrap_or(100));
    let items = history
        .with_dataset(|dataset| match request.query.as_deref() {
            Some(query) if !query.trim().is_empty() => dataset.search(query, limit),
            _ => dataset.list(category, None, limit),
        })
        .ok_or("history unavailable")?
        .map_err(|_| "history could not be read")?;
    Ok(ListHistoryResponse {
        protocol_version: status::PROTOCOL_VERSION,
        items: items.into_iter().map(ItemView::from).collect(),
    })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ItemRequest {
    protocol_version: u16,
    id: String,
}

fn valid_item_id(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

const MAX_DETAIL_TEXT: usize = 256 * 1024;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ItemTextResponse {
    protocol_version: u16,
    text: Option<String>,
    truncated: bool,
}

fn item_text(history: &HistoryService, id: &str) -> Result<Option<String>, &'static str> {
    history
        .with_dataset(|dataset| {
            for format in ["text/plain", "text/uri-list"] {
                match dataset.read(id, format) {
                    Ok(bytes) => return Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
                    Err(storage::StorageError::NotFound) => continue,
                    Err(_) => return Err("item could not be read"),
                }
            }
            Ok(None)
        })
        .ok_or("history unavailable")?
}

/// Inert text for the detail view (plain text or file references only;
/// rich formats and images are not rendered yet).
#[tauri::command]
fn read_item_text(
    window: tauri::WebviewWindow,
    history: State<'_, Arc<HistoryService>>,
    request: ItemRequest,
) -> Result<ItemTextResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    if !valid_item_id(&request.id) {
        return Err("invalid item");
    }
    let text = item_text(&history, &request.id)?;
    let truncated = text.as_ref().is_some_and(|t| t.len() > MAX_DETAIL_TEXT);
    let text = text.map(|mut t| {
        if t.len() > MAX_DETAIL_TEXT {
            let mut end = MAX_DETAIL_TEXT;
            while !t.is_char_boundary(end) {
                end -= 1;
            }
            t.truncate(end);
        }
        t
    });
    Ok(ItemTextResponse {
        protocol_version: status::PROTOCOL_VERSION,
        text,
        truncated,
    })
}

/// Copy an item's text back to the clipboard (an explicit user action).
#[tauri::command]
fn copy_item(
    window: tauri::WebviewWindow,
    history: State<'_, Arc<HistoryService>>,
    runtime: State<'_, Arc<CaptureRuntime>>,
    request: ItemRequest,
) -> Result<bool, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    if !valid_item_id(&request.id) {
        return Err("invalid item");
    }
    let text = item_text(&history, &request.id)?.ok_or("this item can't be copied yet")?;
    Ok(runtime.copy(text))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ExclusionsResponse {
    protocol_version: u16,
    apps: Vec<String>,
    /// Apps seen recently as the source of a copy (memory only).
    recent_sources: Vec<String>,
}

fn exclusions_response(
    history: &HistoryService,
    runtime: &CaptureRuntime,
) -> Result<ExclusionsResponse, &'static str> {
    let apps = history
        .with_dataset(|dataset| dataset.exclusions())
        .ok_or("history unavailable")?
        .map_err(|_| "exclusions could not be read")?;
    Ok(ExclusionsResponse {
        protocol_version: status::PROTOCOL_VERSION,
        apps,
        recent_sources: runtime.recent_sources(),
    })
}

#[tauri::command]
fn list_exclusions(
    window: tauri::WebviewWindow,
    history: State<'_, Arc<HistoryService>>,
    runtime: State<'_, Arc<CaptureRuntime>>,
    request: ProtocolOnly,
) -> Result<ExclusionsResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    exclusions_response(&history, &runtime)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SetExclusionRequest {
    protocol_version: u16,
    app: String,
    excluded: bool,
}

#[tauri::command]
fn set_exclusion(
    window: tauri::WebviewWindow,
    history: State<'_, Arc<HistoryService>>,
    runtime: State<'_, Arc<CaptureRuntime>>,
    request: SetExclusionRequest,
) -> Result<ExclusionsResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    history
        .with_dataset(|dataset| dataset.set_excluded(&request.app, request.excluded))
        .ok_or("history unavailable")?
        .map_err(|_| "invalid app identifier")?;
    runtime.exclusions_changed();
    exclusions_response(&history, &runtime)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PrivateListResponse {
    protocol_version: u16,
    items: Vec<capture::runtime::PrivateView>,
}

/// Items from the current private session (memory only).
#[tauri::command]
fn list_private(
    window: tauri::WebviewWindow,
    runtime: State<'_, Arc<CaptureRuntime>>,
    request: ProtocolOnly,
) -> Result<PrivateListResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    Ok(PrivateListResponse {
        protocol_version: status::PROTOCOL_VERSION,
        items: runtime.private_items(),
    })
}

#[tauri::command]
fn read_private_text(
    window: tauri::WebviewWindow,
    runtime: State<'_, Arc<CaptureRuntime>>,
    request: ItemRequest,
) -> Result<ItemTextResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    if !valid_item_id(&request.id) {
        return Err("invalid item");
    }
    Ok(ItemTextResponse {
        protocol_version: status::PROTOCOL_VERSION,
        text: runtime.private_text(request.id),
        truncated: false,
    })
}

#[tauri::command]
fn copy_private(
    window: tauri::WebviewWindow,
    runtime: State<'_, Arc<CaptureRuntime>>,
    request: ItemRequest,
) -> Result<bool, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    if !valid_item_id(&request.id) {
        return Err("invalid item");
    }
    let text = runtime.private_text(request.id).ok_or("item is gone")?;
    Ok(runtime.copy(text))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RetentionRequest {
    protocol_version: u16,
    retention: Option<storage::history::Retention>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RetentionResponse {
    protocol_version: u16,
    retention: storage::history::Retention,
}

/// Read, or set and immediately apply, how much history to keep.
#[tauri::command]
fn retention(
    window: tauri::WebviewWindow,
    history: State<'_, Arc<HistoryService>>,
    runtime: State<'_, Arc<CaptureRuntime>>,
    request: RetentionRequest,
) -> Result<RetentionResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    if let Some(next) = request.retention {
        history
            .with_dataset(|dataset| dataset.set_retention(next))
            .ok_or("history unavailable")?
            .map_err(|_| "invalid retention limits")?;
        runtime.retention_changed();
    }
    let current = history
        .with_dataset(|dataset| dataset.retention())
        .ok_or("history unavailable")?
        .map_err(|_| "retention could not be read")?;
    Ok(RetentionResponse {
        protocol_version: status::PROTOCOL_VERSION,
        retention: current,
    })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PinRequest {
    protocol_version: u16,
    id: String,
    pinned: bool,
}

/// Pinned items are kept regardless of retention limits.
#[tauri::command]
fn set_pinned(
    window: tauri::WebviewWindow,
    history: State<'_, Arc<HistoryService>>,
    runtime: State<'_, Arc<CaptureRuntime>>,
    request: PinRequest,
) -> Result<bool, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    if !valid_item_id(&request.id) {
        return Err("invalid item");
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or_default();
    history
        .with_dataset(|dataset| dataset.set_pinned(&request.id, request.pinned, now))
        .ok_or("history unavailable")?
        .map_err(|_| "item could not be updated")?;
    history.touch();
    runtime.retention_changed();
    Ok(request.pinned)
}

#[tauri::command]
fn delete_item(
    window: tauri::WebviewWindow,
    history: State<'_, Arc<HistoryService>>,
    request: ItemRequest,
) -> Result<bool, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    if !valid_item_id(&request.id) {
        return Err("invalid item");
    }
    history
        .with_dataset(|dataset| dataset.delete(&request.id))
        .ok_or("history unavailable")?
        .map_err(|_| "item could not be deleted")?;
    history.touch();
    Ok(true)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ReadSettingsRequest {
    protocol_version: u16,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SaveSettingsRequest {
    protocol_version: u16,
    settings: Settings,
}

/// Preferences and a content-free storage state; never a filesystem path.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SettingsResponse {
    protocol_version: u16,
    settings: Settings,
    storage: StorageState,
}

impl From<(Settings, StorageState)> for SettingsResponse {
    fn from((settings, storage): (Settings, StorageState)) -> Self {
        Self {
            protocol_version: status::PROTOCOL_VERSION,
            settings,
            storage,
        }
    }
}

#[tauri::command]
fn read_settings(
    window: tauri::WebviewWindow,
    store: State<'_, SettingsStore>,
    request: ReadSettingsRequest,
) -> Result<SettingsResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    Ok(store.snapshot().into())
}

#[tauri::command]
fn save_settings(
    window: tauri::WebviewWindow,
    store: State<'_, SettingsStore>,
    request: SaveSettingsRequest,
) -> Result<SettingsResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    Ok(store.update(request.settings)?.into())
}

/// Whether closing the window can safely hide it: there must be a way back.
struct BackgroundAvailable(bool);

fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Windows tray icon matching the system light or dark theme.
#[cfg(not(target_os = "macos"))]
fn tray_icon_for(theme: tauri::Theme) -> tauri::image::Image<'static> {
    match theme {
        tauri::Theme::Dark => tauri::include_image!("icons/tray-dark.png"),
        _ => tauri::include_image!("icons/tray-light.png"),
    }
}

fn create_tray(app: &AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Show Atriveo", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Atriveo", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &PredefinedMenuItem::separator(app)?, &quit])?;
    let mut tray = TrayIconBuilder::with_id("atriveo")
        .tooltip("Atriveo")
        .menu(&menu)
        // macOS menu bar convention opens the menu; Windows opens it on right click.
        .show_menu_on_left_click(cfg!(target_os = "macos"))
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => show_main(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if cfg!(target_os = "macos") {
                return;
            }
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        });
    // macOS: a monochrome template the system tints for light and dark menu bars.
    #[cfg(target_os = "macos")]
    {
        tray = tray.icon_templated(tauri::include_image!("icons/tray-template.png"));
    }
    #[cfg(not(target_os = "macos"))]
    {
        let theme = app
            .get_webview_window("main")
            .and_then(|window| window.theme().ok())
            .unwrap_or(tauri::Theme::Light);
        tray = tray.icon(tray_icon_for(theme));
    }
    tray.build(app)?;
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app
                .path()
                .app_local_data_dir()
                .ok()
                .and_then(|dir| lifecycle::prepare_data_dir(dir).ok());
            match data_dir.as_deref().map(lifecycle::acquire_instance_lock) {
                Some(InstanceGuard::Primary(lock)) => {
                    app.manage(lock);
                }
                Some(InstanceGuard::AlreadyRunning) => {
                    // The window is created hidden, so nothing flashes on screen.
                    eprintln!("Atriveo is already running.");
                    std::process::exit(0);
                }
                Some(InstanceGuard::Unchecked) | None => {
                    eprintln!("Atriveo could not verify that it is the only running copy.");
                }
            }
            app.manage(SettingsStore::open(data_dir.clone()));
            // Encrypted history: opened (or created) at launch. Nothing is
            // captured yet; this only provisions keys and checks integrity.
            let history = Arc::new(HistoryService::open(
                data_dir,
                storage::service::KEYCHAIN_SERVICE,
            ));
            // Capture starts only if the user turned it on earlier.
            let capture_enabled = app.state::<SettingsStore>().snapshot().0.capture_enabled;
            #[cfg(any(target_os = "macos", windows))]
            app.manage(CaptureRuntime::spawn(
                capture::PlatformClipboard::default(),
                Arc::clone(&history),
                capture_enabled,
            ));
            #[cfg(not(any(target_os = "macos", windows)))]
            let _ = capture_enabled;
            app.manage(history);

            let tray_ready = create_tray(app.handle()).is_ok();
            // macOS can always return through the Dock icon.
            app.manage(BackgroundAvailable(tray_ready || cfg!(target_os = "macos")));

            show_main(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            #[cfg(not(target_os = "macos"))]
            if let WindowEvent::ThemeChanged(theme) = event
                && let Some(tray) = window.app_handle().tray_by_id("atriveo")
            {
                let _ = tray.set_icon(Some(tray_icon_for(*theme)));
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                let background = window
                    .try_state::<BackgroundAvailable>()
                    .is_some_and(|state| state.0);
                let keep = window
                    .try_state::<SettingsStore>()
                    .is_some_and(|store| store.snapshot().0.keep_running_in_background);
                if background && keep {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            foundation_status,
            read_settings,
            save_settings,
            history_status,
            delete_all_history,
            set_aside_history,
            capture_status,
            set_capture,
            list_history,
            read_item_text,
            copy_item,
            delete_item,
            list_exclusions,
            set_exclusion,
            list_private,
            read_private_text,
            copy_private,
            retention,
            set_pinned
        ])
        .build(tauri::generate_context!())
        .expect("unable to start Atriveo")
        .run(|app, event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = event {
                show_main(app);
            }
            #[cfg(not(target_os = "macos"))]
            let _ = (app, event);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_requests_reject_paths_and_unknown_fields() {
        for input in [
            r#"{"protocolVersion":1,"path":"/synthetic/example"}"#,
            r#"{"protocolVersion":"1"}"#,
            r#"{}"#,
        ] {
            assert!(serde_json::from_str::<ReadSettingsRequest>(input).is_err());
        }
        for input in [
            r#"{"protocolVersion":1}"#,
            r#"{"protocolVersion":1,"settings":{"appearance":"dark","expandedCategories":["text"],"keepRunningInBackground":true,"dir":"/x"}}"#,
            r#"{"protocolVersion":1,"settings":{"appearance":"sepia","expandedCategories":["text"],"keepRunningInBackground":true}}"#,
            r#"{"protocolVersion":1,"settings":{"appearance":"dark","expandedCategories":"text","keepRunningInBackground":true}}"#,
        ] {
            assert!(serde_json::from_str::<SaveSettingsRequest>(input).is_err());
        }
    }

    #[test]
    fn settings_response_contains_no_path() {
        let value = serde_json::to_value(SettingsResponse::from((
            Settings::default(),
            StorageState::FirstRun,
        )))
        .unwrap();
        assert_eq!(value["storage"], "firstRun");
        assert_eq!(value.as_object().unwrap().len(), 3);
        assert_eq!(value["settings"].as_object().unwrap().len(), 4);
    }
}
