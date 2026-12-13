//! Turns clipboard changes into stored history items (#36).
//!
//! - A change is detected by the platform's change counter. Contents are
//!   only read after a change, and only while capture is on.
//! - A snapshot is accepted only if the counter is unchanged after reading
//!   (stable); otherwise it is retried up to three times, then dropped.
//! - Atriveo's own writes are ignored by their exact counter value, never by
//!   a time window that could swallow another app's copy.
//! - The privacy policy runs before persistence. The privacy generation is
//!   captured when the change is seen, so a purge, pause or lock that happens
//!   meanwhile prevents the item from ever being stored.
//! - The same content copied again does not create a duplicate; it moves the
//!   existing item to the top.

use super::policy::{self, CapturePolicy, Decision, SkipReason};
use super::{Clipboard, ClipboardError, Snapshot};
use crate::storage::StorageError;
use crate::storage::history::{Dataset, NewItem, NewRepresentation};
use std::collections::{BTreeMap, VecDeque};
use zeroize::Zeroizing;

/// Most items a private session keeps (oldest are dropped).
pub const PRIVATE_LIMIT: usize = 50;
const PRIVATE_TEXT_LIMIT: usize = 256 * 1024;

/// A copy made during a private session. Lives only in memory; its text is
/// wiped when the item is dropped.
pub struct PrivateItem {
    pub id: String,
    pub category: crate::storage::history::Category,
    pub text: Option<Zeroizing<String>>,
    pub formats: Vec<String>,
    pub at: i64,
}

const STABLE_READ_ATTEMPTS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Off,
    On,
    Paused,
    Denied,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    NoChange,
    /// Kept in the private session (memory only), never stored.
    KeptPrivately(String),
    Stored(String),
    Refreshed(String),
    Skipped(SkipReason),
    OwnWrite,
    Unstable,
    Busy,
    Denied,
    Superseded,
    Failed,
}

/// Content-free counters for the status view and diagnostics.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Counters {
    pub stored: u64,
    pub skipped: BTreeMap<&'static str, u64>,
    pub unstable: u64,
    pub failed: u64,
}

pub struct Coordinator<C: Clipboard> {
    clipboard: C,
    state: State,
    policy: CapturePolicy,
    last_sequence: Option<u64>,
    own_writes: Vec<u64>,
    pub counters: Counters,
    /// Distinct recent source apps, newest first, in memory only, so the
    /// user can pick one to exclude. Never persisted or logged.
    pub recent_sources: Vec<String>,
    /// `Some` while a private session is active.
    private: Option<VecDeque<PrivateItem>>,
}

impl<C: Clipboard> Coordinator<C> {
    pub fn new(clipboard: C, policy: CapturePolicy) -> Self {
        Self {
            clipboard,
            state: State::Off,
            policy,
            last_sequence: None,
            own_writes: Vec::new(),
            counters: Counters::default(),
            recent_sources: Vec::new(),
            private: None,
        }
    }

    pub fn state(&self) -> State {
        self.state
    }

    /// Turn capture on. Whatever is already on the clipboard is *not*
    /// captured; only changes after this point are.
    pub fn start(&mut self) -> State {
        match self.clipboard.sequence() {
            Ok(sequence) => {
                self.last_sequence = Some(sequence);
                self.state = State::On;
            }
            Err(ClipboardError::Denied) => self.state = State::Denied,
            Err(_) => {
                self.last_sequence = None;
                self.state = State::On;
            }
        }
        self.state
    }

    pub fn stop(&mut self) {
        self.state = State::Off;
    }

    /// Pause keeps the change counter moving so resuming does not capture
    /// what was copied while paused.
    pub fn pause(&mut self) {
        if self.state == State::On {
            self.state = State::Paused;
        }
    }

    pub fn resume(&mut self) {
        if self.state == State::Paused {
            if let Ok(sequence) = self.clipboard.sequence() {
                self.last_sequence = Some(sequence);
            }
            self.state = State::On;
        }
    }

    /// Start or end a private session. Ending it drops (and wipes) every
    /// private item; nothing from the session is ever persisted.
    pub fn set_private(&mut self, on: bool) {
        match (on, self.private.is_some()) {
            (true, false) => self.private = Some(VecDeque::new()),
            (false, true) => self.private = None,
            _ => {}
        }
    }

    pub fn is_private(&self) -> bool {
        self.private.is_some()
    }

    pub fn private_items(&self) -> impl Iterator<Item = &PrivateItem> {
        self.private.iter().flatten()
    }

    pub fn set_policy(&mut self, policy: CapturePolicy) {
        self.policy = policy;
    }

    /// Write text for the user (for example "copy again") without
    /// re-capturing it.
    pub fn write_text(&mut self, text: &str) -> Result<(), ClipboardError> {
        let sequence = self.clipboard.write_text(text)?;
        self.own_writes.push(sequence);
        if self.own_writes.len() > 8 {
            self.own_writes.remove(0);
        }
        Ok(())
    }

    /// Check for one change and handle it. `now` is Unix milliseconds.
    pub fn poll(&mut self, dataset: &Dataset, now: i64) -> Outcome {
        if self.state != State::On {
            return Outcome::NoChange;
        }
        let sequence = match self.clipboard.sequence() {
            Ok(sequence) => sequence,
            Err(ClipboardError::Denied) => {
                self.state = State::Denied;
                return Outcome::Denied;
            }
            Err(_) => return Outcome::Busy,
        };
        if Some(sequence) == self.last_sequence {
            return Outcome::NoChange;
        }
        // Generation at the moment the change was observed.
        let generation = dataset.generation();
        if let Some(position) = self.own_writes.iter().position(|own| *own == sequence) {
            self.own_writes.remove(position);
            self.last_sequence = Some(sequence);
            return Outcome::OwnWrite;
        }

        let snapshot = match self.read_stable(sequence) {
            Ok(Some(snapshot)) => snapshot,
            Ok(None) => {
                self.counters.unstable += 1;
                return Outcome::Unstable;
            }
            Err(ClipboardError::Denied) => {
                self.state = State::Denied;
                return Outcome::Denied;
            }
            Err(_) => return Outcome::Busy,
        };
        self.last_sequence = Some(snapshot.sequence);
        if let Some(app) = &snapshot.source_app {
            self.recent_sources.retain(|known| known != app);
            self.recent_sources.insert(0, app.clone());
            self.recent_sources.truncate(8);
        }

        let outcome = if self.private.is_some() {
            self.keep_privately(&snapshot, now)
        } else {
            self.store(dataset, &snapshot, generation, now)
        };
        match &outcome {
            Outcome::Stored(_) | Outcome::Refreshed(_) => self.counters.stored += 1,
            Outcome::Skipped(reason) => {
                *self.counters.skipped.entry(reason.code()).or_default() += 1;
            }
            Outcome::Failed => self.counters.failed += 1,
            _ => {}
        }
        // `snapshot` (clipboard bytes) is dropped here; nothing else kept it.
        outcome
    }

    fn read_stable(&mut self, mut sequence: u64) -> Result<Option<Snapshot>, ClipboardError> {
        for _ in 0..STABLE_READ_ATTEMPTS {
            let mut snapshot = self.clipboard.read()?;
            let after = self.clipboard.sequence()?;
            if after == sequence {
                snapshot.sequence = sequence;
                return Ok(Some(snapshot));
            }
            // Changed while reading: never combine two clipboard generations.
            sequence = after;
        }
        self.last_sequence = Some(sequence);
        Ok(None)
    }

    fn keep_privately(&mut self, snapshot: &Snapshot, now: i64) -> Outcome {
        let category = match policy::evaluate(snapshot, &self.policy) {
            Decision::Store { category, .. } => category,
            Decision::Skip(reason) => return Outcome::Skipped(reason),
        };
        let Ok(id) = crate::storage::blobstore::new_id() else {
            return Outcome::Failed;
        };
        let text = snapshot
            .representations
            .iter()
            .find(|r| r.format == "text/plain" || r.format == "text/uri-list")
            .map(|r| {
                let end = r.data.len().min(PRIVATE_TEXT_LIMIT);
                Zeroizing::new(String::from_utf8_lossy(&r.data[..end]).into_owned())
            });
        let formats = snapshot
            .representations
            .iter()
            .filter(|r| policy::SUPPORTED_FORMATS.contains(&r.format.as_str()))
            .map(|r| r.format.clone())
            .collect();
        let Some(items) = self.private.as_mut() else {
            return Outcome::Failed;
        };
        items.push_front(PrivateItem {
            id: id.clone(),
            category,
            text,
            formats,
            at: now,
        });
        items.truncate(PRIVATE_LIMIT);
        Outcome::KeptPrivately(id)
    }

    fn store(&self, dataset: &Dataset, snapshot: &Snapshot, generation: u64, now: i64) -> Outcome {
        let (category, search_text) = match policy::evaluate(snapshot, &self.policy) {
            Decision::Store {
                category,
                search_text,
            } => (category, search_text),
            Decision::Skip(reason) => return Outcome::Skipped(reason),
        };
        let representations: Vec<NewRepresentation<'_>> = snapshot
            .representations
            .iter()
            .filter(|r| policy::SUPPORTED_FORMATS.contains(&r.format.as_str()))
            .map(|r| NewRepresentation {
                format: &r.format,
                data: &r.data,
            })
            .collect();
        match dataset.insert_or_refresh(
            NewItem {
                category,
                representations,
                search_text: search_text.as_deref(),
                now,
            },
            generation,
        ) {
            Ok((id, true)) => Outcome::Stored(id),
            Ok((id, false)) => Outcome::Refreshed(id),
            Err(StorageError::Superseded) => Outcome::Superseded,
            Err(_) => Outcome::Failed,
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::super::{Representation, Signals};
    use super::*;
    use crate::storage::keys::KeyBundle;
    use std::collections::VecDeque;
    use std::path::PathBuf;

    /// Scriptable in-memory clipboard. `changes_during_read` simulates
    /// another app copying while we read.
    #[derive(Default)]
    pub struct FakeClipboard {
        pub sequence: u64,
        pub contents: Vec<Representation>,
        pub signals: Signals,
        pub source_app: Option<String>,
        pub changes_during_read: VecDeque<u32>,
        pub denied: bool,
        pub reads: u32,
    }

    impl FakeClipboard {
        pub fn copy(&mut self, text: &str) {
            self.sequence += 1;
            self.signals = Signals::default();
            self.contents = vec![Representation {
                format: "text/plain".into(),
                data: text.as_bytes().to_vec(),
            }];
        }
    }

    impl Clipboard for FakeClipboard {
        fn sequence(&mut self) -> Result<u64, ClipboardError> {
            if self.denied {
                return Err(ClipboardError::Denied);
            }
            Ok(self.sequence)
        }
        fn read(&mut self) -> Result<Snapshot, ClipboardError> {
            if self.denied {
                return Err(ClipboardError::Denied);
            }
            self.reads += 1;
            if let Some(n) = self.changes_during_read.pop_front() {
                self.sequence += u64::from(n);
            }
            Ok(Snapshot {
                sequence: self.sequence,
                representations: self.contents.clone(),
                signals: self.signals,
                source_app: self.source_app.clone(),
            })
        }
        fn write_text(&mut self, text: &str) -> Result<u64, ClipboardError> {
            self.copy(text);
            Ok(self.sequence)
        }
    }

    struct Fixture {
        root: PathBuf,
        dataset: Dataset,
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }
    fn fixture(name: &str) -> Fixture {
        let root =
            std::env::temp_dir().join(format!("atriveo-capture-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let keys = KeyBundle::generate().unwrap();
        let (dataset, _) = Dataset::open_with(&root, &keys, true).unwrap();
        Fixture { root, dataset }
    }

    fn policy() -> CapturePolicy {
        CapturePolicy {
            paused: false,
            excluded_apps: vec!["com.example.vault".into()],
            screen_secrets: true,
        }
    }

    #[test]
    fn captures_only_changes_after_capture_is_turned_on() {
        let f = fixture("start");
        let mut clipboard = FakeClipboard::default();
        clipboard.copy("copied before Atriveo was on");
        let mut c = Coordinator::new(clipboard, policy());
        assert_eq!(
            c.poll(&f.dataset, 1),
            Outcome::NoChange,
            "off reads nothing"
        );
        assert_eq!(c.clipboard.reads, 0);
        c.start();
        assert_eq!(c.poll(&f.dataset, 2), Outcome::NoChange);
        c.clipboard.copy("synthetic note");
        assert!(matches!(c.poll(&f.dataset, 3), Outcome::Stored(_)));
        let items = f.dataset.list(None, None, 10).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].preview.as_deref(), Some("synthetic note"));
    }

    #[test]
    fn privacy_rules_drop_content_before_storage() {
        let f = fixture("privacy");
        let mut c = Coordinator::new(FakeClipboard::default(), policy());
        c.start();
        c.clipboard.copy("concealed synthetic value");
        c.clipboard.signals.concealed = true;
        assert_eq!(
            c.poll(&f.dataset, 1),
            Outcome::Skipped(SkipReason::Concealed)
        );
        c.clipboard.copy("from an excluded app");
        c.clipboard.source_app = Some("com.example.vault".into());
        assert_eq!(
            c.poll(&f.dataset, 2),
            Outcome::Skipped(SkipReason::ExcludedApp)
        );
        c.clipboard.source_app = None;
        c.clipboard
            .copy(&crate::capture::policy::tests::synthetic_secrets()[0]);
        assert_eq!(
            c.poll(&f.dataset, 3),
            Outcome::Skipped(SkipReason::LikelySecret)
        );
        assert_eq!(f.dataset.count().unwrap(), 0);
        assert_eq!(c.counters.skipped.values().sum::<u64>(), 3);
        assert!(!std::fs::read_dir(&f.root).unwrap().any(|entry| {
            std::fs::read(entry.unwrap().path())
                .map(|bytes| bytes.windows(9).any(|w| w == b"concealed"))
                .unwrap_or(false)
        }));
    }

    #[test]
    fn pausing_skips_and_resuming_ignores_what_was_copied_while_paused() {
        let f = fixture("pause");
        let mut c = Coordinator::new(FakeClipboard::default(), policy());
        c.start();
        c.pause();
        c.clipboard.copy("copied while paused");
        assert_eq!(c.poll(&f.dataset, 1), Outcome::NoChange);
        assert_eq!(c.clipboard.reads, 0, "paused reads nothing");
        c.resume();
        assert_eq!(c.poll(&f.dataset, 2), Outcome::NoChange);
        c.clipboard.copy("after resume");
        assert!(matches!(c.poll(&f.dataset, 3), Outcome::Stored(_)));
        assert_eq!(f.dataset.count().unwrap(), 1);
    }

    #[test]
    fn unstable_snapshots_are_retried_then_dropped_never_mixed() {
        let f = fixture("unstable");
        let mut c = Coordinator::new(FakeClipboard::default(), policy());
        c.start();
        c.clipboard.copy("first");
        c.clipboard.changes_during_read = VecDeque::from([1]);
        // One change during read, then stable on retry.
        assert!(matches!(c.poll(&f.dataset, 1), Outcome::Stored(_)));
        c.clipboard.copy("busy producer");
        c.clipboard.changes_during_read = VecDeque::from([1, 1, 1]);
        assert_eq!(c.poll(&f.dataset, 2), Outcome::Unstable);
        assert_eq!(c.counters.unstable, 1);
        assert_eq!(f.dataset.count().unwrap(), 1);
    }

    #[test]
    fn atriveos_own_writes_are_not_captured_but_other_copies_are() {
        let f = fixture("self");
        let mut c = Coordinator::new(FakeClipboard::default(), policy());
        c.start();
        c.write_text("copied back by the user from Atriveo")
            .unwrap();
        assert_eq!(c.poll(&f.dataset, 1), Outcome::OwnWrite);
        c.clipboard.copy("another app copied right after");
        assert!(matches!(c.poll(&f.dataset, 2), Outcome::Stored(_)));
        assert_eq!(f.dataset.count().unwrap(), 1);
    }

    #[test]
    fn copying_the_same_content_again_refreshes_instead_of_duplicating() {
        let f = fixture("dedupe");
        let mut c = Coordinator::new(FakeClipboard::default(), policy());
        c.start();
        c.clipboard.copy("same words");
        let Outcome::Stored(first) = c.poll(&f.dataset, 1) else {
            panic!()
        };
        c.clipboard.copy("different words");
        c.poll(&f.dataset, 2);
        c.clipboard.copy("same words");
        assert_eq!(c.poll(&f.dataset, 3), Outcome::Refreshed(first.clone()));
        let items = f.dataset.list(None, None, 10).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].id, first, "moved to the top");
    }

    #[test]
    fn a_purge_during_capture_prevents_storage() {
        let f = fixture("purge");
        let mut c = Coordinator::new(FakeClipboard::default(), policy());
        c.start();
        c.clipboard.copy("in flight");
        let sequence = c.clipboard.sequence;
        let generation = f.dataset.generation();
        f.dataset.purge_all().unwrap();
        let snapshot = c.clipboard.read().unwrap();
        assert_eq!(snapshot.sequence, sequence);
        assert_eq!(
            c.store(&f.dataset, &snapshot, generation, 5),
            Outcome::Superseded
        );
        assert_eq!(f.dataset.count().unwrap(), 0);
    }

    #[test]
    fn a_private_session_keeps_copies_in_memory_only_and_forgets_them() {
        let f = fixture("private");
        let mut c = Coordinator::new(FakeClipboard::default(), policy());
        c.start();
        c.clipboard.copy("saved normally");
        assert!(matches!(c.poll(&f.dataset, 1), Outcome::Stored(_)));
        c.set_private(true);
        c.clipboard.copy("ATRIVEO-SYNTHETIC-PRIVATE-MARKER");
        assert!(matches!(c.poll(&f.dataset, 2), Outcome::KeptPrivately(_)));
        // Privacy rules still apply inside a private session.
        c.clipboard
            .copy(&crate::capture::policy::tests::synthetic_secrets()[0]);
        assert_eq!(
            c.poll(&f.dataset, 3),
            Outcome::Skipped(SkipReason::LikelySecret)
        );
        assert_eq!(c.private_items().count(), 1);
        assert_eq!(
            f.dataset.count().unwrap(),
            1,
            "nothing from the session was stored"
        );
        let on_disk = std::fs::read_dir(&f.root).unwrap().any(|entry| {
            std::fs::read(entry.unwrap().path())
                .map(|bytes| bytes.windows(16).any(|w| w == b"ATRIVEO-SYNTHETI"))
                .unwrap_or(false)
        });
        assert!(!on_disk);
        for n in 0..PRIVATE_LIMIT + 5 {
            c.clipboard.copy(&format!("private {n}"));
            c.poll(&f.dataset, 10 + n as i64);
        }
        assert_eq!(c.private_items().count(), PRIVATE_LIMIT, "bounded");
        c.set_private(false);
        assert_eq!(
            c.private_items().count(),
            0,
            "ending the session forgets everything"
        );
        c.clipboard.copy("after the session");
        assert!(matches!(c.poll(&f.dataset, 100), Outcome::Stored(_)));
        assert_eq!(f.dataset.count().unwrap(), 2);
    }

    /// Every file under `root`, including attachment subdirectories.
    fn all_files(root: &std::path::Path) -> Vec<PathBuf> {
        let mut found = Vec::new();
        let mut pending = vec![root.to_path_buf()];
        while let Some(dir) = pending.pop() {
            for entry in std::fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    pending.push(path);
                } else {
                    found.push(path);
                }
            }
        }
        found
    }

    /// T01/T06: copy distinct synthetic markers down every path (stored,
    /// stored as an attachment, concealed, transient, excluded, secret,
    /// private) and prove none of them appear in any file on disk.
    #[test]
    fn no_synthetic_marker_reaches_any_file_in_plain_text() {
        let f = fixture("marker-scan");
        let mut c = Coordinator::new(FakeClipboard::default(), policy());
        c.start();
        let stored = "ATRIVEO-SYNTHETIC-STORED-1";
        c.clipboard.copy(stored);
        let Outcome::Stored(stored_id) = c.poll(&f.dataset, 1) else {
            panic!("ordinary text is stored");
        };
        let attachment = "ATRIVEO-SYNTHETIC-ATTACHED-2";
        let limit = crate::storage::history::INLINE_LIMIT;
        let large = attachment.repeat(limit / 20);
        c.clipboard.copy(&large);
        let Outcome::Stored(large_id) = c.poll(&f.dataset, 2) else {
            panic!("large text is stored as an attachment");
        };
        let concealed = "ATRIVEO-SYNTHETIC-CONCEALED-3";
        c.clipboard.copy(concealed);
        c.clipboard.signals.concealed = true;
        assert!(matches!(c.poll(&f.dataset, 3), Outcome::Skipped(_)));
        let transient = "ATRIVEO-SYNTHETIC-TRANSIENT-4";
        c.clipboard.copy(transient);
        c.clipboard.signals.transient = true;
        assert!(matches!(c.poll(&f.dataset, 4), Outcome::Skipped(_)));
        let excluded = "ATRIVEO-SYNTHETIC-EXCLUDED-5";
        c.clipboard.copy(excluded);
        c.clipboard.source_app = Some("com.example.vault".into());
        assert!(matches!(c.poll(&f.dataset, 5), Outcome::Skipped(_)));
        c.clipboard.source_app = None;
        let secrets = crate::capture::policy::tests::synthetic_secrets();
        let secret = secrets[0].as_str();
        c.clipboard.copy(secret);
        assert!(matches!(c.poll(&f.dataset, 6), Outcome::Skipped(_)));
        c.set_private(true);
        let private = "ATRIVEO-SYNTHETIC-PRIVATE-6";
        c.clipboard.copy(private);
        assert!(matches!(c.poll(&f.dataset, 7), Outcome::KeptPrivately(_)));
        c.set_private(false);

        // Control: the stored items really are on disk, readable with the key.
        assert_eq!(
            f.dataset.read(&stored_id, "text/plain").unwrap(),
            stored.as_bytes()
        );
        assert_eq!(
            f.dataset.read(&large_id, "text/plain").unwrap(),
            large.as_bytes()
        );
        assert_eq!(f.dataset.count().unwrap(), 2);

        let files = all_files(&f.root);
        assert!(files.len() >= 2, "database and attachment files exist");
        for path in files {
            let bytes = std::fs::read(&path).unwrap();
            for marker in [
                stored,
                attachment,
                concealed,
                transient,
                excluded,
                private,
                secret,
            ] {
                assert!(
                    !bytes.windows(marker.len()).any(|w| w == marker.as_bytes()),
                    "a synthetic marker appeared in plain text on disk"
                );
            }
        }
    }

    #[test]
    fn denied_access_stops_capture_without_retry_loops() {
        let f = fixture("denied");
        let mut c = Coordinator::new(FakeClipboard::default(), policy());
        c.start();
        c.clipboard.denied = true;
        assert_eq!(c.poll(&f.dataset, 1), Outcome::Denied);
        assert_eq!(c.state(), State::Denied);
        assert_eq!(c.poll(&f.dataset, 2), Outcome::NoChange);
        let mut denied_from_start = Coordinator::new(
            FakeClipboard {
                denied: true,
                ..Default::default()
            },
            policy(),
        );
        assert_eq!(denied_from_start.start(), State::Denied);
    }
}
