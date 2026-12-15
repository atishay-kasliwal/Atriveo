//! Background capture thread for the running app (#36).
//!
//! The thread owns the platform clipboard and the coordinator. The UI only
//! sets the desired state (on/off, paused) and reads a content-free status.
//! Polling backs off from 250 ms after recent activity to 1 s when idle.

use super::Clipboard;
use super::coordinator::{Coordinator, Outcome, State};
use super::policy::CapturePolicy;
use crate::storage::service::HistoryService;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const FAST: Duration = Duration::from_millis(250);
const IDLE: Duration = Duration::from_secs(1);

/// What the UI may know about capture: a state and counts, never content.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CaptureState {
    Off,
    On,
    Paused,
    /// The OS refused clipboard access (macOS "always deny", or "ask").
    PermissionNeeded,
    /// Encrypted history is not open, so nothing can be stored.
    HistoryUnavailable,
    /// Pinned items alone fill the retention limit; saving is paused until
    /// the user makes room (pinned items are never deleted automatically).
    StorageFull,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureStatus {
    pub state: CaptureState,
    pub stored: u64,
    pub skipped: u64,
    /// Changes whenever history changes; the UI refetches when it does.
    pub history_revision: u64,
    /// A private session is active: copies stay in memory, never stored.
    pub private: bool,
    pub private_count: u64,
}

/// A private-session item for display (memory only).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrivateView {
    pub id: String,
    pub category: &'static str,
    pub preview: Option<String>,
    pub formats: Vec<String>,
    pub updated_at: i64,
}

enum Request {
    Copy(String, Sender<Option<u64>>),
    PrivateItems(Sender<Vec<PrivateView>>),
    PrivateText(String, Sender<Option<String>>),
}

pub struct CaptureRuntime {
    enabled: AtomicBool,
    paused: AtomicBool,
    /// Set when exclusions change; the thread reloads them from history.
    policy_dirty: AtomicBool,
    private: AtomicBool,
    /// Ask the thread to apply retention now (limits changed, items unpinned).
    retention_dirty: AtomicBool,
    recent_sources: Mutex<Vec<String>>,
    status: Mutex<CaptureStatus>,
    requests: Mutex<Sender<Request>>,
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or_default()
}

impl CaptureRuntime {
    /// Start the background thread. Capture begins only if `enabled`.
    pub fn spawn<C: Clipboard + 'static>(
        clipboard: C,
        history: Arc<HistoryService>,
        enabled: bool,
    ) -> Arc<Self> {
        let (sender, receiver) = mpsc::channel();
        let runtime = Arc::new(Self {
            enabled: AtomicBool::new(enabled),
            paused: AtomicBool::new(false),
            policy_dirty: AtomicBool::new(true),
            private: AtomicBool::new(false),
            retention_dirty: AtomicBool::new(true),
            recent_sources: Mutex::new(Vec::new()),
            status: Mutex::new(CaptureStatus {
                state: CaptureState::Off,
                stored: 0,
                skipped: 0,
                history_revision: history.revision(),
                private: false,
                private_count: 0,
            }),
            requests: Mutex::new(sender),
        });
        let worker = Arc::clone(&runtime);
        std::thread::Builder::new()
            .name("atriveo-capture".into())
            .spawn(move || worker.run(clipboard, history, receiver))
            .expect("capture thread");
        runtime
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::SeqCst);
        if !enabled {
            self.paused.store(false, Ordering::SeqCst);
        }
    }

    /// Start or end a private session (never persisted across restarts).
    pub fn set_private(&self, private: bool) {
        self.private.store(private, Ordering::SeqCst);
    }

    fn ask<T>(&self, make: impl FnOnce(Sender<T>) -> Request) -> Option<T> {
        let (reply, answer) = mpsc::channel();
        self.requests
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .send(make(reply))
            .ok()?;
        answer.recv_timeout(Duration::from_secs(2)).ok()
    }

    pub fn private_items(&self) -> Vec<PrivateView> {
        self.ask(Request::PrivateItems).unwrap_or_default()
    }

    pub fn private_text(&self, id: String) -> Option<String> {
        self.ask(|reply| Request::PrivateText(id, reply)).flatten()
    }

    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::SeqCst);
    }

    /// Re-apply retention limits soon (for example after they change).
    pub fn retention_changed(&self) {
        self.retention_dirty.store(true, Ordering::SeqCst);
    }

    /// Reload exclusions before the next capture.
    pub fn exclusions_changed(&self) {
        self.policy_dirty.store(true, Ordering::SeqCst);
    }

    pub fn recent_sources(&self) -> Vec<String> {
        self.recent_sources
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }

    pub fn status(&self) -> CaptureStatus {
        *self.status.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Put text on the clipboard for the user without capturing it again.
    /// Returns the clipboard's change counter afterwards.
    pub fn copy(&self, text: String) -> Option<u64> {
        self.ask(|reply| Request::Copy(text, reply)).flatten()
    }

    fn publish(&self, status: CaptureStatus) {
        *self.status.lock().unwrap_or_else(|p| p.into_inner()) = status;
    }

    fn run<C: Clipboard>(
        &self,
        clipboard: C,
        history: Arc<HistoryService>,
        requests: Receiver<Request>,
    ) {
        let mut coordinator = Coordinator::new(
            clipboard,
            CapturePolicy {
                paused: false,
                excluded_apps: Vec::new(),
                screen_secrets: true,
            },
        );
        let mut interval = IDLE;
        let mut denied_ticks = 0u32;
        let mut storage_full = false;
        let mut last_retention = std::time::Instant::now();
        let mut waiting: Option<Request> = None;
        loop {
            let mut changed = false;
            let due = last_retention.elapsed() >= Duration::from_secs(60);
            if self.retention_dirty.swap(false, Ordering::SeqCst) || due {
                last_retention = std::time::Instant::now();
                if let Some(Ok(report)) =
                    history.with_dataset(|dataset| dataset.enforce_retention(now_ms()))
                {
                    storage_full = report.over_quota;
                    if report.removed > 0 {
                        history.touch();
                        changed = true;
                    }
                }
            }
            while let Some(request) = waiting.take().or_else(|| requests.try_recv().ok()) {
                match request {
                    Request::Copy(text, reply) => {
                        let _ = reply.send(coordinator.write_text(&text).ok());
                    }
                    Request::PrivateItems(reply) => {
                        let items = coordinator
                            .private_items()
                            .map(|item| PrivateView {
                                id: item.id.clone(),
                                category: item.category.as_str(),
                                preview: item.text.as_ref().map(|t| t.chars().take(240).collect()),
                                formats: item.formats.clone(),
                                updated_at: item.at,
                            })
                            .collect();
                        let _ = reply.send(items);
                    }
                    Request::PrivateText(id, reply) => {
                        let text = coordinator
                            .private_items()
                            .find(|item| item.id == id)
                            .and_then(|item| item.text.as_ref().map(|t| t.as_str().to_owned()));
                        let _ = reply.send(text);
                    }
                }
            }
            let private = self.private.load(Ordering::SeqCst);
            if private != coordinator.is_private() {
                if private {
                    // Barrier: nothing that started before can publish.
                    history.with_dataset(|dataset| dataset.advance_generation());
                }
                coordinator.set_private(private);
                changed = true;
            }
            if self.policy_dirty.swap(false, Ordering::SeqCst) {
                let excluded = history
                    .with_dataset(|dataset| dataset.exclusions())
                    .and_then(Result::ok);
                match excluded {
                    Some(excluded_apps) => coordinator.set_policy(CapturePolicy {
                        paused: false,
                        excluded_apps,
                        screen_secrets: true,
                    }),
                    // Retry later rather than capturing without exclusions.
                    None => self.policy_dirty.store(true, Ordering::SeqCst),
                }
            }
            let wanted = self.enabled.load(Ordering::SeqCst);
            let paused = self.paused.load(Ordering::SeqCst);
            match (wanted, coordinator.state()) {
                (false, State::On | State::Paused | State::Denied) => coordinator.stop(),
                (true, State::Off) => {
                    coordinator.start();
                }
                // Re-check a refused permission every ~5 s. The denied path
                // reads no contents, so this never triggers a system prompt.
                (true, State::Denied) => {
                    denied_ticks += 1;
                    if denied_ticks >= 5 {
                        denied_ticks = 0;
                        coordinator.stop();
                        coordinator.start();
                    }
                }
                _ => {}
            }
            if wanted && paused {
                coordinator.pause();
            } else if wanted && !paused {
                coordinator.resume();
            }

            let policy_ready = !self.policy_dirty.load(Ordering::SeqCst);
            if coordinator.state() == State::On
                && policy_ready
                && !(storage_full && !coordinator.is_private())
            {
                let outcome = history.with_dataset(|dataset| coordinator.poll(dataset, now_ms()));
                match outcome {
                    Some(Outcome::Stored(_)) => {
                        history.touch();
                        changed = true;
                        // Keep within limits right after a new item.
                        self.retention_dirty.store(true, Ordering::SeqCst);
                    }
                    Some(Outcome::Refreshed(_) | Outcome::KeptPrivately(_)) => {
                        history.touch();
                        changed = true;
                    }
                    Some(Outcome::NoChange) | Some(Outcome::Busy) => {}
                    Some(_) => changed = true,
                    None => {}
                }
            }
            let history_open = history.with_dataset(|_| ()).is_some();
            let state = match coordinator.state() {
                _ if !history_open && wanted => CaptureState::HistoryUnavailable,
                State::Off => CaptureState::Off,
                State::On if storage_full && !coordinator.is_private() => CaptureState::StorageFull,
                State::On => CaptureState::On,
                State::Paused => CaptureState::Paused,
                State::Denied => CaptureState::PermissionNeeded,
            };
            *self
                .recent_sources
                .lock()
                .unwrap_or_else(|p| p.into_inner()) = coordinator.recent_sources.clone();
            let skipped = coordinator.counters.skipped.values().sum();
            self.publish(CaptureStatus {
                state,
                stored: coordinator.counters.stored,
                skipped,
                history_revision: history.revision(),
                private: coordinator.is_private(),
                private_count: coordinator.private_items().count() as u64,
            });
            interval = if changed {
                FAST
            } else {
                (interval * 2).min(IDLE)
            };
            // Answer the user at once instead of after the polling pause.
            match requests.recv_timeout(interval) {
                Ok(request) => waiting = Some(request),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => std::thread::sleep(interval),
            }
        }
    }
}
