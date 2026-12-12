//! Windows clipboard adapter (#36, #66) using the Win32 clipboard API.
//!
//! - Change detection uses `GetClipboardSequenceNumber`, which never reads
//!   contents. (A format listener window is a later power optimisation,
//!   tracked in #66; polling is bounded by the coordinator's interval.)
//! - Privacy formats are checked with `IsClipboardFormatAvailable` *before*
//!   the clipboard is opened; marked content is never read:
//!   `ExcludeClipboardContentFromMonitorProcessing` → concealed,
//!   `CanIncludeInClipboardHistory` / `CanUploadToCloudClipboard` = 0 →
//!   transient.
//! - The clipboard is held open only while copying bytes into memory, with
//!   a few short retries when another app holds it.
//! - Images offered only as `CF_DIB` (without a `PNG` format) are not yet
//!   captured and count as unsupported.

use super::policy::MAX_EVENT_BYTES;
use super::{Clipboard, ClipboardError, Representation, Signals, Snapshot};
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use windows_sys::Win32::Foundation::{CloseHandle, GlobalFree, HANDLE};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber,
    IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{
    GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock,
};
use windows_sys::Win32::System::Ole::{CF_HDROP, CF_UNICODETEXT};
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::Shell::DragQueryFileW;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn register(name: &str) -> u32 {
    let name = wide(name);
    // SAFETY: NUL-terminated UTF-16 string.
    unsafe { RegisterClipboardFormatW(name.as_ptr()) }
}

struct Formats {
    exclude: u32,
    history: u32,
    cloud: u32,
    html: u32,
    rtf: u32,
    png: u32,
}

impl Formats {
    fn get() -> Self {
        Self {
            exclude: register("ExcludeClipboardContentFromMonitorProcessing"),
            history: register("CanIncludeInClipboardHistory"),
            cloud: register("CanUploadToCloudClipboard"),
            html: register("HTML Format"),
            rtf: register("Rich Text Format"),
            png: register("PNG"),
        }
    }
}

fn available(format: u32) -> bool {
    // SAFETY: no preconditions; does not open the clipboard.
    format != 0 && unsafe { IsClipboardFormatAvailable(format) } != 0
}

/// Closes the clipboard when dropped.
struct Open;

impl Open {
    fn acquire() -> Result<Self, ClipboardError> {
        for attempt in 0..5 {
            // SAFETY: a null owner window is allowed.
            if unsafe { OpenClipboard(std::ptr::null_mut()) } != 0 {
                return Ok(Self);
            }
            std::thread::sleep(std::time::Duration::from_millis(10 * (attempt + 1)));
        }
        Err(ClipboardError::Busy)
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        // SAFETY: we opened it.
        unsafe { CloseClipboard() };
    }
}

/// Copy a global-memory clipboard handle's bytes (bounded).
fn bytes(_open: &Open, format: u32) -> Option<Vec<u8>> {
    // SAFETY: the clipboard is open; the handle is owned by the clipboard and
    // is only read between GlobalLock and GlobalUnlock.
    unsafe {
        let handle = GetClipboardData(format);
        if handle.is_null() {
            return None;
        }
        let size = GlobalSize(handle);
        if size == 0 || size > MAX_EVENT_BYTES {
            return None;
        }
        let pointer = GlobalLock(handle) as *const u8;
        if pointer.is_null() {
            return None;
        }
        let copy = std::slice::from_raw_parts(pointer, size).to_vec();
        GlobalUnlock(handle);
        Some(copy)
    }
}

fn dword_is_zero(open: &Open, format: u32) -> bool {
    available(format) && bytes(open, format).is_some_and(|b| b.len() >= 4 && b[..4] == [0, 0, 0, 0])
}

fn unicode_text(open: &Open) -> Option<String> {
    let raw = bytes(open, u32::from(CF_UNICODETEXT))?;
    let (pairs, _) = raw.as_chunks::<2>();
    let units: Vec<u16> = pairs
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .take_while(|unit| *unit != 0)
        .collect();
    String::from_utf16(&units).ok()
}

fn file_uris(_open: &Open) -> Vec<String> {
    let mut uris = Vec::new();
    // SAFETY: the clipboard is open; HDROP is read-only and owned by it.
    unsafe {
        let drop = GetClipboardData(u32::from(CF_HDROP));
        if drop.is_null() {
            return uris;
        }
        let count = DragQueryFileW(drop, u32::MAX, std::ptr::null_mut(), 0);
        for index in 0..count.min(1_000) {
            let len = DragQueryFileW(drop, index, std::ptr::null_mut(), 0);
            if len == 0 || len > 32_767 {
                continue;
            }
            let mut buffer = vec![0u16; len as usize + 1];
            let written = DragQueryFileW(drop, index, buffer.as_mut_ptr(), len + 1);
            let path = OsString::from_wide(&buffer[..written as usize]);
            if let Some(path) = path.to_str() {
                // References only: file contents are never read.
                let mut uri = String::from("file:///");
                for c in path.replace('\\', "/").chars() {
                    match c {
                        ' ' => uri.push_str("%20"),
                        '%' => uri.push_str("%25"),
                        '#' => uri.push_str("%23"),
                        '?' => uri.push_str("%3F"),
                        _ => uri.push(c),
                    }
                }
                uris.push(uri);
            }
        }
    }
    uris
}

fn foreground_executable() -> Option<String> {
    // SAFETY: plain Win32 queries with checked handles.
    unsafe {
        let window = GetForegroundWindow();
        if window.is_null() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(window, &mut pid);
        if pid == 0 {
            return None;
        }
        let process: HANDLE = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }
        let mut buffer = vec![0u16; 1024];
        let mut size = buffer.len() as u32;
        let ok =
            QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, buffer.as_mut_ptr(), &mut size);
        CloseHandle(process);
        if ok == 0 {
            return None;
        }
        let path = OsString::from_wide(&buffer[..size as usize]);
        std::path::Path::new(&path)
            .file_name()
            .and_then(|name| name.to_str())
            .map(str::to_owned)
    }
}

#[derive(Default)]
pub struct WindowsClipboard;

impl Clipboard for WindowsClipboard {
    fn sequence(&mut self) -> Result<u64, ClipboardError> {
        // SAFETY: no preconditions. 0 means no access (for example a locked
        // or non-interactive session).
        match unsafe { GetClipboardSequenceNumber() } {
            0 => Err(ClipboardError::Unavailable),
            sequence => Ok(u64::from(sequence)),
        }
    }

    fn read(&mut self) -> Result<Snapshot, ClipboardError> {
        let formats = Formats::get();
        let sequence = self.sequence()?;
        let source_app = foreground_executable();
        let concealed = available(formats.exclude);
        if concealed {
            // Never opened, never read.
            return Ok(Snapshot {
                sequence,
                representations: Vec::new(),
                signals: Signals {
                    concealed: true,
                    transient: false,
                },
                source_app,
            });
        }
        let open = Open::acquire()?;
        let transient =
            dword_is_zero(&open, formats.history) || dword_is_zero(&open, formats.cloud);
        if transient {
            return Ok(Snapshot {
                sequence,
                representations: Vec::new(),
                signals: Signals {
                    concealed: false,
                    transient: true,
                },
                source_app,
            });
        }
        let mut representations = Vec::new();
        if available(u32::from(CF_HDROP)) {
            let uris = file_uris(&open);
            if !uris.is_empty() {
                representations.push(Representation {
                    format: "text/uri-list".into(),
                    data: (uris.join("\r\n") + "\r\n").into_bytes(),
                });
            }
        }
        if let Some(text) = unicode_text(&open) {
            representations.push(Representation {
                format: "text/plain".into(),
                data: text.into_bytes(),
            });
        }
        for (format, mime) in [
            (formats.html, "text/html"),
            (formats.rtf, "text/rtf"),
            (formats.png, "image/png"),
        ] {
            if available(format)
                && let Some(data) = bytes(&open, format)
            {
                representations.push(Representation {
                    format: mime.into(),
                    data,
                });
            }
        }
        drop(open);
        Ok(Snapshot {
            sequence,
            representations,
            signals: Signals::default(),
            source_app,
        })
    }

    fn write_text(&mut self, text: &str) -> Result<u64, ClipboardError> {
        let units = wide(text);
        let size = units.len() * 2;
        let open = Open::acquire()?;
        // SAFETY: standard clipboard write; on failure the allocation is
        // freed, on success the clipboard owns it.
        unsafe {
            if EmptyClipboard() == 0 {
                return Err(ClipboardError::Busy);
            }
            let memory = GlobalAlloc(GMEM_MOVEABLE, size);
            if memory.is_null() {
                return Err(ClipboardError::Busy);
            }
            let pointer = GlobalLock(memory) as *mut u16;
            if pointer.is_null() {
                GlobalFree(memory);
                return Err(ClipboardError::Busy);
            }
            std::ptr::copy_nonoverlapping(units.as_ptr(), pointer, units.len());
            GlobalUnlock(memory);
            if SetClipboardData(u32::from(CF_UNICODETEXT), memory).is_null() {
                GlobalFree(memory);
                return Err(ClipboardError::Busy);
            }
        }
        drop(open);
        self.sequence()
    }
}
