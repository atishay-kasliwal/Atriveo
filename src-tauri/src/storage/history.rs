//! Encrypted local history (#37), with the storage-side privacy barrier
//! (#60/#61) and purge (#62).
//!
//! One `Dataset` owns the encrypted database, the encrypted attachment files
//! and the attachment key. All writes are serialized through one writer lock.
//! A privacy *generation* counter implements the writer barrier: a write
//! records the generation when it starts and commits only if it is unchanged.
//! Purge (and later pause, lock and private mode) advances the generation, so
//! work that began before it can never publish afterwards.
//!
//! No clipboard capture exists yet; callers supply synthetic content.

use super::blobstore::{self, BlobLease, BlobStore};
use super::database::EncryptedDatabase;
use super::keys::{KeyBundle, SecretKey};
use super::keystore::KeyStore;
use super::recovery;
use super::{Result, StorageError};
use rusqlite::{OptionalExtension, TransactionBehavior, params};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

pub const DATABASE_FILE: &str = "history.db";
/// Representations up to this size live inside the encrypted database;
/// larger ones become encrypted attachment files.
pub const INLINE_LIMIT: usize = 64 * 1024;
pub const MAX_PAGE: usize = 100;
/// How long a deletion can be undone.
pub const UNDO_WINDOW_MS: i64 = 10 * 60 * 1000;
/// Most items one bulk action may touch.
pub const MAX_BULK: usize = 500;
const PREVIEW_CHARS: usize = 240;
const MAX_FORMATS: usize = 16;
pub(crate) const MAX_SEARCH_TEXT: usize = 256 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Text,
    Code,
    Links,
    Images,
    Colors,
    Files,
    Snippets,
}

impl Category {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Code => "code",
            Self::Links => "links",
            Self::Images => "images",
            Self::Colors => "colors",
            Self::Files => "files",
            Self::Snippets => "snippets",
        }
    }

    /// Parse a category name from the UI.
    pub fn from_name(value: &str) -> Option<Self> {
        Self::parse(value).ok()
    }

    fn parse(value: &str) -> Result<Self> {
        Ok(match value {
            "text" => Self::Text,
            "code" => Self::Code,
            "links" => Self::Links,
            "images" => Self::Images,
            "colors" => Self::Colors,
            "files" => Self::Files,
            "snippets" => Self::Snippets,
            _ => return Err(StorageError::Damaged),
        })
    }
}

/// One stored format of an item, for example `text/plain` or `image/png`.
pub struct NewRepresentation<'a> {
    pub format: &'a str,
    pub data: &'a [u8],
}

pub struct NewItem<'a> {
    pub category: Category,
    pub representations: Vec<NewRepresentation<'a>>,
    /// Text to index for search; never includes secrets (callers apply
    /// exclusions before persistence).
    pub search_text: Option<&'a str>,
    /// Unix milliseconds.
    pub now: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemSummary {
    pub id: String,
    pub category: Category,
    pub created_at: i64,
    pub updated_at: i64,
    pub pinned: bool,
    pub permanent: bool,
    pub revision: u32,
    pub preview: Option<String>,
    pub formats: Vec<String>,
}

/// Opaque position for "load more"; items older than this.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cursor {
    updated_at: i64,
    id: String,
}

impl ItemSummary {
    pub fn cursor(&self) -> Cursor {
        Cursor {
            updated_at: self.updated_at,
            id: self.id.clone(),
        }
    }
}

/// How much history to keep (#39). `0` in a field means no limit.
/// Pinned items are never removed automatically.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Retention {
    pub max_days: u32,
    pub max_items: u32,
    pub max_bytes: u64,
}

impl Default for Retention {
    fn default() -> Self {
        Self {
            max_days: 90,
            max_items: 5_000,
            max_bytes: 2 * 1024 * 1024 * 1024,
        }
    }
}

impl Retention {
    /// Guard against nonsensical tiny limits from a bad request.
    pub(crate) fn valid(&self) -> bool {
        (self.max_items == 0 || self.max_items >= 10)
            && (self.max_bytes == 0 || self.max_bytes >= 1024 * 1024)
            && i64::try_from(self.max_bytes).is_ok()
            && self.max_days <= 36_500
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Collection {
    pub id: String,
    pub name: String,
    pub count: u64,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct RetentionReport {
    pub removed: usize,
    /// Pinned items alone exceed the item or size limit: new items should
    /// not be saved until the user makes room. Pinned items are never
    /// deleted to fix this.
    pub over_quota: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct OpenReport {
    pub created: bool,
    pub orphan_files_removed: usize,
    /// Items whose attachment file is missing; they stay listed and report
    /// `BlobMissing` when read, rather than crashing browsing.
    pub items_with_missing_files: usize,
}

pub struct Dataset {
    database: Mutex<EncryptedDatabase>,
    blobs: Arc<BlobStore>,
    attachment_key: SecretKey,
    generation: Arc<AtomicU64>,
    root: PathBuf,
}

/// A consistent copy of the history for a backup (#59): an encrypted copy
/// of the database under its own one-time key, plus a lease on the
/// attachment files it refers to. Capture and browsing continue while the
/// backup is written. Recently deleted items are not in it.
pub struct Snapshot {
    pub(crate) database: PathBuf,
    pub(crate) key: SecretKey,
    pub(crate) attachments: Vec<String>,
    pub(crate) items: u64,
    blobs: Arc<BlobStore>,
    attachment_key: SecretKey,
    generation: Arc<AtomicU64>,
    started: u64,
    _lease: BlobLease,
}

impl Snapshot {
    /// Fails once a privacy change (such as *Delete all history*) has
    /// happened since the snapshot: the backup must then be discarded.
    pub fn ensure_current(&self) -> Result<()> {
        if self.generation.load(Ordering::SeqCst) == self.started {
            Ok(())
        } else {
            Err(StorageError::Superseded)
        }
    }

    pub(crate) fn read_attachment(&self, id: &str, output: &mut impl std::io::Write) -> Result<()> {
        self.blobs.read(&self.attachment_key, id, output).map(drop)
    }
}

impl Drop for Snapshot {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.database);
    }
}

impl Dataset {
    /// Open the dataset in `root`, provisioning keys and files on first use.
    ///
    /// - Keys present: open with them. A wrong key or damage is reported.
    /// - Keys missing and no database: create a new dataset and keys.
    /// - Keys missing but a database exists: refuse (`KeysMissing`). The
    ///   existing encrypted history is never replaced by a new empty one.
    pub fn open_or_create(root: &Path, keystore: &KeyStore) -> Result<(Self, OpenReport)> {
        let database_exists = root.join(DATABASE_FILE).exists();
        match keystore.load() {
            Ok(bundle) => Self::open_with(root, &bundle, false),
            Err(StorageError::KeyNotFound) if database_exists => Err(StorageError::KeysMissing),
            Err(StorageError::KeyNotFound) => {
                std::fs::create_dir_all(root)?;
                let bundle = KeyBundle::generate()?;
                keystore.create(&bundle)?;
                match Self::open_with(root, &bundle, true) {
                    Ok(opened) => Ok(opened),
                    Err(error) => {
                        // Provisioning failed: remove only what was just created.
                        let _ = keystore.delete();
                        let _ = std::fs::remove_file(root.join(DATABASE_FILE));
                        Err(error)
                    }
                }
            }
            Err(error) => Err(error),
        }
    }

    /// Open with an already-loaded key bundle.
    pub fn open_with(root: &Path, keys: &KeyBundle, created: bool) -> Result<(Self, OpenReport)> {
        let mut database = EncryptedDatabase::open(&root.join(DATABASE_FILE), &keys.database)?;
        recovery::migrate_safely(&mut database, &root.join(DATABASE_FILE), &keys.database)?;
        let blobs = Arc::new(BlobStore::open(root)?);
        let dataset = Self {
            database: Mutex::new(database),
            blobs,
            attachment_key: SecretKey::from_bytes(*keys.attachments.expose()),
            generation: Arc::new(AtomicU64::new(0)),
            root: root.to_path_buf(),
        };
        let (orphan_files_removed, items_with_missing_files) = dataset.reconcile()?;
        Ok((
            dataset,
            OpenReport {
                created,
                orphan_files_removed,
                items_with_missing_files,
            },
        ))
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, EncryptedDatabase> {
        self.database
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Copy the history for a backup. Writers wait only while the database
    /// is copied, not while the backup file is written.
    pub fn snapshot(&self) -> Result<Snapshot> {
        let database = self.lock();
        let started = self.generation();
        let key = SecretKey::generate()?;
        let path = self.blobs.snapshot_path()?;
        let copied = (|| -> Result<(Vec<String>, u64)> {
            recovery::export_copy(database.connection(), &key, &path)?;
            let copy = EncryptedDatabase::open(&path, &key)?;
            let connection = copy.connection();
            // Items waiting out their undo window were deleted by the user.
            connection.execute_batch(
                "BEGIN IMMEDIATE;
                 DELETE FROM items_fts WHERE item_id IN
                   (SELECT id FROM items WHERE deleted_at IS NOT NULL);
                 DELETE FROM items WHERE deleted_at IS NOT NULL;
                 DELETE FROM blobs WHERE id NOT IN
                   (SELECT blob_id FROM representations WHERE blob_id IS NOT NULL);
                 COMMIT;",
            )?;
            let attachments = connection
                .prepare("SELECT id FROM blobs ORDER BY id")?
                .query_map([], |row| row.get(0))?
                .collect::<rusqlite::Result<Vec<String>>>()?;
            let items: i64 =
                connection.query_row("SELECT count(*) FROM items", [], |row| row.get(0))?;
            // Fold the write-ahead log back in, so the copy is one file.
            connection.query_row("PRAGMA journal_mode = DELETE", [], |_| Ok(()))?;
            Ok((attachments, items as u64))
        })();
        match copied {
            Ok((attachments, items)) => Ok(Snapshot {
                database: path,
                key,
                attachments,
                items,
                _lease: self.blobs.lease(),
                blobs: Arc::clone(&self.blobs),
                attachment_key: SecretKey::from_bytes(*self.attachment_key.expose()),
                generation: Arc::clone(&self.generation),
                started,
            }),
            Err(error) => {
                let _ = std::fs::remove_file(&path);
                Err(error)
            }
        }
    }

    /// Continue the privacy generation of the history this one replaces, so
    /// work that started against the old one can't match by coincidence.
    pub(crate) fn continue_generation(&self, previous: u64) {
        self.generation.store(previous + 1, Ordering::SeqCst);
    }

    /// Lift any limit that would remove items right now. Restoring an old
    /// backup would otherwise delete most of it within a minute. Returns
    /// whether a limit was lifted.
    pub fn lift_exceeded_limits(&self, now: i64) -> Result<bool> {
        let limits = self.retention()?;
        let (count, bytes, oldest): (i64, i64, Option<i64>) = {
            let database = self.lock();
            database.connection().query_row(
                "SELECT (SELECT count(*) FROM items WHERE deleted_at IS NULL),
                        (SELECT COALESCE(sum(byte_len), 0) FROM representations),
                        (SELECT min(updated_at) FROM items
                          WHERE pinned = 0 AND permanent = 0 AND deleted_at IS NULL
                            AND NOT EXISTS (SELECT 1 FROM collection_items c WHERE c.item_id = items.id))",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )?
        };
        let mut next = limits;
        if oldest.is_some_and(|at| at < now - i64::from(limits.max_days) * 86_400_000) {
            next.max_days = 0;
        }
        if count as u64 > u64::from(limits.max_items) {
            next.max_items = 0;
        }
        if bytes as u64 > limits.max_bytes {
            next.max_bytes = 0;
        }
        if next == limits {
            return Ok(false);
        }
        self.set_retention(next)?;
        Ok(true)
    }

    /// Current privacy generation; writes started before a change are dropped.
    /// Privacy barrier without deleting anything (entering private mode,
    /// and later pause/lock): writes that started earlier cannot publish.
    pub fn advance_generation(&self) {
        let _database = self.lock();
        self.generation.fetch_add(1, Ordering::SeqCst);
    }

    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }

    fn reconcile(&self) -> Result<(usize, usize)> {
        let database = self.lock();
        let mut statement = database.connection().prepare("SELECT id FROM blobs")?;
        let referenced: HashSet<String> = statement
            .query_map([], |row| row.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        drop(statement);
        let removed = self.blobs.reconcile(&referenced)?;
        let missing = referenced
            .iter()
            .filter(|id| !self.blobs.exists(id))
            .count();
        Ok((removed, missing))
    }

    /// Store a new item. Large representations are encrypted to attachment
    /// files first; the item becomes visible only when the database
    /// transaction commits, and only if no privacy barrier happened meanwhile.
    pub fn insert(&self, item: NewItem<'_>) -> Result<String> {
        self.insert_started_at(item, self.generation())
    }

    /// `insert`, with the generation observed when the work began (for
    /// example when the clipboard event arrived).
    pub fn insert_started_at(&self, item: NewItem<'_>, started: u64) -> Result<String> {
        self.insert_inner(item, started, None)
    }

    /// Store an item, or if identical content (same formats and bytes) is
    /// already stored, move that item to the top instead of duplicating it.
    /// Returns the item ID and whether a new item was created.
    pub fn insert_or_refresh(&self, item: NewItem<'_>, started: u64) -> Result<(String, bool)> {
        let hash = content_hash(&item.representations);
        {
            let database = self.lock();
            if self.generation() != started {
                return Err(StorageError::Superseded);
            }
            let existing: Option<String> = database
                .connection()
                .query_row(
                    "SELECT id FROM items WHERE content_hash = ?1 AND deleted_at IS NULL LIMIT 1",
                    [&hash],
                    |row| row.get(0),
                )
                .optional()?;
            if let Some(id) = existing {
                database.connection().execute(
                    "UPDATE items SET updated_at = ?2, revision = revision + 1 WHERE id = ?1",
                    params![id, item.now],
                )?;
                return Ok((id, false));
            }
        }
        Ok((self.insert_inner(item, started, Some(&hash))?, true))
    }

    fn insert_inner(&self, item: NewItem<'_>, started: u64, hash: Option<&str>) -> Result<String> {
        if item.representations.is_empty() || item.representations.len() > MAX_FORMATS {
            return Err(StorageError::InvalidInput);
        }
        let mut seen = HashSet::new();
        for representation in &item.representations {
            if !valid_format(representation.format) || !seen.insert(representation.format) {
                return Err(StorageError::InvalidInput);
            }
        }
        if item
            .search_text
            .is_some_and(|text| text.len() > MAX_SEARCH_TEXT)
        {
            return Err(StorageError::InvalidInput);
        }

        // Stage attachment files outside the writer lock.
        let mut staged: Vec<(usize, blobstore::StagedBlob)> = Vec::new();
        for (index, representation) in item.representations.iter().enumerate() {
            if representation.data.len() > INLINE_LIMIT {
                match self
                    .blobs
                    .stage(&self.attachment_key, &mut &representation.data[..])
                {
                    Ok(blob) => staged.push((index, blob)),
                    Err(error) => {
                        self.discard(&staged);
                        return Err(error);
                    }
                }
            }
        }

        let id = blobstore::new_id()?;
        let mut database = self.lock();
        // Barrier check under the writer lock: a purge or privacy change since
        // this write started means it must not publish.
        if self.generation() != started {
            drop(database);
            self.discard(&staged);
            return Err(StorageError::Superseded);
        }
        let result = (|| -> Result<()> {
            let transaction = database
                .connection_mut()
                .transaction_with_behavior(TransactionBehavior::Immediate)?;
            transaction.execute(
                "INSERT INTO items(id, category, created_at, updated_at, content_hash)
                 VALUES (?1, ?2, ?3, ?3, ?4)",
                params![id, item.category.as_str(), item.now, hash],
            )?;
            for (index, representation) in item.representations.iter().enumerate() {
                match staged
                    .iter()
                    .find(|(staged_index, _)| *staged_index == index)
                {
                    Some((_, blob)) => {
                        transaction.execute(
                            "INSERT INTO blobs(id, plain_len, created_at) VALUES (?1, ?2, ?3)",
                            params![blob.id, blob.plain_len as i64, item.now],
                        )?;
                        transaction.execute(
                            "INSERT INTO representations(item_id, format, blob_id, byte_len)
                             VALUES (?1, ?2, ?3, ?4)",
                            params![id, representation.format, blob.id, blob.plain_len as i64],
                        )?;
                    }
                    None => {
                        transaction.execute(
                            "INSERT INTO representations(item_id, format, inline_data, byte_len)
                             VALUES (?1, ?2, ?3, ?4)",
                            params![
                                id,
                                representation.format,
                                representation.data,
                                representation.data.len() as i64
                            ],
                        )?;
                    }
                }
            }
            if let Some(text) = item.search_text {
                transaction.execute(
                    "INSERT INTO items_fts(item_id, body) VALUES (?1, ?2)",
                    params![id, text],
                )?;
            }
            transaction.commit()?;
            Ok(())
        })();
        drop(database);
        if let Err(error) = result {
            self.discard(&staged);
            return Err(error);
        }
        Ok(id)
    }

    fn discard(&self, staged: &[(usize, blobstore::StagedBlob)]) {
        for (_, blob) in staged {
            let _ = self.blobs.remove(&blob.id);
        }
    }

    /// Apps excluded from capture, sorted.
    pub fn exclusions(&self) -> Result<Vec<String>> {
        let database = self.lock();
        let mut statement = database
            .connection()
            .prepare("SELECT app FROM capture_exclusions ORDER BY app COLLATE NOCASE")?;
        let apps = statement
            .query_map([], |row| row.get(0))?
            .collect::<rusqlite::Result<Vec<String>>>()?;
        Ok(apps)
    }

    pub fn set_excluded(&self, app: &str, excluded: bool) -> Result<()> {
        let app = app.trim();
        if !valid_app(app) {
            return Err(StorageError::InvalidInput);
        }
        let database = self.lock();
        if excluded {
            database.connection().execute(
                "INSERT OR IGNORE INTO capture_exclusions(app) VALUES (?1)",
                [app],
            )?;
        } else {
            database.connection().execute(
                "DELETE FROM capture_exclusions WHERE app = ?1 COLLATE NOCASE",
                [app],
            )?;
        }
        Ok(())
    }

    pub fn retention(&self) -> Result<Retention> {
        let database = self.lock();
        Ok(database.connection().query_row(
            "SELECT max_days, max_items, max_bytes FROM retention WHERE id = 1",
            [],
            |row| {
                Ok(Retention {
                    max_days: row.get(0)?,
                    max_items: row.get(1)?,
                    max_bytes: row.get::<_, i64>(2)? as u64,
                })
            },
        )?)
    }

    pub fn set_retention(&self, retention: Retention) -> Result<()> {
        if !retention.valid() {
            return Err(StorageError::InvalidInput);
        }
        let database = self.lock();
        database.connection().execute(
            "UPDATE retention SET max_days = ?1, max_items = ?2, max_bytes = ?3 WHERE id = 1",
            params![
                retention.max_days,
                retention.max_items,
                retention.max_bytes as i64
            ],
        )?;
        Ok(())
    }

    /// Remove the oldest unpinned items beyond the age, count and size
    /// limits. `now` is Unix milliseconds.
    pub fn enforce_retention(&self, now: i64) -> Result<RetentionReport> {
        // Deletions past their undo window are made permanent first.
        self.finalize_deletions(now)?;
        let limits = self.retention()?;
        let mut doomed: Vec<String> = Vec::new();
        {
            let database = self.lock();
            let connection = database.connection();
            if limits.max_days > 0 {
                let cutoff = now - i64::from(limits.max_days) * 86_400_000;
                let mut statement = connection.prepare(
                    "SELECT id FROM items WHERE pinned = 0 AND permanent = 0 AND deleted_at IS NULL AND updated_at < ?1
                   AND NOT EXISTS (SELECT 1 FROM collection_items c WHERE c.item_id = items.id)",
                )?;
                doomed.extend(
                    statement
                        .query_map([cutoff], |row| row.get::<_, String>(0))?
                        .collect::<rusqlite::Result<Vec<_>>>()?,
                );
            }
            // Walk newest to oldest, keeping items until a limit is reached.
            let mut statement = connection.prepare(
                "SELECT items.id,
                        items.pinned OR items.permanent
                          OR EXISTS (SELECT 1 FROM collection_items c WHERE c.item_id = items.id),
                        COALESCE((SELECT sum(byte_len) FROM representations r WHERE r.item_id = items.id), 0)
                 FROM items WHERE deleted_at IS NULL ORDER BY updated_at DESC, id DESC",
            )?;
            let rows = statement
                .query_map([], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, bool>(1)?,
                        row.get::<_, i64>(2)? as u64,
                    ))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            let (mut kept_items, mut kept_bytes) = (0u64, 0u64);
            for (_, exempt, bytes) in &rows {
                if *exempt {
                    kept_items += 1;
                    kept_bytes += bytes;
                }
            }
            let over_items = limits.max_items != 0 && kept_items > u64::from(limits.max_items);
            let over_bytes = limits.max_bytes != 0 && kept_bytes > limits.max_bytes;
            for (id, exempt, bytes) in rows {
                if exempt || doomed.contains(&id) {
                    continue;
                }
                let fits_items = limits.max_items == 0 || kept_items < u64::from(limits.max_items);
                let fits_bytes = limits.max_bytes == 0 || kept_bytes + bytes <= limits.max_bytes;
                if fits_items && fits_bytes {
                    kept_items += 1;
                    kept_bytes += bytes;
                } else {
                    doomed.push(id);
                }
            }
            if over_items || over_bytes {
                drop(statement);
                drop(database);
                for id in &doomed {
                    self.delete(id)?;
                }
                return Ok(RetentionReport {
                    removed: doomed.len(),
                    over_quota: true,
                });
            }
        }
        for id in &doomed {
            self.delete(id)?;
        }
        Ok(RetentionReport {
            removed: doomed.len(),
            over_quota: false,
        })
    }

    /// Hide items now, keeping them restorable for [`UNDO_WINDOW_MS`] (#58).
    /// Returns how many were deleted.
    pub fn soft_delete(&self, ids: &[String], now: i64) -> Result<usize> {
        let mut database = self.lock();
        let transaction = database
            .connection_mut()
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut count = 0;
        for id in ids.iter().take(MAX_BULK) {
            count += transaction.execute(
                "UPDATE items SET deleted_at = ?2 WHERE id = ?1 AND deleted_at IS NULL",
                params![id, now],
            )?;
        }
        transaction.commit()?;
        Ok(count)
    }

    /// Restore items deleted with [`Dataset::soft_delete`] that have not yet
    /// been made permanent. Returns how many came back.
    pub fn undo_delete(&self, ids: &[String]) -> Result<usize> {
        let mut database = self.lock();
        let transaction = database
            .connection_mut()
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut count = 0;
        for id in ids.iter().take(MAX_BULK) {
            count += transaction.execute(
                "UPDATE items SET deleted_at = NULL WHERE id = ?1 AND deleted_at IS NOT NULL",
                [id],
            )?;
        }
        transaction.commit()?;
        Ok(count)
    }

    /// Permanently remove items whose undo window has passed.
    pub fn finalize_deletions(&self, now: i64) -> Result<usize> {
        let expired: Vec<String> = {
            let database = self.lock();
            let mut statement = database.connection().prepare(
                "SELECT id FROM items WHERE deleted_at IS NOT NULL AND deleted_at <= ?1",
            )?;
            statement
                .query_map([now - UNDO_WINDOW_MS], |row| row.get(0))?
                .collect::<rusqlite::Result<_>>()?
        };
        for id in &expired {
            self.delete(id)?;
        }
        Ok(expired.len())
    }

    /// Pin or unpin several items at once.
    pub fn set_pinned_many(&self, ids: &[String], pinned: bool, now: i64) -> Result<usize> {
        let mut count = 0;
        for id in ids.iter().take(MAX_BULK) {
            match self.set_pinned(id, pinned, now) {
                Ok(()) => count += 1,
                Err(StorageError::NotFound) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(count)
    }

    pub fn collections(&self) -> Result<Vec<Collection>> {
        let database = self.lock();
        let mut statement = database.connection().prepare(
            "SELECT c.id, c.name,
                    (SELECT count(*) FROM collection_items ci JOIN items i ON i.id = ci.item_id
                     WHERE ci.collection_id = c.id AND i.deleted_at IS NULL)
             FROM collections c ORDER BY c.name COLLATE NOCASE",
        )?;
        let collections = statement
            .query_map([], |row| {
                Ok(Collection {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    count: row.get::<_, i64>(2)? as u64,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(collections)
    }

    /// Create a collection; names are unique (case-insensitive).
    pub fn create_collection(&self, name: &str, now: i64) -> Result<String> {
        let name = name.trim();
        if !valid_collection_name(name) {
            return Err(StorageError::InvalidInput);
        }
        let id = blobstore::new_id()?;
        let database = self.lock();
        match database.connection().execute(
            "INSERT INTO collections(id, name, created_at) VALUES (?1, ?2, ?3)",
            params![id, name, now],
        ) {
            Ok(_) => Ok(id),
            Err(rusqlite::Error::SqliteFailure(failure, _))
                if failure.code == rusqlite::ErrorCode::ConstraintViolation =>
            {
                Err(StorageError::InvalidInput)
            }
            Err(error) => Err(error.into()),
        }
    }

    /// Delete a collection. Its items stay in history.
    pub fn delete_collection(&self, id: &str) -> Result<()> {
        let database = self.lock();
        if database
            .connection()
            .execute("DELETE FROM collections WHERE id = ?1", [id])?
            == 0
        {
            return Err(StorageError::NotFound);
        }
        Ok(())
    }

    pub fn set_in_collection(
        &self,
        collection: &str,
        ids: &[String],
        member: bool,
        now: i64,
    ) -> Result<usize> {
        let mut database = self.lock();
        let transaction = database
            .connection_mut()
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let exists: bool = transaction.query_row(
            "SELECT EXISTS(SELECT 1 FROM collections WHERE id = ?1)",
            [collection],
            |row| row.get(0),
        )?;
        if !exists {
            return Err(StorageError::NotFound);
        }
        let mut changed = 0;
        for id in ids.iter().take(MAX_BULK) {
            changed += if member {
                transaction.execute(
                    "INSERT OR IGNORE INTO collection_items(collection_id, item_id, added_at)
                     SELECT ?1, id, ?3 FROM items WHERE id = ?2 AND deleted_at IS NULL",
                    params![collection, id, now],
                )?
            } else {
                transaction.execute(
                    "DELETE FROM collection_items WHERE collection_id = ?1 AND item_id = ?2",
                    params![collection, id],
                )?
            };
        }
        transaction.commit()?;
        Ok(changed)
    }

    /// Items in a collection, newest first, optionally one category.
    pub fn list_collection(
        &self,
        collection: &str,
        category: Option<Category>,
        limit: usize,
    ) -> Result<Vec<ItemSummary>> {
        let limit = limit.clamp(1, MAX_PAGE) as i64;
        let database = self.lock();
        let mut statement = database.connection().prepare(
            "SELECT i.id FROM collection_items ci JOIN items i ON i.id = ci.item_id
             WHERE ci.collection_id = ?1 AND i.deleted_at IS NULL AND (?2 IS NULL OR i.category = ?2)
             ORDER BY i.updated_at DESC, i.id DESC LIMIT ?3",
        )?;
        let ids: Vec<String> = statement
            .query_map(
                params![collection, category.map(Category::as_str), limit],
                |row| row.get(0),
            )?
            .collect::<rusqlite::Result<_>>()?;
        drop(statement);
        ids.iter().map(|id| summary(&database, id)).collect()
    }

    /// Collections an item belongs to.
    pub fn item_collections(&self, id: &str) -> Result<Vec<String>> {
        let database = self.lock();
        let mut statement = database
            .connection()
            .prepare("SELECT collection_id FROM collection_items WHERE item_id = ?1")?;
        let ids = statement
            .query_map([id], |row| row.get(0))?
            .collect::<rusqlite::Result<Vec<String>>>()?;
        Ok(ids)
    }

    pub fn count(&self) -> Result<u64> {
        let database = self.lock();
        let count: i64 = database.connection().query_row(
            "SELECT count(*) FROM items WHERE deleted_at IS NULL",
            [],
            |row| row.get(0),
        )?;
        Ok(count as u64)
    }

    /// Newest first, optionally one category, at most [`MAX_PAGE`] items.
    pub fn list(
        &self,
        category: Option<Category>,
        after: Option<&Cursor>,
        limit: usize,
    ) -> Result<Vec<ItemSummary>> {
        let limit = limit.clamp(1, MAX_PAGE) as i64;
        let database = self.lock();
        let (before_time, before_id) = after
            .map(|cursor| (cursor.updated_at, cursor.id.clone()))
            .unwrap_or((i64::MAX, String::new()));
        let mut statement = database.connection().prepare(
            "SELECT id FROM items
             WHERE deleted_at IS NULL
               AND (?1 IS NULL OR category = ?1)
               AND (updated_at < ?2 OR (updated_at = ?2 AND id < ?3) OR ?4)
             ORDER BY updated_at DESC, id DESC
             LIMIT ?5",
        )?;
        let ids: Vec<String> = statement
            .query_map(
                params![
                    category.map(Category::as_str),
                    before_time,
                    before_id,
                    after.is_none(),
                    limit
                ],
                |row| row.get(0),
            )?
            .collect::<rusqlite::Result<_>>()?;
        drop(statement);
        ids.iter()
            .map(|id| summary(&database, id))
            .collect::<Result<Vec<_>>>()
    }

    /// Full-text search over indexed text. Each word is matched as a prefix;
    /// the query is never interpreted as FTS syntax.
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<ItemSummary>> {
        self.search_in(query, None, limit)
    }

    /// Search, optionally within one category (#53).
    pub fn search_in(
        &self,
        query: &str,
        category: Option<Category>,
        limit: usize,
    ) -> Result<Vec<ItemSummary>> {
        let terms: Vec<String> = query
            .split(|c: char| c.is_whitespace() || c.is_control())
            .filter(|word| !word.is_empty())
            .take(16)
            .map(|word| format!("\"{}\"*", word.replace('"', "\"\"")))
            .collect();
        if terms.is_empty() {
            return Ok(Vec::new());
        }
        let limit = limit.clamp(1, MAX_PAGE) as i64;
        let database = self.lock();
        let mut statement = database.connection().prepare(
            "SELECT items_fts.item_id FROM items_fts
             JOIN items ON items.id = items_fts.item_id
             WHERE items_fts MATCH ?1 AND items.deleted_at IS NULL
               AND (?3 IS NULL OR items.category = ?3)
             ORDER BY rank, items.updated_at DESC
             LIMIT ?2",
        )?;
        let ids: Vec<String> = statement
            .query_map(
                params![terms.join(" "), limit, category.map(Category::as_str)],
                |row| row.get(0),
            )?
            .collect::<rusqlite::Result<_>>()?;
        drop(statement);
        ids.iter()
            .map(|id| summary(&database, id))
            .collect::<Result<Vec<_>>>()
    }

    /// Full bytes of one representation.
    pub fn read(&self, id: &str, format: &str) -> Result<Vec<u8>> {
        let database = self.lock();
        let row: Option<(Option<Vec<u8>>, Option<String>)> = database
            .connection()
            .query_row(
                "SELECT inline_data, blob_id FROM representations WHERE item_id = ?1 AND format = ?2",
                params![id, format],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        drop(database);
        match row {
            None => Err(StorageError::NotFound),
            Some((Some(data), None)) => Ok(data),
            Some((None, Some(blob_id))) => {
                let mut out = Vec::new();
                self.blobs.read(&self.attachment_key, &blob_id, &mut out)?;
                Ok(out)
            }
            Some(_) => Err(StorageError::Damaged),
        }
    }

    /// Replace an item's plain text (#41). The first edit keeps the original
    /// text as `text/plain;original`. Fails with `Conflict` if the item
    /// changed since `expected_revision` was read. Returns the new revision.
    pub fn edit_text(&self, id: &str, expected_revision: u32, text: &str, now: i64) -> Result<u32> {
        if text.len() > INLINE_LIMIT * 4 || text.trim().is_empty() {
            return Err(StorageError::InvalidInput);
        }
        let mut database = self.lock();
        let transaction = database
            .connection_mut()
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let revision: Option<u32> = transaction
            .query_row("SELECT revision FROM items WHERE id = ?1", [id], |row| {
                row.get(0)
            })
            .optional()?;
        match revision {
            None => return Err(StorageError::NotFound),
            Some(current) if current != expected_revision => return Err(StorageError::Conflict),
            Some(_) => {}
        }
        let plain: Option<(Option<Vec<u8>>, Option<String>)> = transaction
            .query_row(
                "SELECT inline_data, blob_id FROM representations WHERE item_id = ?1 AND format = 'text/plain'",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let original = match plain {
            Some((Some(data), None)) => data,
            // Large texts stored as attachments, or items without text, are
            // not editable yet.
            _ => return Err(StorageError::InvalidInput),
        };
        transaction.execute(
            "INSERT OR IGNORE INTO representations(item_id, format, inline_data, byte_len)
             VALUES (?1, 'text/plain;original', ?2, ?3)",
            params![id, original, original.len() as i64],
        )?;
        transaction.execute(
            "UPDATE representations SET inline_data = ?2, byte_len = ?3
             WHERE item_id = ?1 AND format = 'text/plain'",
            params![id, text.as_bytes(), text.len() as i64],
        )?;
        transaction.execute("DELETE FROM items_fts WHERE item_id = ?1", [id])?;
        transaction.execute(
            "INSERT INTO items_fts(item_id, body) VALUES (?1, ?2)",
            params![id, text],
        )?;
        // An edited item no longer matches its original content fingerprint.
        transaction.execute(
            "UPDATE items SET revision = revision + 1, updated_at = ?2, content_hash = NULL WHERE id = ?1",
            params![id, now],
        )?;
        transaction.commit()?;
        Ok(expected_revision + 1)
    }

    /// Manual correction of an item's category (#40), and permanent
    /// snippets (#48): permanent items are never removed by retention.
    pub fn update_item(
        &self,
        id: &str,
        category: Option<Category>,
        permanent: Option<bool>,
        now: i64,
    ) -> Result<()> {
        let database = self.lock();
        let changed = database.connection().execute(
            "UPDATE items SET
                 category = COALESCE(?2, category),
                 permanent = COALESCE(?3, permanent),
                 updated_at = ?4,
                 revision = revision + 1
             WHERE id = ?1",
            params![id, category.map(Category::as_str), permanent, now],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound);
        }
        Ok(())
    }

    pub fn set_pinned(&self, id: &str, pinned: bool, now: i64) -> Result<()> {
        let database = self.lock();
        let changed = database.connection().execute(
            "UPDATE items SET pinned = ?2, updated_at = ?3, revision = revision + 1 WHERE id = ?1",
            params![id, pinned, now],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound);
        }
        Ok(())
    }

    /// Delete one item, its search entry and any attachment files it owned.
    pub fn delete(&self, id: &str) -> Result<()> {
        let mut database = self.lock();
        let transaction = database
            .connection_mut()
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let blob_ids: Vec<String> = {
            let mut statement = transaction.prepare(
                "SELECT blob_id FROM representations WHERE item_id = ?1 AND blob_id IS NOT NULL",
            )?;
            statement
                .query_map([id], |row| row.get(0))?
                .collect::<rusqlite::Result<_>>()?
        };
        let deleted = transaction.execute("DELETE FROM items WHERE id = ?1", [id])?;
        if deleted == 0 {
            return Err(StorageError::NotFound);
        }
        transaction.execute("DELETE FROM items_fts WHERE item_id = ?1", [id])?;
        for blob_id in &blob_ids {
            transaction.execute("DELETE FROM blobs WHERE id = ?1", [blob_id])?;
        }
        transaction.commit()?;
        drop(database);
        // Files go after the commit. A crash here leaves unreferenced files,
        // which reconcile removes on the next open.
        for blob_id in &blob_ids {
            self.blobs.remove(blob_id)?;
        }
        Ok(())
    }

    /// Privacy purge: advance the generation (so in-flight writes cannot
    /// publish), delete every item, search entry and attachment file, and
    /// truncate the write-ahead log. With `secure_delete` on, freed pages are
    /// overwritten. This does not erase SSD sectors, OS backups or copies the
    /// user exported.
    pub fn purge_all(&self) -> Result<()> {
        let mut database = self.lock();
        self.generation.fetch_add(1, Ordering::SeqCst);
        let transaction = database
            .connection_mut()
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        transaction.execute_batch(
            "DELETE FROM items_fts;
             DELETE FROM representations;
             DELETE FROM items;
             DELETE FROM blobs;",
        )?;
        transaction.commit()?;
        database
            .connection()
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE); VACUUM;")?;
        drop(database);
        self.blobs.reconcile(&HashSet::new())?;
        Ok(())
    }

    /// Delete the whole dataset: the database and its WAL, any migration
    /// safety copies, attachment and staging files, set-aside `recovery-*`
    /// folders, then the OS-held keys. Preferences (`settings.json`) are not
    /// history and are kept. Consumes the dataset so no handle remains open.
    pub fn destroy(self, keystore: &KeyStore) -> Result<()> {
        let root = self.root.clone();
        drop(self);
        for entry in std::fs::read_dir(&root)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = entry.path();
            if name.starts_with("history.") {
                std::fs::remove_file(&path)?;
            } else if name == "blobs" || name == "staging" || name.starts_with("recovery-") {
                std::fs::remove_dir_all(&path)?;
            }
        }
        keystore.delete()
    }
}

/// SHA-256 over the formats and bytes, in a canonical order with length
/// prefixes so different splits can never collide.
fn content_hash(representations: &[NewRepresentation<'_>]) -> String {
    use sha2::{Digest, Sha256};
    let mut sorted: Vec<&NewRepresentation<'_>> = representations.iter().collect();
    sorted.sort_by_key(|r| r.format);
    let mut hasher = Sha256::new();
    for representation in sorted {
        hasher.update((representation.format.len() as u64).to_be_bytes());
        hasher.update(representation.format.as_bytes());
        hasher.update((representation.data.len() as u64).to_be_bytes());
        hasher.update(representation.data);
    }
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub(crate) fn valid_app(app: &str) -> bool {
    !app.is_empty()
        && app.len() <= 200
        && app
            .chars()
            .all(|c| c.is_alphanumeric() || " ._-+()".contains(c))
}

pub(crate) fn valid_collection_name(name: &str) -> bool {
    !name.trim().is_empty() && name.chars().count() <= 60 && !name.chars().any(char::is_control)
}

pub(crate) fn valid_format(format: &str) -> bool {
    let token = |part: &str, extra: &[u8]| {
        !part.is_empty()
            && part.as_bytes()[0].is_ascii_alphanumeric()
            && part.bytes().all(|byte| {
                byte.is_ascii_alphanumeric() || b"+-_.".contains(&byte) || extra.contains(&byte)
            })
    };
    match format.split_once('/') {
        Some((kind, subtype)) => {
            format.len() <= 100
                && token(kind, b"")
                && token(subtype, b";=")
                && !subtype.contains("..")
        }
        None => false,
    }
}

fn summary(database: &EncryptedDatabase, id: &str) -> Result<ItemSummary> {
    let connection = database.connection();
    #[allow(clippy::type_complexity)]
    let (category, created_at, updated_at, pinned, permanent, revision): (
        String,
        i64,
        i64,
        bool,
        bool,
        u32,
    ) = connection.query_row(
        "SELECT category, created_at, updated_at, pinned, permanent, revision FROM items WHERE id = ?1",
        [id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?)),
    )?;
    let mut statement = connection
        .prepare("SELECT format FROM representations WHERE item_id = ?1 ORDER BY format")?;
    let formats: Vec<String> = statement
        .query_map([id], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let preview: Option<String> = connection
        .query_row(
            "SELECT substr(CAST(inline_data AS TEXT), 1, ?2) FROM representations
             WHERE item_id = ?1 AND format LIKE 'text/%' AND inline_data IS NOT NULL
             ORDER BY format = 'text/plain' DESC LIMIT 1",
            params![id, PREVIEW_CHARS as i64],
            |row| row.get(0),
        )
        .optional()?
        .flatten();
    Ok(ItemSummary {
        id: id.to_string(),
        category: Category::parse(&category)?,
        created_at,
        updated_at,
        pinned,
        permanent,
        revision,
        preview,
        formats,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const MARKER: &str = "ATRIVEO-SYNTHETIC-HISTORY-MARKER-51d0";

    struct Fixture {
        root: PathBuf,
        keys: KeyBundle,
    }

    impl Fixture {
        fn new(name: &str) -> Self {
            let root =
                std::env::temp_dir().join(format!("atriveo-history-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).unwrap();
            Self {
                root,
                keys: KeyBundle::generate().unwrap(),
            }
        }
        fn open(&self) -> (Dataset, OpenReport) {
            Dataset::open_with(&self.root, &self.keys, false).unwrap()
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    fn text(dataset: &Dataset, body: &str, now: i64) -> String {
        dataset
            .insert(NewItem {
                category: Category::Text,
                representations: vec![NewRepresentation {
                    format: "text/plain",
                    data: body.as_bytes(),
                }],
                search_text: Some(body),
                now,
            })
            .unwrap()
    }

    fn large(len: usize) -> Vec<u8> {
        let mut data: Vec<u8> = (0..len).map(|n| (n % 251) as u8).collect();
        data[..MARKER.len()].copy_from_slice(MARKER.as_bytes());
        data
    }

    fn tree_contains(dir: &Path, needle: &[u8]) -> bool {
        fs::read_dir(dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .any(|entry| {
                let path = entry.path();
                if path.is_dir() {
                    tree_contains(&path, needle)
                } else {
                    fs::read(&path)
                        .map(|bytes| bytes.windows(needle.len()).any(|w| w == needle))
                        .unwrap_or(false)
                }
            })
    }

    #[test]
    fn stores_inline_and_attachment_representations() {
        let fixture = Fixture::new("store");
        let (dataset, report) = fixture.open();
        assert_eq!(report, OpenReport::default());
        let image = large(INLINE_LIMIT * 3 + 17);
        let id = dataset
            .insert(NewItem {
                category: Category::Images,
                representations: vec![
                    NewRepresentation {
                        format: "image/png",
                        data: &image,
                    },
                    NewRepresentation {
                        format: "text/plain",
                        data: b"synthetic alt text",
                    },
                ],
                search_text: Some("synthetic alt text"),
                now: 1_000,
            })
            .unwrap();
        assert_eq!(dataset.read(&id, "image/png").unwrap(), image);
        assert_eq!(
            dataset.read(&id, "text/plain").unwrap(),
            b"synthetic alt text"
        );
        assert!(matches!(
            dataset.read(&id, "text/html"),
            Err(StorageError::NotFound)
        ));

        let listed = dataset.list(None, None, 10).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].category, Category::Images);
        assert_eq!(listed[0].formats, vec!["image/png", "text/plain"]);
        assert_eq!(listed[0].preview.as_deref(), Some("synthetic alt text"));
        assert_eq!(fs::read_dir(fixture.root.join("blobs")).unwrap().count(), 1);

        // No plaintext in the database, WAL or attachment files.
        assert!(!tree_contains(&fixture.root, MARKER.as_bytes()));
        drop(dataset);
        assert!(!tree_contains(&fixture.root, MARKER.as_bytes()));
        let (reopened, report) = fixture.open();
        assert_eq!(report.orphan_files_removed, 0);
        assert_eq!(reopened.read(&id, "image/png").unwrap(), image);
    }

    #[test]
    fn lists_newest_first_with_categories_and_stable_paging() {
        let fixture = Fixture::new("paging");
        let (dataset, _) = fixture.open();
        for n in 0..250 {
            text(&dataset, &format!("note {n}"), 10_000 + n / 2);
        }
        dataset
            .insert(NewItem {
                category: Category::Code,
                representations: vec![NewRepresentation {
                    format: "text/plain",
                    data: b"let x = 1;",
                }],
                search_text: Some("let x = 1;"),
                now: 5,
            })
            .unwrap();
        assert_eq!(
            dataset.list(Some(Category::Code), None, 100).unwrap().len(),
            1
        );
        assert_eq!(dataset.list(None, None, 1_000).unwrap().len(), MAX_PAGE);

        let mut seen = HashSet::new();
        let mut cursor = None;
        let mut last_time = i64::MAX;
        loop {
            let page = dataset
                .list(Some(Category::Text), cursor.as_ref(), 37)
                .unwrap();
            if page.is_empty() {
                break;
            }
            for item in &page {
                assert!(item.updated_at <= last_time);
                last_time = item.updated_at;
                assert!(seen.insert(item.id.clone()), "duplicate across pages");
            }
            cursor = Some(page.last().unwrap().cursor());
        }
        assert_eq!(seen.len(), 250);
    }

    #[test]
    fn search_matches_prefixes_and_never_interprets_query_syntax() {
        let fixture = Fixture::new("search");
        let (dataset, _) = fixture.open();
        let quarterly = text(&dataset, "Quarterly review notes", 1);
        text(&dataset, "Grocery list", 2);
        let hits = dataset.search("quart rev", 10).unwrap();
        assert_eq!(
            hits.iter().map(|h| h.id.as_str()).collect::<Vec<_>>(),
            vec![quarterly.as_str()]
        );
        for hostile in [
            "\"",
            "a OR b",
            "NEAR(x y)",
            "*",
            "items_fts:x",
            "'; DROP TABLE items; --",
            "(((",
            "\u{0}",
        ] {
            assert!(dataset.search(hostile, 10).is_ok(), "query {hostile:?}");
        }
        assert!(dataset.search("   ", 10).unwrap().is_empty());
        assert_eq!(dataset.list(None, None, 10).unwrap().len(), 2);
    }

    #[test]
    fn exclusions_are_stored_encrypted_validated_and_removable() {
        let fixture = Fixture::new("exclusions");
        let (dataset, _) = fixture.open();
        dataset.set_excluded("com.example.Vault", true).unwrap();
        dataset.set_excluded("KeePassXC.exe", true).unwrap();
        dataset.set_excluded("com.example.Vault", true).unwrap();
        assert_eq!(
            dataset.exclusions().unwrap(),
            vec!["com.example.Vault", "KeePassXC.exe"]
        );
        for bad in ["", "   ", "../x", "a;b", &"x".repeat(201)] {
            assert!(
                matches!(
                    dataset.set_excluded(bad, true),
                    Err(StorageError::InvalidInput)
                ),
                "{bad}"
            );
        }
        dataset.set_excluded("COM.EXAMPLE.VAULT", false).unwrap();
        assert_eq!(dataset.exclusions().unwrap(), vec!["KeePassXC.exe"]);
        drop(dataset);
        assert!(
            !tree_contains(&fixture.root, b"KeePassXC"),
            "never stored in plaintext"
        );
        let (dataset, _) = fixture.open();
        assert_eq!(dataset.exclusions().unwrap(), vec!["KeePassXC.exe"]);
    }

    #[test]
    fn retention_removes_oldest_unpinned_items_and_never_pinned_ones() {
        let fixture = Fixture::new("retention");
        let (dataset, _) = fixture.open();
        assert_eq!(dataset.retention().unwrap(), Retention::default());
        let day = 86_400_000i64;
        let now = 1_000 * day;
        let old = text(&dataset, "very old", now - 200 * day);
        let pinned_old = text(&dataset, "pinned and old", now - 300 * day);
        dataset
            .set_pinned(&pinned_old, true, now - 300 * day)
            .unwrap();
        for n in 0..30 {
            text(&dataset, &format!("recent {n}"), now - n);
        }
        // Age: 90-day default removes the 200-day-old item, not the pinned one.
        assert_eq!(
            dataset.enforce_retention(now).unwrap(),
            RetentionReport {
                removed: 1,
                over_quota: false
            }
        );
        assert!(matches!(
            dataset.read(&old, "text/plain"),
            Err(StorageError::NotFound)
        ));
        assert!(dataset.read(&pinned_old, "text/plain").is_ok());

        // Count: keep 10 items (the pinned one counts but is never removed).
        dataset
            .set_retention(Retention {
                max_days: 0,
                max_items: 10,
                max_bytes: 0,
            })
            .unwrap();
        let report = dataset.enforce_retention(now).unwrap();
        assert_eq!(
            report,
            RetentionReport {
                removed: 21,
                over_quota: false
            }
        );
        assert_eq!(dataset.count().unwrap(), 10);
        assert!(dataset.read(&pinned_old, "text/plain").is_ok());
        let newest = dataset.list(None, None, 1).unwrap();
        assert_eq!(
            newest[0].preview.as_deref(),
            Some("recent 0"),
            "newest kept"
        );

        // Nonsense limits are refused.
        for bad in [
            Retention {
                max_days: 0,
                max_items: 3,
                max_bytes: 0,
            },
            Retention {
                max_days: 0,
                max_items: 0,
                max_bytes: 10,
            },
            Retention {
                max_days: 40_000,
                max_items: 0,
                max_bytes: 0,
            },
        ] {
            assert!(dataset.set_retention(bad).is_err());
        }
    }

    #[test]
    fn retention_reports_over_quota_when_pinned_items_alone_exceed_it() {
        let fixture = Fixture::new("quota");
        let (dataset, _) = fixture.open();
        dataset
            .set_retention(Retention {
                max_days: 0,
                max_items: 10,
                max_bytes: 0,
            })
            .unwrap();
        let mut pinned = Vec::new();
        for n in 0..12 {
            let id = text(&dataset, &format!("pinned {n}"), n);
            dataset.set_pinned(&id, true, n).unwrap();
            pinned.push(id);
        }
        text(&dataset, "unpinned", 100);
        let report = dataset.enforce_retention(200).unwrap();
        assert!(report.over_quota);
        assert_eq!(report.removed, 1, "only the unpinned item is removed");
        for id in &pinned {
            assert!(
                dataset.read(id, "text/plain").is_ok(),
                "pinned items are never deleted"
            );
        }
    }

    #[test]
    fn categories_can_be_corrected_and_snippets_are_permanent() {
        let fixture = Fixture::new("organize");
        let (dataset, _) = fixture.open();
        let id = text(&dataset, "let total = 1;", 1);
        dataset
            .update_item(&id, Some(Category::Code), None, 2)
            .unwrap();
        assert_eq!(
            dataset.list(Some(Category::Code), None, 10).unwrap()[0].id,
            id
        );
        dataset
            .update_item(&id, Some(Category::Snippets), Some(true), 3)
            .unwrap();
        let item = &dataset.list(Some(Category::Snippets), None, 10).unwrap()[0];
        assert!(item.permanent);
        // Permanent snippets survive even a 1-day, 10-item limit.
        dataset
            .set_retention(Retention {
                max_days: 1,
                max_items: 10,
                max_bytes: 0,
            })
            .unwrap();
        dataset.enforce_retention(10 * 86_400_000).unwrap();
        assert!(dataset.read(&id, "text/plain").is_ok());
        assert!(matches!(
            dataset.update_item(
                "ffffffffffffffffffffffffffffffff",
                Some(Category::Text),
                None,
                4
            ),
            Err(StorageError::NotFound)
        ));
    }

    #[test]
    fn text_edits_keep_the_original_and_detect_conflicts() {
        let fixture = Fixture::new("edit");
        let (dataset, _) = fixture.open();
        let id = text(&dataset, "Draft one", 1);
        let revision = dataset.list(None, None, 1).unwrap()[0].revision;
        let next = dataset
            .edit_text(&id, revision, "Draft two, improved", 2)
            .unwrap();
        assert_eq!(
            dataset.read(&id, "text/plain").unwrap(),
            b"Draft two, improved"
        );
        assert_eq!(
            dataset.read(&id, "text/plain;original").unwrap(),
            b"Draft one"
        );
        assert_eq!(dataset.search("improved", 10).unwrap().len(), 1);
        assert!(
            dataset.search("one", 10).unwrap().is_empty(),
            "search follows the edit"
        );
        // A second edit keeps the *first* original.
        dataset.edit_text(&id, next, "Draft three", 3).unwrap();
        assert_eq!(
            dataset.read(&id, "text/plain;original").unwrap(),
            b"Draft one"
        );
        // Stale revision is refused and nothing changes.
        assert!(matches!(
            dataset.edit_text(&id, revision, "stale", 4),
            Err(StorageError::Conflict)
        ));
        assert_eq!(dataset.read(&id, "text/plain").unwrap(), b"Draft three");
        assert!(matches!(
            dataset.edit_text(&id, next + 1, "   ", 5),
            Err(StorageError::InvalidInput)
        ));
        // Copying the edited text again is a new item, not a refresh of the edited one.
        let (_, created) = dataset
            .insert_or_refresh(
                NewItem {
                    category: Category::Text,
                    representations: vec![NewRepresentation {
                        format: "text/plain",
                        data: b"Draft three",
                    }],
                    search_text: Some("Draft three"),
                    now: 6,
                },
                dataset.generation(),
            )
            .unwrap();
        assert!(created);
    }

    #[test]
    fn deletions_can_be_undone_until_the_window_passes() {
        let fixture = Fixture::new("undo");
        let (dataset, _) = fixture.open();
        let data = large(INLINE_LIMIT + 3);
        let keep = text(&dataset, "keep me", 1);
        let note = text(&dataset, "undo me", 2);
        let image = dataset
            .insert(NewItem {
                category: Category::Images,
                representations: vec![NewRepresentation {
                    format: "image/png",
                    data: &data,
                }],
                search_text: None,
                now: 3,
            })
            .unwrap();
        let both = vec![note.clone(), image.clone()];
        assert_eq!(dataset.soft_delete(&both, 1_000).unwrap(), 2);
        assert_eq!(dataset.count().unwrap(), 1);
        assert_eq!(dataset.list(None, None, 10).unwrap()[0].id, keep);
        assert!(dataset.search("undo", 10).unwrap().is_empty());
        assert_eq!(dataset.undo_delete(std::slice::from_ref(&note)).unwrap(), 1);
        assert_eq!(dataset.count().unwrap(), 2);
        // Within the window nothing is permanent yet.
        assert_eq!(
            dataset
                .finalize_deletions(1_000 + UNDO_WINDOW_MS - 1)
                .unwrap(),
            0
        );
        assert_eq!(fs::read_dir(fixture.root.join("blobs")).unwrap().count(), 1);
        // After the window the image and its attachment file are gone for good.
        assert_eq!(
            dataset.finalize_deletions(1_000 + UNDO_WINDOW_MS).unwrap(),
            1
        );
        assert_eq!(
            dataset.undo_delete(std::slice::from_ref(&image)).unwrap(),
            0
        );
        assert_eq!(fs::read_dir(fixture.root.join("blobs")).unwrap().count(), 0);
        // Bulk pin.
        assert_eq!(
            dataset
                .set_pinned_many(&[keep.clone(), note.clone(), image], true, 5)
                .unwrap(),
            2
        );
        // A privacy purge removes soft-deleted items too.
        dataset.soft_delete(&[keep], 6).unwrap();
        dataset.purge_all().unwrap();
        assert_eq!(dataset.undo_delete(&[note]).unwrap(), 0);
        assert_eq!(dataset.count().unwrap(), 0);
    }

    #[test]
    fn search_can_be_limited_to_one_category() {
        let fixture = Fixture::new("search-category");
        let (dataset, _) = fixture.open();
        text(&dataset, "release notes draft", 1);
        let code = dataset
            .insert(NewItem {
                category: Category::Code,
                representations: vec![NewRepresentation {
                    format: "text/plain",
                    data: b"// release script",
                }],
                search_text: Some("// release script"),
                now: 2,
            })
            .unwrap();
        assert_eq!(dataset.search("release", 10).unwrap().len(), 2);
        let only_code = dataset
            .search_in("release", Some(Category::Code), 10)
            .unwrap();
        assert_eq!(only_code.len(), 1);
        assert_eq!(only_code[0].id, code);
        assert!(
            dataset
                .search_in("release", Some(Category::Links), 10)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn collections_group_items_and_protect_them_from_retention() {
        let fixture = Fixture::new("collections");
        let (dataset, _) = fixture.open();
        let pearl = text(&dataset, "#F3EFE9", 1);
        let slate = text(&dataset, "#4A5061", 2);
        let other = text(&dataset, "unrelated", 3);
        let palette = dataset.create_collection("Brand palette", 4).unwrap();
        assert!(matches!(
            dataset.create_collection("brand PALETTE", 5),
            Err(StorageError::InvalidInput)
        ));
        assert!(matches!(
            dataset.create_collection("  ", 5),
            Err(StorageError::InvalidInput)
        ));
        assert_eq!(
            dataset
                .set_in_collection(&palette, &[pearl.clone(), slate.clone()], true, 6)
                .unwrap(),
            2
        );
        assert_eq!(
            dataset
                .set_in_collection(&palette, std::slice::from_ref(&pearl), true, 7)
                .unwrap(),
            0,
            "no duplicates"
        );
        assert_eq!(
            dataset.collections().unwrap(),
            vec![Collection {
                id: palette.clone(),
                name: "Brand palette".into(),
                count: 2
            }]
        );
        let members: Vec<String> = dataset
            .list_collection(&palette, None, 10)
            .unwrap()
            .into_iter()
            .map(|i| i.id)
            .collect();
        assert_eq!(members, vec![slate.clone(), pearl.clone()]);
        assert_eq!(
            dataset.item_collections(&pearl).unwrap(),
            vec![palette.clone()]
        );
        // Collected items survive a 1-day / 10-item limit; the other one doesn't.
        dataset
            .set_retention(Retention {
                max_days: 1,
                max_items: 10,
                max_bytes: 0,
            })
            .unwrap();
        dataset.enforce_retention(10 * 86_400_000).unwrap();
        assert!(dataset.read(&pearl, "text/plain").is_ok());
        assert!(matches!(
            dataset.read(&other, "text/plain"),
            Err(StorageError::NotFound)
        ));
        // Removing from a collection and deleting the collection keep items.
        dataset
            .set_in_collection(&palette, std::slice::from_ref(&slate), false, 8)
            .unwrap();
        dataset.delete_collection(&palette).unwrap();
        assert!(dataset.collections().unwrap().is_empty());
        assert!(dataset.read(&slate, "text/plain").is_ok());
        assert!(matches!(
            dataset.set_in_collection(&palette, &[pearl], true, 9),
            Err(StorageError::NotFound)
        ));
    }

    #[test]
    fn rejects_invalid_items() {
        let fixture = Fixture::new("invalid");
        let (dataset, _) = fixture.open();
        let item = |format: &'static str| NewItem {
            category: Category::Text,
            representations: vec![NewRepresentation { format, data: b"x" }],
            search_text: None,
            now: 1,
        };
        for format in ["", "../x", "text plain", "text/plain\n"] {
            assert!(matches!(
                dataset.insert(item(format)),
                Err(StorageError::InvalidInput)
            ));
        }
        assert!(matches!(
            dataset.insert(NewItem {
                category: Category::Text,
                representations: vec![],
                search_text: None,
                now: 1
            }),
            Err(StorageError::InvalidInput)
        ));
        assert!(matches!(
            dataset.insert(NewItem {
                category: Category::Text,
                representations: vec![
                    NewRepresentation {
                        format: "text/plain",
                        data: b"a"
                    },
                    NewRepresentation {
                        format: "text/plain",
                        data: b"b"
                    },
                ],
                search_text: None,
                now: 1,
            }),
            Err(StorageError::InvalidInput)
        ));
        assert!(dataset.list(None, None, 10).unwrap().is_empty());
    }

    #[test]
    fn delete_removes_item_search_entry_and_attachment_files() {
        let fixture = Fixture::new("delete");
        let (dataset, _) = fixture.open();
        let data = large(INLINE_LIMIT + 1);
        let id = dataset
            .insert(NewItem {
                category: Category::Files,
                representations: vec![NewRepresentation {
                    format: "application/pdf",
                    data: &data,
                }],
                search_text: Some("synthetic report"),
                now: 1,
            })
            .unwrap();
        let keep = text(&dataset, "keep me", 2);
        dataset.delete(&id).unwrap();
        assert!(matches!(
            dataset.read(&id, "application/pdf"),
            Err(StorageError::NotFound)
        ));
        assert!(dataset.search("synthetic", 10).unwrap().is_empty());
        assert_eq!(fs::read_dir(fixture.root.join("blobs")).unwrap().count(), 0);
        assert!(matches!(dataset.delete(&id), Err(StorageError::NotFound)));
        assert_eq!(dataset.list(None, None, 10).unwrap()[0].id, keep);
    }

    #[test]
    fn purge_removes_everything_and_blocks_writes_that_started_before_it() {
        let fixture = Fixture::new("purge");
        let (dataset, _) = fixture.open();
        let data = large(INLINE_LIMIT * 2);
        for n in 0..20 {
            text(&dataset, &format!("{MARKER} {n}"), n);
        }
        dataset
            .insert(NewItem {
                category: Category::Images,
                representations: vec![NewRepresentation {
                    format: "image/png",
                    data: &data,
                }],
                search_text: None,
                now: 30,
            })
            .unwrap();

        let started = dataset.generation();
        dataset.purge_all().unwrap();
        assert!(dataset.list(None, None, 100).unwrap().is_empty());
        assert!(dataset.search("ATRIVEO", 10).unwrap().is_empty());
        assert_eq!(fs::read_dir(fixture.root.join("blobs")).unwrap().count(), 0);

        // Work that began before the purge (an in-flight capture) is dropped,
        // including any attachment file it had already staged.
        let stale = dataset.insert_started_at(
            NewItem {
                category: Category::Images,
                representations: vec![NewRepresentation {
                    format: "image/png",
                    data: &data,
                }],
                search_text: Some("stale"),
                now: 40,
            },
            started,
        );
        assert!(matches!(stale, Err(StorageError::Superseded)));
        assert!(dataset.list(None, None, 10).unwrap().is_empty());
        assert_eq!(fs::read_dir(fixture.root.join("blobs")).unwrap().count(), 0);

        // New work after the purge is accepted.
        text(&dataset, "after purge", 50);
        assert_eq!(dataset.list(None, None, 10).unwrap().len(), 1);
    }

    #[test]
    fn recovers_from_a_crash_between_file_write_and_commit() {
        let fixture = Fixture::new("crash");
        let (dataset, _) = fixture.open();
        let id = text(&dataset, "committed", 1);
        // Simulate a crash after an attachment was staged and renamed into
        // place but before its database row committed.
        let orphan = dataset
            .blobs
            .stage(&dataset.attachment_key, &mut &large(INLINE_LIMIT + 5)[..])
            .unwrap();
        fs::write(
            fixture.root.join("staging").join("half-written.tmp"),
            b"partial",
        )
        .unwrap();
        drop(dataset);

        let (dataset, report) = fixture.open();
        assert_eq!(report.orphan_files_removed, 2);
        assert!(!dataset.blobs.exists(&orphan.id));
        assert_eq!(dataset.read(&id, "text/plain").unwrap(), b"committed");
    }

    #[test]
    fn a_missing_attachment_file_is_reported_not_fatal() {
        let fixture = Fixture::new("missing");
        let (dataset, _) = fixture.open();
        let id = dataset
            .insert(NewItem {
                category: Category::Images,
                representations: vec![NewRepresentation {
                    format: "image/png",
                    data: &large(INLINE_LIMIT + 9),
                }],
                search_text: None,
                now: 1,
            })
            .unwrap();
        drop(dataset);
        for entry in fs::read_dir(fixture.root.join("blobs")).unwrap() {
            fs::remove_file(entry.unwrap().path()).unwrap();
        }
        let (dataset, report) = fixture.open();
        assert_eq!(report.items_with_missing_files, 1);
        assert_eq!(dataset.list(None, None, 10).unwrap().len(), 1);
        assert!(matches!(
            dataset.read(&id, "image/png"),
            Err(StorageError::BlobMissing)
        ));
    }

    #[test]
    fn wrong_keys_fail_closed_and_destroy_removes_all_files() {
        let fixture = Fixture::new("destroy");
        let (dataset, _) = fixture.open();
        text(&dataset, "synthetic", 1);
        drop(dataset);
        let wrong = KeyBundle::generate().unwrap();
        assert!(matches!(
            Dataset::open_with(&fixture.root, &wrong, false),
            Err(StorageError::WrongKeyOrDamaged)
        ));
        assert!(fixture.root.join(DATABASE_FILE).exists());

        let (dataset, _) = fixture.open();
        let keystore = KeyStore::new(
            "com.atriveo.workspace.test",
            "never-created",
            fixture.root.clone(),
        );
        // Key deletion of an absent item succeeds or reports the platform
        // store as unavailable (non-desktop targets); files go either way.
        fs::write(fixture.root.join("history.pre-migration-v1.db"), b"copy").unwrap();
        fs::create_dir(fixture.root.join("recovery-1")).unwrap();
        fs::write(fixture.root.join("recovery-1").join(DATABASE_FILE), b"old").unwrap();
        fs::write(fixture.root.join("settings.json"), b"{}").unwrap();
        let _ = dataset.destroy(&keystore);
        assert!(!fixture.root.join(DATABASE_FILE).exists());
        assert!(!fixture.root.join("blobs").exists());
        assert!(!fixture.root.join("history.pre-migration-v1.db").exists());
        assert!(!fixture.root.join("recovery-1").exists());
        assert!(
            fixture.root.join("settings.json").exists(),
            "preferences are not history"
        );
    }
}
