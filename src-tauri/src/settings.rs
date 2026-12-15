//! Versioned, validated workspace preferences stored in the app's local data
//! directory. Preferences never contain clipboard content or file paths.

use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub const SETTINGS_FILE: &str = "settings.json";
pub const MIN_COLUMN_WIDTH: u16 = 200;
pub const MAX_COLUMN_WIDTH: u16 = 800;
pub const MAX_PRESETS: usize = 10;
const SETTINGS_VERSION: u16 = 1;
const MAX_SETTINGS_BYTES: u64 = 64 * 1024;
pub const CATEGORY_IDS: [&str; 7] = [
    "text", "code", "links", "images", "colors", "files", "snippets",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    System,
    Light,
    Dark,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    pub appearance: Appearance,
    pub expanded_categories: Vec<String>,
    pub keep_running_in_background: bool,
    /// Clipboard capture switched on by the user (off until first-run
    /// activation). Older settings files without it read as off.
    #[serde(default)]
    pub capture_enabled: bool,
    /// Custom column widths in pixels by category (#50); missing = automatic.
    #[serde(default)]
    pub column_widths: std::collections::BTreeMap<String, u16>,
    /// Named layouts the user saved (#51), at most [`MAX_PRESETS`].
    #[serde(default)]
    pub layout_presets: Vec<LayoutPreset>,
    /// Global shortcut that brings Atriveo forward (#56), stored in canonical
    /// form. Off (`None`) until the user picks one.
    #[serde(default)]
    pub summon_shortcut: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LayoutPreset {
    pub name: String,
    pub expanded_categories: Vec<String>,
    #[serde(default)]
    pub column_widths: std::collections::BTreeMap<String, u16>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            appearance: Appearance::System,
            expanded_categories: ["text", "code", "links", "images"]
                .map(String::from)
                .to_vec(),
            keep_running_in_background: true,
            capture_enabled: false,
            column_widths: std::collections::BTreeMap::new(),
            layout_presets: Vec::new(),
            summon_shortcut: None,
        }
    }
}

impl Settings {
    /// These settings with the look and layout from a backup. Capture, the
    /// global shortcut and background behavior belong to this device: a
    /// backup must never switch capture on.
    pub fn with_workspace_of(self, saved: Self) -> Self {
        Self {
            appearance: saved.appearance,
            expanded_categories: saved.expanded_categories,
            column_widths: saved.column_widths,
            layout_presets: saved.layout_presets,
            ..self
        }
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        validate_layout(&self.expanded_categories, &self.column_widths)?;
        if let Some(shortcut) = &self.summon_shortcut
            && crate::shortcut::canonical(shortcut).as_deref() != Ok(shortcut.as_str())
        {
            return Err("invalid shortcut");
        }
        if self.layout_presets.len() > MAX_PRESETS {
            return Err("too many layouts");
        }
        for (index, preset) in self.layout_presets.iter().enumerate() {
            let name = preset.name.trim();
            if name.is_empty() || name.chars().count() > 40 || name.chars().any(char::is_control) {
                return Err("invalid layout name");
            }
            if self.layout_presets[..index]
                .iter()
                .any(|other| other.name.trim().eq_ignore_ascii_case(name))
            {
                return Err("duplicate layout name");
            }
            validate_layout(&preset.expanded_categories, &preset.column_widths)?;
        }
        Ok(())
    }
}

fn validate_layout(
    ids: &[String],
    column_widths: &std::collections::BTreeMap<String, u16>,
) -> Result<(), &'static str> {
    if ids.is_empty() || ids.len() > CATEGORY_IDS.len() {
        return Err("invalid category count");
    }
    for (index, id) in ids.iter().enumerate() {
        if !CATEGORY_IDS.contains(&id.as_str()) {
            return Err("unknown category");
        }
        if ids[..index].contains(id) {
            return Err("duplicate category");
        }
    }
    for (category, width) in column_widths {
        if !CATEGORY_IDS.contains(&category.as_str()) {
            return Err("unknown category width");
        }
        if !(MIN_COLUMN_WIDTH..=MAX_COLUMN_WIDTH).contains(width) {
            return Err("column width out of range");
        }
    }
    Ok(())
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SettingsFile {
    version: u16,
    appearance: Appearance,
    expanded_categories: Vec<String>,
    keep_running_in_background: bool,
    #[serde(default)]
    capture_enabled: bool,
    #[serde(default)]
    column_widths: std::collections::BTreeMap<String, u16>,
    #[serde(default)]
    layout_presets: Vec<LayoutPreset>,
    #[serde(default)]
    summon_shortcut: Option<String>,
}

/// Content-free description of where preferences stand. Never includes a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum StorageState {
    /// Preferences were read from, or written to, disk.
    Saved,
    /// No preferences existed; defaults were written on this first run.
    FirstRun,
    /// The saved file was unreadable; it was set aside and defaults restored.
    Recovered,
    /// Preferences cannot be saved; changes last until the app quits.
    Unavailable,
}

pub struct SettingsStore {
    dir: Option<PathBuf>,
    current: Mutex<(Settings, StorageState)>,
}

impl SettingsStore {
    pub fn open(dir: Option<PathBuf>) -> Self {
        let loaded = load(dir.as_deref());
        Self {
            dir,
            current: Mutex::new(loaded),
        }
    }

    pub fn snapshot(&self) -> (Settings, StorageState) {
        self.current
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    pub fn update(&self, next: Settings) -> Result<(Settings, StorageState), &'static str> {
        next.validate()?;
        let mut current = self
            .current
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let state = match (&self.dir, current.1) {
            (Some(dir), state) if state != StorageState::Unavailable => match save(dir, &next) {
                Ok(()) if state == StorageState::Recovered => StorageState::Recovered,
                Ok(()) => StorageState::Saved,
                Err(_) => StorageState::Unavailable,
            },
            _ => StorageState::Unavailable,
        };
        *current = (next, state);
        Ok(current.clone())
    }
}

pub fn load(dir: Option<&Path>) -> (Settings, StorageState) {
    let Some(dir) = dir else {
        return (Settings::default(), StorageState::Unavailable);
    };
    let path = dir.join(SETTINGS_FILE);
    match read_bounded(&path) {
        Ok(bytes) => match parse(&bytes) {
            Some(settings) => (settings, StorageState::Saved),
            None => recover(dir, &path),
        },
        Err(error) if error.kind() == ErrorKind::NotFound => {
            let defaults = Settings::default();
            let state = match save(dir, &defaults) {
                Ok(()) => StorageState::FirstRun,
                Err(_) => StorageState::Unavailable,
            };
            (defaults, state)
        }
        Err(error) if error.kind() == ErrorKind::InvalidData => recover(dir, &path),
        // Unreadable for another reason (permissions, I/O): never overwrite it.
        Err(_) => (Settings::default(), StorageState::Unavailable),
    }
}

fn read_bounded(path: &Path) -> std::io::Result<Vec<u8>> {
    let file = fs::File::open(path)?;
    let mut bytes = Vec::new();
    file.take(MAX_SETTINGS_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_SETTINGS_BYTES {
        return Err(ErrorKind::InvalidData.into());
    }
    Ok(bytes)
}

fn parse(bytes: &[u8]) -> Option<Settings> {
    let file: SettingsFile = serde_json::from_slice(bytes).ok()?;
    if file.version != SETTINGS_VERSION {
        return None;
    }
    let settings = Settings {
        appearance: file.appearance,
        expanded_categories: file.expanded_categories,
        keep_running_in_background: file.keep_running_in_background,
        capture_enabled: file.capture_enabled,
        column_widths: file.column_widths,
        layout_presets: file.layout_presets,
        summon_shortcut: file.summon_shortcut,
    };
    settings.validate().ok()?;
    Some(settings)
}

/// Keep the unreadable file beside the new one instead of deleting it.
fn recover(dir: &Path, path: &Path) -> (Settings, StorageState) {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default();
    let aside = dir.join(format!("settings.unreadable-{stamp}.json"));
    let defaults = Settings::default();
    if fs::rename(path, aside).is_err() {
        return (defaults, StorageState::Unavailable);
    }
    let state = match save(dir, &defaults) {
        Ok(()) => StorageState::Recovered,
        Err(_) => StorageState::Unavailable,
    };
    (defaults, state)
}

/// Write to a temporary file, flush it to disk, then atomically replace.
pub fn save(dir: &Path, settings: &Settings) -> std::io::Result<()> {
    let file = SettingsFile {
        version: SETTINGS_VERSION,
        appearance: settings.appearance,
        expanded_categories: settings.expanded_categories.clone(),
        keep_running_in_background: settings.keep_running_in_background,
        capture_enabled: settings.capture_enabled,
        column_widths: settings.column_widths.clone(),
        layout_presets: settings.layout_presets.clone(),
        summon_shortcut: settings.summon_shortcut.clone(),
    };
    let bytes = serde_json::to_vec_pretty(&file).map_err(std::io::Error::other)?;
    let temporary = dir.join(format!("{SETTINGS_FILE}.tmp"));
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut handle = options.open(&temporary)?;
    handle.write_all(&bytes)?;
    handle.sync_all()?;
    drop(handle);
    fs::rename(&temporary, dir.join(SETTINGS_FILE))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TempDir(PathBuf);
    impl TempDir {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "atriveo-settings-test-{name}-{}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn custom() -> Settings {
        Settings {
            appearance: Appearance::Dark,
            expanded_categories: vec!["colors".into(), "text".into()],
            keep_running_in_background: false,
            capture_enabled: true,
            column_widths: [("text".to_string(), 320u16)].into_iter().collect(),
            layout_presets: Vec::new(),
            summon_shortcut: Some("shift+alt+KeyK".into()),
        }
    }

    #[test]
    fn restored_preferences_never_change_capture_or_device_behavior() {
        let device = Settings::default();
        let saved = custom();
        assert!(saved.capture_enabled && !device.capture_enabled);
        let merged = device.clone().with_workspace_of(saved.clone());
        assert_eq!(merged.appearance, saved.appearance);
        assert_eq!(merged.expanded_categories, saved.expanded_categories);
        assert_eq!(merged.column_widths, saved.column_widths);
        assert!(!merged.capture_enabled);
        assert_eq!(merged.summon_shortcut, None);
        assert_eq!(
            merged.keep_running_in_background,
            device.keep_running_in_background
        );
    }

    #[test]
    fn first_run_writes_defaults_and_later_runs_read_them() {
        let dir = TempDir::new("first-run");
        assert_eq!(
            load(Some(&dir.0)),
            (Settings::default(), StorageState::FirstRun)
        );
        assert_eq!(
            load(Some(&dir.0)),
            (Settings::default(), StorageState::Saved)
        );
    }

    #[test]
    fn saved_preferences_survive_a_restart() {
        let dir = TempDir::new("restart");
        let store = SettingsStore::open(Some(dir.0.clone()));
        assert_eq!(
            store.update(custom()).unwrap(),
            (custom(), StorageState::Saved)
        );
        assert_eq!(load(Some(&dir.0)), (custom(), StorageState::Saved));
        assert!(!dir.0.join("settings.json.tmp").exists());
    }

    #[test]
    fn malformed_files_are_set_aside_not_deleted() {
        for (name, content) in [
            ("garbage", "{not json".to_string()),
            ("wrong-version", r#"{"version":2,"appearance":"dark","expandedCategories":["text"],"keepRunningInBackground":true}"#.to_string()),
            ("unknown-field", r#"{"version":1,"appearance":"dark","expandedCategories":["text"],"keepRunningInBackground":true,"path":"/x"}"#.to_string()),
            ("bad-category", r#"{"version":1,"appearance":"dark","expandedCategories":["vault"],"keepRunningInBackground":true}"#.to_string()),
            ("oversized", " ".repeat(MAX_SETTINGS_BYTES as usize + 1)),
        ] {
            let dir = TempDir::new(name);
            fs::write(dir.0.join(SETTINGS_FILE), &content).unwrap();
            assert_eq!(
                load(Some(&dir.0)),
                (Settings::default(), StorageState::Recovered),
                "{name}"
            );
            let kept: Vec<_> = fs::read_dir(&dir.0)
                .unwrap()
                .filter_map(|entry| entry.ok())
                .filter(|entry| entry.file_name().to_string_lossy().starts_with("settings.unreadable-"))
                .collect();
            assert_eq!(kept.len(), 1, "{name}");
            assert_eq!(fs::read_to_string(kept[0].path()).unwrap(), content, "{name}");
            assert_eq!(load(Some(&dir.0)).1, StorageState::Saved, "{name}");
        }
    }

    #[test]
    fn missing_directory_keeps_preferences_in_memory_only() {
        let store = SettingsStore::open(None);
        assert_eq!(store.snapshot().1, StorageState::Unavailable);
        assert_eq!(
            store.update(custom()).unwrap(),
            (custom(), StorageState::Unavailable)
        );
    }

    #[test]
    fn unwritable_directory_reports_unavailable() {
        let dir = TempDir::new("unwritable");
        let blocked = dir.0.join("not-a-directory");
        fs::write(&blocked, b"").unwrap();
        assert_eq!(load(Some(&blocked)).1, StorageState::Unavailable);
    }

    #[test]
    fn column_widths_are_validated_and_survive_a_restart() {
        let dir = TempDir::new("widths");
        let store = SettingsStore::open(Some(dir.0.clone()));
        let mut next = Settings::default();
        next.column_widths.insert("code".into(), 420);
        store.update(next.clone()).unwrap();
        assert_eq!(load(Some(&dir.0)).0.column_widths.get("code"), Some(&420));
        for (category, width) in [("vault", 300u16), ("code", 120), ("code", 2000)] {
            let mut bad = Settings::default();
            bad.column_widths.insert(category.into(), width);
            assert!(store.update(bad).is_err(), "{category} {width}");
        }
        // Older files without widths still load.
        std::fs::write(
            dir.0.join(SETTINGS_FILE),
            r#"{"version":1,"appearance":"dark","expandedCategories":["text"],"keepRunningInBackground":true}"#,
        )
        .unwrap();
        assert!(load(Some(&dir.0)).0.column_widths.is_empty());
    }

    #[test]
    fn layout_presets_are_validated_and_saved() {
        let dir = TempDir::new("presets");
        let store = SettingsStore::open(Some(dir.0.clone()));
        let preset = |name: &str, ids: &[&str]| LayoutPreset {
            name: name.into(),
            expanded_categories: ids.iter().map(|id| id.to_string()).collect(),
            column_widths: Default::default(),
        };
        let next = Settings {
            layout_presets: vec![
                preset("Writing", &["text", "snippets"]),
                preset("Design", &["colors", "images"]),
            ],
            ..Settings::default()
        };
        store.update(next.clone()).unwrap();
        assert_eq!(load(Some(&dir.0)).0.layout_presets, next.layout_presets);
        for bad in [
            vec![preset("", &["text"])],
            vec![preset("Same", &["text"]), preset("same", &["code"])],
            vec![preset("Bad", &["vault"])],
            vec![preset("Empty", &[])],
            (0..11)
                .map(|n| preset(&format!("P{n}"), &["text"]))
                .collect(),
        ] {
            let settings = Settings {
                layout_presets: bad,
                ..Settings::default()
            };
            assert!(store.update(settings).is_err());
        }
    }

    #[test]
    fn invalid_layouts_are_rejected_before_saving() {
        let store = SettingsStore::open(None);
        for categories in [
            vec![],
            vec!["text".to_string(), "text".to_string()],
            vec!["vault".to_string()],
            vec!["../text".to_string()],
            CATEGORY_IDS
                .iter()
                .chain(["text"].iter())
                .map(|id| id.to_string())
                .collect(),
        ] {
            let next = Settings {
                expanded_categories: categories,
                ..Settings::default()
            };
            assert!(store.update(next).is_err());
        }
        assert_eq!(store.snapshot().0, Settings::default());
    }
}
