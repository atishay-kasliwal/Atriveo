//! SQLCipher-encrypted SQLite database (ADR 0004).
//!
//! Every page, including indexes and full-text search tables, is encrypted
//! with the dataset's database key. There is no plaintext fallback: a wrong
//! key or damaged file is reported, never replaced with a new empty database.

use super::keys::SecretKey;
use super::{Result, StorageError};
use rusqlite::{Connection, OpenFlags};
use std::fmt::Write as _;
use std::path::Path;
use zeroize::Zeroizing;

pub struct EncryptedDatabase {
    connection: Connection,
}

impl EncryptedDatabase {
    /// Open an existing encrypted database, or create it if missing.
    pub fn open(path: &Path, key: &SecretKey) -> Result<Self> {
        let connection = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_CREATE
                | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        apply_key(&connection, key)?;

        // Reading the schema is the first access that decrypts a page, so a
        // wrong key or a damaged file is detected here.
        connection
            .query_row("SELECT count(*) FROM sqlite_master", [], |row| {
                row.get::<_, i64>(0)
            })
            .map_err(|error| match error {
                rusqlite::Error::SqliteFailure(failure, _)
                    if failure.code == rusqlite::ErrorCode::NotADatabase =>
                {
                    StorageError::WrongKeyOrDamaged
                }
                other => StorageError::Database(other),
            })?;

        connection.execute_batch(
            "PRAGMA cipher_memory_security = ON;
             PRAGMA temp_store = MEMORY;
             PRAGMA secure_delete = ON;
             PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;",
        )?;
        Ok(Self { connection })
    }

    pub fn connection(&self) -> &Connection {
        &self.connection
    }

    pub fn connection_mut(&mut self) -> &mut Connection {
        &mut self.connection
    }

    /// SQLCipher library version, for example "4.20.0 community".
    pub fn cipher_version(&self) -> Result<String> {
        Ok(self
            .connection
            .query_row("PRAGMA cipher_version", [], |row| row.get(0))?)
    }

    /// Crypto library in use: "commoncrypto" on macOS, "openssl" on Windows.
    pub fn cipher_provider(&self) -> Result<String> {
        Ok(self
            .connection
            .query_row("PRAGMA cipher_provider", [], |row| row.get(0))?)
    }

    /// 2 means temporary tables and indices are held in memory.
    pub fn temp_store(&self) -> Result<i64> {
        Ok(self
            .connection
            .query_row("PRAGMA temp_store", [], |row| row.get(0))?)
    }

    pub fn compile_options(&self) -> Result<Vec<String>> {
        let mut statement = self.connection.prepare("PRAGMA compile_options")?;
        let options = statement
            .query_map([], |row| row.get(0))?
            .collect::<rusqlite::Result<Vec<String>>>()?;
        Ok(options)
    }
}

/// Use the 256-bit key directly (SQLCipher raw-key syntax), skipping
/// SQLCipher's passphrase KDF because the key is already random.
fn apply_key(connection: &Connection, key: &SecretKey) -> Result<()> {
    let mut statement = Zeroizing::new(String::with_capacity(80));
    statement.push_str("PRAGMA key = \"x'");
    for byte in key.expose() {
        let _ = write!(statement, "{byte:02X}");
    }
    statement.push_str("'\";");
    connection.execute_batch(&statement)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    /// Synthetic marker; must never appear in any file on disk.
    const MARKER: &str = "ATRIVEO-SYNTHETIC-PLAINTEXT-MARKER-7f3c9a";

    struct TempDir(PathBuf);
    impl TempDir {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("atriveo-db-test-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn files_contain(dir: &Path, needle: &[u8]) -> Vec<String> {
        fs::read_dir(dir)
            .unwrap()
            .filter_map(|entry| entry.ok())
            .filter(|entry| {
                fs::read(entry.path())
                    .map(|bytes| bytes.windows(needle.len()).any(|window| window == needle))
                    .unwrap_or(false)
            })
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect()
    }

    fn write_marker(db: &EncryptedDatabase) {
        db.connection()
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS items(id INTEGER PRIMARY KEY, body TEXT);
                 CREATE INDEX IF NOT EXISTS items_body ON items(body);
                 CREATE VIRTUAL TABLE IF NOT EXISTS items_fts USING fts5(body);",
            )
            .unwrap();
        for _ in 0..200 {
            db.connection()
                .execute("INSERT INTO items(body) VALUES (?1)", [MARKER])
                .unwrap();
            db.connection()
                .execute("INSERT INTO items_fts(body) VALUES (?1)", [MARKER])
                .unwrap();
        }
    }

    #[test]
    fn reports_sqlcipher_and_platform_provider() {
        let dir = TempDir::new("version");
        let key = SecretKey::generate().unwrap();
        let db = EncryptedDatabase::open(&dir.0.join("history.db"), &key).unwrap();
        let version = db.cipher_version().unwrap();
        assert!(version.starts_with("4.20.0"), "cipher_version {version}");
        let provider = db.cipher_provider().unwrap();
        let expected = if cfg!(target_os = "macos") {
            "commoncrypto"
        } else {
            "openssl"
        };
        assert_eq!(provider, expected);
        eprintln!("SQLCipher {version}, provider {provider}");
    }

    #[test]
    fn temp_storage_is_memory_only() {
        let dir = TempDir::new("temp");
        let key = SecretKey::generate().unwrap();
        let db = EncryptedDatabase::open(&dir.0.join("history.db"), &key).unwrap();
        assert_eq!(db.temp_store().unwrap(), 2);
        let options = db.compile_options().unwrap();
        assert!(
            options.iter().any(|option| option == "TEMP_STORE=3"),
            "compile options: {options:?}"
        );
        assert!(options.iter().any(|option| option == "HAS_CODEC"));
    }

    #[test]
    fn no_plaintext_reaches_database_wal_or_journal_files() {
        let dir = TempDir::new("plaintext");
        let key = SecretKey::generate().unwrap();
        let path = dir.0.join("history.db");
        {
            let db = EncryptedDatabase::open(&path, &key).unwrap();
            write_marker(&db);
            // While open, the WAL holds the newest pages.
            assert!(dir.0.join("history.db-wal").exists());
            assert_eq!(
                files_contain(&dir.0, MARKER.as_bytes()),
                Vec::<String>::new()
            );
            // Exercise a sort that needs temporary storage.
            let count: i64 = db
                .connection()
                .query_row(
                    "SELECT count(*) FROM (SELECT body FROM items ORDER BY random())",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(count, 200);
        }
        assert_eq!(
            files_contain(&dir.0, MARKER.as_bytes()),
            Vec::<String>::new()
        );
        // The data is really there when opened with the right key.
        let db = EncryptedDatabase::open(&path, &key).unwrap();
        let found: i64 = db
            .connection()
            .query_row(
                "SELECT count(*) FROM items_fts WHERE items_fts MATCH ?1",
                ["\"ATRIVEO\""],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(found, 200);
    }

    #[test]
    fn wrong_or_missing_key_fails_closed_without_replacing_the_file() {
        let dir = TempDir::new("wrong-key");
        let key = SecretKey::generate().unwrap();
        let path = dir.0.join("history.db");
        write_marker(&EncryptedDatabase::open(&path, &key).unwrap());
        let before = fs::read(&path).unwrap();

        let wrong = SecretKey::generate().unwrap();
        assert!(matches!(
            EncryptedDatabase::open(&path, &wrong),
            Err(StorageError::WrongKeyOrDamaged)
        ));

        // Plain SQLite (no key) cannot read it either.
        let plain = Connection::open(&path).unwrap();
        assert!(
            plain
                .query_row("SELECT count(*) FROM sqlite_master", [], |row| row
                    .get::<_, i64>(0))
                .is_err()
        );
        drop(plain);

        assert_eq!(fs::read(&path).unwrap(), before, "file must be untouched");
        assert!(EncryptedDatabase::open(&path, &key).is_ok());
    }

    #[test]
    fn damaged_file_is_reported_not_reset() {
        let dir = TempDir::new("damaged");
        let key = SecretKey::generate().unwrap();
        let path = dir.0.join("history.db");
        write_marker(&EncryptedDatabase::open(&path, &key).unwrap());
        let mut bytes = fs::read(&path).unwrap();
        for byte in bytes.iter_mut().take(64) {
            *byte ^= 0xFF;
        }
        fs::write(&path, &bytes).unwrap();
        assert!(matches!(
            EncryptedDatabase::open(&path, &key),
            Err(StorageError::WrongKeyOrDamaged)
        ));
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
}
