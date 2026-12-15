//! Backup and restore tests (#59). All content is synthetic.

use super::*;
use crate::storage::history::{Dataset, INLINE_LIMIT, NewItem, NewRepresentation};
use std::path::PathBuf;

const MARKER: &str = "ATRIVEO-SYNTHETIC-BACKUP-MARKER-93ab";
const PASSPHRASE: &str = "synthetic passphrase 1";
const NOW: i64 = 1_800_000_000_000;
const DAY: i64 = 86_400_000;

struct Fixture {
    root: PathBuf,
    keys: KeyBundle,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("atriveo-backup-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("source")).unwrap();
        Self {
            root,
            keys: KeyBundle::generate().unwrap(),
        }
    }

    fn dataset(&self) -> Dataset {
        Dataset::open_with(&self.root.join("source"), &self.keys, false)
            .unwrap()
            .0
    }

    fn file(&self) -> PathBuf {
        self.root.join("synthetic.atriveobackup")
    }

    fn back_up(&self, dataset: &Dataset) -> BackupReport {
        write(
            &dataset.snapshot().unwrap(),
            &self.file(),
            PASSPHRASE,
            None,
            NOW,
            FAST,
        )
        .unwrap()
    }

    /// Restore into a fresh folder with new keys.
    fn restore(&self, passphrase: &str) -> Result<(Dataset, RestoreReport)> {
        let target = self.root.join("restored");
        let _ = fs::remove_dir_all(&target);
        fs::create_dir_all(&target).unwrap();
        let keys = KeyBundle::generate().unwrap();
        let report = read_into(&self.file(), passphrase, &target, &keys, NOW)?;
        let (dataset, _) = Dataset::open_with(&target, &keys, false)?;
        Ok((dataset, report))
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn add(dataset: &Dataset, body: &str, now: i64) -> String {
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

fn add_image(dataset: &Dataset, len: usize, now: i64) -> (String, Vec<u8>) {
    let mut data: Vec<u8> = (0..len).map(|n| (n % 251) as u8).collect();
    data[..MARKER.len()].copy_from_slice(MARKER.as_bytes());
    let id = dataset
        .insert(NewItem {
            category: Category::Images,
            representations: vec![NewRepresentation {
                format: "image/png",
                data: &data,
            }],
            search_text: None,
            now,
        })
        .unwrap();
    (id, data)
}

fn files(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir)
        .unwrap()
        .flat_map(|entry| {
            let path = entry.unwrap().path();
            if path.is_dir() {
                files(&path)
            } else {
                vec![path]
            }
        })
        .collect()
}

#[test]
fn a_backup_restores_everything_into_a_new_history_with_new_keys() {
    let fixture = Fixture::new("round-trip");
    let dataset = fixture.dataset();
    let note = add(&dataset, &format!("{MARKER} first note"), NOW - 5 * DAY);
    let edited = add(&dataset, "before editing", NOW - 4 * DAY);
    dataset
        .edit_text(&edited, 1, "after editing", NOW - 3 * DAY)
        .unwrap();
    let (image, bytes) = add_image(&dataset, INLINE_LIMIT * 3 + 17, NOW - 2 * DAY);
    dataset.set_pinned(&note, true, NOW - DAY).unwrap();
    dataset
        .update_item(&edited, Some(Category::Snippets), Some(true), NOW - DAY)
        .unwrap();
    let collection = dataset.create_collection("Synthetic set", NOW).unwrap();
    dataset
        .set_in_collection(&collection, std::slice::from_ref(&image), true, NOW)
        .unwrap();
    dataset.set_excluded("com.example.synthetic", true).unwrap();
    let limits = Retention {
        max_days: 30,
        max_items: 1_000,
        max_bytes: 0,
    };
    dataset.set_retention(limits).unwrap();
    let deleted = add(&dataset, "deleted a moment ago", NOW);
    dataset
        .soft_delete(std::slice::from_ref(&deleted), NOW)
        .unwrap();

    let preferences = serde_json::json!({ "appearance": "dark" });
    let report = write(
        &dataset.snapshot().unwrap(),
        &fixture.file(),
        PASSPHRASE,
        Some(preferences.clone()),
        NOW,
        FAST,
    )
    .unwrap();
    assert_eq!(
        report,
        BackupReport {
            items: 3,
            unavailable: 0
        }
    );

    let (restored, report) = fixture.restore(PASSPHRASE).unwrap();
    assert_eq!((report.items, report.unavailable), (3, 0));
    assert_eq!(report.created_at, NOW);
    assert_eq!(report.preferences, Some(preferences));
    assert_eq!(
        restored.list(None, None, 10).unwrap(),
        dataset.list(None, None, 10).unwrap()
    );
    assert_eq!(restored.read(&image, "image/png").unwrap(), bytes);
    assert_eq!(
        restored.read(&edited, "text/plain").unwrap(),
        b"after editing"
    );
    assert_eq!(
        restored.read(&edited, "text/plain;original").unwrap(),
        b"before editing"
    );
    assert_eq!(restored.search("first", 10).unwrap()[0].id, note);
    assert!(restored.search("deleted", 10).unwrap().is_empty());
    assert_eq!(restored.undo_delete(&[deleted]).unwrap(), 0);
    assert_eq!(
        restored.collections().unwrap(),
        dataset.collections().unwrap()
    );
    assert_eq!(restored.item_collections(&image).unwrap(), [collection]);
    assert_eq!(restored.exclusions().unwrap(), ["com.example.synthetic"]);
    assert_eq!(restored.retention().unwrap(), limits);

    // Nothing readable in the backup, the restored files, or left behind.
    for path in files(&fixture.root) {
        let bytes = fs::read(&path).unwrap();
        assert!(
            !bytes.windows(20).any(|w| w == &MARKER.as_bytes()[..20]),
            "{path:?}"
        );
    }
    let names: Vec<String> = files(&fixture.root)
        .iter()
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert!(
        !names
            .iter()
            .any(|n| n.contains("snapshot") || n.contains("partial") || n.contains("incoming")),
        "{names:?}"
    );
}

#[test]
fn an_empty_history_can_be_backed_up_and_restored() {
    let fixture = Fixture::new("empty");
    assert_eq!(fixture.back_up(&fixture.dataset()), BackupReport::default());
    let (restored, report) = fixture.restore(PASSPHRASE).unwrap();
    assert_eq!(report.items, 0);
    assert_eq!(restored.count().unwrap(), 0);
}

#[test]
fn wrong_passphrases_and_other_files_have_distinct_errors() {
    let fixture = Fixture::new("errors");
    let dataset = fixture.dataset();
    add(&dataset, "synthetic", NOW);
    fixture.back_up(&dataset);
    assert!(matches!(
        fixture.restore("not the passphrase"),
        Err(StorageError::WrongPassphrase)
    ));
    let good = fs::read(fixture.file()).unwrap();

    let expect = |bytes: &[u8], check: fn(&StorageError) -> bool, what: &str| {
        fs::write(fixture.file(), bytes).unwrap();
        match fixture.restore(PASSPHRASE) {
            Ok(_) => panic!("{what} was accepted"),
            Err(error) => assert!(check(&error), "{what}: {error:?}"),
        }
    };
    expect(b"", |e| matches!(e, StorageError::NotABackup), "empty file");
    expect(
        b"PK\x03\x04 synthetic archive",
        |e| matches!(e, StorageError::NotABackup),
        "another file type",
    );
    let mut newer = good.clone();
    newer[8] = 2;
    expect(
        &newer,
        |e| matches!(e, StorageError::UnsupportedFormat),
        "newer format",
    );
    // Absurd hashing costs are refused before any memory is allocated.
    for (at, value) in [(9, u32::MAX), (9, 1), (13, u32::MAX), (13, 0), (17, 200)] {
        let mut costly = good.clone();
        costly[at..at + 4].copy_from_slice(&value.to_be_bytes());
        expect(
            &costly,
            |e| matches!(e, StorageError::UnsupportedFormat),
            "unacceptable cost",
        );
    }
}

#[test]
fn any_change_or_truncation_is_detected() {
    let fixture = Fixture::new("tamper");
    let dataset = fixture.dataset();
    add_image(&dataset, INLINE_LIMIT * 2, NOW);
    fixture.back_up(&dataset);
    let good = fs::read(fixture.file()).unwrap();
    for at in [
        22,
        PREAMBLE_LEN + 3,
        HEADER_LEN - 1,
        HEADER_LEN + 12,
        HEADER_LEN + 40,
        good.len() / 2,
        good.len() - 1,
    ] {
        let mut bad = good.clone();
        bad[at] ^= 1;
        fs::write(fixture.file(), &bad).unwrap();
        assert!(fixture.restore(PASSPHRASE).is_err(), "flip at {at}");
    }
    for len in [
        HEADER_LEN - 1,
        HEADER_LEN,
        HEADER_LEN + 100,
        good.len() / 2,
        good.len() - 1,
    ] {
        fs::write(fixture.file(), &good[..len]).unwrap();
        assert!(fixture.restore(PASSPHRASE).is_err(), "cut to {len}");
    }
    let mut longer = good.clone();
    longer.extend_from_slice(b"more");
    fs::write(fixture.file(), &longer).unwrap();
    assert!(fixture.restore(PASSPHRASE).is_err(), "extra bytes");
    fs::write(fixture.file(), &good).unwrap();
    assert!(fixture.restore(PASSPHRASE).is_ok());
}

#[test]
fn a_failed_backup_leaves_an_earlier_one_alone() {
    let fixture = Fixture::new("failed");
    let dataset = fixture.dataset();
    add_image(&dataset, INLINE_LIMIT * 2, NOW);
    fs::write(fixture.file(), b"an earlier backup").unwrap();

    // Deleting all history while a backup is being made cancels it.
    let snapshot = dataset.snapshot().unwrap();
    dataset.purge_all().unwrap();
    assert!(matches!(
        write(&snapshot, &fixture.file(), PASSPHRASE, None, NOW, FAST),
        Err(StorageError::Superseded | StorageError::Io(_))
    ));
    drop(snapshot);
    assert!(matches!(
        write(
            &dataset.snapshot().unwrap(),
            &fixture.file(),
            "too short",
            None,
            NOW,
            FAST
        ),
        Err(StorageError::InvalidInput)
    ));
    assert_eq!(fs::read(fixture.file()).unwrap(), b"an earlier backup");
    let left: Vec<_> = fs::read_dir(&fixture.root)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(left.len(), 2, "no partial file: {left:?}");
}

#[test]
fn items_deleted_after_the_snapshot_are_still_in_that_backup() {
    let fixture = Fixture::new("lease");
    let dataset = fixture.dataset();
    let (id, bytes) = add_image(&dataset, INLINE_LIMIT * 2, NOW);
    let snapshot = dataset.snapshot().unwrap();
    dataset.delete(&id).unwrap();
    add(&dataset, "added after the snapshot", NOW);
    write(&snapshot, &fixture.file(), PASSPHRASE, None, NOW, FAST).unwrap();
    drop(snapshot);
    let blobs = fixture.root.join("source").join("blobs");
    assert_eq!(files(&blobs).len(), 0, "removed once the backup is done");

    let (restored, report) = fixture.restore(PASSPHRASE).unwrap();
    assert_eq!((report.items, report.unavailable), (1, 0));
    assert_eq!(restored.read(&id, "image/png").unwrap(), bytes);
}

#[test]
fn unreadable_attachments_do_not_stop_a_backup() {
    let fixture = Fixture::new("unreadable");
    let dataset = fixture.dataset();
    let (missing, _) = add_image(&dataset, INLINE_LIMIT * 2, NOW - 3);
    let blobs = fixture.root.join("source").join("blobs");
    fs::remove_file(&files(&blobs)[0]).unwrap();
    let (damaged, _) = add_image(&dataset, INLINE_LIMIT * 4, NOW - 2);
    let path = files(&blobs).remove(0);
    let mut bytes = fs::read(&path).unwrap();
    // Damage the second half, so part of it has already been written.
    let at = bytes.len() - 10;
    bytes[at] ^= 1;
    fs::write(&path, &bytes).unwrap();
    let (good, expected) = add_image(&dataset, INLINE_LIMIT * 2 + 5, NOW - 1);

    assert_eq!(
        fixture.back_up(&dataset),
        BackupReport {
            items: 3,
            unavailable: 2
        }
    );
    let (restored, report) = fixture.restore(PASSPHRASE).unwrap();
    assert_eq!((report.items, report.unavailable), (3, 2));
    assert_eq!(restored.list(None, None, 10).unwrap().len(), 3);
    for id in [&missing, &damaged] {
        assert!(matches!(
            restored.read(id, "image/png"),
            Err(StorageError::BlobMissing)
        ));
    }
    assert_eq!(restored.read(&good, "image/png").unwrap(), expected);
}

#[test]
fn restoring_an_old_backup_lifts_limits_that_would_delete_it() {
    let fixture = Fixture::new("limits");
    let dataset = fixture.dataset();
    for n in 0..12 {
        add(&dataset, &format!("synthetic {n}"), NOW - 200 * DAY + n);
    }
    dataset
        .set_retention(Retention {
            max_days: 90,
            max_items: 10,
            max_bytes: 1024 * 1024,
        })
        .unwrap();
    assert!(dataset.lift_exceeded_limits(NOW).unwrap());
    assert_eq!(
        dataset.retention().unwrap(),
        Retention {
            max_days: 0,
            max_items: 0,
            max_bytes: 1024 * 1024
        }
    );
    assert_eq!(dataset.enforce_retention(NOW).unwrap().removed, 0);
    assert!(!dataset.lift_exceeded_limits(NOW).unwrap());
}

/// A well-formed backup with arbitrary contents, as someone who knows the
/// passphrase could make it.
struct Forgery {
    version: i64,
    sql: String,
    attachments: Vec<(String, Vec<u8>)>,
}

impl Forgery {
    const ITEM: &'static str = "0123456789abcdef0123456789abcdef";

    fn new(sql: &str) -> Self {
        Self {
            version: schema::CURRENT_VERSION,
            sql: sql.to_owned(),
            attachments: Vec::new(),
        }
    }

    fn write(&self, fixture: &Fixture) {
        let key = SecretKey::generate().unwrap();
        let path = fixture.root.join("forged.db");
        for suffix in ["", "-wal", "-shm"] {
            let _ = fs::remove_file(fixture.root.join(format!("forged.db{suffix}")));
        }
        {
            let mut database = EncryptedDatabase::open(&path, &key).unwrap();
            schema::migrate(database.connection_mut()).unwrap();
            let connection = database.connection();
            connection
                .execute_batch("PRAGMA foreign_keys = OFF; PRAGMA ignore_check_constraints = ON;")
                .unwrap();
            connection
                .execute_batch(&format!(
                    "INSERT INTO items(id, category, created_at, updated_at)
                       VALUES ('{id}', 'text', 1, 1);
                     INSERT INTO representations(item_id, format, inline_data, byte_len)
                       VALUES ('{id}', 'text/plain', CAST('ok' AS BLOB), 2);",
                    id = Self::ITEM
                ))
                .unwrap();
            connection.execute_batch(&self.sql).unwrap();
            connection
                .pragma_update(None, "user_version", self.version)
                .unwrap();
            connection
                .query_row("PRAGMA journal_mode = DELETE", [], |_| Ok(()))
                .unwrap();
        }
        let manifest = serde_json::to_vec(&Manifest {
            app_version: "0.0.0".into(),
            created_at: NOW,
            schema_version: self.version,
            attachments: self.attachments.len() as u64,
            preferences: None,
        })
        .unwrap();
        let (header, backup_key) = seal_header(PASSPHRASE, FAST).unwrap();
        let mut out = header.to_vec();
        let mut stream = SealWriter::new(&backup_key, &stream_context(&header), &mut out).unwrap();
        stream
            .write_all(&(manifest.len() as u32).to_be_bytes())
            .unwrap();
        stream.write_all(&manifest).unwrap();
        stream.write_all(key.expose()).unwrap();
        let mut frames = FrameWriter(&mut stream);
        frames.write_all(&fs::read(&path).unwrap()).unwrap();
        frames.end(true).unwrap();
        for (id, data) in &self.attachments {
            stream.write_all(id.as_bytes()).unwrap();
            let mut frames = FrameWriter(&mut stream);
            frames.write_all(data).unwrap();
            frames.end(true).unwrap();
        }
        stream.finish().unwrap();
        fs::write(fixture.file(), out).unwrap();
    }
}

#[test]
fn well_formed_but_hostile_backups_are_refused() {
    let fixture = Fixture::new("hostile");
    let id = Forgery::ITEM;
    let blob = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    // The forgery helper itself makes acceptable backups.
    Forgery::new("").write(&fixture);
    assert_eq!(fixture.restore(PASSPHRASE).unwrap().1.items, 1);

    let second = |values: &str| {
        format!("INSERT INTO items(id, category, created_at, updated_at) VALUES ({values});")
    };
    for (what, sql) in [
        (
            "a trigger",
            "CREATE TRIGGER t AFTER INSERT ON items BEGIN DELETE FROM items; END;".to_owned(),
        ),
        ("a view", "CREATE VIEW v AS SELECT 1;".to_owned()),
        (
            "a view in place of a table",
            "DROP TABLE retention; CREATE VIEW retention AS SELECT 1 AS id, 0 AS max_days, 0 AS max_items, 0 AS max_bytes;".to_owned(),
        ),
        (
            "a virtual table in place of a table",
            "DROP TABLE capture_exclusions; CREATE VIRTUAL TABLE capture_exclusions USING fts5(app);".to_owned(),
        ),
        ("a missing table", "DROP TABLE collection_items;".to_owned()),
        (
            "an item ID that is a path",
            second("'../../settings.json', 'text', 1, 1"),
        ),
        (
            "an unknown category",
            second(&format!("'{blob}', 'vault', 1, 1")),
        ),
        (
            "an item with no content",
            second(&format!("'{blob}', 'text', 1, 1")),
        ),
        (
            "a format that is a path",
            format!("UPDATE representations SET format = '../x' WHERE item_id = '{id}';"),
        ),
        (
            "an attachment that is not in the file",
            format!("INSERT INTO representations(item_id, format, blob_id, byte_len) VALUES ('{id}', 'image/png', '{blob}', 5);"),
        ),
        (
            "content for an item that does not exist",
            format!("INSERT INTO representations(item_id, format, inline_data, byte_len) VALUES ('{blob}', 'text/plain', x'00', 1);
                     INSERT INTO items_fts(item_id, body) VALUES ('{blob}', 'x');"),
        ),
        (
            "two search entries for one item",
            format!("INSERT INTO items_fts(item_id, body) VALUES ('{id}', 'x'), ('{id}', 'y');"),
        ),
        (
            "an invalid excluded app",
            "INSERT INTO capture_exclusions(app) VALUES ('<script>');".to_owned(),
        ),
        (
            "a negative limit",
            "UPDATE retention SET max_days = -1;".to_owned(),
        ),
        (
            "a limit that would delete everything",
            "UPDATE retention SET max_items = 1;".to_owned(),
        ),
        (
            "a collection with a control character",
            format!("INSERT INTO collections(id, name, created_at) VALUES ('{blob}', 'a' || char(7), 1);"),
        ),
    ] {
        Forgery::new(&sql).write(&fixture);
        match fixture.restore(PASSPHRASE) {
            Ok(_) => panic!("{what} was accepted"),
            Err(error) => assert!(matches!(error, StorageError::Damaged), "{what}: {error:?}"),
        }
    }

    // Attachment sections: not our ID format, repeated, or used twice.
    let use_blob = |format: &str| {
        format!(
            "INSERT INTO representations(item_id, format, blob_id, byte_len)
             VALUES ('{id}', '{format}', '{blob}', 1);"
        )
    };
    for (what, sql, attachments) in [
        (
            "an attachment ID that is a path",
            String::new(),
            vec!["../../../../../settings.json-pad"],
        ),
        (
            "a repeated attachment",
            use_blob("image/png"),
            vec![blob, blob],
        ),
        (
            "an attachment used twice",
            use_blob("image/png") + &use_blob("image/tiff"),
            vec![blob],
        ),
    ] {
        let mut forgery = Forgery::new(&sql);
        forgery.attachments = attachments
            .into_iter()
            .map(|id| (id.to_owned(), vec![1]))
            .collect();
        assert!(forgery.attachments.iter().all(|(id, _)| id.len() == 32));
        forgery.write(&fixture);
        assert!(
            matches!(fixture.restore(PASSPHRASE), Err(StorageError::Damaged)),
            "{what}"
        );
    }
}

#[test]
fn versions_other_than_supported_ones_are_refused() {
    let fixture = Fixture::new("versions");
    let mut newer = Forgery::new("");
    newer.version = schema::CURRENT_VERSION + 1;
    newer.write(&fixture);
    assert!(matches!(
        fixture.restore(PASSPHRASE),
        Err(StorageError::NewerSchema)
    ));
    let mut older = Forgery::new("");
    older.version = OLDEST_SCHEMA - 1;
    older.write(&fixture);
    assert!(matches!(
        fixture.restore(PASSPHRASE),
        Err(StorageError::Damaged)
    ));
}

#[test]
fn dates_in_the_future_are_brought_back_to_now() {
    let fixture = Fixture::new("future");
    Forgery::new("UPDATE items SET updated_at = 9223372036854775807, created_at = -5;")
        .write(&fixture);
    let (restored, _) = fixture.restore(PASSPHRASE).unwrap();
    let item = &restored.list(None, None, 10).unwrap()[0];
    assert_eq!((item.created_at, item.updated_at), (0, NOW));
}

#[test]
fn the_default_cost_is_acceptable_and_headers_do_not_repeat() {
    assert!(Cost::DEFAULT.acceptable());
    let (first, _) = seal_header(PASSPHRASE, FAST).unwrap();
    let (second, _) = seal_header(PASSPHRASE, FAST).unwrap();
    assert_ne!(first[21..], second[21..]);
    assert!(passphrase_is_acceptable("twelve chars"));
    assert!(!passphrase_is_acceptable("eleven char"));
    assert!(!passphrase_is_acceptable(&"x".repeat(1025)));
}

#[test]
fn argon2id_matches_the_published_vector_and_openssl() {
    // RFC 9106, section 5.3.
    let mut parameters = argon2::ParamsBuilder::new();
    parameters
        .m_cost(32)
        .t_cost(3)
        .p_cost(4)
        .output_len(32)
        .data(argon2::AssociatedData::new(&[4; 12]).unwrap());
    let mut tag = [0u8; 32];
    Argon2::new_with_secret(
        &[3; 8],
        Algorithm::Argon2id,
        Version::V0x13,
        parameters.build().unwrap(),
    )
    .unwrap()
    .hash_password_into(&[1; 32], &[2; 16], &mut tag)
    .unwrap();
    assert_eq!(
        tag,
        hex_literal::hex!("0d640df58d78766c08c037a34a8b53c9d01ef0452d75b65eb52520e96b01e659")
    );

    // Our own use of it, against `openssl kdf ... ARGON2ID` (3.6.5, 4.1.0).
    // If this changes, existing backups can no longer be opened.
    let key = passphrase_key(PASSPHRASE, &[7; SALT_LEN], FAST).unwrap();
    assert_eq!(
        key.expose(),
        &hex_literal::hex!("e3a1d89196a10038bb323ba52eb3d1f653ee83876853b7c613459bd205ae2a01")
    );
}

#[test]
fn the_shipping_passphrase_cost_round_trips_and_is_accepted_on_import() {
    assert!(Cost::DEFAULT.acceptable());
    let started = std::time::Instant::now();
    let (header, key) = seal_header(PASSPHRASE, Cost::DEFAULT).unwrap();
    println!("one derivation: {:?}", started.elapsed());
    let opened = open_header(&header, PASSPHRASE).unwrap();
    assert_eq!(opened.expose(), key.expose());
    assert!(matches!(
        open_header(&header, "synthetic passphrase 2"),
        Err(StorageError::WrongPassphrase)
    ));
}
