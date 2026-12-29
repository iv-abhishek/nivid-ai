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
fn a_password_that_looks_like_a_key_is_still_a_password() {
    let words = format!("x'{}'", "ab".repeat(32));
    assert!(Secret::Words(Zeroizing::new(words)).pragma().starts_with("nivid:"));
}
