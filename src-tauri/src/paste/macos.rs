//! macOS side of direct paste (#55, #65).
//!
//! - The target comes from `NSWorkspace` activation notifications: which app
//!   became active, nothing about its windows or contents.
//! - Sending the paste shortcut needs the Accessibility permission. It is
//!   asked for only when the user chooses to, and copying works without it.
//! - The keystroke is posted to the target's process ID, so it can't reach
//!   another app even if focus moves at the last moment.

use super::{App, Desktop, TRACKER};
use crate::capture::{Clipboard, PlatformClipboard};
use block2::RcBlock;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSApplicationActivationOptions, NSApplicationActivationPolicy, NSRunningApplication,
    NSWorkspace, NSWorkspaceDidActivateApplicationNotification,
};
use objc2_core_graphics::{CGEvent, CGEventFlags, CGEventSource, CGEventSourceStateID};
use objc2_foundation::{NSDictionary, NSNotification, NSNumber, NSString};
use std::ffi::c_void;
use std::ptr::NonNull;
use std::sync::mpsc;
use std::time::Duration;
use tauri::AppHandle;

/// `kVK_ANSI_V`: the V key on most layouts.
const DEFAULT_V_KEY: u16 = 9;
const RETURN_KEYS: [u16; 2] = [36, 76];
/// `NX_DEVICELCMDKEYMASK`: some apps look for the left Command key.
const LEFT_COMMAND: u64 = 0x8;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> u8;
    fn AXIsProcessTrustedWithOptions(options: *const c_void) -> u8;
    static kAXTrustedCheckOptionPrompt: *const c_void;
}

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn TISCopyCurrentKeyboardLayoutInputSource() -> *const c_void;
    fn TISGetInputSourceProperty(source: *const c_void, key: *const c_void) -> *const c_void;
    static kTISPropertyUnicodeKeyLayoutData: *const c_void;
    fn LMGetKbdType() -> u8;
    fn UCKeyTranslate(
        layout: *const c_void,
        key: u16,
        action: u16,
        modifiers: u32,
        keyboard: u32,
        options: u32,
        dead_keys: *mut u32,
        capacity: usize,
        length: *mut usize,
        output: *mut u16,
    ) -> i32;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFDataGetBytePtr(data: *const c_void) -> *const c_void;
    fn CFRelease(object: *const c_void);
}

pub fn permitted() -> bool {
    // SAFETY: no arguments.
    unsafe { AXIsProcessTrusted() != 0 }
}

/// Let the system show its own explanation and a link to System Settings.
pub fn request_permission() -> bool {
    // SAFETY: the key is a constant CFString, which is an NSString, and the
    // dictionary lives for the whole call.
    unsafe {
        let key = &*kAXTrustedCheckOptionPrompt.cast::<NSString>();
        let yes = NSNumber::new_bool(true);
        let options = NSDictionary::from_slices(&[key], &[&*yes]);
        AXIsProcessTrustedWithOptions(Retained::as_ptr(&options).cast()) != 0
    }
}

fn describe(app: &NSRunningApplication) -> Option<App> {
    let pid = app.processIdentifier();
    if pid <= 0
        || pid as u32 == std::process::id()
        || app.activationPolicy() != NSApplicationActivationPolicy::Regular
    {
        return None;
    }
    Some(App {
        pid,
        window: 0,
        identity: app.bundleIdentifier()?.to_string(),
        name: app.localizedName()?.to_string(),
    })
}

fn record_front() {
    if let Some(app) = NSWorkspace::sharedWorkspace()
        .frontmostApplication()
        .and_then(|app| describe(&app))
    {
        TRACKER.record(app);
    }
}

/// Remember the app in front from now on. Call once, on the main thread.
pub fn track() {
    record_front();
    let block = RcBlock::new(|_: NonNull<NSNotification>| record_front());
    // SAFETY: an AppKit notification name, no object filter, and a block
    // that captures nothing. Without a queue it runs where it is posted.
    let observer = unsafe {
        NSWorkspace::sharedWorkspace()
            .notificationCenter()
            .addObserverForName_object_queue_usingBlock(
                Some(NSWorkspaceDidActivateApplicationNotification),
                None,
                None,
                &block,
            )
    };
    // Observed until the app quits.
    std::mem::forget(observer);
}

/// The key that types "v" while Command is held, in the current layout.
/// Main thread only: the input source API requires it.
fn paste_key() -> u16 {
    const COMMAND: u32 = 1; // cmdKey >> 8
    const DISPLAY: u16 = 3; // kUCKeyActionDisplay
    const NO_DEAD_KEYS: u32 = 1; // kUCKeyTranslateNoDeadKeysMask
    // SAFETY: the source is released after its layout data, which it owns,
    // has been used; every output buffer matches the length passed.
    unsafe {
        let source = TISCopyCurrentKeyboardLayoutInputSource();
        if source.is_null() {
            return DEFAULT_V_KEY;
        }
        let data = TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData);
        let mut found = DEFAULT_V_KEY;
        if !data.is_null() {
            let layout = CFDataGetBytePtr(data);
            let keyboard = u32::from(LMGetKbdType());
            let types_v = |key: u16| {
                let (mut dead, mut length, mut output) = (0u32, 0usize, [0u16; 4]);
                UCKeyTranslate(
                    layout,
                    key,
                    DISPLAY,
                    COMMAND,
                    keyboard,
                    NO_DEAD_KEYS,
                    &mut dead,
                    output.len(),
                    &mut length,
                    output.as_mut_ptr(),
                ) == 0
                    && length == 1
                    && output[0] == u16::from(b'v')
            };
            if !types_v(DEFAULT_V_KEY)
                && let Some(key) = (0..128).find(|key| types_v(*key))
            {
                found = key;
            }
        }
        CFRelease(source);
        found
    }
}

pub struct PlatformDesktop {
    app: AppHandle,
    paste_key: u16,
}

impl PlatformDesktop {
    /// Not from the main thread: it waits for it.
    pub fn new(app: &AppHandle) -> Self {
        let (send, receive) = mpsc::channel();
        let _ = app.run_on_main_thread(move || {
            let _ = send.send(paste_key());
        });
        Self {
            app: app.clone(),
            paste_key: receive
                .recv_timeout(Duration::from_secs(1))
                .unwrap_or(DEFAULT_V_KEY),
        }
    }
}

fn running(app: &App) -> Option<Retained<NSRunningApplication>> {
    NSRunningApplication::runningApplicationWithProcessIdentifier(app.pid)
        .filter(|found| !found.isTerminated() && describe(found).as_ref() == Some(app))
}

impl Desktop for PlatformDesktop {
    fn permitted(&self) -> bool {
        permitted()
    }

    fn alive(&self, app: &App) -> bool {
        running(app).is_some()
    }

    fn accepts_input(&self, _: &App) -> bool {
        true
    }

    fn keys_released(&self) -> bool {
        let state = CGEventSourceStateID::CombinedSessionState;
        let modifiers = CGEventFlags::MaskCommand
            | CGEventFlags::MaskShift
            | CGEventFlags::MaskAlternate
            | CGEventFlags::MaskControl;
        !CGEventSource::flags_state(state).intersects(modifiers)
            && !RETURN_KEYS
                .iter()
                .any(|key| CGEventSource::key_state(state, *key))
    }

    fn bring_forward(&self, app: &App) {
        // Hiding returns to the previous app on its own; activating covers
        // the case where that is a background utility.
        let _ = self.app.hide();
        if let Some(running) = running(app) {
            running.activateWithOptions(NSApplicationActivationOptions::empty());
        }
    }

    fn in_front(&self, app: &App) -> bool {
        NSWorkspace::sharedWorkspace()
            .frontmostApplication()
            .is_some_and(|front| front.processIdentifier() == app.pid)
    }

    fn clipboard_sequence(&self) -> Option<u64> {
        PlatformClipboard::default().sequence().ok()
    }

    fn press_paste(&self, app: &App) -> bool {
        press_with_command(app.pid, self.paste_key)
    }
}

/// Press Command and one key in one process.
fn press_with_command(pid: i32, key: u16) -> bool {
    // A private source, so keys the user presses now don't mix in.
    let source = CGEventSource::new(CGEventSourceStateID::Private);
    let flags = CGEventFlags::MaskCommand | CGEventFlags::from_bits_retain(LEFT_COMMAND);
    let events =
        [true, false].map(|down| CGEvent::new_keyboard_event(source.as_deref(), key, down));
    let [Some(down), Some(up)] = events else {
        return false;
    };
    for event in [down, up] {
        CGEvent::set_flags(Some(&event), flags);
        CGEvent::post_to_pid(pid, Some(&event));
    }
    true
}

/// Pastes synthetic text into a scratch TextEdit document and saves it.
/// Takes over the screen and the clipboard, so it needs ATRIVEO_PASTE_TESTS=1
/// (set on CI runners).
#[cfg(test)]
mod tests {
    use super::*;

    const S_KEY: u16 = 1;
    const TEXT_EDIT: &str = "com.apple.TextEdit";

    fn text_edit() -> Option<Retained<NSRunningApplication>> {
        NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str(
            TEXT_EDIT,
        ))
        .firstObject()
    }

    /// Asked through a separate process: this one has no run loop, so its own
    /// idea of the front app never changes.
    fn front_app() -> String {
        let run = |program: &str, args: &[&str]| {
            std::process::Command::new(program)
                .args(args)
                .output()
                .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
                .unwrap_or_default()
        };
        let front = run("lsappinfo", &["front"]);
        run("lsappinfo", &["info", "-only", "bundleid", &front])
    }

    #[test]
    fn paste_reaches_a_real_app() {
        use super::super::wait_until;

        if std::env::var("ATRIVEO_PASTE_TESTS").as_deref() != Ok("1") {
            return;
        }
        if !permitted() {
            eprintln!("PASTE TEST SKIPPED: no Accessibility access on this runner");
            return;
        }
        let step = Duration::from_millis(250);
        let marker = "ATRIVEO-SYNTHETIC-PASTE-TEST";
        let file = std::env::temp_dir().join("atriveo-paste-test.txt");
        std::fs::write(&file, "").unwrap();
        // Through Launch Services, which lets the sandboxed app save the file.
        let opened = std::process::Command::new("open")
            .args(["-a", "TextEdit"])
            .arg(&file)
            .status()
            .unwrap();
        assert!(opened.success());
        let in_front = wait_until(Duration::from_secs(30), step, || {
            text_edit().is_some() && front_app().contains(TEXT_EDIT)
        });
        std::thread::sleep(Duration::from_secs(5));
        let app = text_edit().expect("TextEdit is running");
        let pid = app.processIdentifier();
        eprintln!(
            "TextEdit came to the front: {in_front}, now {}",
            front_app()
        );

        PlatformClipboard::default().write_text(marker).unwrap();
        assert!(press_with_command(pid, DEFAULT_V_KEY));
        std::thread::sleep(Duration::from_secs(1));
        assert!(press_with_command(pid, S_KEY));
        let saved = wait_until(Duration::from_secs(10), step, || {
            std::fs::read_to_string(&file).is_ok_and(|text| text == marker)
        });
        if !saved {
            eprintln!(
                "file after the paste: {:?}, front app {}",
                std::fs::read_to_string(&file),
                front_app()
            );
            let _ = std::process::Command::new("screencapture")
                .args(["-x", "paste-test.png"])
                .status();
        }
        app.forceTerminate();
        let _ = std::fs::remove_file(&file);
        assert!(saved, "TextEdit did not receive exactly one paste");
        eprintln!("PASTE TEST RAN: TextEdit received and saved the text");
    }
}
