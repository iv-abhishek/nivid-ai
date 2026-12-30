//! What needs a look inside: a save that stops half way, a full disk, and other layouts.
use super::*;
use serde_json::json;

struct Plain;

impl Guard for Plain {
    fn protect(&self, key: &[u8]) -> Result<Vec<u8>, String> {
        Ok(key.to_vec())
    }
    fn open(&self, kept: &[u8]) -> Result<Vec<u8>, String> {
        Ok(kept.to_vec())
    }
}

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nivid-storage-in-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn secret() -> Secret {
    Secret::Key(Zeroizing::new(vec![9; KEY_BYTES]))
}

#[test]
fn t08_a_save_that_stops_half_way_leaves_the_last_state() {
    let (dir, copy) = (folder("t08"), folder("t08-copy"));
    let (mut s, _) = Storage::create(&dir, &Plain).unwrap();
    let id = s.save_project(None, &json!({"quantity": 1})).unwrap();
    // Little memory, so that the half save is already in the file.
    s.db.execute_batch("PRAGMA cache_size = 5;").unwrap();
    let t = s.db.transaction_with_behavior(TransactionBehavior::Immediate).unwrap();
    for n in 0..200 {
        put_project(&t, Some(&id), &json!({"quantity": n + 2, "text": "word ".repeat(2000)})).unwrap();
    }
    // The power goes now: the files are as they are on the disk.
    let mut names = Vec::new();
    for f in std::fs::read_dir(&dir).unwrap().map(|f| f.unwrap()) {
        std::fs::copy(f.path(), copy.join(f.file_name())).unwrap();
        names.push(f.file_name().into_string().unwrap());
    }
    assert!(names.iter().any(|n| n.ends_with("-journal")), "{names:?}");
    // The half save cannot be read in any of the files either.
    for f in std::fs::read_dir(&copy).unwrap().map(|f| f.unwrap().path()) {
        let bytes = std::fs::read(&f).unwrap();
        assert!([&b"word word"[..], b"quantity", b"SQLite format", b"CREATE TABLE"].iter().all(|w| !bytes.windows(w.len()).any(|x| x == *w)), "{}", f.display());
    }
    drop(t);
    let after = Storage::open(&copy, &Plain).unwrap();
    assert_eq!(after.project(&id).unwrap(), json!({"quantity": 1}));
    assert_eq!(after.versions(&id).unwrap().len(), 1);
    drop((s, after));
    [dir, copy].iter().for_each(|d| std::fs::remove_dir_all(d).unwrap());
}

#[test]
fn t09_a_full_disk_gives_a_clear_message_and_keeps_the_last_state() {
    let dir = folder("t09");
    let (mut s, _) = Storage::create(&dir, &Plain).unwrap();
    let id = s.save_project(None, &json!({"quantity": 1})).unwrap();
    let pages = number(&s.db, "page_count").unwrap();
    s.db.query_row(&format!("PRAGMA max_page_count = {}", pages + 2), [], |_| Ok(())).unwrap();
    let e = s.save_project(Some(&id), &json!({"text": "word ".repeat(20000)})).unwrap_err();
    assert!(e.contains("disk is full"), "{e}");
    assert_eq!(s.project(&id).unwrap(), json!({"quantity": 1}));
    drop(s);
    assert_eq!(Storage::open(&dir, &Plain).unwrap().project(&id).unwrap(), json!({"quantity": 1}));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn t10_t11_older_and_newer_layouts() {
    let dir = folder("t10");
    let file = dir.join("a.db");
    drop(new_file(&file, &secret(), &["CREATE TABLE a (x);"]).unwrap());
    let old = std::fs::read(&file).unwrap();
    // The update fails: the file is as it was, and the copy is there.
    let e = open_file(&file, &secret(), &["CREATE TABLE a (x);", "CREATE TABLE b (x); CREATE TABLE a (x);"], DAMAGED).err().unwrap();
    assert!(!e.contains("CREATE"), "{e}");
    assert_eq!(std::fs::read(&file).unwrap(), old);
    assert_eq!(std::fs::read(dir.join("a.before-update-1")).unwrap(), old);
    // It works: the copy goes.
    let two = ["CREATE TABLE a (x);", "CREATE TABLE b (x);"];
    let db = open_file(&file, &secret(), &two, DAMAGED).unwrap();
    assert_eq!(number(&db, "user_version").unwrap(), 2);
    drop(db);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    // A newer one is refused and stays as it is.
    let new = std::fs::read(&file).unwrap();
    let e = open_file(&file, &secret(), &two[..1], DAMAGED).err().unwrap();
    assert!(e.contains("newer version"), "{e}");
    assert_eq!(std::fs::read(&file).unwrap(), new);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn t15_a_storage_in_use_is_not_called_damaged() {
    let dir = folder("t15");
    let (mut s, code) = Storage::create(&dir, &Plain).unwrap();
    let mut other = Storage::open(&dir, &Plain).unwrap();
    s.db.execute_batch("BEGIN EXCLUSIVE").unwrap();
    for e in [Storage::open(&dir, &Plain).err(), Storage::open_once(&dir, &code).err(), other.save_project(None, &json!({})).err(), other.project("x").err()] {
        let e = e.unwrap();
        assert!(e.contains("in use"), "{e}");
    }
    s.db.execute_batch("COMMIT").unwrap();
    s.save_project(None, &json!({})).unwrap();
    drop((s, other));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn t14_the_place_of_a_deleted_project_leaves_the_file() {
    let dir = folder("t14");
    let (mut s, _) = Storage::create(&dir, &Plain).unwrap();
    let before = number(&s.db, "page_count").unwrap();
    let id = s.save_project(None, &json!({"text": "word ".repeat(50000)})).unwrap();
    assert!(number(&s.db, "page_count").unwrap() > before + 10);
    s.delete(&id).unwrap();
    assert_eq!((number(&s.db, "page_count").unwrap(), number(&s.db, "freelist_count").unwrap(), number(&s.db, "secure_delete").unwrap()), (before, 0, 1));
    // The pages as they are inside the encryption.
    let file = dir.join(STORAGE_FILE);
    s.db.execute("ATTACH ?1 AS plain KEY ''", [dir.join("plain").to_str().unwrap()]).unwrap();
    s.db.query_row("SELECT sqlcipher_export('plain')", [], |_| Ok(())).unwrap();
    let plain = std::fs::read(dir.join("plain")).unwrap();
    assert!(plain.starts_with(b"SQLite format") && !plain.windows(9).any(|w| w == b"word word"));
    assert!(file.exists());
    drop(s);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_backup_with_strange_contents_does_no_harm() {
    let dir = folder("strange");
    let (mut s, _) = Storage::create(&dir, &Plain).unwrap();
    s.save_project(None, &json!({"quantity": 1})).unwrap();
    let words = "one two three four";
    let make = |name: &str, sql: &str| {
        let file = dir.join(name);
        let db = new_file(&file, &Secret::Words(password(words)), LAYOUT).unwrap();
        db.execute_batch("PRAGMA foreign_keys = OFF").unwrap();
        db.execute_batch(sql).unwrap();
        file
    };
    let id = "0123456789abcdef";
    let put = |id: &str, body: &str| format!("INSERT INTO projects VALUES ('{id}', 'x', 'never', NULL); INSERT INTO versions VALUES ('{id}', 9223372036854775807, 'never', '{body}');");
    let refused = [
        put(id, "not json"), put(id, "[1]"), put("../../x", "{}"),
        format!("INSERT INTO projects VALUES ('{id}', 'x', 'never', NULL);"),
        "DROP TABLE profiles; CREATE VIEW profiles AS SELECT 1 AS id, 1 AS changed, 1 AS copy_of, 1 AS body, 1 AS logo;".to_string(),
        "CREATE TRIGGER t AFTER INSERT ON projects BEGIN DELETE FROM projects; END;".to_string(),
        "DROP TABLE records;".to_string(),
    ];
    for (n, sql) in refused.iter().enumerate() {
        let e = s.restore(&make(&format!("r{n}"), sql), words).err().unwrap_or_else(|| panic!("{sql}"));
        assert_eq!(e, BAD_BACKUP);
    }
    assert_eq!(s.projects().unwrap().len(), 1, "nothing of them came in");
    // Odd numbers, times and signs are put right.
    let title = "{\"document\": {\"values\": {\"bid_title\": \"A\\u001b[2J\"}}}";
    s.restore(&make("ok", &put(id, title)), words).unwrap();
    let e = s.projects().unwrap().into_iter().find(|e| e.id == id).unwrap();
    assert!(e.title == "A[2J" && e.changed.starts_with("20"), "{e:?}");
    s.save_project(Some(id), &json!({"quantity": 2})).unwrap();
    assert_eq!(s.versions(id).unwrap().iter().map(|v| v.number).collect::<Vec<_>>(), [1, 2]);
    let left: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).filter(|n| n.starts_with(RESTORE)).collect();
    assert!(left.is_empty(), "{left:?}");
    drop(s);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn only_old_files_that_nivid_made_are_removed() {
    let dir = folder("tidy");
    drop(Storage::create(&dir, &Plain).unwrap());
    let ours = ["nivid-restoring-0123456789abcdef.part", "nivid-restoring-0123456789abcdef.before-update-0", "nivid.before-update-1"];
    let theirs = ["restore-notes.txt", "restore-20261228", "nivid-restoring-notes.part", "nivid-restoring-0123456789abcdef.docx", "nivid.before-update-notes.txt", "nivid.before-update-", "nivid.docx"];
    let long_ago = std::time::SystemTime::now() - Duration::from_secs(9000);
    for name in ours.iter().chain(&theirs) {
        std::fs::File::create(dir.join(name)).unwrap().set_modified(long_ago).unwrap();
    }
    let running = dir.join("nivid-restoring-ffffffffffffffff.part");
    std::fs::write(&running, "x").unwrap();
    Storage::open(&dir, &Plain).unwrap();
    assert!(ours.iter().all(|n| !dir.join(n).exists()) && theirs.iter().all(|n| dir.join(n).exists()) && running.exists());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_password_that_looks_like_a_key_is_still_a_password() {
    let words = format!("x'{}'", "ab".repeat(32));
    assert!(Secret::Words(Zeroizing::new(words)).pragma().starts_with("nivid:"));
}

/// A backup that somebody changed by hand.
fn crafted(name: &str, sql: &str) -> (Result<Moved, String>, Storage, PathBuf) {
    let (from, to) = (folder(&format!("{name}-from")), folder(&format!("{name}-to")));
    let (mut a, _) = Storage::create(&from, &Plain).unwrap();
    let (mut b, _) = Storage::create(&to, &Plain).unwrap();
    a.save_project(None, &serde_json::json!({"title": "One"})).unwrap();
    let file = from.join("backup");
    const WORDS: &str = "green rabbit table magnet";
    a.backup(&file, WORDS, None).unwrap();
    let db = connect(&file, &Secret::Words(password(WORDS)), false).unwrap();
    db.execute_batch(sql).unwrap();
    drop(db);
    let got = b.restore(&file, WORDS);
    // Windows does not delete a file that is open.
    drop(a);
    std::fs::remove_dir_all(from).unwrap();
    (got, b, to)
}

#[test]
fn a_crafted_backup_is_refused() {
    let profile = |logo: &str| format!("INSERT INTO profiles (id, title, changed, body, logo) VALUES ('00000000000000aa', 'x', '2026-12-30 00:00:00', '{{\"name\": \"x\"}}', {logo})");
    let cases = [
        ("same-id", "INSERT INTO records (id, title, changed, body) SELECT id, 'x', changed, '{}' FROM projects".to_string()),
        ("grown", "ALTER TABLE projects ADD COLUMN more TEXT AS (hex(zeroblob(1000)))".to_string()),
        ("view", "CREATE VIEW more AS SELECT 1".to_string()),
        ("trigger", "CREATE TRIGGER more AFTER INSERT ON projects BEGIN SELECT 1; END".to_string()),
        ("table", "CREATE TABLE more (a)".to_string()),
        ("logo", profile("CAST('echo here' AS BLOB)")),
    ];
    for (name, sql) in cases {
        let (got, to, dir) = crafted(name, &sql);
        assert_eq!(got, Err(BAD_BACKUP.into()), "{name}");
        assert!(to.projects().unwrap().is_empty() && to.profiles().unwrap().is_empty() && to.loose_records().unwrap().is_empty(), "{name}");
        drop(to);
        std::fs::remove_dir_all(dir).unwrap();
    }
    // The same way with a real picture, and without any change, is taken.
    for (name, sql) in [("fine", String::new()), ("picture", profile("x'89504e470d0a1a0a00'"))] {
        let (got, _, dir) = crafted(name, &sql);
        assert_eq!(got.unwrap().projects, 1, "{name}");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
