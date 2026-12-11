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
use std::sync::mpsc::{self, Receiver, Sender};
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureStatus {
    pub state: CaptureState,
    pub stored: u64,
    pub skipped: u64,
    /// Changes whenever history changes; the UI refetches when it does.
    pub history_revision: u64,
}

enum Request {
    Copy(String, Sender<bool>),
}

pub struct CaptureRuntime {
    enabled: AtomicBool,
    paused: AtomicBool,
    /// Set when exclusions change; the thread reloads them from history.
    policy_dirty: AtomicBool,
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
            recent_sources: Mutex::new(Vec::new()),
            status: Mutex::new(CaptureStatus {
                state: CaptureState::Off,
                stored: 0,
                skipped: 0,
                history_revision: history.revision(),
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

    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::SeqCst);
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
    pub fn copy(&self, text: String) -> bool {
        let (reply, answer) = mpsc::channel();
        let sent = self
            .requests
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .send(Request::Copy(text, reply))
            .is_ok();
        sent && answer.recv_timeout(Duration::from_secs(2)).unwrap_or(false)
    }

    fn publish(&self, state: CaptureState, coordinator_stored: u64, skipped: u64, revision: u64) {
        *self.status.lock().unwrap_or_else(|p| p.into_inner()) = CaptureStatus {
            state,
            stored: coordinator_stored,
            skipped,
            history_revision: revision,
        };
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
        loop {
            while let Ok(Request::Copy(text, reply)) = requests.try_recv() {
                let _ = reply.send(coordinator.write_text(&text).is_ok());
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

            let mut changed = false;
            let policy_ready = !self.policy_dirty.load(Ordering::SeqCst);
            if coordinator.state() == State::On && policy_ready {
                let outcome = history.with_dataset(|dataset| coordinator.poll(dataset, now_ms()));
                match outcome {
                    Some(Outcome::Stored(_) | Outcome::Refreshed(_)) => {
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
                State::On => CaptureState::On,
                State::Paused => CaptureState::Paused,
                State::Denied => CaptureState::PermissionNeeded,
            };
            *self
                .recent_sources
                .lock()
                .unwrap_or_else(|p| p.into_inner()) = coordinator.recent_sources.clone();
            let skipped = coordinator.counters.skipped.values().sum();
            self.publish(
                state,
                coordinator.counters.stored,
                skipped,
                history.revision(),
            );
            interval = if changed {
                FAST
            } else {
                (interval * 2).min(IDLE)
            };
            std::thread::sleep(interval);
        }
    }
}
