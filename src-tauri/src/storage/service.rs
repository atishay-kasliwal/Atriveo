//! App-facing history service: opens the encrypted dataset at launch and
//! exposes a content-free status plus the two user actions that exist before
//! capture: delete all history, and set unreadable history aside.

use super::diagnostics::{Diagnostics, Event};
use super::history::{Dataset, OpenReport};
use super::keystore::KeyStore;
use super::recovery;
use super::{Result, StorageError};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::Mutex;

pub const KEYCHAIN_SERVICE: &str = "com.atriveo.workspace.history";
pub const DATASET_ID: &str = "default";

/// What the UI may know about history storage. Never a path or content.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Health {
    /// Opened an existing encrypted history.
    Ready,
    /// Created a new encrypted history on this launch.
    Created,
    /// History exists but its keys are gone: recovery only.
    KeysMissing,
    /// Wrong key, failed integrity check or damaged file.
    Damaged,
    /// Written by a newer Atriveo; left untouched.
    NewerVersion,
    /// The OS key store refused or is locked.
    KeystoreUnavailable,
    /// No data directory, or another storage failure.
    Unavailable,
}

pub fn health_for(error: &StorageError) -> Health {
    match error {
        StorageError::KeysMissing => Health::KeysMissing,
        StorageError::WrongKeyOrDamaged | StorageError::Damaged => Health::Damaged,
        StorageError::NewerSchema => Health::NewerVersion,
        StorageError::KeyStoreUnavailable => Health::KeystoreUnavailable,
        _ => Health::Unavailable,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub health: Health,
    pub encrypted: bool,
    pub item_count: Option<u64>,
}

enum Slot {
    Open(Dataset, Health),
    Failed(Health),
}

pub struct HistoryService {
    root: Option<PathBuf>,
    keystore: Option<KeyStore>,
    slot: Mutex<Slot>,
    /// Bumped whenever history changes, so the UI can refresh cheaply.
    revision: std::sync::atomic::AtomicU64,
    pub diagnostics: Diagnostics,
}

impl HistoryService {
    pub fn open(root: Option<PathBuf>, keychain_service: &str) -> Self {
        let keystore = root
            .as_ref()
            .map(|dir| KeyStore::new(keychain_service, DATASET_ID, dir.clone()));
        let service = Self {
            root,
            keystore,
            slot: Mutex::new(Slot::Failed(Health::Unavailable)),
            revision: std::sync::atomic::AtomicU64::new(0),
            diagnostics: Diagnostics::default(),
        };
        let slot = service.try_open();
        *service.lock() = slot;
        service
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Slot> {
        self.slot
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn try_open(&self) -> Slot {
        let (Some(root), Some(keystore)) = (&self.root, &self.keystore) else {
            return Slot::Failed(Health::Unavailable);
        };
        match Dataset::open_or_create(root, keystore) {
            Ok((dataset, report)) => {
                self.record_open(&report);
                let health = if report.created {
                    Health::Created
                } else {
                    Health::Ready
                };
                Slot::Open(dataset, health)
            }
            Err(error) => {
                self.diagnostics.record_error(&error);
                Slot::Failed(health_for(&error))
            }
        }
    }

    fn record_open(&self, report: &OpenReport) {
        self.diagnostics.record(if report.created {
            Event::DatasetCreated
        } else {
            Event::DatasetOpened
        });
        if report.orphan_files_removed > 0 {
            self.diagnostics.record_count(
                Event::OrphanFilesRemoved,
                report.orphan_files_removed as u64,
            );
        }
        if report.items_with_missing_files > 0 {
            self.diagnostics.record_count(
                Event::MissingAttachments,
                report.items_with_missing_files as u64,
            );
        }
    }

    /// Run `action` with the open dataset, if history is open.
    pub fn with_dataset<R>(&self, action: impl FnOnce(&Dataset) -> R) -> Option<R> {
        match &*self.lock() {
            Slot::Open(dataset, _) => Some(action(dataset)),
            Slot::Failed(_) => None,
        }
    }

    pub fn revision(&self) -> u64 {
        self.revision.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn touch(&self) {
        self.revision
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn status(&self) -> Status {
        match &*self.lock() {
            Slot::Open(dataset, health) => Status {
                health: *health,
                encrypted: true,
                item_count: dataset.count().ok(),
            },
            Slot::Failed(health) => Status {
                health: *health,
                encrypted: true,
                item_count: None,
            },
        }
    }

    /// Privacy purge of an open history. Refused when history is not open,
    /// so a damaged dataset is never "cleaned" by accident.
    pub fn delete_all(&self) -> Result<Status> {
        {
            let slot = self.lock();
            let Slot::Open(dataset, _) = &*slot else {
                return Err(StorageError::InvalidInput);
            };
            if let Err(error) = dataset.purge_all() {
                self.diagnostics.record_error(&error);
                return Err(error);
            }
        }
        self.diagnostics.record(Event::PurgeCompleted);
        self.touch();
        Ok(self.status())
    }

    /// For unreadable history only: move it to a recovery folder (nothing is
    /// deleted) and start a new history.
    pub fn set_aside_and_restart(&self) -> Result<Status> {
        let root = self.root.clone().ok_or(StorageError::InvalidInput)?;
        {
            let mut slot = self.lock();
            match &*slot {
                Slot::Failed(Health::KeysMissing | Health::Damaged) => {}
                _ => return Err(StorageError::InvalidInput),
            }
            recovery::set_aside(&root)?;
            self.diagnostics.record(Event::HistorySetAside);
            *slot = self.try_open();
        }
        self.touch();
        Ok(self.status())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_map_to_content_free_health_states() {
        assert_eq!(health_for(&StorageError::KeysMissing), Health::KeysMissing);
        assert_eq!(
            health_for(&StorageError::WrongKeyOrDamaged),
            Health::Damaged
        );
        assert_eq!(health_for(&StorageError::Damaged), Health::Damaged);
        assert_eq!(health_for(&StorageError::NewerSchema), Health::NewerVersion);
        assert_eq!(
            health_for(&StorageError::KeyStoreUnavailable),
            Health::KeystoreUnavailable
        );
        assert_eq!(
            health_for(&StorageError::Io(std::io::Error::other("x"))),
            Health::Unavailable
        );
    }

    #[test]
    fn without_a_data_directory_history_is_unavailable_and_actions_are_refused() {
        let service = HistoryService::open(None, "com.atriveo.workspace.test");
        assert_eq!(
            service.status(),
            Status {
                health: Health::Unavailable,
                encrypted: true,
                item_count: None
            }
        );
        assert!(service.delete_all().is_err());
        assert!(service.set_aside_and_restart().is_err());
    }

    #[test]
    fn status_serializes_without_paths_or_content() {
        let value = serde_json::to_value(Status {
            health: Health::KeysMissing,
            encrypted: true,
            item_count: None,
        })
        .unwrap();
        assert_eq!(value["health"], "keysMissing");
        assert_eq!(value.as_object().unwrap().len(), 3);
    }

    /// Uses the real OS key store with a throwaway service name (CI only).
    #[test]
    fn full_lifecycle_with_the_os_key_store() {
        if std::env::var("ATRIVEO_KEYSTORE_TESTS").as_deref() != Ok("1") {
            eprintln!("skipped: set ATRIVEO_KEYSTORE_TESTS=1 to use the OS key store");
            return;
        }
        use crate::storage::history::{Category, NewItem, NewRepresentation};
        let root = std::env::temp_dir().join(format!("atriveo-service-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let name = format!("com.atriveo.workspace.test.{}", std::process::id());

        let service = HistoryService::open(Some(root.clone()), &name);
        assert_eq!(service.status().health, Health::Created);
        if let Slot::Open(dataset, _) = &*service.lock() {
            dataset
                .insert(NewItem {
                    category: Category::Text,
                    representations: vec![NewRepresentation {
                        format: "text/plain",
                        data: b"synthetic",
                    }],
                    search_text: Some("synthetic"),
                    now: 1,
                })
                .unwrap();
        }
        assert_eq!(service.status().item_count, Some(1));
        drop(service);

        let service = HistoryService::open(Some(root.clone()), &name);
        assert_eq!(service.status().health, Health::Ready);
        assert_eq!(service.delete_all().unwrap().item_count, Some(0));
        drop(service);

        // Keys removed but history present: recovery only, never a new empty
        // history over the old one; set aside, then a fresh history starts.
        let keystore = KeyStore::new(&name, DATASET_ID, root.clone());
        keystore.delete().unwrap();
        let service = HistoryService::open(Some(root.clone()), &name);
        assert_eq!(service.status().health, Health::KeysMissing);
        assert!(service.delete_all().is_err());
        assert_eq!(
            service.set_aside_and_restart().unwrap().health,
            Health::Created
        );
        assert!(std::fs::read_dir(&root).unwrap().any(|entry| {
            entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with("recovery-")
        }));
        drop(service);
        keystore.delete().unwrap();
        let _ = std::fs::remove_dir_all(&root);
    }
}
