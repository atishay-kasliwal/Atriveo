//! Privacy-safe diagnostics (#62).
//!
//! Diagnostics can only contain fixed event codes from this file, counts and
//! timestamps. There is no way to record a string from user data: no
//! clipboard content, URLs, file names, search queries, paths or keys. The
//! log lives in memory, holds at most [`CAPACITY`] events and is never sent
//! anywhere. A user can choose to export it, for example for a bug report.

use super::StorageError;
use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub const CAPACITY: usize = 200;

/// Every possible diagnostic event. Adding a variant is the only way to add
/// a code, which keeps the allowlist reviewable in one place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    DatasetCreated,
    DatasetOpened,
    OrphanFilesRemoved,
    MissingAttachments,
    MigrationCompleted,
    PurgeCompleted,
    DatasetDestroyed,
    HistorySetAside,
    BackupCompleted,
    RestoreCompleted,
    HistorySwitched,
    OtherHistoryRemoved,
    WriteSuperseded,
    WrongKeyOrDamaged,
    KeysMissing,
    KeyStoreUnavailable,
    IntegrityCheckFailed,
    NewerSchema,
    AttachmentAuthenticationFailed,
    StorageIoFailed,
    OtherStorageError,
}

impl Event {
    pub fn code(self) -> &'static str {
        match self {
            Self::DatasetCreated => "storage.dataset.created",
            Self::DatasetOpened => "storage.dataset.opened",
            Self::OrphanFilesRemoved => "storage.reconcile.orphans_removed",
            Self::MissingAttachments => "storage.reconcile.missing_attachments",
            Self::MigrationCompleted => "storage.schema.migrated",
            Self::PurgeCompleted => "storage.purge.completed",
            Self::DatasetDestroyed => "storage.dataset.destroyed",
            Self::HistorySetAside => "storage.recovery.set_aside",
            Self::BackupCompleted => "storage.backup.completed",
            Self::RestoreCompleted => "storage.restore.completed",
            Self::HistorySwitched => "storage.active.switched",
            Self::OtherHistoryRemoved => "storage.active.other_removed",
            Self::WriteSuperseded => "storage.write.superseded",
            Self::WrongKeyOrDamaged => "storage.error.wrong_key_or_damaged",
            Self::KeysMissing => "storage.error.keys_missing",
            Self::KeyStoreUnavailable => "storage.error.keystore_unavailable",
            Self::IntegrityCheckFailed => "storage.error.integrity",
            Self::NewerSchema => "storage.error.newer_schema",
            Self::AttachmentAuthenticationFailed => "storage.error.attachment_auth",
            Self::StorageIoFailed => "storage.error.io",
            Self::OtherStorageError => "storage.error.other",
        }
    }
}

impl From<&StorageError> for Event {
    /// Maps an error to its code only. The error's own data (such as an
    /// underlying SQLite message) is deliberately discarded.
    fn from(error: &StorageError) -> Self {
        match error {
            StorageError::WrongKeyOrDamaged => Self::WrongKeyOrDamaged,
            StorageError::KeysMissing => Self::KeysMissing,
            StorageError::KeyStoreUnavailable => Self::KeyStoreUnavailable,
            StorageError::Damaged => Self::IntegrityCheckFailed,
            StorageError::NewerSchema => Self::NewerSchema,
            StorageError::Authentication => Self::AttachmentAuthenticationFailed,
            StorageError::Io(_) => Self::StorageIoFailed,
            StorageError::Superseded => Self::WriteSuperseded,
            _ => Self::OtherStorageError,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Entry {
    unix_seconds: u64,
    event: Event,
    count: Option<u64>,
}

#[derive(Default)]
pub struct Diagnostics {
    entries: Mutex<VecDeque<Entry>>,
}

impl Diagnostics {
    pub fn record(&self, event: Event) {
        self.push(event, None);
    }

    pub fn record_count(&self, event: Event, count: u64) {
        self.push(event, Some(count));
    }

    pub fn record_error(&self, error: &StorageError) {
        self.push(Event::from(error), None);
    }

    fn push(&self, event: Event, count: Option<u64>) {
        let unix_seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs())
            .unwrap_or_default();
        let mut entries = self
            .entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if entries.len() == CAPACITY {
            entries.pop_front();
        }
        entries.push_back(Entry {
            unix_seconds,
            event,
            count,
        });
    }

    pub fn len(&self) -> usize {
        self.entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn clear(&self) {
        self.entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clear();
    }

    /// JSON for a user-initiated export: app version, OS and the events.
    pub fn export(&self) -> String {
        let entries = self
            .entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let events: Vec<serde_json::Value> = entries
            .iter()
            .map(|entry| {
                serde_json::json!({
                    "t": entry.unix_seconds,
                    "code": entry.event.code(),
                    "count": entry.count,
                })
            })
            .collect();
        serde_json::json!({
            "format": 1,
            "app": env!("CARGO_PKG_VERSION"),
            "os": std::env::consts::OS,
            "events": events,
        })
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Event; 17] = [
        Event::DatasetCreated,
        Event::DatasetOpened,
        Event::OrphanFilesRemoved,
        Event::MissingAttachments,
        Event::MigrationCompleted,
        Event::PurgeCompleted,
        Event::DatasetDestroyed,
        Event::HistorySetAside,
        Event::WriteSuperseded,
        Event::WrongKeyOrDamaged,
        Event::KeysMissing,
        Event::KeyStoreUnavailable,
        Event::IntegrityCheckFailed,
        Event::NewerSchema,
        Event::AttachmentAuthenticationFailed,
        Event::StorageIoFailed,
        Event::OtherStorageError,
    ];

    #[test]
    fn codes_are_unique_lowercase_identifiers() {
        let mut seen = std::collections::HashSet::new();
        for event in ALL {
            let code = event.code();
            assert!(seen.insert(code), "duplicate {code}");
            assert!(code.starts_with("storage."));
            assert!(
                code.bytes()
                    .all(|b| b.is_ascii_lowercase() || b == b'.' || b == b'_')
            );
        }
    }

    #[test]
    fn error_details_never_reach_the_export() {
        let marker = "ATRIVEO-SYNTHETIC-DIAGNOSTIC-MARKER /Users/someone/secret.txt https://example.org/q?token=abc";
        let diagnostics = Diagnostics::default();
        let errors = [
            StorageError::Io(std::io::Error::other(marker)),
            StorageError::Database(rusqlite::Error::InvalidParameterName(marker.into())),
            StorageError::Database(rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(1),
                Some(marker.into()),
            )),
            StorageError::WrongKeyOrDamaged,
        ];
        for error in &errors {
            diagnostics.record_error(error);
        }
        diagnostics.record_count(Event::OrphanFilesRemoved, 3);
        let export = diagnostics.export();
        assert!(!export.contains("ATRIVEO-SYNTHETIC"));
        assert!(!export.contains("/Users/"));
        assert!(!export.contains("example.org"));
        assert!(export.contains("storage.error.io"));
        assert!(export.contains("storage.error.wrong_key_or_damaged"));
        assert!(export.contains("\"count\":3"));
        let parsed: serde_json::Value = serde_json::from_str(&export).unwrap();
        for event in parsed["events"].as_array().unwrap() {
            let mut keys: Vec<_> = event.as_object().unwrap().keys().cloned().collect();
            keys.sort();
            assert_eq!(keys, vec!["code", "count", "t"]);
            let code = event["code"].as_str().unwrap();
            assert!(ALL.iter().any(|known| known.code() == code));
        }
    }

    #[test]
    fn the_log_is_bounded_and_clearable() {
        let diagnostics = Diagnostics::default();
        for _ in 0..CAPACITY + 50 {
            diagnostics.record(Event::DatasetOpened);
        }
        assert_eq!(diagnostics.len(), CAPACITY);
        diagnostics.clear();
        assert!(diagnostics.is_empty());
        assert!(diagnostics.export().contains("\"events\":[]"));
    }
}
