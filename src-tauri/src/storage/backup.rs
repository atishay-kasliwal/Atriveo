//! Passphrase-protected backups (#59, storage-security.md).
//!
//! A backup is one file. Everything except a short header is inside a single
//! authenticated stream ([`blob::SealWriter`]), so truncation, reordering
//! and changes anywhere in the file are detected.
//!
//! File format, version 1 (integers are big-endian):
//!
//! | Bytes | Field |
//! |---|---|
//! | 8 | magic `ATRVBAK\0` |
//! | 1 | format version (1) |
//! | 4 + 4 + 4 | Argon2id memory (KiB), passes, lanes |
//! | 16 | random salt |
//! | 24 | random nonce |
//! | 48 | random backup key, sealed with the passphrase key |
//! | ... | the stream, under the backup key |
//!
//! The stream holds, in order: a JSON [`Manifest`]; the one-time key and the
//! bytes of an encrypted database copy; then each attachment's contents. The
//! device's own keys are never in the file, so a leaked backup passphrase
//! exposes that backup only, not the history on the device.
//!
//! Restoring treats the contents as untrusted even after they authenticate:
//! a file someone else made can be well formed and still hostile. Rows are
//! copied one by one into a new database with this app's own schema and are
//! validated on the way. Nothing in the file names a path, and nothing is
//! compressed, so a restore never needs much more space than the file.

use super::blob::{OpenReader, SealWriter};
use super::blobstore::{self, BlobStore, StagedBlob};
use super::database::EncryptedDatabase;
use super::history::{self, Category, DATABASE_FILE, Retention, Snapshot};
use super::keys::{KEY_LEN, KeyBundle, SecretKey};
use super::{Result, StorageError, recovery, schema};
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, Payload};
use chacha20poly1305::{KeyInit, XChaCha20Poly1305};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::Path;
use zeroize::Zeroizing;

pub const EXTENSION: &str = "atriveobackup";
pub const MIN_PASSPHRASE_CHARS: usize = 12;
pub const MAX_PASSPHRASE_BYTES: usize = 1024;

const MAGIC: &[u8; 8] = b"ATRVBAK\0";
const FORMAT_VERSION: u8 = 1;
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 24;
const PREAMBLE_LEN: usize = 8 + 1 + 12 + SALT_LEN;
const HEADER_LEN: usize = PREAMBLE_LEN + NONCE_LEN + KEY_LEN + 16;
/// Largest piece of a framed section.
const FRAME_LEN: usize = 64 * 1024;
const MAX_MANIFEST: usize = 256 * 1024;
/// The first schema version that could be backed up.
const OLDEST_SCHEMA: i64 = 6;
/// Formats per item the app can produce, with room for a kept original.
const MAX_ITEM_FORMATS: usize = 32;

/// Passphrase hashing cost, stored in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cost {
    memory_kib: u32,
    passes: u32,
    lanes: u32,
}

impl Cost {
    /// Four times the memory of RFC 9106's second recommended option: a
    /// backup file can be attacked offline for as long as it exists.
    pub const DEFAULT: Self = Self {
        memory_kib: 256 * 1024,
        passes: 3,
        lanes: 4,
    };

    /// Bounds for files from elsewhere, so opening one can't exhaust memory.
    fn acceptable(self) -> bool {
        (8 * 1024..=1024 * 1024).contains(&self.memory_kib)
            && (1..=10).contains(&self.passes)
            && (1..=8).contains(&self.lanes)
    }
}

/// Cheap hashing for tests that check behavior, not the cost.
#[cfg(test)]
pub(crate) const FAST: Cost = Cost {
    memory_kib: 8 * 1024,
    passes: 1,
    lanes: 1,
};

/// Check a passphrase for a new backup.
pub fn passphrase_is_acceptable(passphrase: &str) -> bool {
    passphrase.chars().count() >= MIN_PASSPHRASE_CHARS && passphrase.len() <= MAX_PASSPHRASE_BYTES
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Manifest {
    app_version: String,
    created_at: i64,
    schema_version: i64,
    attachments: u64,
    /// Workspace preferences, validated by the settings code on restore.
    preferences: Option<serde_json::Value>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BackupReport {
    pub items: u64,
    /// Attachments that were already missing or damaged on this device.
    pub unavailable: u64,
}

#[derive(Debug, Default)]
pub struct RestoreReport {
    pub items: u64,
    /// Attachments that were missing or damaged when the backup was made.
    pub unavailable: u64,
    pub created_at: i64,
    pub preferences: Option<serde_json::Value>,
}

fn passphrase_key(passphrase: &str, salt: &[u8], cost: Cost) -> Result<SecretKey> {
    let parameters = Params::new(cost.memory_kib, cost.passes, cost.lanes, Some(KEY_LEN))
        .map_err(|_| StorageError::UnsupportedFormat)?;
    let mut key = Zeroizing::new([0u8; KEY_LEN]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, parameters)
        .hash_password_into(passphrase.as_bytes(), salt, &mut *key)
        .map_err(|_| StorageError::UnsupportedFormat)?;
    Ok(SecretKey::from_bytes(*key))
}

fn stream_context(header: &[u8; HEADER_LEN]) -> Vec<u8> {
    [b"atriveo-backup:".as_slice(), header].concat()
}

/// A new random backup key, and the header that seals it.
fn seal_header(passphrase: &str, cost: Cost) -> Result<([u8; HEADER_LEN], SecretKey)> {
    let mut random = [0u8; SALT_LEN + NONCE_LEN];
    getrandom::fill(&mut random).map_err(|_| StorageError::Random)?;
    let (salt, nonce) = random.split_at(SALT_LEN);
    let mut header = [0u8; HEADER_LEN];
    header[..8].copy_from_slice(MAGIC);
    header[8] = FORMAT_VERSION;
    header[9..13].copy_from_slice(&cost.memory_kib.to_be_bytes());
    header[13..17].copy_from_slice(&cost.passes.to_be_bytes());
    header[17..21].copy_from_slice(&cost.lanes.to_be_bytes());
    header[21..PREAMBLE_LEN].copy_from_slice(salt);
    let backup_key = SecretKey::generate()?;
    let wrapping = passphrase_key(passphrase, salt, cost)?;
    let mut fixed_nonce = [0u8; NONCE_LEN];
    fixed_nonce.copy_from_slice(nonce);
    let sealed = XChaCha20Poly1305::new(wrapping.expose().into())
        .encrypt(
            (&fixed_nonce).into(),
            Payload {
                msg: backup_key.expose(),
                aad: &header[..PREAMBLE_LEN],
            },
        )
        .map_err(|_| StorageError::Authentication)?;
    header[PREAMBLE_LEN..PREAMBLE_LEN + NONCE_LEN].copy_from_slice(nonce);
    header[PREAMBLE_LEN + NONCE_LEN..].copy_from_slice(&sealed);
    Ok((header, backup_key))
}

fn read_header(input: &mut impl Read) -> Result<[u8; HEADER_LEN]> {
    let mut header = [0u8; HEADER_LEN];
    input
        .read_exact(&mut header)
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::UnexpectedEof => StorageError::NotABackup,
            _ => error.into(),
        })?;
    if &header[..8] != MAGIC {
        return Err(StorageError::NotABackup);
    }
    if header[8] != FORMAT_VERSION {
        return Err(StorageError::UnsupportedFormat);
    }
    Ok(header)
}

fn open_header(header: &[u8; HEADER_LEN], passphrase: &str) -> Result<SecretKey> {
    let number = |at: usize| {
        u32::from_be_bytes([header[at], header[at + 1], header[at + 2], header[at + 3]])
    };
    let cost = Cost {
        memory_kib: number(9),
        passes: number(13),
        lanes: number(17),
    };
    if !cost.acceptable() || passphrase.len() > MAX_PASSPHRASE_BYTES {
        return Err(StorageError::UnsupportedFormat);
    }
    let wrapping = passphrase_key(passphrase, &header[21..PREAMBLE_LEN], cost)?;
    let mut nonce = [0u8; NONCE_LEN];
    nonce.copy_from_slice(&header[PREAMBLE_LEN..PREAMBLE_LEN + NONCE_LEN]);
    let key = Zeroizing::new(
        XChaCha20Poly1305::new(wrapping.expose().into())
            .decrypt(
                (&nonce).into(),
                Payload {
                    msg: &header[PREAMBLE_LEN + NONCE_LEN..],
                    aad: &header[..PREAMBLE_LEN],
                },
            )
            .map_err(|_| StorageError::WrongPassphrase)?,
    );
    let bytes: [u8; KEY_LEN] = key
        .as_slice()
        .try_into()
        .map_err(|_| StorageError::Framing)?;
    Ok(SecretKey::from_bytes(bytes))
}

/// Writes a section as length-prefixed frames, then a zero length and one
/// byte saying whether the section is complete.
struct FrameWriter<'a, W: Write>(&'a mut W);

impl<W: Write> Write for FrameWriter<'_, W> {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        let count = data.len().min(FRAME_LEN);
        if count > 0 {
            self.0.write_all(&(count as u32).to_be_bytes())?;
            self.0.write_all(&data[..count])?;
        }
        Ok(count)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<W: Write> FrameWriter<'_, W> {
    fn end(self, complete: bool) -> Result<()> {
        self.0.write_all(&0u32.to_be_bytes())?;
        self.0.write_all(&[u8::from(complete)])?;
        Ok(())
    }
}

/// Reads one framed section. Storage errors can't travel through
/// [`std::io::Error`] unchanged, so the first one is kept for the caller.
struct FrameReader<'a, R: Read> {
    stream: &'a mut OpenReader<R>,
    left: usize,
    /// Set at the end of the section.
    complete: Option<bool>,
    error: Option<StorageError>,
}

impl<'a, R: Read> FrameReader<'a, R> {
    fn new(stream: &'a mut OpenReader<R>) -> Self {
        Self {
            stream,
            left: 0,
            complete: None,
            error: None,
        }
    }

    fn next(&mut self, buffer: &mut [u8]) -> Result<usize> {
        if self.left == 0 {
            if self.complete.is_some() {
                return Ok(0);
            }
            let mut length = [0u8; 4];
            self.stream.read_exact(&mut length)?;
            self.left = u32::from_be_bytes(length) as usize;
            if self.left > FRAME_LEN {
                return Err(StorageError::Framing);
            }
            if self.left == 0 {
                let mut complete = [0u8; 1];
                self.stream.read_exact(&mut complete)?;
                self.complete = Some(match complete[0] {
                    0 => false,
                    1 => true,
                    _ => return Err(StorageError::Framing),
                });
                return Ok(0);
            }
        }
        let count = buffer.len().min(self.left);
        self.stream.read_exact(&mut buffer[..count])?;
        self.left -= count;
        Ok(count)
    }

    /// Turn the result of consuming this section into the real error.
    fn check<T>(self, result: Result<T>) -> Result<(T, bool)> {
        match (self.error, result, self.complete) {
            (Some(error), _, _) => Err(error),
            (None, Err(error), _) => Err(error),
            (None, Ok(value), Some(complete)) => Ok((value, complete)),
            (None, Ok(_), None) => Err(StorageError::Framing),
        }
    }
}

impl<R: Read> Read for FrameReader<'_, R> {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }
        self.next(buffer).map_err(|error| {
            self.error = Some(error);
            std::io::Error::other("backup section")
        })
    }
}

fn private_file(path: &Path) -> Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    Ok(options.open(path)?)
}

/// Write `snapshot` to `destination`. The file appears there only once it is
/// complete and has been read back and authenticated; on any error a file
/// already at `destination` is left as it was.
pub fn write(
    snapshot: &Snapshot,
    destination: &Path,
    passphrase: &str,
    preferences: Option<serde_json::Value>,
    now: i64,
    cost: Cost,
) -> Result<BackupReport> {
    if !passphrase_is_acceptable(passphrase) {
        return Err(StorageError::InvalidInput);
    }
    let name = destination.file_name().ok_or(StorageError::InvalidInput)?;
    let temporary = destination.with_file_name(format!(
        ".{}.{}.partial",
        name.to_string_lossy(),
        &blobstore::new_id()?[..8]
    ));
    let result = (|| {
        let report = write_file(snapshot, &temporary, passphrase, preferences, now, cost)?;
        snapshot.ensure_current()?;
        fs::rename(&temporary, destination)?;
        if let Some(folder) = destination.parent() {
            blobstore::sync_dir(folder);
        }
        Ok(report)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn write_file(
    snapshot: &Snapshot,
    path: &Path,
    passphrase: &str,
    preferences: Option<serde_json::Value>,
    now: i64,
    cost: Cost,
) -> Result<BackupReport> {
    let manifest = serde_json::to_vec(&Manifest {
        app_version: env!("CARGO_PKG_VERSION").to_owned(),
        created_at: now,
        schema_version: schema::CURRENT_VERSION,
        attachments: snapshot.attachments.len() as u64,
        preferences,
    })
    .map_err(|_| StorageError::InvalidInput)?;
    if manifest.len() > MAX_MANIFEST {
        return Err(StorageError::InvalidInput);
    }

    let (header, key) = seal_header(passphrase, cost)?;
    let mut output = BufWriter::new(private_file(path)?);
    output.write_all(&header)?;
    let mut stream = SealWriter::new(&key, &stream_context(&header), output)?;
    stream.write_all(&(manifest.len() as u32).to_be_bytes())?;
    stream.write_all(&manifest)?;

    stream.write_all(snapshot.key.expose())?;
    let mut frames = FrameWriter(&mut stream);
    std::io::copy(&mut File::open(&snapshot.database)?, &mut frames)?;
    frames.end(true)?;

    let mut unavailable = 0;
    for id in &snapshot.attachments {
        snapshot.ensure_current()?;
        stream.write_all(id.as_bytes())?;
        let mut frames = FrameWriter(&mut stream);
        // One unreadable attachment must not stop everything else from being
        // backed up. Its item is kept and shows the attachment as missing.
        let complete = match snapshot.read_attachment(id, &mut frames) {
            Ok(()) => true,
            Err(
                StorageError::BlobMissing
                | StorageError::Authentication
                | StorageError::Framing
                | StorageError::UnsupportedFormat,
            ) => {
                unavailable += 1;
                false
            }
            Err(error) => return Err(error),
        };
        frames.end(complete)?;
    }
    let file = stream
        .finish()?
        .into_inner()
        .map_err(|error| error.into_error())?;
    file.sync_all()?;
    drop(file);

    let mut written = BufReader::new(File::open(path)?);
    if read_header(&mut written)? != header {
        return Err(StorageError::Damaged);
    }
    OpenReader::new(&key, &stream_context(&header), written)?.verify_rest()?;
    Ok(BackupReport {
        items: snapshot.items,
        unavailable,
    })
}

/// Build a complete new history in the empty folder `root`, encrypted with
/// `keys`, from the backup at `source`. The caller discards `root` on error.
pub fn read_into(
    source: &Path,
    passphrase: &str,
    root: &Path,
    keys: &KeyBundle,
    now: i64,
) -> Result<RestoreReport> {
    if !fs::metadata(source)?.is_file() {
        return Err(StorageError::NotABackup);
    }
    let mut input = BufReader::new(File::open(source)?);
    let header = read_header(&mut input)?;
    let key = open_header(&header, passphrase)?;
    let mut stream = OpenReader::new(&key, &stream_context(&header), input)?;

    let mut length = [0u8; 4];
    stream.read_exact(&mut length)?;
    let length = u32::from_be_bytes(length) as usize;
    if length > MAX_MANIFEST {
        return Err(StorageError::Framing);
    }
    let mut manifest = vec![0u8; length];
    stream.read_exact(&mut manifest)?;
    let manifest: Manifest =
        serde_json::from_slice(&manifest).map_err(|_| StorageError::Damaged)?;
    if manifest.schema_version > schema::CURRENT_VERSION {
        return Err(StorageError::NewerSchema);
    }

    let mut snapshot_key = Zeroizing::new([0u8; KEY_LEN]);
    stream.read_exact(&mut *snapshot_key)?;
    let snapshot_key = SecretKey::from_bytes(*snapshot_key);
    let snapshot_path = root.join("incoming.db");
    let mut file = private_file(&snapshot_path)?;
    let mut frames = FrameReader::new(&mut stream);
    let copied = std::io::copy(&mut frames, &mut file).map_err(StorageError::from);
    let ((), complete) = frames.check(copied.map(drop))?;
    if !complete {
        return Err(StorageError::Damaged);
    }
    drop(file);

    let store = BlobStore::open(root)?;
    let mut attachments: HashMap<String, Option<StagedBlob>> = HashMap::new();
    let mut unavailable = 0;
    for _ in 0..manifest.attachments {
        let mut id = [0u8; 32];
        stream.read_exact(&mut id)?;
        let id = String::from_utf8(id.to_vec()).map_err(|_| StorageError::Damaged)?;
        blobstore::validate_id(&id).map_err(|_| StorageError::Damaged)?;
        let mut frames = FrameReader::new(&mut stream);
        let staged = store.stage(&keys.attachments, &mut frames);
        let (staged, complete) = frames.check(staged)?;
        let staged = if complete {
            Some(staged)
        } else {
            store.remove(&staged.id)?;
            unavailable += 1;
            None
        };
        if attachments.insert(id, staged).is_some() {
            return Err(StorageError::Damaged);
        }
    }
    // Only now is the whole file known to be authentic and complete.
    stream.finish()?;

    let mut database = EncryptedDatabase::open(&root.join(DATABASE_FILE), &keys.database)?;
    schema::migrate(database.connection_mut())?;
    let items = {
        let mut snapshot = EncryptedDatabase::open(&snapshot_path, &snapshot_key)
            .map_err(|_| StorageError::Damaged)?;
        check_untrusted_schema(snapshot.connection(), manifest.schema_version)?;
        schema::migrate(snapshot.connection_mut()).map_err(|_| StorageError::Damaged)?;
        copy_rows(
            snapshot.connection(),
            database.connection_mut(),
            attachments,
            now,
        )?
    };
    for suffix in ["", "-wal", "-shm", "-journal"] {
        match fs::remove_file(root.join(format!("incoming.db{suffix}"))) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                return Err(error.into());
            }
            _ => {}
        }
    }
    recovery::full_check(database.connection())?;
    Ok(RestoreReport {
        items,
        unavailable,
        created_at: manifest.created_at,
        preferences: manifest.preferences,
    })
}

/// Tables rows are copied from. The search text is read from the index's
/// plain content table, so untrusted full-text index data is never parsed.
const SOURCE_TABLES: [&str; 8] = [
    "items",
    "representations",
    "blobs",
    "items_fts_content",
    "collections",
    "collection_items",
    "capture_exclusions",
    "retention",
];

fn check_untrusted_schema(connection: &Connection, expected_version: i64) -> Result<()> {
    connection.execute_batch("PRAGMA trusted_schema = OFF; PRAGMA cell_size_check = ON;")?;
    if !(OLDEST_SCHEMA..=schema::CURRENT_VERSION).contains(&expected_version)
        || schema::version(connection).map_err(|_| StorageError::Damaged)? != expected_version
    {
        return Err(StorageError::Damaged);
    }
    // No triggers or views, and every source is an ordinary table.
    let active: i64 = connection
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE type NOT IN ('table', 'index')",
            [],
            |row| row.get(0),
        )
        .map_err(|_| StorageError::Damaged)?;
    if active != 0 {
        return Err(StorageError::Damaged);
    }
    for table in SOURCE_TABLES {
        let ordinary: Option<bool> = connection
            .query_row(
                "SELECT rootpage > 0 AND upper(sql) NOT LIKE 'CREATE VIRTUAL%'
                 FROM sqlite_master WHERE type = 'table' AND name = ?1",
                [table],
                |row| row.get(0),
            )
            .optional()
            .map_err(|_| StorageError::Damaged)?;
        if ordinary != Some(true) {
            return Err(StorageError::Damaged);
        }
    }
    Ok(())
}

/// Run `each` for every row of an untrusted query. Anything wrong with the
/// source is `Damaged`; errors from `each` (such as a full disk) pass through.
fn for_rows(
    source: &Connection,
    sql: &str,
    mut each: impl FnMut(&rusqlite::Row<'_>) -> Result<()>,
) -> Result<()> {
    let mut statement = source.prepare(sql).map_err(|_| StorageError::Damaged)?;
    let mut rows = statement.query([]).map_err(|_| StorageError::Damaged)?;
    while let Some(row) = rows.next().map_err(|_| StorageError::Damaged)? {
        each(row)?;
    }
    Ok(())
}

fn field<T: rusqlite::types::FromSql>(row: &rusqlite::Row<'_>, index: usize) -> Result<T> {
    row.get(index).map_err(|_| StorageError::Damaged)
}

fn require(condition: bool) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(StorageError::Damaged)
    }
}

/// Copy validated rows into a fresh database, in one transaction. Returns
/// the number of items.
fn copy_rows(
    source: &Connection,
    target: &mut Connection,
    mut attachments: HashMap<String, Option<StagedBlob>>,
    now: i64,
) -> Result<u64> {
    let transaction = target.transaction_with_behavior(TransactionBehavior::Immediate)?;
    // A clock that was ahead on the old device must not pin items to the top.
    let time = |value: i64| value.clamp(0, now);

    let mut items: HashMap<String, usize> = HashMap::new();
    for_rows(
        source,
        "SELECT id, category, created_at, updated_at, revision, pinned, permanent, content_hash
         FROM items WHERE deleted_at IS NULL",
        |row| {
            let id: String = field(row, 0)?;
            blobstore::validate_id(&id).map_err(|_| StorageError::Damaged)?;
            let category: String = field(row, 1)?;
            let category = Category::from_name(&category).ok_or(StorageError::Damaged)?;
            let hash: Option<String> = field(row, 7)?;
            let hash = hash.filter(|hash| {
                hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
            });
            transaction.execute("INSERT INTO items(id, category, created_at, updated_at, revision, pinned, permanent, content_hash)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)", params![
                id,
                category.as_str(),
                time(field(row, 2)?),
                time(field(row, 3)?),
                field::<i64>(row, 4)?.clamp(1, i64::from(i32::MAX)),
                field::<bool>(row, 5)?,
                field::<bool>(row, 6)?,
                hash,
            ])?;
            require(items.insert(id, 0).is_none())
        },
    )?;

    for_rows(
        source,
        "SELECT item_id, format, inline_data, blob_id, byte_len FROM representations
         WHERE item_id IN (SELECT id FROM items WHERE deleted_at IS NULL)",
        |row| {
            let item: String = field(row, 0)?;
            let formats = items.get_mut(&item).ok_or(StorageError::Damaged)?;
            *formats += 1;
            require(*formats <= MAX_ITEM_FORMATS)?;
            let format: String = field(row, 1)?;
            require(history::valid_format(&format))?;
            let data: Option<Vec<u8>> = field(row, 2)?;
            let blob: Option<String> = field(row, 3)?;
            let (blob, length) = match (&data, blob) {
                (Some(data), None) => (None, data.len() as i64),
                (None, Some(blob)) => {
                    // Each attachment belongs to exactly one item.
                    let staged = attachments.remove(&blob).ok_or(StorageError::Damaged)?;
                    let (id, length) = match staged {
                        Some(staged) => (staged.id, staged.plain_len as i64),
                        // Unavailable when backed up: the item stays and
                        // reports its attachment as missing.
                        None => (blobstore::new_id()?, field::<i64>(row, 4)?.max(0)),
                    };
                    transaction.execute(
                        "INSERT INTO blobs(id, plain_len, created_at) VALUES (?1, ?2, ?3)",
                        params![id, length, now],
                    )?;
                    (Some(id), length)
                }
                _ => return Err(StorageError::Damaged),
            };
            transaction.execute(
                "INSERT INTO representations(item_id, format, inline_data, blob_id, byte_len)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                params![item, format, data, blob, length],
            )?;
            Ok(())
        },
    )?;
    require(items.values().all(|formats| *formats > 0))?;

    let mut indexed = HashSet::new();
    for_rows(source, "SELECT c0, c1 FROM items_fts_content", |row| {
        let item: String = field(row, 0)?;
        let body: String = field(row, 1)?;
        require(items.contains_key(&item) && body.len() <= history::MAX_SEARCH_TEXT)?;
        transaction.execute(
            "INSERT INTO items_fts(item_id, body) VALUES (?1, ?2)",
            params![item, body],
        )?;
        require(indexed.insert(item))
    })?;

    let mut collections = HashSet::new();
    for_rows(
        source,
        "SELECT id, name, created_at FROM collections",
        |row| {
            let id: String = field(row, 0)?;
            let name: String = field(row, 1)?;
            blobstore::validate_id(&id).map_err(|_| StorageError::Damaged)?;
            require(history::valid_collection_name(&name))?;
            require(collections.insert(id.clone()))?;
            transaction.execute(
                "INSERT INTO collections(id, name, created_at) VALUES (?1, ?2, ?3)",
                params![id, name, time(field(row, 2)?)],
            )?;
            Ok(())
        },
    )?;
    for_rows(
        source,
        "SELECT collection_id, item_id, added_at FROM collection_items",
        |row| {
            let collection: String = field(row, 0)?;
            let item: String = field(row, 1)?;
            require(collections.contains(&collection) && items.contains_key(&item))?;
            transaction.execute(
                "INSERT INTO collection_items(collection_id, item_id, added_at)
                     VALUES (?1, ?2, ?3)",
                params![collection, item, time(field(row, 2)?)],
            )?;
            Ok(())
        },
    )?;

    for_rows(source, "SELECT app FROM capture_exclusions", |row| {
        let app: String = field(row, 0)?;
        require(history::valid_app(&app))?;
        transaction.execute(
            "INSERT OR IGNORE INTO capture_exclusions(app) VALUES (?1)",
            [app],
        )?;
        Ok(())
    })?;
    for_rows(
        source,
        "SELECT max_days, max_items, max_bytes FROM retention WHERE id = 1",
        |row| {
            let limit = |index| -> Result<u64> {
                u64::try_from(field::<i64>(row, index)?).map_err(|_| StorageError::Damaged)
            };
            let retention = Retention {
                max_days: u32::try_from(limit(0)?).map_err(|_| StorageError::Damaged)?,
                max_items: u32::try_from(limit(1)?).map_err(|_| StorageError::Damaged)?,
                max_bytes: limit(2)?,
            };
            require(retention.valid())?;
            transaction.execute(
                "UPDATE retention SET max_days = ?1, max_items = ?2, max_bytes = ?3 WHERE id = 1",
                params![
                    retention.max_days,
                    retention.max_items,
                    retention.max_bytes as i64
                ],
            )?;
            Ok(())
        },
    )?;
    transaction.commit()?;
    Ok(items.len() as u64)
}

#[cfg(test)]
#[path = "backup_tests.rs"]
mod tests;
