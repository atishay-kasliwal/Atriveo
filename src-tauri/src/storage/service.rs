//! App-facing history service: opens the encrypted dataset at launch and
//! exposes a content-free status plus the maintenance actions: delete all
//! history, set unreadable history aside, back up and restore (#59).

use super::active::{self, Active};
use super::backup::{self, BackupReport, Cost, RestoreReport};
use super::blobstore;
use super::diagnostics::{Diagnostics, Event};
use super::history::{DATABASE_FILE, Dataset, OpenReport};
use super::keys::KeyBundle;
use super::keystore::KeyStore;
use super::recovery;
use super::{Result, StorageError};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

pub const KEYCHAIN_SERVICE: &str = "com.atriveo.workspace.history";
pub const DATASET_ID: &str = active::DEFAULT;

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
    /// The history from before the last restore is still on this device.
    pub other_history: bool,
}

/// Outcome of a restore for the UI: counts and flags only.
#[derive(Debug)]
pub struct Restored {
    pub report: RestoreReport,
    /// A limit was lifted so restored items aren't removed straight away.
    pub limits_lifted: bool,
}

enum Slot {
    Open(Dataset, Health),
    Failed(Health),
}

struct State {
    slot: Slot,
    /// `None` when the record of the active history can't be read.
    active: Option<Active>,
}

pub struct HistoryService {
    /// The app's data directory, which holds every history.
    root: Option<PathBuf>,
    key_service: String,
    state: Mutex<State>,
    /// A backup, restore or switch is running.
    transfer: AtomicBool,
    /// Bumped whenever history changes, so the UI can refresh cheaply.
    revision: std::sync::atomic::AtomicU64,
    pub diagnostics: Diagnostics,
}

/// Held while a backup, restore or switch runs, so only one can.
struct Transfer<'a>(&'a AtomicBool);

impl Drop for Transfer<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

impl HistoryService {
    pub fn open(root: Option<PathBuf>, keychain_service: &str) -> Self {
        let service = Self {
            root,
            key_service: keychain_service.to_owned(),
            state: Mutex::new(State {
                slot: Slot::Failed(Health::Unavailable),
                active: None,
            }),
            transfer: AtomicBool::new(false),
            revision: std::sync::atomic::AtomicU64::new(0),
            diagnostics: Diagnostics::default(),
        };
        let state = service.load_state();
        *service.lock() = state;
        service
    }

    fn load_state(&self) -> State {
        let Some(root) = &self.root else {
            return State {
                slot: Slot::Failed(Health::Unavailable),
                active: None,
            };
        };
        match active::load(root) {
            Ok(active) => {
                // Finish removals and clear interrupted restores. Anything
                // that can't be removed now is tried again next time.
                if let Err(error) = active::remove_unnamed(root, &active, |id| self.keystore(id)) {
                    self.diagnostics.record_error(&error);
                }
                State {
                    slot: self.try_open(&active.active),
                    active: Some(active),
                }
            }
            Err(error) => {
                self.diagnostics.record_error(&error);
                State {
                    slot: Slot::Failed(health_for(&error)),
                    active: None,
                }
            }
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn keystore(&self, id: &str) -> KeyStore {
        KeyStore::new(&self.key_service, id, self.root.clone().unwrap_or_default())
    }

    fn begin_transfer(&self) -> Result<Transfer<'_>> {
        if self.transfer.swap(true, Ordering::SeqCst) {
            Err(StorageError::Busy)
        } else {
            Ok(Transfer(&self.transfer))
        }
    }

    fn try_open(&self, id: &str) -> Slot {
        let Some(root) = &self.root else {
            return Slot::Failed(Health::Unavailable);
        };
        // Only the first history is ever created here. A restored one that
        // has vanished is reported, not replaced with an empty one.
        let folder = active::folder(root, id);
        if id != active::DEFAULT && !folder.join(DATABASE_FILE).exists() {
            return Slot::Failed(Health::Damaged);
        }
        match Dataset::open_or_create(&folder, &self.keystore(id)) {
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
        match &self.lock().slot {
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
        let state = self.lock();
        let (health, item_count) = match &state.slot {
            Slot::Open(dataset, health) => (*health, dataset.count().ok()),
            Slot::Failed(health) => (*health, None),
        };
        Status {
            health,
            encrypted: true,
            item_count,
            other_history: state
                .active
                .as_ref()
                .is_some_and(|active| active.other.is_some()),
        }
    }

    /// Privacy purge of an open history. Refused when history is not open,
    /// so a damaged dataset is never "cleaned" by accident. A history kept
    /// from before a restore is deleted too.
    pub fn delete_all(&self) -> Result<Status> {
        {
            let mut state = self.lock();
            let Slot::Open(dataset, _) = &state.slot else {
                return Err(StorageError::InvalidInput);
            };
            let purged = dataset
                .purge_all()
                .and_then(|()| self.forget_other(&mut state));
            if let Err(error) = purged {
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
        let _transfer = self.begin_transfer()?;
        {
            let mut state = self.lock();
            match &state.slot {
                Slot::Failed(Health::KeysMissing | Health::Damaged) => {}
                _ => return Err(StorageError::InvalidInput),
            }
            match state.active.clone() {
                Some(active) if active.active != active::DEFAULT => {
                    // Keep the unreadable restored history as a recovery
                    // folder. If it has vanished there is nothing to move.
                    let folder = active::folder(&root, &active.active);
                    if folder.exists() {
                        recovery::set_aside_folder(&root, &folder, &active.active)?;
                    }
                    // Continue with the other history if there is one, or
                    // start the first one again.
                    let next = Active::new(
                        active.other.unwrap_or_else(|| active::DEFAULT.to_owned()),
                        None,
                    );
                    active::store(&root, &next)?;
                    state.active = Some(next);
                }
                Some(_) => {
                    recovery::set_aside(&root)?;
                }
                None => {
                    recovery::set_aside_everything(&root)?;
                    state.active = Some(Active::default());
                }
            }
            self.diagnostics.record(Event::HistorySetAside);
            let id = state
                .active
                .as_ref()
                .map_or(active::DEFAULT, |active| active.active.as_str())
                .to_owned();
            state.slot = self.try_open(&id);
        }
        self.touch();
        Ok(self.status())
    }

    /// Write a passphrase-protected backup of the open history. Capture and
    /// browsing continue while it is written.
    pub fn back_up(
        &self,
        destination: &Path,
        passphrase: &str,
        preferences: Option<serde_json::Value>,
        now: i64,
    ) -> Result<BackupReport> {
        self.back_up_with(destination, passphrase, preferences, now, Cost::DEFAULT)
    }

    fn back_up_with(
        &self,
        destination: &Path,
        passphrase: &str,
        preferences: Option<serde_json::Value>,
        now: i64,
        cost: Cost,
    ) -> Result<BackupReport> {
        let _transfer = self.begin_transfer()?;
        let result = self
            .with_dataset(Dataset::snapshot)
            .ok_or(StorageError::InvalidInput)?
            .and_then(|snapshot| {
                backup::write(&snapshot, destination, passphrase, preferences, now, cost)
            });
        match &result {
            Ok(report) => self
                .diagnostics
                .record_count(Event::BackupCompleted, report.items),
            Err(error) => self.diagnostics.record_error(error),
        }
        result
    }

    /// Replace the history in use with the one in a backup. The current
    /// history is untouched until the restored one has been built, checked
    /// and opened, and is then kept so the user can switch back.
    pub fn restore(&self, source: &Path, passphrase: &str, now: i64) -> Result<Restored> {
        let _transfer = self.begin_transfer()?;
        let root = self.root.clone().ok_or(StorageError::InvalidInput)?;
        let current = {
            let state = self.lock();
            match (&state.slot, &state.active) {
                (
                    Slot::Open(..) | Slot::Failed(Health::KeysMissing | Health::Damaged),
                    Some(active),
                ) => active.clone(),
                _ => return Err(StorageError::InvalidInput),
            }
        };
        // Once the record exists, an interrupted restore is recognisable as
        // unnamed and is removed at the next launch.
        active::store(&root, &current)?;
        let id = blobstore::new_id()?;
        let result = self.restore_as(&id, &root, current, source, passphrase, now);
        if let Err(error) = &result {
            self.diagnostics.record_error(error);
            let _ = self.keystore(&id).delete();
            let _ = std::fs::remove_dir_all(active::folder(&root, &id));
        }
        self.touch();
        result
    }

    fn restore_as(
        &self,
        id: &str,
        root: &Path,
        current: Active,
        source: &Path,
        passphrase: &str,
        now: i64,
    ) -> Result<Restored> {
        let folder = active::folder(root, id);
        blobstore::private_dir(&folder)?;
        let report = {
            let keys = KeyBundle::generate()?;
            let report = backup::read_into(source, passphrase, &folder, &keys, now)?;
            self.keystore(id).create(&keys)?;
            report
        };
        // Open it the way every later launch will, with the stored keys.
        let (restored, _) = Dataset::open_with(&folder, &self.keystore(id).load()?, false)?;
        let limits_lifted = restored.lift_exceeded_limits(now)?;

        {
            let mut state = self.lock();
            if let Slot::Open(dataset, _) = &state.slot {
                carry_over(dataset, &restored)?;
            }
            let next = Active::new(id.to_owned(), Some(current.active));
            active::store(root, &next)?;
            // Committed: from here on the restored history is the active one.
            state.slot = Slot::Open(restored, Health::Ready);
            state.active = Some(next);
        }
        // Only one earlier history is kept. If this fails, the next launch
        // removes it.
        if let Some(older) = current.other
            && let Err(error) = active::remove(root, &older, &self.keystore(&older))
        {
            self.diagnostics.record_error(&error);
        }
        self.diagnostics
            .record_count(Event::RestoreCompleted, report.items);
        Ok(Restored {
            report,
            limits_lifted,
        })
    }

    /// Swap the history in use with the one kept from before a restore.
    pub fn switch_history(&self) -> Result<Status> {
        let _transfer = self.begin_transfer()?;
        let root = self.root.clone().ok_or(StorageError::InvalidInput)?;
        {
            let mut state = self.lock();
            let active = state.active.clone().ok_or(StorageError::InvalidInput)?;
            let other = active.other.ok_or(StorageError::NotFound)?;
            let slot = match self.try_open(&other) {
                slot @ Slot::Open(..) => slot,
                // Stay with the history that works.
                Slot::Failed(_) => return Err(StorageError::Damaged),
            };
            if let (Slot::Open(next, _), Slot::Open(dataset, _)) = (&slot, &state.slot) {
                carry_over(dataset, next)?;
            }
            let next = Active::new(other, Some(active.active));
            active::store(&root, &next)?;
            state.slot = slot;
            state.active = Some(next);
        }
        self.diagnostics.record(Event::HistorySwitched);
        self.touch();
        Ok(self.status())
    }

    /// Permanently delete the history kept from before a restore.
    pub fn remove_other_history(&self) -> Result<Status> {
        let _transfer = self.begin_transfer()?;
        self.forget_other(&mut self.lock())?;
        self.diagnostics.record(Event::OtherHistoryRemoved);
        Ok(self.status())
    }

    fn forget_other(&self, state: &mut State) -> Result<()> {
        let (Some(root), Some(active)) = (&self.root, &mut state.active) else {
            return Err(StorageError::InvalidInput);
        };
        let Some(other) = active.other.clone() else {
            return Ok(());
        };
        let next = Active::new(active.active.clone(), None);
        active::store(root, &next)?;
        *active = next;
        active::remove(root, &other, &self.keystore(&other))
    }
}

/// What must outlive a change of history: apps excluded from capture stay
/// excluded, and work started against the old history can't publish.
fn carry_over(from: &Dataset, to: &Dataset) -> Result<()> {
    for app in from.exclusions()? {
        to.set_excluded(&app, true)?;
    }
    to.continue_generation(from.generation());
    Ok(())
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
                item_count: None,
                other_history: false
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
            other_history: false,
        })
        .unwrap();
        assert_eq!(value["health"], "keysMissing");
        assert_eq!(value.as_object().unwrap().len(), 4);
    }

    use crate::storage::history::{Category, NewItem, NewRepresentation, Retention};

    const PASSPHRASE: &str = "synthetic passphrase 1";
    const NOW: i64 = 1_800_000_000_000;

    struct Fixture {
        root: PathBuf,
        service: String,
    }

    impl Fixture {
        fn new(name: &str) -> Self {
            let root =
                std::env::temp_dir().join(format!("atriveo-restore-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(root.join("data")).unwrap();
            Self {
                root,
                service: format!("memory:{name}"),
            }
        }
        fn data(&self) -> PathBuf {
            self.root.join("data")
        }
        fn file(&self) -> PathBuf {
            self.root.join("synthetic.atriveobackup")
        }
        fn launch(&self) -> HistoryService {
            HistoryService::open(Some(self.data()), &self.service)
        }
        fn back_up(&self, service: &HistoryService) -> BackupReport {
            service
                .back_up_with(&self.file(), PASSPHRASE, None, NOW, backup::FAST)
                .unwrap()
        }
        fn has_key(&self, id: &str) -> bool {
            KeyStore::new(&self.service, id, self.data()).load().is_ok()
        }
        fn restored_folders(&self) -> Vec<String> {
            std::fs::read_dir(self.data())
                .unwrap()
                .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                .filter_map(|name| active::generation_id(&name).map(str::to_owned))
                .collect()
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    fn add(service: &HistoryService, body: &str, now: i64) {
        service
            .with_dataset(|dataset| {
                dataset
                    .insert(NewItem {
                        category: Category::Text,
                        representations: vec![NewRepresentation {
                            format: "text/plain",
                            data: body.as_bytes(),
                        }],
                        search_text: Some(body),
                        now,
                    })
                    .unwrap()
            })
            .unwrap();
    }

    fn bodies(service: &HistoryService) -> Vec<String> {
        service
            .with_dataset(|dataset| dataset.list(None, None, 100).unwrap())
            .unwrap()
            .into_iter()
            .filter_map(|item| item.preview)
            .collect()
    }

    #[test]
    fn restore_switch_back_and_remove_survive_relaunches() {
        let fixture = Fixture::new("flow");
        let service = fixture.launch();
        add(&service, "in the backup", NOW - 1);
        assert_eq!(fixture.back_up(&service).items, 1);
        add(&service, "after the backup", NOW);
        service
            .with_dataset(|d| d.set_excluded("com.example.later", true))
            .unwrap()
            .unwrap();
        let before = service.with_dataset(|d| d.generation()).unwrap();
        let revision = service.revision();

        let restored = service.restore(&fixture.file(), PASSPHRASE, NOW).unwrap();
        assert_eq!(restored.report.items, 1);
        assert!(!restored.limits_lifted);
        assert_eq!(bodies(&service), ["in the backup"]);
        assert!(service.revision() > revision, "the UI refreshes");
        assert!(service.with_dataset(|d| d.generation()).unwrap() > before);
        assert_eq!(
            service.with_dataset(|d| d.exclusions()).unwrap().unwrap(),
            ["com.example.later"],
            "exclusions on this device are kept"
        );
        assert!(service.status().other_history);
        drop(service);

        let service = fixture.launch();
        assert_eq!(service.status().health, Health::Ready);
        assert_eq!(bodies(&service), ["in the backup"]);
        add(&service, "after the restore", NOW + 1);

        // Switching swaps the two; nothing is lost in either direction.
        assert!(service.switch_history().unwrap().other_history);
        assert_eq!(bodies(&service), ["after the backup", "in the backup"]);
        drop(service);
        let service = fixture.launch();
        assert_eq!(bodies(&service), ["after the backup", "in the backup"]);
        service.switch_history().unwrap();
        assert_eq!(bodies(&service), ["after the restore", "in the backup"]);

        // Removing the other one deletes its files and its key.
        assert!(fixture.has_key(DATASET_ID));
        assert!(!service.remove_other_history().unwrap().other_history);
        assert!(!fixture.has_key(DATASET_ID));
        assert!(!fixture.data().join("history.db").exists());
        assert!(service.switch_history().is_err());
        drop(service);
        let service = fixture.launch();
        assert_eq!(bodies(&service), ["after the restore", "in the backup"]);
        assert_eq!(fixture.restored_folders().len(), 1);
    }

    #[test]
    fn a_second_restore_keeps_only_the_latest_earlier_history() {
        let fixture = Fixture::new("second");
        let service = fixture.launch();
        add(&service, "original", NOW);
        fixture.back_up(&service);
        service.restore(&fixture.file(), PASSPHRASE, NOW).unwrap();
        add(&service, "added to the first restore", NOW + 1);
        service.restore(&fixture.file(), PASSPHRASE, NOW).unwrap();
        assert_eq!(bodies(&service), ["original"]);
        assert!(!fixture.has_key(DATASET_ID));
        assert_eq!(fixture.restored_folders().len(), 2);
        service.switch_history().unwrap();
        assert_eq!(bodies(&service), ["added to the first restore", "original"]);
    }

    #[test]
    fn a_failed_restore_changes_nothing() {
        let fixture = Fixture::new("failed");
        let service = fixture.launch();
        add(&service, "kept", NOW);
        fixture.back_up(&service);
        assert!(matches!(
            service.restore(&fixture.file(), "not the passphrase", NOW),
            Err(StorageError::WrongPassphrase)
        ));
        let mut bytes = std::fs::read(fixture.file()).unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        std::fs::write(fixture.file(), &bytes).unwrap();
        assert!(service.restore(&fixture.file(), PASSPHRASE, NOW).is_err());
        assert!(
            service
                .restore(&fixture.root.join("missing"), PASSPHRASE, NOW)
                .is_err()
        );
        assert_eq!(bodies(&service), ["kept"]);
        assert!(!service.status().other_history);
        assert!(fixture.restored_folders().is_empty());
        drop(service);
        assert_eq!(bodies(&fixture.launch()), ["kept"]);
    }

    #[test]
    fn a_crash_before_the_switch_keeps_the_old_history_and_is_cleaned_up() {
        let fixture = Fixture::new("crash");
        let service = fixture.launch();
        add(&service, "kept", NOW);
        fixture.back_up(&service);
        // Everything a restore does except the final switch.
        active::store(&fixture.data(), &Active::default()).unwrap();
        let id = blobstore::new_id().unwrap();
        let folder = active::folder(&fixture.data(), &id);
        std::fs::create_dir(&folder).unwrap();
        let keys = KeyBundle::generate().unwrap();
        backup::read_into(&fixture.file(), PASSPHRASE, &folder, &keys, NOW).unwrap();
        service.keystore(&id).create(&keys).unwrap();
        drop(service);

        let service = fixture.launch();
        assert_eq!(bodies(&service), ["kept"]);
        assert!(!service.status().other_history);
        assert!(!folder.exists());
        assert!(!fixture.has_key(&id));
        assert!(fixture.has_key(DATASET_ID));
    }

    #[test]
    fn a_lost_or_damaged_record_is_reported_and_can_be_set_aside() {
        let fixture = Fixture::new("record");
        let service = fixture.launch();
        add(&service, "original", NOW);
        fixture.back_up(&service);
        service.restore(&fixture.file(), PASSPHRASE, NOW).unwrap();
        drop(service);
        let pointer = fixture.data().join(active::POINTER_FILE);
        for damage in [None, Some("{")] {
            match damage {
                None => std::fs::remove_file(&pointer).unwrap(),
                Some(text) => std::fs::write(&pointer, text).unwrap(),
            }
            let service = fixture.launch();
            assert_eq!(service.status().health, Health::Damaged);
            assert_eq!(fixture.restored_folders().len(), 1, "nothing was deleted");
            assert!(service.restore(&fixture.file(), PASSPHRASE, NOW).is_err());
        }
        let service = fixture.launch();
        assert_eq!(service.set_aside_and_restart().unwrap().item_count, Some(0));
        assert!(fixture.restored_folders().is_empty());
        let aside = std::fs::read_dir(fixture.data())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| path.to_string_lossy().contains("recovery-"))
            .unwrap();
        assert!(aside.join("history.db").exists());
        assert_eq!(
            std::fs::read_dir(&aside)
                .unwrap()
                .filter(|entry| active::generation_id(
                    &entry.as_ref().unwrap().file_name().to_string_lossy()
                )
                .is_some())
                .count(),
            1
        );
    }

    #[test]
    fn a_damaged_restored_history_can_be_set_aside_for_the_earlier_one() {
        let fixture = Fixture::new("damaged");
        let service = fixture.launch();
        add(&service, "original", NOW);
        fixture.back_up(&service);
        service.restore(&fixture.file(), PASSPHRASE, NOW).unwrap();
        drop(service);
        let id = fixture.restored_folders().remove(0);
        let database = active::folder(&fixture.data(), &id).join(DATABASE_FILE);
        let mut bytes = std::fs::read(&database).unwrap();
        bytes.iter_mut().take(64).for_each(|byte| *byte ^= 0xFF);
        std::fs::write(&database, &bytes).unwrap();

        let service = fixture.launch();
        assert_eq!(service.status().health, Health::Damaged);
        let status = service.set_aside_and_restart().unwrap();
        assert_eq!(status.health, Health::Ready);
        assert!(!status.other_history);
        assert_eq!(bodies(&service), ["original"]);
        assert!(fixture.has_key(&id), "its key is kept with it");
    }

    #[test]
    fn unreadable_history_can_be_replaced_by_a_backup() {
        let fixture = Fixture::new("new-device");
        let service = fixture.launch();
        add(&service, "in the backup", NOW);
        fixture.back_up(&service);
        drop(service);
        KeyStore::new(&fixture.service, DATASET_ID, fixture.data())
            .delete()
            .unwrap();
        let service = fixture.launch();
        assert_eq!(service.status().health, Health::KeysMissing);
        assert!(
            service
                .back_up_with(&fixture.file(), PASSPHRASE, None, NOW, backup::FAST)
                .is_err()
        );
        service.restore(&fixture.file(), PASSPHRASE, NOW).unwrap();
        assert_eq!(bodies(&service), ["in the backup"]);
        // The unreadable one can't be switched to; the working one stays.
        assert!(service.switch_history().is_err());
        assert_eq!(bodies(&service), ["in the backup"]);
    }

    #[test]
    fn deleting_all_history_includes_the_one_kept_from_before_a_restore() {
        let fixture = Fixture::new("delete-all");
        let service = fixture.launch();
        add(&service, "original", NOW);
        fixture.back_up(&service);
        service.restore(&fixture.file(), PASSPHRASE, NOW).unwrap();
        let status = service.delete_all().unwrap();
        assert_eq!(status.item_count, Some(0));
        assert!(!status.other_history);
        assert!(!fixture.has_key(DATASET_ID));
        assert!(!fixture.data().join("history.db").exists());
        assert!(fixture.file().exists(), "backups are the user's own files");
    }

    #[test]
    fn restoring_a_backup_older_than_the_limits_keeps_its_items() {
        let fixture = Fixture::new("old");
        let service = fixture.launch();
        add(&service, "from long ago", NOW - 400 * 86_400_000);
        fixture.back_up(&service);
        let restored = service.restore(&fixture.file(), PASSPHRASE, NOW).unwrap();
        assert!(restored.limits_lifted);
        service
            .with_dataset(|dataset| {
                assert_eq!(dataset.enforce_retention(NOW).unwrap().removed, 0);
                assert_eq!(
                    dataset.retention().unwrap(),
                    Retention {
                        max_days: 0,
                        ..Retention::default()
                    }
                );
            })
            .unwrap();
    }

    #[test]
    fn only_one_backup_or_restore_runs_at_a_time() {
        let fixture = Fixture::new("busy");
        let service = fixture.launch();
        let running = service.begin_transfer().unwrap();
        assert!(matches!(
            service.back_up_with(&fixture.file(), PASSPHRASE, None, NOW, backup::FAST),
            Err(StorageError::Busy)
        ));
        assert!(matches!(
            service.restore(&fixture.file(), PASSPHRASE, NOW),
            Err(StorageError::Busy)
        ));
        drop(running);
        fixture.back_up(&service);
    }

    /// Uses the real OS key store with a throwaway service name (CI only).
    #[test]
    fn full_lifecycle_with_the_os_key_store() {
        if std::env::var("ATRIVEO_KEYSTORE_TESTS").as_deref() != Ok("1") {
            eprintln!("skipped: set ATRIVEO_KEYSTORE_TESTS=1 to use the OS key store");
            return;
        }
        let root = std::env::temp_dir().join(format!("atriveo-service-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let name = format!("com.atriveo.workspace.test.{}", std::process::id());

        let service = HistoryService::open(Some(root.clone()), &name);
        assert_eq!(service.status().health, Health::Created);
        if let Slot::Open(dataset, _) = &service.lock().slot {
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

        // Back up, restore and switch with real OS-protected keys.
        let file = std::env::temp_dir().join(format!(
            "atriveo-service-{}.atriveobackup",
            std::process::id()
        ));
        service
            .back_up(&file, PASSPHRASE, None, NOW)
            .expect("backup at the real cost");
        service.restore(&file, PASSPHRASE, NOW).unwrap();
        std::fs::remove_file(&file).unwrap();
        assert_eq!(service.status().item_count, Some(1));
        service.switch_history().unwrap();
        assert!(!service.remove_other_history().unwrap().other_history);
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
