//! In-memory key material. Keys are wiped from memory on drop (best effort:
//! this cannot prevent copies in swap or crash dumps).

use super::{Result, StorageError};
use zeroize::Zeroize;

pub const KEY_LEN: usize = 32;
const BUNDLE_VERSION: u8 = 1;
pub const BUNDLE_LEN: usize = 1 + 2 * KEY_LEN;

/// A 256-bit symmetric key.
pub struct SecretKey([u8; KEY_LEN]);

impl SecretKey {
    /// Generate a key from the operating system's random number generator.
    pub fn generate() -> Result<Self> {
        let mut bytes = [0u8; KEY_LEN];
        getrandom::fill(&mut bytes).map_err(|_| StorageError::Random)?;
        Ok(Self(bytes))
    }

    pub fn from_bytes(bytes: [u8; KEY_LEN]) -> Self {
        Self(bytes)
    }

    pub(crate) fn expose(&self) -> &[u8; KEY_LEN] {
        &self.0
    }
}

impl Drop for SecretKey {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl std::fmt::Debug for SecretKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("SecretKey(..)")
    }
}

/// The independent keys for one dataset: database pages and attachment files.
/// Generated separately; neither is derived from the other.
#[derive(Debug)]
pub struct KeyBundle {
    pub database: SecretKey,
    pub attachments: SecretKey,
}

impl KeyBundle {
    pub fn generate() -> Result<Self> {
        Ok(Self {
            database: SecretKey::generate()?,
            attachments: SecretKey::generate()?,
        })
    }

    /// Versioned serialization handed to the OS key store. The returned
    /// buffer is wiped on drop.
    pub fn to_bytes(&self) -> zeroize::Zeroizing<Vec<u8>> {
        let mut out = zeroize::Zeroizing::new(Vec::with_capacity(BUNDLE_LEN));
        out.push(BUNDLE_VERSION);
        out.extend_from_slice(self.database.expose());
        out.extend_from_slice(self.attachments.expose());
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != BUNDLE_LEN {
            return Err(StorageError::UnsupportedFormat);
        }
        if bytes[0] != BUNDLE_VERSION {
            return Err(StorageError::UnsupportedFormat);
        }
        let mut database = [0u8; KEY_LEN];
        let mut attachments = [0u8; KEY_LEN];
        database.copy_from_slice(&bytes[1..1 + KEY_LEN]);
        attachments.copy_from_slice(&bytes[1 + KEY_LEN..]);
        let bundle = Self {
            database: SecretKey::from_bytes(database),
            attachments: SecretKey::from_bytes(attachments),
        };
        database.zeroize();
        attachments.zeroize();
        Ok(bundle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_keys_are_independent_and_round_trip() {
        let bundle = KeyBundle::generate().unwrap();
        assert_ne!(bundle.database.expose(), bundle.attachments.expose());
        assert_ne!(bundle.database.expose(), &[0u8; KEY_LEN]);
        let restored = KeyBundle::from_bytes(&bundle.to_bytes()).unwrap();
        assert_eq!(restored.database.expose(), bundle.database.expose());
        assert_eq!(restored.attachments.expose(), bundle.attachments.expose());
    }

    #[test]
    fn malformed_bundles_are_rejected() {
        let good = KeyBundle::generate().unwrap().to_bytes();
        let mut wrong_version = good.to_vec();
        wrong_version[0] = 2;
        for bad in [&[][..], &good[..BUNDLE_LEN - 1], &wrong_version[..]] {
            assert!(KeyBundle::from_bytes(bad).is_err());
        }
    }

    #[test]
    fn debug_output_never_shows_key_bytes() {
        let key = SecretKey::from_bytes([0xAB; KEY_LEN]);
        assert_eq!(format!("{key:?}"), "SecretKey(..)");
    }
}
