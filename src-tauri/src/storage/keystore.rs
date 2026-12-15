//! OS-protected storage for a dataset's key bundle (ADR 0003 and ADR 0004).
//!
//! - macOS: a generic password item in the Keychain, never synchronized.
//! - Windows: the bundle encrypted with current-user DPAPI, stored as a file
//!   in the app's private data directory.
//!
//! Neither protects against other software already running as the logged-in
//! user. Raw keys are never written to logs, the webview or project files.

use super::keys::KeyBundle;
use super::{Result, StorageError};
use std::path::PathBuf;

/// Where one dataset's key bundle lives.
pub struct KeyStore {
    /// Keychain service name (macOS) or envelope file stem (Windows).
    service: String,
    /// Dataset identifier (Keychain account name).
    dataset: String,
    #[cfg_attr(not(windows), allow(dead_code))]
    data_dir: PathBuf,
}

impl KeyStore {
    pub fn new(service: &str, dataset: &str, data_dir: PathBuf) -> Self {
        Self {
            service: service.to_owned(),
            dataset: dataset.to_owned(),
            data_dir,
        }
    }

    /// Store a bundle. Fails if one already exists, so an existing dataset's
    /// keys are never silently replaced.
    pub fn create(&self, bundle: &KeyBundle) -> Result<()> {
        match self.load() {
            Err(StorageError::KeyNotFound) => {
                #[cfg(test)]
                if memory::applies(self) {
                    return memory::store(self, &bundle.to_bytes());
                }
                platform::store(self, &bundle.to_bytes())
            }
            Ok(_) => Err(StorageError::KeyAlreadyExists),
            Err(other) => Err(other),
        }
    }

    pub fn load(&self) -> Result<KeyBundle> {
        #[cfg(test)]
        if memory::applies(self) {
            return KeyBundle::from_bytes(&memory::load(self)?);
        }
        let bytes = platform::load(self)?;
        KeyBundle::from_bytes(&bytes)
    }

    pub fn delete(&self) -> Result<()> {
        #[cfg(test)]
        if memory::applies(self) {
            memory::delete(self);
            return Ok(());
        }
        platform::delete(self)
    }
}

/// Test-only key store for services named `memory:...`, so tests that are
/// not about the OS key store never touch it.
#[cfg(test)]
mod memory {
    use super::{KeyStore, Result, StorageError};
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex, MutexGuard};

    type Keys = HashMap<(String, String), Vec<u8>>;
    static KEYS: LazyLock<Mutex<Keys>> = LazyLock::new(Mutex::default);

    fn keys() -> MutexGuard<'static, Keys> {
        KEYS.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
    fn name(store: &KeyStore) -> (String, String) {
        (store.service.clone(), store.dataset.clone())
    }
    pub(super) fn applies(store: &KeyStore) -> bool {
        store.service.starts_with("memory:")
    }
    pub(super) fn store(store: &KeyStore, bytes: &[u8]) -> Result<()> {
        keys().insert(name(store), bytes.to_vec());
        Ok(())
    }
    pub(super) fn load(store: &KeyStore) -> Result<Vec<u8>> {
        keys()
            .get(&name(store))
            .cloned()
            .ok_or(StorageError::KeyNotFound)
    }
    pub(super) fn delete(store: &KeyStore) {
        keys().remove(&name(store));
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use super::{KeyStore, Result, StorageError};
    use security_framework::passwords::{
        delete_generic_password_options, generic_password, set_generic_password_options,
    };
    use security_framework::passwords_options::PasswordOptions;
    use zeroize::Zeroizing;

    // errSecItemNotFound
    const NOT_FOUND: i32 = -25300;

    fn options(store: &KeyStore) -> PasswordOptions {
        let mut options = PasswordOptions::new_generic_password(&store.service, &store.dataset);
        // Never copy the key to other devices through iCloud Keychain.
        options.set_access_synchronized(Some(false));
        options
    }

    pub(super) fn store(store: &KeyStore, bytes: &[u8]) -> Result<()> {
        set_generic_password_options(bytes, options(store))
            .map_err(|_| StorageError::KeyStoreUnavailable)
    }

    pub(super) fn load(store: &KeyStore) -> Result<Zeroizing<Vec<u8>>> {
        match generic_password(options(store)) {
            Ok(bytes) => Ok(Zeroizing::new(bytes)),
            Err(error) if error.code() == NOT_FOUND => Err(StorageError::KeyNotFound),
            Err(_) => Err(StorageError::KeyStoreUnavailable),
        }
    }

    pub(super) fn delete(store: &KeyStore) -> Result<()> {
        match delete_generic_password_options(options(store)) {
            Ok(()) => Ok(()),
            Err(error) if error.code() == NOT_FOUND => Ok(()),
            Err(_) => Err(StorageError::KeyStoreUnavailable),
        }
    }
}

#[cfg(windows)]
mod platform {
    use super::{KeyStore, Result, StorageError};
    use std::fs;
    use std::io::Write;
    use std::path::PathBuf;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    };
    use zeroize::Zeroizing;

    const ENVELOPE_MAGIC: &[u8; 8] = b"ATRVKEY\0";

    fn envelope_path(store: &KeyStore) -> PathBuf {
        store
            .data_dir
            .join(format!("{}.{}.keyenvelope", store.service, store.dataset))
    }

    /// Run a DPAPI call and copy its LocalAlloc'd output into Rust memory.
    fn dpapi(
        input: &[u8],
        call: impl FnOnce(*const CRYPT_INTEGER_BLOB, *mut CRYPT_INTEGER_BLOB) -> i32,
    ) -> Result<Zeroizing<Vec<u8>>> {
        let input_blob = CRYPT_INTEGER_BLOB {
            cbData: u32::try_from(input.len()).map_err(|_| StorageError::UnsupportedFormat)?,
            pbData: input.as_ptr().cast_mut(),
        };
        let mut output_blob = CRYPT_INTEGER_BLOB::default();
        if call(&input_blob, &mut output_blob) == 0 {
            return Err(StorageError::KeyStoreUnavailable);
        }
        // SAFETY: on success DPAPI returns a LocalAlloc'd buffer of cbData bytes.
        let output = unsafe {
            let bytes = std::slice::from_raw_parts(output_blob.pbData, output_blob.cbData as usize)
                .to_vec();
            std::ptr::write_bytes(output_blob.pbData, 0, output_blob.cbData as usize);
            LocalFree(output_blob.pbData.cast());
            bytes
        };
        Ok(Zeroizing::new(output))
    }

    pub(super) fn store(store: &KeyStore, bytes: &[u8]) -> Result<()> {
        // Current-user scope only: no CRYPTPROTECT_LOCAL_MACHINE flag.
        let protected = dpapi(bytes, |input, output| unsafe {
            CryptProtectData(
                input,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                output,
            )
        })?;
        let path = envelope_path(store);
        let temporary = path.with_extension("keyenvelope.tmp");
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        file.write_all(ENVELOPE_MAGIC)?;
        file.write_all(&protected)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, &path)?;
        Ok(())
    }

    pub(super) fn load(store: &KeyStore) -> Result<Zeroizing<Vec<u8>>> {
        let envelope = match fs::read(envelope_path(store)) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Err(StorageError::KeyNotFound);
            }
            Err(error) => return Err(error.into()),
        };
        let Some(protected) = envelope.strip_prefix(ENVELOPE_MAGIC.as_slice()) else {
            return Err(StorageError::UnsupportedFormat);
        };
        dpapi(protected, |input, output| unsafe {
            CryptUnprotectData(
                input,
                std::ptr::null_mut(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                output,
            )
        })
    }

    pub(super) fn delete(store: &KeyStore) -> Result<()> {
        match fs::remove_file(envelope_path(store)) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.into()),
        }
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
mod platform {
    use super::{KeyStore, Result, StorageError};
    use zeroize::Zeroizing;

    pub(super) fn store(_: &KeyStore, _: &[u8]) -> Result<()> {
        Err(StorageError::KeyStoreUnavailable)
    }
    pub(super) fn load(_: &KeyStore) -> Result<Zeroizing<Vec<u8>>> {
        Err(StorageError::KeyStoreUnavailable)
    }
    pub(super) fn delete(_: &KeyStore) -> Result<()> {
        Err(StorageError::KeyStoreUnavailable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Touches the real OS key store with a throwaway test-only item, so it
    /// only runs when ATRIVEO_KEYSTORE_TESTS=1 (set in CI).
    #[test]
    fn stores_loads_and_deletes_a_bundle_in_the_os_key_store() {
        if std::env::var("ATRIVEO_KEYSTORE_TESTS").as_deref() != Ok("1") {
            eprintln!("skipped: set ATRIVEO_KEYSTORE_TESTS=1 to use the OS key store");
            return;
        }
        let dir = std::env::temp_dir().join(format!("atriveo-keystore-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = KeyStore::new(
            "com.atriveo.workspace.test",
            &format!("synthetic-{}", std::process::id()),
            dir.clone(),
        );
        let _ = store.delete();
        assert!(matches!(store.load(), Err(StorageError::KeyNotFound)));

        let bundle = KeyBundle::generate().unwrap();
        store.create(&bundle).unwrap();
        let loaded = store.load().unwrap();
        assert_eq!(loaded.database.expose(), bundle.database.expose());
        assert_eq!(loaded.attachments.expose(), bundle.attachments.expose());

        // An existing dataset's keys are never replaced.
        assert!(store.create(&KeyBundle::generate().unwrap()).is_err());
        assert_eq!(
            store.load().unwrap().database.expose(),
            bundle.database.expose()
        );

        store.delete().unwrap();
        assert!(matches!(store.load(), Err(StorageError::KeyNotFound)));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
