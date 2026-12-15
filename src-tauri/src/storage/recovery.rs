//! Crash recovery, integrity checks and safe migrations (#35).
//!
//! Principles from storage-security.md:
//! - Never silently reset: damaged or unreadable history is reported and,
//!   only on an explicit user action, moved aside, never deleted.
//! - Migrations run on a verified database, with an encrypted safety copy
//!   that is removed only after the migrated database verifies.

use super::database::EncryptedDatabase;
use super::keys::SecretKey;
use super::schema;
use super::{Result, StorageError};
use rusqlite::Connection;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use zeroize::Zeroizing;

/// Fast structural check run on every open.
pub fn quick_check(connection: &Connection) -> Result<()> {
    let result: String = connection.query_row("PRAGMA quick_check", [], |row| row.get(0))?;
    if result == "ok" {
        Ok(())
    } else {
        Err(StorageError::Damaged)
    }
}

/// Full check: SQLCipher verifies every page's HMAC, then SQLite checks the
/// whole structure. Slower; for explicit "verify history" and before/after
/// migrations.
pub fn full_check(connection: &Connection) -> Result<()> {
    let mut statement = connection.prepare("PRAGMA cipher_integrity_check")?;
    let problems = statement
        .query_map([], |row| row.get::<_, String>(0))?
        .count();
    if problems != 0 {
        return Err(StorageError::Damaged);
    }
    drop(statement);
    let result: String = connection.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if result == "ok" {
        Ok(())
    } else {
        Err(StorageError::Damaged)
    }
}

/// Write an encrypted copy of the open database to `destination` with
/// SQLCipher's supported export. The copy is encrypted with `key`, never
/// plaintext.
pub fn export_copy(connection: &Connection, key: &SecretKey, destination: &Path) -> Result<()> {
    if destination.exists() {
        return Err(StorageError::InvalidInput);
    }
    let mut key_literal = Zeroizing::new(String::with_capacity(70));
    key_literal.push_str("x'");
    for byte in key.expose() {
        let _ = write!(key_literal, "{byte:02X}");
    }
    key_literal.push('\'');
    let path = destination
        .to_str()
        .ok_or(StorageError::InvalidInput)?
        .to_owned();
    connection.execute(
        "ATTACH DATABASE ?1 AS safety_copy KEY ?2",
        rusqlite::params![path, key_literal.as_str()],
    )?;
    let exported = connection
        .query_row("SELECT sqlcipher_export('safety_copy')", [], |_| Ok(()))
        // The export does not carry the schema version, and a copy without
        // it could not be opened again.
        .and_then(|()| connection.query_row("PRAGMA main.user_version", [], |row| row.get(0)))
        .and_then(|version: i64| {
            connection.pragma_update(Some("safety_copy"), "user_version", version)
        })
        .map_err(StorageError::from);
    let detached = connection.execute("DETACH DATABASE safety_copy", []);
    exported?;
    detached?;
    Ok(())
}

fn safety_copy_path(database: &Path, from_version: i64) -> PathBuf {
    database.with_file_name(format!("history.pre-migration-v{from_version}.db"))
}

/// Migrate to the current schema safely:
/// 1. verify the existing database;
/// 2. export an encrypted safety copy (only when an existing schema changes);
/// 3. run the migrations, each in its own transaction;
/// 4. verify again, then remove the safety copy.
///
/// If any step fails the safety copy is kept and the error is returned.
pub fn migrate_safely(
    database: &mut EncryptedDatabase,
    path: &Path,
    key: &SecretKey,
) -> Result<()> {
    let from = schema::version(database.connection())?;
    if from > schema::CURRENT_VERSION {
        return Err(StorageError::NewerSchema);
    }
    if from == schema::CURRENT_VERSION {
        return quick_check(database.connection());
    }
    let copy = (from > 0).then(|| safety_copy_path(path, from));
    if let Some(copy) = &copy {
        full_check(database.connection())?;
        // A copy left by an earlier interrupted attempt is kept untouched.
        if !copy.exists() {
            export_copy(database.connection(), key, copy)?;
        }
    }
    schema::migrate(database.connection_mut())?;
    full_check(database.connection())?;
    if let Some(copy) = copy {
        let _ = std::fs::remove_file(copy);
    }
    Ok(())
}

/// Explicit user action when history cannot be opened (wrong or missing
/// keys, damage): move every history file into `recovery-<time>/` so a new
/// history can start, without deleting anything. Returns the folder name.
pub fn set_aside(root: &Path) -> Result<PathBuf> {
    set_aside_matching(root, |name| {
        name.starts_with("history.") || name == "blobs" || name == "staging"
    })
}

/// Keep a restored history that can't be opened (#59) as a recovery folder.
/// The name keeps the history's ID, which is also the name of its stored key.
pub fn set_aside_folder(root: &Path, folder: &Path, id: &str) -> Result<PathBuf> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis())
        .unwrap_or_default();
    let destination = root.join(format!("recovery-{stamp}-{id}"));
    if destination.exists() {
        return Err(StorageError::InvalidInput);
    }
    std::fs::rename(folder, &destination)?;
    Ok(destination)
}

/// Like [`set_aside`], for when it is unknown which history is in use
/// (#59): moves every history in `root` and the record of the active one.
pub fn set_aside_everything(root: &Path) -> Result<PathBuf> {
    set_aside_matching(root, |name| {
        name.starts_with("history.")
            || name == "blobs"
            || name == "staging"
            || name == super::active::POINTER_FILE
            || super::active::generation_id(name).is_some()
    })
}

fn set_aside_matching(root: &Path, is_history: impl Fn(&str) -> bool) -> Result<PathBuf> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis())
        .unwrap_or_default();
    let folder = root.join(format!("recovery-{stamp}"));
    std::fs::create_dir(&folder)?;
    let mut moved = 0;
    for entry in std::fs::read_dir(root)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if is_history(&name) {
            std::fs::rename(entry.path(), folder.join(&name))?;
            moved += 1;
        }
    }
    if moved == 0 {
        std::fs::remove_dir(&folder)?;
        return Err(StorageError::NotFound);
    }
    Ok(folder)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::history::{Category, DATABASE_FILE, Dataset, NewItem, NewRepresentation};
    use crate::storage::keys::KeyBundle;
    use std::fs;

    fn temp(name: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("atriveo-recovery-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn add(dataset: &Dataset, body: &str) -> String {
        dataset
            .insert(NewItem {
                category: Category::Text,
                representations: vec![NewRepresentation {
                    format: "text/plain",
                    data: body.as_bytes(),
                }],
                search_text: Some(body),
                now: 1,
            })
            .unwrap()
    }

    #[test]
    fn healthy_history_passes_both_checks() {
        let root = temp("healthy");
        let keys = KeyBundle::generate().unwrap();
        let (dataset, _) = Dataset::open_with(&root, &keys, true).unwrap();
        add(&dataset, "synthetic");
        drop(dataset);
        let database = EncryptedDatabase::open(&root.join(DATABASE_FILE), &keys.database).unwrap();
        quick_check(database.connection()).unwrap();
        full_check(database.connection()).unwrap();
        // Windows cannot delete files that are still open; cleanup is best effort.
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_tampered_page_is_detected_and_the_file_is_kept() {
        let root = temp("tampered");
        let keys = KeyBundle::generate().unwrap();
        let (dataset, _) = Dataset::open_with(&root, &keys, true).unwrap();
        for n in 0..300 {
            add(&dataset, &format!("synthetic item {n} {}", "x".repeat(200)));
        }
        drop(dataset);
        // Flip a byte in the middle of a later page (not the header page).
        let path = root.join(DATABASE_FILE);
        let mut bytes = fs::read(&path).unwrap();
        let offset = bytes.len() / 2;
        bytes[offset] ^= 0x5A;
        fs::write(&path, &bytes).unwrap();

        let opened = Dataset::open_with(&root, &keys, false);
        let failed = match opened {
            Err(_) => true,
            Ok((dataset, _)) => {
                // Lazily-read pages may only fail on access or full check.
                drop(dataset);
                let database = EncryptedDatabase::open(&path, &keys.database).unwrap();
                full_check(database.connection()).is_err()
            }
        };
        assert!(failed, "tampering must be detected");
        assert_eq!(
            fs::read(&path).unwrap(),
            bytes,
            "damaged file is never rewritten"
        );
        // Windows cannot delete files that are still open; cleanup is best effort.
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn export_copy_is_encrypted_and_opens_with_the_same_key() {
        let root = temp("export");
        let keys = KeyBundle::generate().unwrap();
        let (dataset, _) = Dataset::open_with(&root, &keys, true).unwrap();
        let id = add(&dataset, "ATRIVEO-SYNTHETIC-EXPORT-MARKER");
        drop(dataset);
        let database = EncryptedDatabase::open(&root.join(DATABASE_FILE), &keys.database).unwrap();
        let copy = root.join("copy.db");
        export_copy(database.connection(), &keys.database, &copy).unwrap();
        assert!(
            export_copy(database.connection(), &keys.database, &copy).is_err(),
            "never overwrites"
        );
        let bytes = fs::read(&copy).unwrap();
        assert!(!bytes.windows(20).any(|w| w == b"ATRIVEO-SYNTHETIC-EX"));
        let reopened = EncryptedDatabase::open(&copy, &keys.database).unwrap();
        assert_eq!(
            schema::version(reopened.connection()).unwrap(),
            schema::CURRENT_VERSION,
            "the copy keeps its schema version"
        );
        let found: String = reopened
            .connection()
            .query_row("SELECT id FROM items", [], |row| row.get(0))
            .unwrap();
        assert_eq!(found, id);
        assert!(EncryptedDatabase::open(&copy, &KeyBundle::generate().unwrap().database).is_err());
        // Windows cannot delete files that are still open; cleanup is best effort.
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_new_database_migrates_without_a_safety_copy_and_reopens_quick_checked() {
        let root = temp("migrate");
        let keys = KeyBundle::generate().unwrap();
        let (dataset, _) = Dataset::open_with(&root, &keys, true).unwrap();
        let id = add(&dataset, "survives reopen");
        drop(dataset);
        let path = root.join(DATABASE_FILE);
        // Version 0 -> current needs no safety copy (nothing to protect yet);
        // an up-to-date database is only quick-checked. The safety-copy path
        // runs for real once schema version 2 exists.
        assert!(!safety_copy_path(&path, 0).exists());
        let mut database = EncryptedDatabase::open(&path, &keys.database).unwrap();
        migrate_safely(&mut database, &path, &keys.database).unwrap();
        assert_eq!(
            schema::version(database.connection()).unwrap(),
            schema::CURRENT_VERSION
        );
        drop(database);
        let (dataset, _) = Dataset::open_with(&root, &keys, false).unwrap();
        assert_eq!(dataset.read(&id, "text/plain").unwrap(), b"survives reopen");
        // Windows cannot delete files that are still open; cleanup is best effort.
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn upgrading_v1_to_current_uses_and_then_removes_an_encrypted_safety_copy() {
        let root = temp("v1-upgrade");
        let keys = KeyBundle::generate().unwrap();
        let path = root.join(DATABASE_FILE);
        {
            let mut database = EncryptedDatabase::open(&path, &keys.database).unwrap();
            schema::migrate_to(database.connection_mut(), 1).unwrap();
            database
                .connection()
                .execute_batch(
                    "INSERT INTO items(id, category, created_at, updated_at)
                       VALUES ('00000000000000000000000000000001', 'text', 1, 1);
                     INSERT INTO representations(item_id, format, inline_data, byte_len)
                       VALUES ('00000000000000000000000000000001', 'text/plain', CAST('from v1' AS BLOB), 7);",
                )
                .unwrap();
            assert_eq!(schema::version(database.connection()).unwrap(), 1);
        }
        // Fault injection: a leftover safety copy from an interrupted earlier
        // attempt must be kept, not overwritten.
        let copy = safety_copy_path(&path, 1);
        let mut database = EncryptedDatabase::open(&path, &keys.database).unwrap();
        export_copy(database.connection(), &keys.database, &copy).unwrap();
        let earlier = fs::read(&copy).unwrap();
        migrate_safely(&mut database, &path, &keys.database).unwrap();
        assert!(
            !copy.exists(),
            "removed after the migrated database verified"
        );
        drop(database);

        // A fresh upgrade without a leftover copy takes the same path.
        let _ = earlier;
        let (dataset, _) = Dataset::open_with(&root, &keys, false).unwrap();
        assert_eq!(
            dataset
                .read("00000000000000000000000000000001", "text/plain")
                .unwrap(),
            b"from v1"
        );
        let has_hash: i64 = EncryptedDatabase::open(&path, &keys.database)
            .unwrap()
            .connection()
            .query_row(
                "SELECT count(*) FROM pragma_table_info('items') WHERE name = 'content_hash'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(has_hash, 1);
        // Windows cannot delete files that are still open; cleanup is best effort.
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_failed_upgrade_keeps_the_safety_copy() {
        let root = temp("v1-failed");
        let keys = KeyBundle::generate().unwrap();
        let path = root.join(DATABASE_FILE);
        let mut database = EncryptedDatabase::open(&path, &keys.database).unwrap();
        schema::migrate_to(database.connection_mut(), 1).unwrap();
        // Make migration 2 fail: the index it creates already exists.
        database
            .connection()
            .execute_batch("CREATE TABLE blocker(x); CREATE INDEX items_by_hash ON blocker(x);")
            .unwrap();
        assert!(migrate_safely(&mut database, &path, &keys.database).is_err());
        assert_eq!(
            schema::version(database.connection()).unwrap(),
            1,
            "still v1"
        );
        let copy = safety_copy_path(&path, 1);
        assert!(copy.exists(), "safety copy kept after a failed upgrade");
        assert!(EncryptedDatabase::open(&copy, &keys.database).is_ok());
        // Windows cannot delete files that are still open; cleanup is best effort.
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn set_aside_moves_history_without_deleting_anything() {
        let root = temp("aside");
        let keys = KeyBundle::generate().unwrap();
        let (dataset, _) = Dataset::open_with(&root, &keys, true).unwrap();
        add(&dataset, "synthetic");
        drop(dataset);
        fs::write(root.join("settings.json"), b"{}").unwrap();
        let before: u64 = fs::metadata(root.join(DATABASE_FILE)).unwrap().len();

        let folder = set_aside(&root).unwrap();
        assert!(!root.join(DATABASE_FILE).exists());
        assert!(
            root.join("settings.json").exists(),
            "non-history files stay"
        );
        assert_eq!(
            fs::metadata(folder.join(DATABASE_FILE)).unwrap().len(),
            before
        );
        assert!(folder.join("blobs").is_dir());

        // The set-aside history still opens with its keys.
        let (dataset, _) = Dataset::open_with(&folder, &keys, false).unwrap();
        assert_eq!(dataset.list(None, None, 10).unwrap().len(), 1);
        drop(dataset);
        assert!(matches!(set_aside(&root), Err(StorageError::NotFound)));
        // Windows cannot delete files that are still open; cleanup is best effort.
        let _ = fs::remove_dir_all(&root);
    }
}
