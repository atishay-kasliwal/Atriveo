//! Direct paste into the app the user came from (#55).
//!
//! Copying only fills the clipboard. Pasting also returns to the app that
//! was in front before Atriveo and presses its paste shortcut once. The rules:
//!
//! - The target is the app the user last used, remembered in memory only,
//!   and the UI names it before anything is pasted.
//! - A request says which target the user saw. If another app has been in
//!   front since, nothing is pasted.
//! - The keystroke is sent only when that target is really in front and the
//!   clipboard still holds the item. There is no retry and no second choice.
//! - A refusal is reported. The item can always be copied instead.

#[cfg(target_os = "macos")]
#[path = "macos.rs"]
pub mod platform;
#[cfg(windows)]
#[path = "windows.rs"]
pub mod platform;

pub use platform::PlatformDesktop;

use serde::Serialize;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const MAX_NAME_CHARS: usize = 60;

/// An app that can be pasted into. On Windows also one of its windows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct App {
    pub pid: i32,
    /// Window handle on Windows, 0 on macOS.
    pub window: isize,
    /// Bundle ID or executable name. Guards against a reused process ID.
    pub identity: String,
    /// Shown to the user. Never a window title, which can hold content.
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    /// Changes whenever another app (or window) becomes the target.
    pub token: u64,
    pub app: App,
}

/// The last app in front that isn't Atriveo. Kept in memory only.
pub struct Tracker(Mutex<(u64, Option<App>)>);

/// OS callbacks can't carry state, so there is one tracker per process.
pub static TRACKER: Tracker = Tracker::new();

impl Tracker {
    const fn new() -> Self {
        Self(Mutex::new((0, None)))
    }

    pub fn record(&self, mut app: App) {
        app.name = app
            .name
            .chars()
            .filter(|c| !c.is_control())
            .take(MAX_NAME_CHARS)
            .collect();
        if app.name.trim().is_empty() {
            return;
        }
        let mut state = self.0.lock().unwrap_or_else(|p| p.into_inner());
        if state.1.as_ref() != Some(&app) {
            state.0 += 1;
            state.1 = Some(app);
        }
    }

    pub fn current(&self) -> Option<Target> {
        let state = self.0.lock().unwrap_or_else(|p| p.into_inner());
        state.1.clone().map(|app| Target {
            token: state.0,
            app,
        })
    }
}

/// Why nothing was pasted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Problem {
    /// macOS: the user has not allowed Accessibility access.
    PermissionNeeded,
    /// No other app has been in front yet, or it has quit.
    NoTarget,
    /// Another app has been in front since the user saw the target.
    TargetChanged,
    /// The OS doesn't let Atriveo send keys to this app (Windows: it runs
    /// with higher rights).
    NotAllowed,
    /// Keys stayed pressed. They would mix with the paste shortcut, or
    /// repeat in the target app.
    KeysHeld,
    /// The target did not come to the front.
    NotInFront,
    /// Something else replaced the clipboard contents first.
    ClipboardChanged,
    /// The clipboard couldn't be written or the keystroke couldn't be sent.
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub problem: Problem,
    /// Whether the item is on the clipboard, so the user can paste it.
    pub copied: bool,
    /// Atriveo had already stepped aside.
    pub left: bool,
}

/// What pasting needs from the OS.
pub trait Desktop {
    fn permitted(&self) -> bool;
    /// The same process (and window) still exists.
    fn alive(&self, app: &App) -> bool;
    fn accepts_input(&self, app: &App) -> bool;
    /// No modifier or Return key is down.
    fn keys_released(&self) -> bool;
    /// Put Atriveo away and the app in front.
    fn bring_forward(&self, app: &App);
    fn in_front(&self, app: &App) -> bool;
    fn clipboard_sequence(&self) -> Option<u64>;
    /// Press the paste shortcut once. False if the OS refused it.
    fn press_paste(&self, app: &App) -> bool;
}

/// How long to wait for the user and the OS.
#[derive(Clone, Copy)]
pub struct Timing {
    pub keys: Duration,
    pub front: Duration,
    /// After the app is in front, until its text field has focus again.
    pub settle: Duration,
    pub step: Duration,
}

impl Timing {
    pub const DEFAULT: Self = Self {
        keys: Duration::from_millis(1500),
        front: Duration::from_millis(1500),
        settle: Duration::from_millis(80),
        step: Duration::from_millis(15),
    };
}

fn wait_until(limit: Duration, step: Duration, done: impl Fn() -> bool) -> bool {
    let started = Instant::now();
    loop {
        if done() {
            return true;
        }
        if started.elapsed() >= limit {
            return false;
        }
        std::thread::sleep(step);
    }
}

/// Paste into the target the user saw. `copy` puts the item on the clipboard
/// and returns the clipboard's change counter.
pub fn deliver(
    desktop: &impl Desktop,
    tracker: &Tracker,
    expected: u64,
    timing: Timing,
    copy: impl FnOnce() -> Option<u64>,
) -> Result<(), Refusal> {
    let refuse = |problem| {
        Err(Refusal {
            problem,
            copied: false,
            left: false,
        })
    };
    let Some(target) = tracker.current() else {
        return refuse(Problem::NoTarget);
    };
    if target.token != expected {
        return refuse(Problem::TargetChanged);
    }
    let app = &target.app;
    if !desktop.alive(app) {
        return refuse(Problem::NoTarget);
    }
    if !desktop.permitted() {
        return refuse(Problem::PermissionNeeded);
    }
    if !desktop.accepts_input(app) {
        return refuse(Problem::NotAllowed);
    }
    // A held Command-Return would otherwise repeat in the target app, where
    // it can mean "send".
    if !wait_until(timing.keys, timing.step, || desktop.keys_released()) {
        return refuse(Problem::KeysHeld);
    }
    let Some(sequence) = copy() else {
        return refuse(Problem::Failed);
    };

    let refuse = |problem| {
        Err(Refusal {
            problem,
            copied: problem != Problem::ClipboardChanged,
            left: true,
        })
    };
    desktop.bring_forward(app);
    if !wait_until(timing.front, timing.step, || desktop.in_front(app)) {
        return refuse(Problem::NotInFront);
    }
    std::thread::sleep(timing.settle);
    // Everything that matters is checked again right before the keystroke.
    if !wait_until(timing.keys, timing.step, || desktop.keys_released()) {
        return refuse(Problem::KeysHeld);
    }
    if desktop.clipboard_sequence() != Some(sequence) {
        return refuse(Problem::ClipboardChanged);
    }
    if !desktop.alive(app) || !desktop.in_front(app) {
        return refuse(Problem::NotInFront);
    }
    if !desktop.press_paste(app) {
        return refuse(Problem::Failed);
    }
    Ok(())
}

/// Lets one paste run at a time.
#[derive(Default)]
pub struct PasteGate(AtomicBool);

pub struct PasteTurn<'a>(&'a AtomicBool);

impl PasteGate {
    pub fn enter(&self) -> Option<PasteTurn<'_>> {
        (!self.0.swap(true, Ordering::SeqCst)).then_some(PasteTurn(&self.0))
    }
}

impl Drop for PasteTurn<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    const FAST: Timing = Timing {
        keys: Duration::from_millis(20),
        front: Duration::from_millis(20),
        settle: Duration::ZERO,
        step: Duration::from_millis(1),
    };

    fn app(pid: i32, name: &str) -> App {
        App {
            pid,
            window: 0,
            identity: format!("com.example.{name}"),
            name: name.into(),
        }
    }

    /// A pretend desktop that logs what was done to it.
    struct Fake {
        permitted: bool,
        alive: bool,
        accepts: bool,
        /// `keys_released` turns true after this many checks.
        held_for: Cell<u32>,
        /// Which app comes to the front when asked.
        comes_forward: Option<i32>,
        front: Cell<Option<i32>>,
        sequence: Cell<u64>,
        /// Another app copies something while the target comes forward.
        copies_meanwhile: bool,
        sends: bool,
        log: RefCell<Vec<String>>,
    }

    impl Default for Fake {
        fn default() -> Self {
            Self {
                permitted: true,
                alive: true,
                accepts: true,
                held_for: Cell::new(0),
                comes_forward: Some(7),
                front: Cell::new(None),
                sequence: Cell::new(40),
                copies_meanwhile: false,
                sends: true,
                log: RefCell::default(),
            }
        }
    }

    impl Desktop for Fake {
        fn permitted(&self) -> bool {
            self.permitted
        }
        fn alive(&self, _: &App) -> bool {
            self.alive
        }
        fn accepts_input(&self, _: &App) -> bool {
            self.accepts
        }
        fn keys_released(&self) -> bool {
            let left = self.held_for.get();
            self.held_for.set(left.saturating_sub(1));
            left == 0
        }
        fn bring_forward(&self, app: &App) {
            self.log.borrow_mut().push(format!("forward {}", app.pid));
            self.front.set(self.comes_forward);
            if self.copies_meanwhile {
                self.sequence.set(self.sequence.get() + 1);
            }
        }
        fn in_front(&self, app: &App) -> bool {
            self.front.get() == Some(app.pid)
        }
        fn clipboard_sequence(&self) -> Option<u64> {
            Some(self.sequence.get())
        }
        fn press_paste(&self, app: &App) -> bool {
            self.log.borrow_mut().push(format!("paste {}", app.pid));
            self.sends
        }
    }

    fn run(fake: &Fake, tracker: &Tracker, expected: u64) -> Result<(), Refusal> {
        deliver(fake, tracker, expected, FAST, || {
            fake.log.borrow_mut().push("copy".into());
            fake.sequence.set(41);
            Some(41)
        })
    }

    fn tracker() -> Tracker {
        let tracker = Tracker::new();
        tracker.record(app(7, "Notes"));
        tracker
    }

    #[test]
    fn pastes_once_into_the_target_the_user_saw() {
        let fake = Fake::default();
        assert_eq!(run(&fake, &tracker(), 1), Ok(()));
        assert_eq!(*fake.log.borrow(), ["copy", "forward 7", "paste 7"]);
    }

    #[test]
    fn refusals_before_anything_happens_leave_clipboard_and_windows_alone() {
        let cases = [
            (
                Fake {
                    permitted: false,
                    ..Fake::default()
                },
                Problem::PermissionNeeded,
            ),
            (
                Fake {
                    alive: false,
                    ..Fake::default()
                },
                Problem::NoTarget,
            ),
            (
                Fake {
                    accepts: false,
                    ..Fake::default()
                },
                Problem::NotAllowed,
            ),
            (
                Fake {
                    held_for: Cell::new(u32::MAX),
                    ..Fake::default()
                },
                Problem::KeysHeld,
            ),
        ];
        for (fake, problem) in cases {
            assert_eq!(
                run(&fake, &tracker(), 1),
                Err(Refusal {
                    problem,
                    copied: false,
                    left: false
                })
            );
            assert!(fake.log.borrow().is_empty(), "{problem:?}");
        }
        let fake = Fake::default();
        assert_eq!(
            run(&fake, &Tracker::new(), 0).unwrap_err().problem,
            Problem::NoTarget
        );
        assert!(fake.log.borrow().is_empty());
    }

    #[test]
    fn another_app_in_front_since_then_means_no_paste() {
        let tracker = tracker();
        let seen = tracker.current().unwrap().token;
        tracker.record(app(8, "Mail"));
        let fake = Fake::default();
        assert_eq!(
            run(&fake, &tracker, seen).unwrap_err().problem,
            Problem::TargetChanged
        );
        // Coming back to the first app is still a change the user must see.
        tracker.record(app(7, "Notes"));
        assert_eq!(
            run(&fake, &tracker, seen).unwrap_err().problem,
            Problem::TargetChanged
        );
        assert!(fake.log.borrow().is_empty());
    }

    #[test]
    fn never_pastes_when_another_app_comes_to_the_front() {
        for comes_forward in [None, Some(8)] {
            let fake = Fake {
                comes_forward,
                ..Fake::default()
            };
            assert_eq!(
                run(&fake, &tracker(), 1),
                Err(Refusal {
                    problem: Problem::NotInFront,
                    copied: true,
                    left: true
                })
            );
            assert_eq!(*fake.log.borrow(), ["copy", "forward 7"]);
        }
    }

    #[test]
    fn never_pastes_something_else_that_was_copied_meanwhile() {
        let fake = Fake {
            copies_meanwhile: true,
            ..Fake::default()
        };
        assert_eq!(
            run(&fake, &tracker(), 1),
            Err(Refusal {
                problem: Problem::ClipboardChanged,
                copied: false,
                left: true
            })
        );
        assert_eq!(*fake.log.borrow(), ["copy", "forward 7"]);
    }

    #[test]
    fn waits_for_keys_and_reports_failed_steps() {
        let fake = Fake {
            held_for: Cell::new(3),
            ..Fake::default()
        };
        assert_eq!(run(&fake, &tracker(), 1), Ok(()));

        let fake = Fake {
            sends: false,
            ..Fake::default()
        };
        assert_eq!(
            run(&fake, &tracker(), 1),
            Err(Refusal {
                problem: Problem::Failed,
                copied: true,
                left: true
            })
        );

        let fake = Fake::default();
        assert_eq!(
            deliver(&fake, &tracker(), 1, FAST, || None),
            Err(Refusal {
                problem: Problem::Failed,
                copied: false,
                left: false
            })
        );
        assert!(
            fake.log.borrow().is_empty(),
            "the window stays when copying fails"
        );
    }

    #[test]
    fn the_tracker_keeps_one_app_and_a_clean_short_name() {
        let tracker = Tracker::new();
        assert_eq!(tracker.current(), None);
        tracker.record(app(7, "Notes"));
        let first = tracker.current().unwrap();
        tracker.record(app(7, "Notes"));
        assert_eq!(tracker.current().unwrap(), first, "same app, same token");
        tracker.record(app(9, "  \u{7}"));
        assert_eq!(
            tracker.current().unwrap(),
            first,
            "nameless apps are ignored"
        );
        tracker.record(app(9, &format!("Line\nbreak{}", "x".repeat(200))));
        let next = tracker.current().unwrap();
        assert!(next.token > first.token);
        assert!(next.app.name.starts_with("Linebreak"));
        assert_eq!(next.app.name.chars().count(), MAX_NAME_CHARS);
    }

    #[test]
    fn only_one_paste_runs_at_a_time() {
        let gate = PasteGate::default();
        let turn = gate.enter().unwrap();
        assert!(gate.enter().is_none());
        drop(turn);
        assert!(gate.enter().is_some());
    }
}
