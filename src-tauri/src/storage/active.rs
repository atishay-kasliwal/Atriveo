//! Which history is in use (#59).
//!
//! A restore never overwrites history in place. It builds a complete new
//! history in its own folder, with its own keys, and then switches to it by
//! replacing one small file, [`POINTER_FILE`], in a single atomic rename.
//! Before that rename the old history is active; after it the new one is.
//! The history that was active before is kept so the user can switch back.
//!
//! The first history lives directly in the data directory under the ID
//! [`DEFAULT`]; restored ones live in `history-<id>/`. Once the file exists
//! it is authoritative, so anything it does not name is left over from an
//! interrupted restore or a removal and can be deleted.

use super::blobstore::{sync_dir, validate_id};
use super::keystore::KeyStore;
use super::{Result, StorageError};
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

pub const POINTER_FILE: &str = "active-history.json";
pub const DEFAULT: &str = "default";
const FOLDER_PREFIX: &str = "history-";
const VERSION: u16 = 1;
const MAX_POINTER_BYTES: u64 = 4 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Active {
    version: u16,
    /// The history in use.
    pub active: String,
    /// The history that was in use before the last restore, if kept.
    pub other: Option<String>,
}

impl Default for Active {
    fn default() -> Self {
        Self::new(DEFAULT.to_owned(), None)
    }
}

impl Active {
    pub fn new(active: String, other: Option<String>) -> Self {
        Self {
            version: VERSION,
            active,
            other,
        }
    }

    fn names(&self, id: &str) -> bool {
        self.active == id || self.other.as_deref() == Some(id)
    }

    fn valid(&self) -> bool {
        let known = |id: &str| id == DEFAULT || validate_id(id).is_ok();
        self.version == VERSION
            && known(&self.active)
            && self
                .other
                .as_deref()
                .is_none_or(|other| known(other) && other != self.active)
    }
}

/// The ID in a `history-<id>` folder name.
pub fn generation_id(name: &str) -> Option<&str> {
    name.strip_prefix(FOLDER_PREFIX)
        .filter(|id| validate_id(id).is_ok())
}

/// Folder holding one history.
pub fn folder(base: &Path, id: &str) -> PathBuf {
    if id == DEFAULT {
        base.to_path_buf()
    } else {
        base.join(format!("{FOLDER_PREFIX}{id}"))
    }
}

fn generations(base: &Path) -> Result<Vec<String>> {
    let entries = match fs::read_dir(base) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let mut ids = Vec::new();
    for entry in entries {
        if let Some(id) = generation_id(&entry?.file_name().to_string_lossy()) {
            ids.push(id.to_owned());
        }
    }
    Ok(ids)
}

/// Read which history is active. An unreadable record, or restored
/// histories without a record, is `Damaged`: guessing could hide the user's
/// history behind an empty one.
pub fn load(base: &Path) -> Result<Active> {
    let path = base.join(POINTER_FILE);
    let metadata = match fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return if generations(base)?.is_empty() {
                Ok(Active::default())
            } else {
                Err(StorageError::Damaged)
            };
        }
        Err(error) => return Err(error.into()),
    };
    if !metadata.is_file() || metadata.len() > MAX_POINTER_BYTES {
        return Err(StorageError::Damaged);
    }
    serde_json::from_slice::<Active>(&fs::read(&path)?)
        .ok()
        .filter(Active::valid)
        .ok_or(StorageError::Damaged)
}

/// Atomically replace the record. This is the commit point of a restore.
pub fn store(base: &Path, active: &Active) -> Result<()> {
    if !active.valid() {
        return Err(StorageError::InvalidInput);
    }
    let bytes = serde_json::to_vec(active).map_err(|_| StorageError::InvalidInput)?;
    let temporary = base.join(format!("{POINTER_FILE}.tmp"));
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&temporary)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&temporary, base.join(POINTER_FILE))?;
    sync_dir(base);
    Ok(())
}

/// Delete one history, key first: without its key the rest is unreadable
/// even if removing the files is interrupted.
pub fn remove(base: &Path, id: &str, keystore: &KeyStore) -> Result<()> {
    keystore.delete()?;
    if id != DEFAULT {
        return match fs::remove_dir_all(folder(base, id)) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(error.into()),
            _ => Ok(()),
        };
    }
    for path in default_files(base)? {
        if path.is_dir() {
            fs::remove_dir_all(path)?;
        } else {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

/// The first history's files; it shares the data directory with other files.
fn default_files(base: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(base)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("history.") || name == "blobs" || name == "staging" {
            files.push(entry.path());
        }
    }
    Ok(files)
}

/// Delete every history the record does not name: an interrupted restore, or
/// a removal that did not finish. Only for use at launch, when no restore is
/// running. Without a record nothing is deleted.
pub fn remove_unnamed(
    base: &Path,
    active: &Active,
    keystore: impl Fn(&str) -> KeyStore,
) -> Result<usize> {
    if !base.join(POINTER_FILE).exists() {
        return Ok(0);
    }
    let mut unnamed = generations(base)?;
    if !default_files(base)?.is_empty() {
        unnamed.push(DEFAULT.to_owned());
    }
    unnamed.retain(|id| !active.names(id));
    for id in &unnamed {
        remove(base, id, &keystore(id))?;
    }
    Ok(unnamed.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &str = "0123456789abcdef0123456789abcdef";
    const SECOND: &str = "fedcba9876543210fedcba9876543210";

    fn temp(name: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("atriveo-active-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn defaults_then_round_trips() {
        let base = temp("round-trip");
        assert_eq!(load(&base).unwrap(), Active::default());
        let active = Active::new(FIRST.into(), Some(DEFAULT.into()));
        store(&base, &active).unwrap();
        assert_eq!(load(&base).unwrap(), active);
        assert_eq!(folder(&base, DEFAULT), base);
        assert_eq!(folder(&base, FIRST), base.join(format!("history-{FIRST}")));
        fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn unreadable_or_forged_records_are_damaged_never_defaulted() {
        let base = temp("damaged");
        for text in [
            "",
            "{",
            r#"{"version":2,"active":"default","other":null}"#,
            r#"{"version":1,"active":"../../elsewhere","other":null}"#,
            r#"{"version":1,"active":"default","other":"default"}"#,
            r#"{"version":1,"active":"default","other":null,"path":"/x"}"#,
        ] {
            fs::write(base.join(POINTER_FILE), text).unwrap();
            assert!(matches!(load(&base), Err(StorageError::Damaged)), "{text}");
        }
        fs::write(base.join(POINTER_FILE), vec![b' '; 5000]).unwrap();
        assert!(matches!(load(&base), Err(StorageError::Damaged)));

        // A lost record must not make a restored history look empty.
        fs::remove_file(base.join(POINTER_FILE)).unwrap();
        fs::create_dir(folder(&base, FIRST)).unwrap();
        assert!(matches!(load(&base), Err(StorageError::Damaged)));
        assert!(
            store(&base, &Active::new("../x".into(), None)).is_err(),
            "never writes a path"
        );
        fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn only_histories_the_record_does_not_name_are_removed() {
        let base = temp("unnamed");
        let keystore = |id: &str| KeyStore::new("memory:unnamed", id, base.clone());
        let fill = || {
            for id in [FIRST, SECOND] {
                fs::create_dir_all(folder(&base, id).join("blobs")).unwrap();
                fs::write(folder(&base, id).join("history.db"), b"x").unwrap();
            }
            fs::create_dir_all(base.join("blobs")).unwrap();
            fs::write(base.join("history.db"), b"x").unwrap();
            fs::write(base.join("settings.json"), b"{}").unwrap();
            fs::create_dir_all(base.join("recovery-1")).unwrap();
        };
        fill();
        // No record yet: nothing may be deleted.
        assert_eq!(
            remove_unnamed(&base, &Active::default(), keystore).unwrap(),
            0
        );
        assert!(folder(&base, FIRST).exists());

        let active = Active::new(FIRST.into(), Some(DEFAULT.into()));
        store(&base, &active).unwrap();
        assert_eq!(remove_unnamed(&base, &active, keystore).unwrap(), 1);
        assert!(folder(&base, FIRST).exists());
        assert!(!folder(&base, SECOND).exists());
        assert!(base.join("history.db").exists());

        let active = Active::new(FIRST.into(), None);
        store(&base, &active).unwrap();
        assert_eq!(remove_unnamed(&base, &active, keystore).unwrap(), 1);
        assert!(folder(&base, FIRST).join("history.db").exists());
        assert!(!base.join("history.db").exists());
        assert!(!base.join("blobs").exists());
        assert!(base.join("settings.json").exists());
        assert!(base.join("recovery-1").exists());
        assert_eq!(remove_unnamed(&base, &active, keystore).unwrap(), 0);
        fs::remove_dir_all(&base).unwrap();
    }
}
