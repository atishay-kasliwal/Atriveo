//! Encrypted local storage foundation (ADR 0003 and ADR 0004).
//!
//! This is the stage 2 build spike: an encrypted SQLCipher database,
//! authenticated attachment streams and OS-protected key storage. It is
//! exercised by tests only and is not yet wired into the running app. No
//! clipboard content is captured or stored.

pub mod blob;
pub mod database;
pub mod keys;
pub mod keystore;

/// Content-free storage errors. Messages never include payloads, paths or keys.
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("the key is wrong or the encrypted database is damaged")]
    WrongKeyOrDamaged,
    #[error("database operation failed")]
    Database(#[from] rusqlite::Error),
    #[error("encrypted data failed authentication")]
    Authentication,
    #[error("encrypted data is truncated or has unexpected trailing bytes")]
    Framing,
    #[error("unsupported encrypted format version")]
    UnsupportedFormat,
    #[error("storage I/O failed")]
    Io(#[from] std::io::Error),
    #[error("the operating system key store is unavailable")]
    KeyStoreUnavailable,
    #[error("no key is stored for this dataset")]
    KeyNotFound,
    #[error("keys already exist for this dataset and will not be replaced")]
    KeyAlreadyExists,
    #[error("the operating system random number generator failed")]
    Random,
}

pub type Result<T> = std::result::Result<T, StorageError>;
