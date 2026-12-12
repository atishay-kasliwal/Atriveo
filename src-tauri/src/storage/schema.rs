//! Versioned schema and forward-only migrations (#35, #37).
//!
//! The schema version lives in SQLite's `user_version`, inside the encrypted
//! database. Each migration runs in its own transaction, so a crash leaves
//! the database at the previous version, never half-migrated. A database
//! from a newer app version is refused rather than modified.

use super::{Result, StorageError};
use rusqlite::{Connection, TransactionBehavior};

/// Ordered migrations; index + 1 is the version each one produces.
const MIGRATIONS: &[&str] = &[
    // 1: items, their representations, encrypted attachment files and search.
    "CREATE TABLE items (
         id          TEXT PRIMARY KEY NOT NULL,
         category    TEXT NOT NULL CHECK (category IN
                       ('text','code','links','images','colors','files','snippets')),
         created_at  INTEGER NOT NULL,
         updated_at  INTEGER NOT NULL,
         revision    INTEGER NOT NULL DEFAULT 1,
         pinned      INTEGER NOT NULL DEFAULT 0 CHECK (pinned IN (0, 1)),
         permanent   INTEGER NOT NULL DEFAULT 0 CHECK (permanent IN (0, 1))
     ) STRICT;
     CREATE INDEX items_by_category ON items(category, updated_at DESC, id);
     CREATE INDEX items_by_recency ON items(updated_at DESC, id);

     CREATE TABLE blobs (
         id           TEXT PRIMARY KEY NOT NULL,
         plain_len    INTEGER NOT NULL CHECK (plain_len >= 0),
         created_at   INTEGER NOT NULL
     ) STRICT;

     CREATE TABLE representations (
         item_id     TEXT NOT NULL REFERENCES items(id) ON DELETE CASCADE,
         format      TEXT NOT NULL,
         inline_data BLOB,
         blob_id     TEXT REFERENCES blobs(id),
         byte_len    INTEGER NOT NULL CHECK (byte_len >= 0),
         PRIMARY KEY (item_id, format),
         CHECK ((inline_data IS NULL) <> (blob_id IS NULL))
     ) STRICT;
     CREATE INDEX representations_by_blob ON representations(blob_id) WHERE blob_id IS NOT NULL;

     CREATE VIRTUAL TABLE items_fts USING fts5(item_id UNINDEXED, body, tokenize = 'unicode61');",
    // 2: content fingerprint for duplicate detection (#36). The hash lives
    // only inside the encrypted database.
    "ALTER TABLE items ADD COLUMN content_hash TEXT;
     CREATE INDEX items_by_hash ON items(content_hash) WHERE content_hash IS NOT NULL;",
    // 3: apps whose copies are never captured (#61). Kept inside the
    // encrypted database, never in plaintext settings.
    "CREATE TABLE capture_exclusions (
         app TEXT PRIMARY KEY NOT NULL CHECK (length(app) BETWEEN 1 AND 200)
     ) STRICT;",
    // 4: retention limits (#39). 0 means "no limit" for that dimension.
    "CREATE TABLE retention (
         id         INTEGER PRIMARY KEY CHECK (id = 1),
         max_days   INTEGER NOT NULL CHECK (max_days >= 0),
         max_items  INTEGER NOT NULL CHECK (max_items >= 0),
         max_bytes  INTEGER NOT NULL CHECK (max_bytes >= 0)
     ) STRICT;
     INSERT INTO retention(id, max_days, max_items, max_bytes) VALUES (1, 90, 5000, 2147483648);",
    // 5: undoable deletion (#58). Deleted items are hidden immediately and
    // permanently removed after a short undo window.
    "ALTER TABLE items ADD COLUMN deleted_at INTEGER;
     CREATE INDEX items_deleted ON items(deleted_at) WHERE deleted_at IS NOT NULL;",
    // 6: collections (#48), including color palettes (#45). Items in a
    // collection are exempt from automatic retention.
    "CREATE TABLE collections (
         id         TEXT PRIMARY KEY NOT NULL,
         name       TEXT NOT NULL UNIQUE COLLATE NOCASE CHECK (length(name) BETWEEN 1 AND 60),
         created_at INTEGER NOT NULL
     ) STRICT;
     CREATE TABLE collection_items (
         collection_id TEXT NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
         item_id       TEXT NOT NULL REFERENCES items(id) ON DELETE CASCADE,
         added_at      INTEGER NOT NULL,
         PRIMARY KEY (collection_id, item_id)
     ) STRICT;
     CREATE INDEX collection_items_by_item ON collection_items(item_id);",
];

pub const CURRENT_VERSION: i64 = MIGRATIONS.len() as i64;

pub fn version(connection: &Connection) -> Result<i64> {
    Ok(connection.query_row("PRAGMA user_version", [], |row| row.get(0))?)
}

/// Bring the schema up to [`CURRENT_VERSION`].
pub fn migrate(connection: &mut Connection) -> Result<()> {
    migrate_to(connection, CURRENT_VERSION)
}

/// Bring the schema up to `target` (tests use this to build older versions).
pub(crate) fn migrate_to(connection: &mut Connection, target: i64) -> Result<()> {
    let current = version(connection)?;
    if current > CURRENT_VERSION {
        return Err(StorageError::NewerSchema);
    }
    for (index, sql) in MIGRATIONS
        .iter()
        .enumerate()
        .skip(current as usize)
        .take((target - current).max(0) as usize)
    {
        let target = index as i64 + 1;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        transaction.execute_batch(sql)?;
        transaction.pragma_update(None, "user_version", target)?;
        transaction.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_an_empty_database_and_is_idempotent() {
        let mut connection = Connection::open_in_memory().unwrap();
        migrate(&mut connection).unwrap();
        assert_eq!(version(&connection).unwrap(), CURRENT_VERSION);
        migrate(&mut connection).unwrap();
        assert_eq!(version(&connection).unwrap(), CURRENT_VERSION);
    }

    #[test]
    fn refuses_a_database_from_a_newer_app_without_touching_it() {
        let mut connection = Connection::open_in_memory().unwrap();
        connection
            .pragma_update(None, "user_version", CURRENT_VERSION + 1)
            .unwrap();
        assert!(matches!(
            migrate(&mut connection),
            Err(StorageError::NewerSchema)
        ));
        assert_eq!(version(&connection).unwrap(), CURRENT_VERSION + 1);
        let tables: i64 = connection
            .query_row("SELECT count(*) FROM sqlite_master", [], |row| row.get(0))
            .unwrap();
        assert_eq!(tables, 0);
    }

    #[test]
    fn a_failing_migration_leaves_the_previous_version_intact() {
        let mut connection = Connection::open_in_memory().unwrap();
        // Simulate an interrupted/failed migration: a conflicting object makes
        // migration 1 fail part-way through its batch.
        connection.execute_batch("CREATE TABLE blobs(x)").unwrap();
        assert!(migrate(&mut connection).is_err());
        assert_eq!(version(&connection).unwrap(), 0);
        let items: i64 = connection
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name = 'items'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(
            items, 0,
            "the items table from the failed batch was rolled back"
        );
    }
}
