//! Global summon shortcut (#56).
//!
//! Off until the user picks one. A shortcut must use Control, Option/Alt or
//! Command/Windows, so it can never swallow ordinary typing, and common
//! system and editing shortcuts are refused. If another app already owns
//! the combination, registration fails and the user is told it is in use.

use std::str::FromStr;
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut};

const MAX_LEN: usize = 64;

#[derive(Debug, PartialEq, Eq)]
pub enum ShortcutError {
    Invalid,
    NeedsModifier,
    Reserved,
}

/// Combinations the OS or nearly every app already uses.
fn reserved(shortcut: &Shortcut) -> bool {
    let mods = shortcut.mods;
    let key = shortcut.key;
    let primary = if cfg!(target_os = "macos") {
        Modifiers::SUPER
    } else {
        Modifiers::CONTROL
    };
    let editing = [
        Code::KeyA,
        Code::KeyC,
        Code::KeyF,
        Code::KeyN,
        Code::KeyO,
        Code::KeyP,
        Code::KeyQ,
        Code::KeyS,
        Code::KeyV,
        Code::KeyW,
        Code::KeyX,
        Code::KeyZ,
        Code::Tab,
    ];
    let control_alt = Modifiers::CONTROL | Modifiers::ALT;
    // Window switching and quitting, and Control-Alt-Delete.
    let system = (mods == Modifiers::ALT && matches!(key, Code::Tab | Code::F4))
        || (mods == control_alt && key == Code::Delete);
    // macOS Spotlight and input sources; Windows clipboard history, lock
    // screen and desktop.
    let space = key == Code::Space && (mods == Modifiers::SUPER || mods == Modifiers::CONTROL);
    let windows = mods == Modifiers::SUPER && matches!(key, Code::KeyV | Code::KeyL | Code::KeyD);
    let os = space || windows;
    (mods == primary && editing.contains(&key)) || system || os
}

/// Parse a shortcut the user chose and return it, or why it can't be used.
pub fn parse(text: &str) -> Result<Shortcut, ShortcutError> {
    if text.is_empty() || text.len() > MAX_LEN || text.chars().any(char::is_control) {
        return Err(ShortcutError::Invalid);
    }
    let parsed = Shortcut::from_str(text);
    let shortcut = parsed.map_err(|_| ShortcutError::Invalid)?;
    let needed = Modifiers::CONTROL | Modifiers::ALT | Modifiers::SUPER;
    if !shortcut.mods.intersects(needed) {
        return Err(ShortcutError::NeedsModifier);
    }
    if reserved(&shortcut) {
        return Err(ShortcutError::Reserved);
    }
    Ok(shortcut)
}

/// The stored form of a valid shortcut, for example `shift+super+KeyK`.
pub fn canonical(text: &str) -> Result<String, ShortcutError> {
    parse(text).map(Shortcut::into_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_modified_shortcuts_and_stores_them_canonically() {
        assert_eq!(
            canonical("Shift+Alt+KeyK").unwrap(),
            canonical("alt+shift+KeyK").unwrap()
        );
        assert!(canonical("CmdOrCtrl+Shift+Space").is_ok());
        assert!(canonical("Control+Alt+KeyB").is_ok());
        assert_eq!(parse("CmdOrCtrl+Shift+Space").unwrap().key, Code::Space);
    }

    #[test]
    fn refuses_shortcuts_that_would_swallow_typing_or_system_keys() {
        for text in ["KeyK", "Shift+KeyK", "Space", "F5"] {
            assert_eq!(parse(text), Err(ShortcutError::NeedsModifier), "{text}");
        }
        for text in [
            "CmdOrCtrl+KeyC",
            "CmdOrCtrl+KeyV",
            "CmdOrCtrl+KeyQ",
            "Alt+Tab",
            "Alt+F4",
            "Control+Alt+Delete",
            "Super+Space",
            "Super+KeyV",
        ] {
            assert_eq!(parse(text), Err(ShortcutError::Reserved), "{text}");
        }
        for text in ["", "Ctrl+", "Ctrl+Shift+C+A", "Ctrl+Bogus", "Ctrl+\u{0}"] {
            assert_eq!(parse(text), Err(ShortcutError::Invalid), "{text:?}");
        }
        assert_eq!(parse(&"Ctrl+".repeat(20)), Err(ShortcutError::Invalid));
    }
}
