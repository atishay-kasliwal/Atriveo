//! Encrypted local storage foundation (ADR 0003 and ADR 0004).
//!
//! An encrypted SQLCipher database, authenticated attachment streams,
//! OS-protected key storage, and passphrase-protected backups (#59).

pub mod active;
pub mod backup;
pub mod blob;
pub mod blobstore;
pub mod database;
pub mod diagnostics;
pub mod history;
pub mod keys;
pub mod keystore;
pub mod recovery;
pub mod schema;
pub mod service;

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
    #[error("the history was created by a newer version of Atriveo")]
    NewerSchema,
    #[error("invalid request")]
    InvalidInput,
    #[error("item not found")]
    NotFound,
    #[error("an attachment file is missing")]
    BlobMissing,
    #[error("stored data is inconsistent")]
    Damaged,
    #[error("history exists but its keys are missing; recovery is required")]
    KeysMissing,
    #[error("a privacy change happened while this write was in progress")]
    Superseded,
    #[error("the item changed since it was opened")]
    Conflict,
    #[error("the backup passphrase is wrong or the backup header is damaged")]
    WrongPassphrase,
    #[error("the file is not an Atriveo backup")]
    NotABackup,
    #[error("another backup or restore is running")]
    Busy,
}

pub type Result<T> = std::result::Result<T, StorageError>;
