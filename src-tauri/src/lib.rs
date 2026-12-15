#[cfg(any(target_os = "macos", windows))]
mod backup_files;
pub mod capture;
pub mod decoder;
mod files;
mod lifecycle;
mod paste;
mod settings;
mod shortcut;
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

/// A passphrase on its way from the webview. Wiped on drop, never printed.
#[derive(Deserialize)]
#[serde(from = "String")]
struct Passphrase(zeroize::Zeroizing<String>);

impl From<String> for Passphrase {
    fn from(text: String) -> Self {
        Self(zeroize::Zeroizing::new(text))
    }
}

impl std::fmt::Debug for Passphrase {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Passphrase(..)")
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CreateBackupRequest {
    protocol_version: u16,
    passphrase: Passphrase,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RestoreBackupRequest {
    protocol_version: u16,
    /// Must be "replace-history".
    confirmation: String,
    passphrase: Passphrase,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct OtherHistoryRequest {
    protocol_version: u16,
    /// "switch-history" or "remove-other-history".
    action: String,
}

/// Outcome of a backup or restore. Never a path, a name or content.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct BackupResponse {
    protocol_version: u16,
    /// Why nothing was done: "cancelled", "busy", "weakPassphrase",
    /// "wrongPassphrase", "notABackup", "newerVersion", "damaged",
    /// "historyChanged" or "failed".
    problem: Option<&'static str>,
    items: u64,
    /// Attachments that could not be included.
    unavailable: u64,
    /// Restore only: a history limit was lifted so items aren't removed.
    limits_lifted: bool,
}

impl BackupResponse {
    fn problem(problem: &'static str) -> Self {
        Self {
            protocol_version: status::PROTOCOL_VERSION,
            problem: Some(problem),
            ..Self::default()
        }
    }
}

fn backup_problem(error: &storage::StorageError) -> &'static str {
    use storage::StorageError as E;
    match error {
        E::Busy => "busy",
        E::WrongPassphrase => "wrongPassphrase",
        E::NotABackup => "notABackup",
        E::UnsupportedFormat | E::NewerSchema => "newerVersion",
        E::Authentication | E::Framing | E::Damaged => "damaged",
        E::Superseded => "historyChanged",
        _ => "failed",
    }
}

/// Save an encrypted backup where the user chooses (#59).
#[tauri::command]
async fn create_backup(
    window: tauri::WebviewWindow,
    app: AppHandle,
    request: CreateBackupRequest,
) -> Result<BackupResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    if !storage::backup::passphrase_is_acceptable(&request.passphrase.0) {
        return Ok(BackupResponse::problem("weakPassphrase"));
    }
    #[cfg(any(target_os = "macos", windows))]
    let destination = backup_files::choose(&app, backup_files::Purpose::Save, now_ms()).await;
    #[cfg(not(any(target_os = "macos", windows)))]
    let destination: Option<std::path::PathBuf> = None;
    let Some(destination) = destination else {
        return Ok(BackupResponse::problem("cancelled"));
    };
    let history = Arc::clone(&app.state::<Arc<HistoryService>>());
    let preferences = serde_json::to_value(app.state::<SettingsStore>().snapshot().0).ok();
    let result = tauri::async_runtime::spawn_blocking(move || {
        history.back_up(&destination, &request.passphrase.0, preferences, now_ms())
    })
    .await
    .map_err(|_| "backup failed")?;
    Ok(match result {
        Ok(report) => BackupResponse {
            protocol_version: status::PROTOCOL_VERSION,
            items: report.items,
            unavailable: report.unavailable,
            ..BackupResponse::default()
        },
        Err(error) => BackupResponse::problem(backup_problem(&error)),
    })
}

/// Replace the current history with a backup the user chooses. The current
/// history is kept and can be switched back to.
#[tauri::command]
async fn restore_backup(
    window: tauri::WebviewWindow,
    app: AppHandle,
    request: RestoreBackupRequest,
) -> Result<BackupResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    if request.confirmation != "replace-history" {
        return Err("confirmation required");
    }
    #[cfg(any(target_os = "macos", windows))]
    let source = backup_files::choose(&app, backup_files::Purpose::Open, now_ms()).await;
    #[cfg(not(any(target_os = "macos", windows)))]
    let source: Option<std::path::PathBuf> = None;
    let Some(source) = source else {
        return Ok(BackupResponse::problem("cancelled"));
    };
    let history = Arc::clone(&app.state::<Arc<HistoryService>>());
    let result = tauri::async_runtime::spawn_blocking(move || {
        history.restore(&source, &request.passphrase.0, now_ms())
    })
    .await
    .map_err(|_| "restore failed")?;
    let restored = match result {
        Ok(restored) => restored,
        Err(error) => return Ok(BackupResponse::problem(backup_problem(&error))),
    };
    history_replaced(&app);
    // Preferences are a convenience: one that isn't valid here is skipped.
    if let Some(saved) = restored
        .report
        .preferences
        .and_then(|value| serde_json::from_value::<Settings>(value).ok())
    {
        let store = app.state::<SettingsStore>();
        let _ = store.update(store.snapshot().0.with_workspace_of(saved));
    }
    Ok(BackupResponse {
        protocol_version: status::PROTOCOL_VERSION,
        problem: None,
        items: restored.report.items,
        unavailable: restored.report.unavailable,
        limits_lifted: restored.limits_lifted,
    })
}

/// Capture must pick up the exclusions and limits of the new history.
fn history_replaced(app: &AppHandle) {
    if let Some(runtime) = app.try_state::<Arc<CaptureRuntime>>() {
        runtime.exclusions_changed();
        runtime.retention_changed();
    }
}

/// Switch back to, or permanently delete, the history kept from before a
/// restore.
#[tauri::command]
async fn other_history(
    window: tauri::WebviewWindow,
    app: AppHandle,
    request: OtherHistoryRequest,
) -> Result<HistoryStatusResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    let history = Arc::clone(&app.state::<Arc<HistoryService>>());
    let switch = match request.action.as_str() {
        "switch-history" => true,
        "remove-other-history" => false,
        _ => return Err("unknown action"),
    };
    let status = tauri::async_runtime::spawn_blocking(move || {
        if switch {
            history.switch_history()
        } else {
            history.remove_other_history()
        }
    })
    .await
    .map_err(|_| "history could not be changed")?
    .map_err(|_| "history could not be changed")?;
    if switch {
        history_replaced(&app);
    }
    Ok(status.into())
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
    /// Show only items in this collection.
    collection: Option<String>,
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
    permanent: bool,
    revision: u32,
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
            permanent: item.permanent,
            revision: item.revision,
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
    if request
        .collection
        .as_deref()
        .is_some_and(|id| !valid_item_id(id))
    {
        return Err("invalid collection");
    }
    let items = history
        .with_dataset(
            |dataset| match (request.collection.as_deref(), request.query.as_deref()) {
                (_, Some(query)) if !query.trim().is_empty() => {
                    dataset.search_in(query, category, limit)
                }
                (Some(collection), _) => dataset.list_collection(collection, category, limit),
                _ => dataset.list(category, None, limit),
            },
        )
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
    Ok(runtime.copy(text).is_some())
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
    Ok(runtime.copy(text).is_some())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PasteTargetRequest {
    protocol_version: u16,
    /// Ask macOS for Accessibility access (an explicit user action).
    request_permission: bool,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct PasteTargetView {
    token: u64,
    /// Stays the same for the same app, unlike the token.
    app: String,
    name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PasteTargetResponse {
    protocol_version: u16,
    /// The app in front before Atriveo, if any.
    target: Option<PasteTargetView>,
    permitted: bool,
}

/// Which app a paste would go to, and whether the OS allows it (#55).
#[tauri::command]
fn paste_target(
    window: tauri::WebviewWindow,
    request: PasteTargetRequest,
) -> Result<PasteTargetResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    let permitted = if request.request_permission {
        paste::platform::request_permission()
    } else {
        paste::platform::permitted()
    };
    Ok(PasteTargetResponse {
        protocol_version: status::PROTOCOL_VERSION,
        target: paste::TRACKER.current().map(|target| PasteTargetView {
            token: target.token,
            app: format!("{}:{}", target.app.pid, target.app.window),
            name: target.app.name,
        }),
        permitted,
    })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PasteItemRequest {
    protocol_version: u16,
    id: String,
    /// The target the user saw, from `paste_target`.
    target: u64,
    /// The item is from the private session.
    private: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PasteItemResponse {
    protocol_version: u16,
    /// Why nothing was pasted; `None` when the keystroke was sent.
    problem: Option<paste::Problem>,
    /// The item is on the clipboard.
    copied: bool,
}

/// Paste an item's plain text into the app the user came from (#55).
/// Runs off the main thread because it waits for that app.
#[tauri::command(async)]
fn paste_item(
    window: tauri::WebviewWindow,
    app: AppHandle,
    history: State<'_, Arc<HistoryService>>,
    runtime: State<'_, Arc<CaptureRuntime>>,
    gate: State<'_, paste::PasteGate>,
    request: PasteItemRequest,
) -> Result<PasteItemResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    if !valid_item_id(&request.id) {
        return Err("invalid item");
    }
    let _turn = gate.enter().ok_or("a paste is already running")?;
    let text = if request.private {
        runtime.private_text(request.id).ok_or("item is gone")?
    } else {
        item_text(&history, &request.id)?.ok_or("this item can't be pasted yet")?
    };
    let result = paste::deliver(
        &paste::PlatformDesktop::new(&app),
        &paste::TRACKER,
        request.target,
        paste::Timing::DEFAULT,
        || runtime.copy(text),
    );
    let refusal = result.err();
    if refusal.is_some_and(|refusal| refusal.left) {
        // Atriveo is already out of the way, so come back to explain.
        show_main(&app);
    }
    Ok(PasteItemResponse {
        protocol_version: status::PROTOCOL_VERSION,
        problem: refusal.map(|refusal| refusal.problem),
        copied: refusal.is_none_or(|refusal| refusal.copied),
    })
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

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ThumbnailResponse {
    protocol_version: u16,
    /// Base64 PNG produced by the restricted helper, or `None`.
    png_base64: Option<String>,
    /// Why there is no preview: "unsupportedFormat", "tooLarge",
    /// "unavailableOnPlatform" or "failed".
    reason: Option<&'static str>,
}

fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        for (i, shift) in [18u32, 12, 6, 0].into_iter().enumerate() {
            if i <= chunk.len() {
                out.push(TABLE[((n >> shift) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// A preview for an image item, decoded only in the restricted helper.
#[tauri::command]
async fn item_thumbnail(
    window: tauri::WebviewWindow,
    history: State<'_, Arc<HistoryService>>,
    request: ItemRequest,
) -> Result<ThumbnailResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    if !valid_item_id(&request.id) {
        return Err("invalid item");
    }
    let respond = |png_base64, reason| ThumbnailResponse {
        protocol_version: status::PROTOCOL_VERSION,
        png_base64,
        reason,
    };
    if !decoder::previews_supported() {
        return Ok(respond(None, Some("unavailableOnPlatform")));
    }
    let image = match history
        .with_dataset(|dataset| dataset.read(&request.id, "image/png"))
        .ok_or("history unavailable")?
    {
        Ok(bytes) => bytes,
        Err(storage::StorageError::NotFound) => {
            return Ok(respond(None, Some("unsupportedFormat")));
        }
        Err(_) => return Err("item could not be read"),
    };
    let result = tauri::async_runtime::spawn_blocking(move || decoder::request_thumbnail(&image))
        .await
        .map_err(|_| "preview failed")?;
    Ok(match result {
        Ok(png) => respond(Some(base64(&png)), None),
        Err(decoder::ThumbnailError::TooLarge) => respond(None, Some("tooLarge")),
        Err(decoder::ThumbnailError::Unsupported) => respond(None, Some("unsupportedFormat")),
        Err(decoder::ThumbnailError::RestrictionUnavailable) => {
            respond(None, Some("unavailableOnPlatform"))
        }
        Err(_) => respond(None, Some("failed")),
    })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct UpdateItemRequest {
    protocol_version: u16,
    id: String,
    category: Option<String>,
    permanent: Option<bool>,
}

/// Move an item to another category, or keep it as a permanent snippet.
#[tauri::command]
fn update_item(
    window: tauri::WebviewWindow,
    history: State<'_, Arc<HistoryService>>,
    request: UpdateItemRequest,
) -> Result<bool, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    if !valid_item_id(&request.id) {
        return Err("invalid item");
    }
    let category = match request.category.as_deref() {
        None => None,
        Some(name) => Some(Category::from_name(name).ok_or("unknown category")?),
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or_default();
    history
        .with_dataset(|dataset| dataset.update_item(&request.id, category, request.permanent, now))
        .ok_or("history unavailable")?
        .map_err(|_| "item could not be updated")?;
    history.touch();
    Ok(true)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct FileReferencesResponse {
    protocol_version: u16,
    files: Vec<files::FileReference>,
}

/// File references of an item, with availability checked now (local only).
#[tauri::command]
fn item_files(
    window: tauri::WebviewWindow,
    history: State<'_, Arc<HistoryService>>,
    request: ItemRequest,
) -> Result<FileReferencesResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    if !valid_item_id(&request.id) {
        return Err("invalid item");
    }
    let list = match history
        .with_dataset(|dataset| dataset.read(&request.id, "text/uri-list"))
        .ok_or("history unavailable")?
    {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(storage::StorageError::NotFound) => String::new(),
        Err(_) => return Err("item could not be read"),
    };
    Ok(FileReferencesResponse {
        protocol_version: status::PROTOCOL_VERSION,
        files: files::describe(&list),
    })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct EditTextRequest {
    protocol_version: u16,
    id: String,
    revision: u32,
    text: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct EditTextResponse {
    protocol_version: u16,
    /// New revision, or `None` when the item changed meanwhile (conflict).
    revision: Option<u32>,
}

/// Replace an item's text; the original is kept the first time.
#[tauri::command]
fn edit_item_text(
    window: tauri::WebviewWindow,
    history: State<'_, Arc<HistoryService>>,
    request: EditTextRequest,
) -> Result<EditTextResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    if !valid_item_id(&request.id) {
        return Err("invalid item");
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or_default();
    let result = history
        .with_dataset(|dataset| {
            dataset.edit_text(&request.id, request.revision, &request.text, now)
        })
        .ok_or("history unavailable")?;
    let revision = match result {
        Ok(revision) => Some(revision),
        Err(storage::StorageError::Conflict) => None,
        Err(storage::StorageError::InvalidInput) => return Err("this text can't be edited"),
        Err(_) => return Err("item could not be edited"),
    };
    history.touch();
    Ok(EditTextResponse {
        protocol_version: status::PROTOCOL_VERSION,
        revision,
    })
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CollectionsResponse {
    protocol_version: u16,
    collections: Vec<storage::history::Collection>,
    /// Collections containing the requested item, if one was given.
    item_in: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CollectionsRequest {
    protocol_version: u16,
    /// Create a collection with this name.
    create: Option<String>,
    /// Delete this collection (its items stay in history).
    delete: Option<String>,
    /// Report which collections contain this item.
    item: Option<String>,
}

/// List, create or delete collections (#48; palettes for #45).
#[tauri::command]
fn collections(
    window: tauri::WebviewWindow,
    history: State<'_, Arc<HistoryService>>,
    request: CollectionsRequest,
) -> Result<CollectionsResponse, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    for id in [&request.delete, &request.item].into_iter().flatten() {
        if !valid_item_id(id) {
            return Err("invalid id");
        }
    }
    let response = history
        .with_dataset(|dataset| -> Result<CollectionsResponse, &'static str> {
            if let Some(name) = &request.create {
                dataset
                    .create_collection(name, now_ms())
                    .map_err(|_| "a collection needs a new, unique name of up to 60 characters")?;
            }
            if let Some(id) = &request.delete {
                dataset
                    .delete_collection(id)
                    .map_err(|_| "collection could not be deleted")?;
            }
            let item_in = match &request.item {
                Some(id) => dataset
                    .item_collections(id)
                    .map_err(|_| "collections could not be read")?,
                None => Vec::new(),
            };
            Ok(CollectionsResponse {
                protocol_version: status::PROTOCOL_VERSION,
                collections: dataset
                    .collections()
                    .map_err(|_| "collections could not be read")?,
                item_in,
            })
        })
        .ok_or("history unavailable")??;
    if request.create.is_some() || request.delete.is_some() {
        history.touch();
    }
    Ok(response)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CollectionMembershipRequest {
    protocol_version: u16,
    collection: String,
    ids: Vec<String>,
    member: bool,
}

/// Add items to, or remove them from, a collection.
#[tauri::command]
fn set_in_collection(
    window: tauri::WebviewWindow,
    history: State<'_, Arc<HistoryService>>,
    runtime: State<'_, Arc<CaptureRuntime>>,
    request: CollectionMembershipRequest,
) -> Result<usize, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    if !valid_item_id(&request.collection) {
        return Err("invalid collection");
    }
    valid_ids(&request.ids)?;
    let changed = history
        .with_dataset(|dataset| {
            dataset.set_in_collection(&request.collection, &request.ids, request.member, now_ms())
        })
        .ok_or("history unavailable")?
        .map_err(|_| "collection could not be updated")?;
    history.touch();
    runtime.retention_changed();
    Ok(changed)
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
    // Undoable for a short window (see delete_items / undo_delete).
    let ids = [request.id];
    history
        .with_dataset(|dataset| dataset.soft_delete(&ids, now_ms()))
        .ok_or("history unavailable")?
        .map_err(|_| "item could not be deleted")?;
    history.touch();
    Ok(true)
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or_default()
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct BulkRequest {
    protocol_version: u16,
    ids: Vec<String>,
    /// For pin_items: the pinned state to set.
    pinned: Option<bool>,
}

fn valid_ids(ids: &[String]) -> Result<(), &'static str> {
    if ids.is_empty() || ids.len() > storage::history::MAX_BULK {
        return Err("invalid selection");
    }
    if !ids.iter().all(|id| valid_item_id(id)) {
        return Err("invalid item");
    }
    Ok(())
}

/// Delete several items (undoable for a short window). Returns the count.
#[tauri::command]
fn delete_items(
    window: tauri::WebviewWindow,
    history: State<'_, Arc<HistoryService>>,
    request: BulkRequest,
) -> Result<usize, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    valid_ids(&request.ids)?;
    let count = history
        .with_dataset(|dataset| dataset.soft_delete(&request.ids, now_ms()))
        .ok_or("history unavailable")?
        .map_err(|_| "items could not be deleted")?;
    history.touch();
    Ok(count)
}

/// Restore recently deleted items. Returns how many came back.
#[tauri::command]
fn undo_delete(
    window: tauri::WebviewWindow,
    history: State<'_, Arc<HistoryService>>,
    request: BulkRequest,
) -> Result<usize, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    valid_ids(&request.ids)?;
    let count = history
        .with_dataset(|dataset| dataset.undo_delete(&request.ids))
        .ok_or("history unavailable")?
        .map_err(|_| "items could not be restored")?;
    history.touch();
    Ok(count)
}

/// Pin or unpin several items. Returns the count.
#[tauri::command]
fn pin_items(
    window: tauri::WebviewWindow,
    history: State<'_, Arc<HistoryService>>,
    runtime: State<'_, Arc<CaptureRuntime>>,
    request: BulkRequest,
) -> Result<usize, &'static str> {
    status::authorize(window.label(), request.protocol_version)?;
    valid_ids(&request.ids)?;
    let pinned = request.pinned.ok_or("pinned state required")?;
    let count = history
        .with_dataset(|dataset| dataset.set_pinned_many(&request.ids, pinned, now_ms()))
        .ok_or("history unavailable")?
        .map_err(|_| "items could not be updated")?;
    history.touch();
    runtime.retention_changed();
    Ok(count)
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
    let mut next = request.settings;
    // The shortcut changes only through `summon_shortcut`, which registers it.
    next.summon_shortcut = store.snapshot().0.summon_shortcut;
    Ok(store.update(next)?.into())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SummonShortcutRequest {
    protocol_version: u16,
    /// True to change the shortcut to `shortcut` (`None` turns it off).
    change: bool,
    shortcut: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SummonShortcutResponse {
    protocol_version: u16,
    shortcut: Option<String>,
    /// Registered with the OS right now.
    active: bool,
    /// Why the requested change wasn't made, if it wasn't.
    problem: Option<&'static str>,
}

/// Read, set or turn off the global summon shortcut (#56).
#[tauri::command]
fn summon_shortcut(
    window: tauri::WebviewWindow,
    app: AppHandle,
    store: State<'_, SettingsStore>,
    request: SummonShortcutRequest,
) -> Result<SummonShortcutResponse, &'static str> {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;
    status::authorize(window.label(), request.protocol_version)?;
    let shortcuts = app.global_shortcut();
    let current = store.snapshot().0.summon_shortcut;
    let respond = |shortcut: Option<String>, problem| {
        let active = shortcut
            .as_deref()
            .is_some_and(|text| shortcuts.is_registered(text));
        SummonShortcutResponse {
            protocol_version: status::PROTOCOL_VERSION,
            shortcut,
            active,
            problem,
        }
    };
    if !request.change {
        return Ok(respond(current, None));
    }
    let next = match request.shortcut.as_deref().map(shortcut::canonical) {
        None => None,
        Some(Ok(text)) => Some(text),
        Some(Err(error)) => {
            let problem = match error {
                shortcut::ShortcutError::Invalid => "invalid",
                shortcut::ShortcutError::NeedsModifier => "needsModifier",
                shortcut::ShortcutError::Reserved => "reserved",
            };
            return Ok(respond(current, Some(problem)));
        }
    };
    if next == current && next.as_deref().is_none_or(|t| shortcuts.is_registered(t)) {
        return Ok(respond(current, None));
    }
    // Register the new one first so a taken shortcut leaves the old in place.
    if let Some(text) = next.as_deref()
        && shortcuts.register(text).is_err()
    {
        return Ok(respond(current, Some("inUse")));
    }
    if let Some(old) = current.as_deref()
        && Some(old) != next.as_deref()
    {
        let _ = shortcuts.unregister(old);
    }
    let mut settings = store.snapshot().0;
    settings.summon_shortcut = next.clone();
    store.update(settings)?;
    Ok(respond(next, None))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LaunchAtLoginRequest {
    protocol_version: u16,
    /// Set to turn opening at login on or off; omit to read the state.
    enabled: Option<bool>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct LaunchAtLoginResponse {
    protocol_version: u16,
    enabled: bool,
    /// False when the OS refused or the state couldn't be read.
    available: bool,
}

/// Open Atriveo at login, in the background (#67, #68). The OS holds the
/// setting (a per-user LaunchAgent on macOS, the per-user Run key on
/// Windows); no administrator rights are needed.
#[tauri::command]
fn launch_at_login(
    window: tauri::WebviewWindow,
    app: AppHandle,
    request: LaunchAtLoginRequest,
) -> Result<LaunchAtLoginResponse, &'static str> {
    use tauri_plugin_autostart::ManagerExt;
    status::authorize(window.label(), request.protocol_version)?;
    let manager = app.autolaunch();
    let changed = match request.enabled {
        Some(true) => manager.enable().is_ok(),
        Some(false) => manager.disable().is_ok(),
        None => true,
    };
    let state = manager.is_enabled();
    Ok(LaunchAtLoginResponse {
        protocol_version: status::PROTOCOL_VERSION,
        enabled: *state.as_ref().unwrap_or(&false),
        available: changed && state.is_ok(),
    })
}

/// Bring the window forward, or hide it if it is already in front.
fn toggle_main(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let in_front = window.is_visible().unwrap_or(false) && window.is_focused().unwrap_or(false);
    if in_front && app.try_state::<BackgroundAvailable>().is_some_and(|s| s.0) {
        let _ = window.hide();
    } else {
        show_main(app);
    }
}

/// Argument the login item passes, so Atriveo starts in the background.
const AUTOSTART_ARG: &str = "--autostart";

/// Whether closing the window can safely hide it: there must be a way back.
struct BackgroundAvailable(bool);

fn show_main(app: &AppHandle) {
    // A paste hides the whole app on macOS, not just its window.
    #[cfg(target_os = "macos")]
    let _ = app.show();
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
        // macOS uses the builder's default, a per-user LaunchAgent (not the
        // AppleScript mode, which would trigger an Automation prompt).
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .args([AUTOSTART_ARG])
                .build(),
        )
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        toggle_main(app);
                    }
                })
                .build(),
        )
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
            // Before the window shows, so the app in front now is remembered.
            paste::platform::track();
            app.manage(paste::PasteGate::default());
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

            let settings = app.state::<SettingsStore>().snapshot().0;
            // Re-register the saved summon shortcut. If another app took it
            // meanwhile, Settings shows it as inactive.
            if let Some(text) = settings.summon_shortcut.as_deref() {
                use tauri_plugin_global_shortcut::GlobalShortcutExt;
                let _ = app.global_shortcut().register(text);
            }

            // Started by the login item: stay in the background if possible.
            let background =
                app.state::<BackgroundAvailable>().0 && settings.keep_running_in_background;
            if !(background && std::env::args().any(|arg| arg == AUTOSTART_ARG)) {
                show_main(app.handle());
            }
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
            paste_target,
            paste_item,
            retention,
            set_pinned,
            item_thumbnail,
            update_item,
            item_files,
            edit_item_text,
            delete_items,
            undo_delete,
            pin_items,
            collections,
            set_in_collection,
            summon_shortcut,
            launch_at_login,
            create_backup,
            restore_backup,
            other_history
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
    fn forged_item_ids_and_selections_are_rejected() {
        let good = "0123456789abcdef0123456789abcdef";
        assert!(valid_item_id(good));
        let long = format!("{good}0");
        for forged in [
            "",
            "../../../../etc/passwd",
            "0123456789ABCDEF0123456789ABCDEF",
            &good[..31],
            long.as_str(),
            "0123456789abcdef0123456789abcde/",
            "0123456789abcdef0123456789abcde\0",
            "0123456789abcdef0123456789abcd\u{e9}",
            "0123456789abcdef' OR '1'='1'--",
        ] {
            assert!(!valid_item_id(forged), "{forged:?}");
        }
        assert!(valid_ids(&[good.to_owned()]).is_ok());
        assert!(valid_ids(&[]).is_err());
        let too_many = vec![good.to_owned(); storage::history::MAX_BULK + 1];
        assert!(valid_ids(&too_many).is_err());
        assert!(valid_ids(&[good.to_owned(), "../x".to_owned()]).is_err());
    }

    #[test]
    fn item_requests_cannot_carry_paths_or_extra_operations() {
        for input in [
            r#"{"protocolVersion":1,"id":"0123456789abcdef0123456789abcdef","path":"/x"}"#,
            r#"{"protocolVersion":1,"id":0}"#,
            r#"{"protocolVersion":1}"#,
        ] {
            assert!(
                serde_json::from_str::<ItemRequest>(input).is_err(),
                "{input}"
            );
        }
        for input in [
            r#"{"protocolVersion":1,"ids":[],"pinned":true,"delete":true}"#,
            r#"{"protocolVersion":1,"ids":"0123456789abcdef0123456789abcdef"}"#,
        ] {
            assert!(
                serde_json::from_str::<BulkRequest>(input).is_err(),
                "{input}"
            );
        }
        assert!(
            serde_json::from_str::<ListHistoryRequest>(
                r#"{"protocolVersion":1,"query":"x","sql":"DROP TABLE items"}"#
            )
            .is_err()
        );
    }

    #[test]
    fn backup_requests_reject_paths_and_never_print_the_passphrase() {
        let request: CreateBackupRequest =
            serde_json::from_str(r#"{"protocolVersion":1,"passphrase":"synthetic passphrase"}"#)
                .unwrap();
        assert!(!format!("{request:?}").contains("synthetic"));
        for input in [
            r#"{"protocolVersion":1,"passphrase":"synthetic passphrase","path":"/x"}"#,
            r#"{"protocolVersion":1}"#,
            r#"{"protocolVersion":1,"passphrase":null}"#,
        ] {
            assert!(
                serde_json::from_str::<CreateBackupRequest>(input).is_err(),
                "{input}"
            );
        }
        for input in [
            r#"{"protocolVersion":1,"passphrase":"synthetic passphrase"}"#,
            r#"{"protocolVersion":1,"passphrase":"x","confirmation":"replace-history","file":"/x"}"#,
        ] {
            assert!(
                serde_json::from_str::<RestoreBackupRequest>(input).is_err(),
                "{input}"
            );
        }
    }

    #[test]
    fn backup_responses_are_counts_and_codes_only() {
        let value = serde_json::to_value(BackupResponse::problem(backup_problem(
            &storage::StorageError::Io(std::io::Error::other("/synthetic/path")),
        )))
        .unwrap();
        assert_eq!(value["problem"], "failed");
        assert_eq!(value.as_object().unwrap().len(), 5);
        assert!(!value.to_string().contains("path"));
    }

    #[test]
    fn base64_matches_the_standard_alphabet_and_padding() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64(&[0xFF, 0xEE, 0xDD]), "/+7d");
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
        assert_eq!(value["settings"].as_object().unwrap().len(), 7);
    }
}
