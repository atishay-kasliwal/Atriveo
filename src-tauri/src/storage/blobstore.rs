//! Encrypted attachment files (storage-security.md, "Attachment commit protocol").
//!
//! Files are written encrypted to `staging/`, flushed, then renamed into
//! `blobs/` under a random ID. The database row that references a blob is
//! committed afterwards, so a crash in between leaves only an unreferenced
//! file, which [`BlobStore::reconcile`] removes on the next open. File names
//! are random and never derived from content.

use super::blob;
use super::keys::SecretKey;
use super::{Result, StorageError};
use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

const ID_BYTES: usize = 16;

pub struct BlobStore {
    blobs: PathBuf,
    staging: PathBuf,
    leases: Mutex<Leases>,
}

/// While any lease is active, deleted attachment files stay on disk and are
/// removed when the last lease ends.
#[derive(Default)]
struct Leases {
    active: usize,
    deferred: HashSet<String>,
}

/// Keeps the attachment files a backup snapshot refers to on disk until the
/// backup has read them. A privacy purge does not wait for leases.
pub struct BlobLease(Arc<BlobStore>);

impl Drop for BlobLease {
    fn drop(&mut self) {
        let deferred = {
            let mut leases = self.0.leases();
            leases.active -= 1;
            if leases.active > 0 {
                return;
            }
            std::mem::take(&mut leases.deferred)
        };
        for id in deferred {
            // A file that can't be removed now is unreferenced, so the next
            // open removes it.
            let _ = self.0.remove(&id);
        }
    }
}

/// A blob that is durably on disk but not yet referenced by the database.
#[derive(Debug)]
pub struct StagedBlob {
    pub id: String,
    pub plain_len: u64,
}

pub fn new_id() -> Result<String> {
    let mut bytes = [0u8; ID_BYTES];
    getrandom::fill(&mut bytes).map_err(|_| StorageError::Random)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// IDs come from the database; reject anything that is not exactly our own
/// format so an ID can never name a path outside the blob directory.
pub(crate) fn validate_id(id: &str) -> Result<()> {
    if id.len() == ID_BYTES * 2
        && id
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        Ok(())
    } else {
        Err(StorageError::InvalidInput)
    }
}

fn context(id: &str) -> Vec<u8> {
    format!("atriveo-blob:{id}").into_bytes()
}

pub(crate) fn private_dir(path: &Path) -> Result<()> {
    fs::create_dir_all(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

/// Flush a directory entry so a completed rename survives power loss where
/// the platform supports it (not available on Windows).
pub(crate) fn sync_dir(path: &Path) {
    #[cfg(unix)]
    if let Ok(directory) = File::open(path) {
        let _ = directory.sync_all();
    }
    #[cfg(not(unix))]
    let _ = path;
}

impl BlobStore {
    pub fn open(root: &Path) -> Result<Self> {
        let store = Self {
            blobs: root.join("blobs"),
            staging: root.join("staging"),
            leases: Mutex::default(),
        };
        private_dir(&store.blobs)?;
        private_dir(&store.staging)?;
        Ok(store)
    }

    fn leases(&self) -> MutexGuard<'_, Leases> {
        self.leases
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn lease(self: &Arc<Self>) -> BlobLease {
        self.leases().active += 1;
        BlobLease(Arc::clone(self))
    }

    /// A private file for a backup snapshot. Anything left in this folder
    /// after a crash is removed on the next open.
    pub(crate) fn snapshot_path(&self) -> Result<PathBuf> {
        Ok(self.staging.join(format!("{}.snapshot", new_id()?)))
    }

    fn path(&self, id: &str) -> Result<PathBuf> {
        validate_id(id)?;
        Ok(self.blobs.join(id))
    }

    /// Encrypt `input` into a new blob file and make it durable.
    pub fn stage(&self, key: &SecretKey, input: &mut impl Read) -> Result<StagedBlob> {
        let id = new_id()?;
        let staging_path = self.staging.join(format!("{id}.tmp"));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let result = (|| {
            let file = options.open(&staging_path)?;
            let mut writer = BufWriter::new(file);
            let plain_len = blob::encrypt(key, &context(&id), input, &mut writer)?;
            let file = writer.into_inner().map_err(|error| error.into_error())?;
            file.sync_all()?;
            drop(file);
            fs::rename(&staging_path, self.path(&id)?)?;
            sync_dir(&self.blobs);
            Ok(plain_len)
        })();
        match result {
            Ok(plain_len) => Ok(StagedBlob { id, plain_len }),
            Err(error) => {
                let _ = fs::remove_file(&staging_path);
                Err(error)
            }
        }
    }

    /// Decrypt a blob into `output`. Authentication failure or a missing file
    /// is reported; the caller must discard partial output on error.
    pub fn read(&self, key: &SecretKey, id: &str, output: &mut impl Write) -> Result<u64> {
        let file = match File::open(self.path(id)?) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Err(StorageError::BlobMissing);
            }
            Err(error) => return Err(error.into()),
        };
        blob::decrypt(key, &context(id), &mut BufReader::new(file), output)
    }

    pub fn remove(&self, id: &str) -> Result<()> {
        let path = self.path(id)?;
        {
            let mut leases = self.leases();
            if leases.active > 0 {
                leases.deferred.insert(id.to_owned());
                return Ok(());
            }
        }
        match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.into()),
        }
    }

    /// Remove interrupted staging files and blob files the database does not
    /// reference. Returns how many files were removed.
    pub fn reconcile(&self, referenced: &HashSet<String>) -> Result<usize> {
        let mut removed = 0;
        for entry in fs::read_dir(&self.staging)? {
            let entry = entry?;
            fs::remove_file(entry.path())?;
            removed += 1;
        }
        for entry in fs::read_dir(&self.blobs)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if !referenced.contains(&name) {
                fs::remove_file(entry.path())?;
                removed += 1;
            }
        }
        if removed > 0 {
            sync_dir(&self.blobs);
        }
        Ok(removed)
    }

    pub fn exists(&self, id: &str) -> bool {
        self.path(id).map(|path| path.is_file()).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("atriveo-blobstore-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        path
    }

    #[test]
    fn stages_reads_and_removes_blobs() {
        let root = temp("basic");
        let store = BlobStore::open(&root).unwrap();
        let key = SecretKey::generate().unwrap();
        let plain: Vec<u8> = (0..200_000u32).map(|n| (n % 251) as u8).collect();
        let staged = store.stage(&key, &mut &plain[..]).unwrap();
        assert_eq!(staged.plain_len, plain.len() as u64);
        assert!(store.exists(&staged.id));
        assert_eq!(fs::read_dir(root.join("staging")).unwrap().count(), 0);

        let mut out = Vec::new();
        store.read(&key, &staged.id, &mut out).unwrap();
        assert_eq!(out, plain);

        store.remove(&staged.id).unwrap();
        assert!(matches!(
            store.read(&key, &staged.id, &mut Vec::new()),
            Err(StorageError::BlobMissing)
        ));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_lease_defers_deletion_until_the_last_one_ends() {
        let root = temp("lease");
        let store = Arc::new(BlobStore::open(&root).unwrap());
        let key = SecretKey::generate().unwrap();
        let staged = store.stage(&key, &mut &b"synthetic"[..]).unwrap();
        let (first, second) = (store.lease(), store.lease());
        store.remove(&staged.id).unwrap();
        assert!(store.exists(&staged.id));
        drop(first);
        assert!(store.exists(&staged.id));
        drop(second);
        assert!(!store.exists(&staged.id));

        // A purge removes files even while a lease is active.
        let staged = store.stage(&key, &mut &b"synthetic"[..]).unwrap();
        let lease = store.lease();
        store.reconcile(&HashSet::new()).unwrap();
        assert!(!store.exists(&staged.id));
        drop(lease);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn rejects_ids_that_could_escape_the_blob_directory() {
        let root = temp("ids");
        let store = BlobStore::open(&root).unwrap();
        let key = SecretKey::generate().unwrap();
        for id in [
            "../settings.json",
            "",
            "ABCDEF0123456789abcdef0123456789",
            "0123",
            "../../../../etc/passwd",
        ] {
            assert!(matches!(
                store.read(&key, id, &mut Vec::new()),
                Err(StorageError::InvalidInput)
            ));
            assert!(store.remove(id).is_err());
        }
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_blob_moved_to_another_id_fails_authentication() {
        let root = temp("moved");
        let store = BlobStore::open(&root).unwrap();
        let key = SecretKey::generate().unwrap();
        let first = store.stage(&key, &mut &b"synthetic one"[..]).unwrap();
        let second = store.stage(&key, &mut &b"synthetic two"[..]).unwrap();
        fs::copy(
            root.join("blobs").join(&first.id),
            root.join("blobs").join(&second.id),
        )
        .unwrap();
        assert!(matches!(
            store.read(&key, &second.id, &mut Vec::new()),
            Err(StorageError::Authentication)
        ));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn reconcile_removes_interrupted_and_unreferenced_files_only() {
        let root = temp("reconcile");
        let store = BlobStore::open(&root).unwrap();
        let key = SecretKey::generate().unwrap();
        let kept = store.stage(&key, &mut &b"referenced"[..]).unwrap();
        let orphan = store.stage(&key, &mut &b"crash before commit"[..]).unwrap();
        fs::write(root.join("staging").join("interrupted.tmp"), b"partial").unwrap();

        let referenced = HashSet::from([kept.id.clone()]);
        assert_eq!(store.reconcile(&referenced).unwrap(), 2);
        assert!(store.exists(&kept.id));
        assert!(!store.exists(&orphan.id));
        assert_eq!(fs::read_dir(root.join("staging")).unwrap().count(), 0);
        fs::remove_dir_all(&root).unwrap();
    }
}
