//! Windows side of direct paste (#55, #66).
//!
//! - The target comes from foreground-window events: the window handle and
//!   its executable name, never its title.
//! - Windows silently drops keys sent to apps running with higher rights
//!   (UIPI). Such a target is refused up front; there is no elevation.
//! - `SendInput` goes to whichever window has focus, so the foreground
//!   window is checked right before it. A switch in the moment between the
//!   two can't be excluded.

use super::{App, Desktop, TRACKER};
use crate::capture::{Clipboard, PlatformClipboard};
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use tauri::{AppHandle, Manager};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM};
use windows_sys::Win32::Security::{
    GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, TOKEN_MANDATORY_LABEL,
    TOKEN_QUERY, TokenIntegrityLevel,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC,
    MapVirtualKeyW, SendInput, VK_CONTROL, VK_LWIN, VK_MENU, VK_RETURN, VK_RWIN, VK_SHIFT, VK_V,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EVENT_SYSTEM_FOREGROUND, EnumChildWindows, GetClassNameW, GetForegroundWindow,
    GetWindowThreadProcessId, IsIconic, IsWindow, SetForegroundWindow, WINEVENT_OUTOFCONTEXT,
    WINEVENT_SKIPOWNPROCESS,
};

/// Taskbar, tray overflow, window switcher, Start and the desktop. The user
/// passes through these on the way to Atriveo.
const SHELL_CLASSES: &[&str] = &[
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "NotifyIconOverflowWindow",
    "TopLevelWindowForOverflowXamlIsland",
    "XamlExplorerHostIslandWindow",
    "MultitaskingViewFrame",
    "ForegroundStaging",
    "TaskSwitcherWnd",
    "Windows.UI.Core.CoreWindow",
    "Progman",
    "WorkerW",
];
/// Store apps show their window through this process.
const FRAME_HOST: &str = "ApplicationFrameHost.exe";

/// Windows needs no permission for this.
pub fn permitted() -> bool {
    true
}

pub fn request_permission() -> bool {
    true
}

fn process_of(window: HWND) -> u32 {
    let mut pid = 0;
    // SAFETY: a valid output pointer; an invalid window leaves 0.
    unsafe { GetWindowThreadProcessId(window, &mut pid) };
    pid
}

fn class_of(window: HWND) -> String {
    let mut buffer = [0u16; 128];
    // SAFETY: the buffer and its length match.
    let length = unsafe { GetClassNameW(window, buffer.as_mut_ptr(), buffer.len() as i32) };
    String::from_utf16_lossy(&buffer[..length.max(0) as usize])
}

/// Closes a handle when dropped.
struct Owned(HANDLE);

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: we own this open handle.
        unsafe { CloseHandle(self.0) };
    }
}

fn open_process(pid: u32) -> Option<Owned> {
    // SAFETY: plain query; null is checked.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    (!process.is_null()).then_some(Owned(process))
}

fn executable(pid: u32) -> Option<String> {
    let process = open_process(pid)?;
    let mut buffer = vec![0u16; 1024];
    let mut size = buffer.len() as u32;
    // SAFETY: the buffer and its length match.
    let ok = unsafe {
        QueryFullProcessImageNameW(
            process.0,
            PROCESS_NAME_WIN32,
            buffer.as_mut_ptr(),
            &mut size,
        )
    };
    if ok == 0 {
        return None;
    }
    let path = OsString::from_wide(&buffer[..size as usize]);
    std::path::Path::new(&path)
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned)
}

struct ChildSearch {
    frame_pid: u32,
    found: u32,
}

unsafe extern "system" fn find_other_process(window: HWND, search: LPARAM) -> i32 {
    // SAFETY: `hosted_process` passes a live `ChildSearch` for the duration
    // of the enumeration, on this thread.
    let search = unsafe { &mut *(search as *mut ChildSearch) };
    let pid = process_of(window);
    if pid != 0 && pid != search.frame_pid {
        search.found = pid;
        return 0;
    }
    1
}

/// The Store app inside a frame window.
fn hosted_process(frame: HWND, frame_pid: u32) -> Option<u32> {
    let mut search = ChildSearch {
        frame_pid,
        found: 0,
    };
    // SAFETY: the callback only uses `search` during this call.
    unsafe { EnumChildWindows(frame, Some(find_other_process), &raw mut search as LPARAM) };
    (search.found != 0).then_some(search.found)
}

fn describe(window: HWND) -> Option<App> {
    if window.is_null() || SHELL_CLASSES.contains(&class_of(window).as_str()) {
        return None;
    }
    let pid = process_of(window);
    if pid == 0 || pid == std::process::id() {
        return None;
    }
    let mut identity = executable(pid)?;
    if identity.eq_ignore_ascii_case(FRAME_HOST) {
        identity = executable(hosted_process(window, pid)?)?;
    }
    let name = identity
        .strip_suffix(".exe")
        .or_else(|| identity.strip_suffix(".EXE"))
        .unwrap_or(&identity)
        .to_owned();
    Some(App {
        pid: pid as i32,
        window: window as isize,
        identity,
        name,
    })
}

unsafe extern "system" fn foreground_changed(
    _hook: HWINEVENTHOOK,
    _event: u32,
    window: HWND,
    _object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    if let Some(app) = describe(window) {
        TRACKER.record(app);
    }
}

/// Remember the window in front from now on. Call once, on the main thread:
/// the events arrive through its message loop.
pub fn track() {
    // SAFETY: no preconditions.
    if let Some(app) = describe(unsafe { GetForegroundWindow() }) {
        TRACKER.record(app);
    }
    // SAFETY: an out-of-context hook with a static callback. Windows removes
    // it when the process ends.
    unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            std::ptr::null_mut(),
            Some(foreground_changed),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        )
    };
}

/// Integrity level of a process, for example 0x2000 for a normal app and
/// 0x3000 for one running as administrator.
fn integrity(process: HANDLE) -> Option<u32> {
    let mut token: HANDLE = std::ptr::null_mut();
    // SAFETY: the output pointer is valid.
    if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 {
        return None;
    }
    let token = Owned(token);
    // Pointer-aligned, and larger than the label plus any integrity SID.
    let mut buffer = [0usize; 32];
    let mut size = 0;
    // SAFETY: the buffer is aligned and its size is passed; the SID it
    // returns points into that buffer and has at least one sub-authority.
    unsafe {
        if GetTokenInformation(
            token.0,
            TokenIntegrityLevel,
            buffer.as_mut_ptr().cast(),
            size_of_val(&buffer) as u32,
            &mut size,
        ) == 0
        {
            return None;
        }
        let sid = (*buffer.as_ptr().cast::<TOKEN_MANDATORY_LABEL>()).Label.Sid;
        let count = *GetSidSubAuthorityCount(sid);
        (count > 0).then(|| *GetSidSubAuthority(sid, u32::from(count) - 1))
    }
}

pub struct PlatformDesktop {
    app: AppHandle,
}

impl PlatformDesktop {
    pub fn new(app: &AppHandle) -> Self {
        Self { app: app.clone() }
    }
}

fn handle(app: &App) -> HWND {
    app.window as HWND
}

fn key(code: u16, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: code,
                // SAFETY: no preconditions. Some apps read the scan code.
                wScan: unsafe { MapVirtualKeyW(u32::from(code), MAPVK_VK_TO_VSC) } as u16,
                dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn send(keys: &[INPUT]) -> usize {
    // SAFETY: the slice and the element size match.
    unsafe { SendInput(keys.len() as u32, keys.as_ptr(), size_of::<INPUT>() as i32) as usize }
}

impl Desktop for PlatformDesktop {
    fn permitted(&self) -> bool {
        permitted()
    }

    fn alive(&self, app: &App) -> bool {
        // SAFETY: both accept any handle value.
        let usable = unsafe { IsWindow(handle(app)) != 0 && IsIconic(handle(app)) == 0 };
        usable && describe(handle(app)).as_ref() == Some(app)
    }

    /// A target whose rights can't be read is refused too: that is how
    /// Windows answers for apps running as administrator.
    fn accepts_input(&self, app: &App) -> bool {
        // SAFETY: a pseudo-handle that needs no closing.
        let own = integrity(unsafe { GetCurrentProcess() });
        let theirs = open_process(app.pid as u32).and_then(|process| integrity(process.0));
        matches!((own, theirs), (Some(own), Some(theirs)) if theirs <= own)
    }

    fn keys_released(&self) -> bool {
        [VK_SHIFT, VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN, VK_RETURN]
            .iter()
            // SAFETY: no preconditions. The top bit means "down now".
            .all(|code| unsafe { GetAsyncKeyState(i32::from(*code)) } >= 0)
    }

    fn bring_forward(&self, app: &App) {
        // Windows allows this only while Atriveo is in front, so it comes
        // before hiding.
        // SAFETY: accepts any handle value.
        let switched = unsafe { SetForegroundWindow(handle(app)) } != 0;
        if switched && let Some(window) = self.app.get_webview_window("main") {
            let _ = window.hide();
        }
    }

    fn in_front(&self, app: &App) -> bool {
        // SAFETY: no preconditions.
        unsafe { GetForegroundWindow() == handle(app) }
    }

    fn clipboard_sequence(&self) -> Option<u64> {
        PlatformClipboard::default().sequence().ok()
    }

    fn press_paste(&self, _: &App) -> bool {
        press_with_control(VK_V)
    }
}

/// Press Control and one key in the window that has focus.
fn press_with_control(code: u16) -> bool {
    let sent = send(&[
        key(VK_CONTROL, false),
        key(code, false),
        key(code, true),
        key(VK_CONTROL, true),
    ]);
    if sent != 4 {
        // Never leave a key down.
        send(&[key(code, true), key(VK_CONTROL, true)]);
    }
    sent == 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_process_has_an_integrity_level_and_is_never_a_target() {
        // SAFETY: a pseudo-handle that needs no closing.
        assert!(integrity(unsafe { GetCurrentProcess() }).is_some_and(|level| level >= 0x1000));
        assert!(executable(std::process::id()).is_some());
        assert_eq!(describe(std::ptr::null_mut()), None);
    }

    /// Pastes synthetic text into a scratch Notepad document and saves it.
    /// Takes over the screen and the clipboard, so it needs
    /// ATRIVEO_PASTE_TESTS=1 (set on CI runners).
    #[test]
    fn paste_reaches_a_real_app() {
        use super::super::wait_until;
        use std::time::Duration;
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_S;

        if std::env::var("ATRIVEO_PASTE_TESTS").as_deref() != Ok("1") {
            return;
        }
        let step = Duration::from_millis(200);
        let marker = "ATRIVEO-SYNTHETIC-PASTE-TEST";
        let file = std::env::temp_dir().join("atriveo-paste-test.txt");
        std::fs::write(&file, "").unwrap();
        let mut editor = std::process::Command::new("notepad.exe")
            .arg(&file)
            .spawn()
            .unwrap();
        // SAFETY: no preconditions.
        let front = || describe(unsafe { GetForegroundWindow() });
        let opened = wait_until(Duration::from_secs(20), step, || {
            front().is_some_and(|app| app.identity.eq_ignore_ascii_case("notepad.exe"))
        });
        if !opened {
            let _ = editor.kill().and_then(|()| editor.wait());
            eprintln!("PASTE TEST SKIPPED: Notepad never came to the front on this runner");
            return;
        }
        std::thread::sleep(Duration::from_secs(2));
        PlatformClipboard::default().write_text(marker).unwrap();
        assert!(press_with_control(VK_V));
        std::thread::sleep(Duration::from_secs(1));
        assert!(press_with_control(VK_S));
        let saved = wait_until(Duration::from_secs(10), step, || {
            std::fs::read_to_string(&file)
                .is_ok_and(|text| text.trim_start_matches('\u{feff}') == marker)
        });
        let _ = editor.kill().and_then(|()| editor.wait());
        let _ = std::fs::remove_file(&file);
        assert!(saved, "Notepad did not receive exactly one paste");
        eprintln!("PASTE TEST RAN: Notepad received and saved the text");
    }
}
