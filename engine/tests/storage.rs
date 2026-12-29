//! TASK-016: the encrypted storage. The numbers are those of the task's test table. Those that need
//! to stop a save half way, or another layout, are beside the code in `src/storage/`.
use nivid_engine::storage::*;
use nivid_engine::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::Instant;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("nivid-storage-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Stands for a Windows account. It opens only what it closed itself.
struct Account(u8);

impl Guard for Account {
    fn protect(&self, key: &[u8]) -> Result<Vec<u8>, String> {
        Ok(std::iter::once(self.0).chain(key.iter().map(|b| b ^ self.0)).collect())
    }

    fn open(&self, kept: &[u8]) -> Result<Vec<u8>, String> {
        match kept.split_first() {
            Some((who, rest)) if *who == self.0 => Ok(rest.iter().map(|b| b ^ self.0).collect()),
            _ => Err("This is the key of another account.".into()),
        }
    }
}

const ME: Account = Account(0x5a);
const WORDS: [&str; 5] = ["Secret laboratory", "Department of Tests", "Officer Example", "48.7531", "Hidden point"];

fn project() -> Value {
    json!({"value_cr": 48.7531, "quantity": 120, "items": {"Item A": 120}, "warranty_months": 36, "modules": ["installation"],
        "terms": {"rule_set": "central", "channel": "gem", "method": "bid", "bid_date": "2026-12-30", "emd_pct": 2.35},
        "document": {"type": "goods", "values": {"bid_title": "Secret laboratory", "note": "क ख"}}})
}

fn profile() -> Profile {
    serde_json::from_value(json!({"name": "Department of Tests", "rule_set": "central", "address": "Officer Example"})).unwrap()
}

fn record(id: &str) -> word::Record {
    let v = json!({"version": word::RECORD_VERSION, "file": id, "kind": "goods", "project": project(), "points": [], "pages": ["Hidden point"]});
    word::Record::parse(&v.to_string()).unwrap()
}

fn holds(dir: &Path, words: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for f in std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()) {
        let bytes = std::fs::read(&f).unwrap();
        out.extend(words.iter().filter(|w| bytes.windows(w.len()).any(|x| x == w.as_bytes())).map(|w| format!("{}: {w}", f.display())));
    }
    out
}

fn bytes(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut all: Vec<_> = std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()).map(|f| (f.clone(), std::fs::read(&f).unwrap())).collect();
    all.sort();
    all
}

/// The error, which must not hold anything that is secret.
fn refused<T>(r: Result<T, String>, secrets: &[&str]) -> String {
    let e = r.err().expect("must be refused");
    for s in WORDS.iter().chain(secrets) {
        assert!(!e.contains(s), "the message holds a secret: {e}");
    }
    assert!(!e.contains("SELECT") && !e.contains("PRAGMA") && !e.contains("INSERT"), "{e}");
    e
}

#[test]
fn t01_a_project_comes_back_with_every_field_and_its_earlier_versions() {
    let f = Folder::new("t01");
    let (mut s, _) = Storage::create(&f.0, &ME).unwrap();
    let id = s.save_project(None, &project()).unwrap();
    assert_eq!(s.project(&id).unwrap(), project());
    let mut second = project();
    second["quantity"] = json!(121);
    assert_eq!(s.save_project(Some(&id), &second).unwrap(), id);
    // The same again is no new version.
    s.save_project(Some(&id), &second).unwrap();
    drop(s);
    let s = Storage::open(&f.0, &ME).unwrap();
    assert_eq!(s.project(&id).unwrap(), second);
    assert_eq!(s.versions(&id).unwrap().len(), 2);
    assert_eq!(s.project_version(&id, 1).unwrap(), project());
    let all = s.projects().unwrap();
    assert!(all.len() == 1 && all[0].title == "Secret laboratory" && all[0].id == id);
}

#[test]
fn a_profile_comes_back_with_its_logo() {
    let f = Folder::new("profile");
    let (mut s, _) = Storage::create(&f.0, &ME).unwrap();
    let id = s.save_profile(None, &profile(), Some(b"logo bytes")).unwrap();
    assert_eq!(s.profile(&id).unwrap(), (profile(), Some(b"logo bytes".to_vec())));
    assert_eq!(s.profiles().unwrap()[0].title, "Department of Tests");
}

#[test]
fn t02_t03_nothing_can_be_read_in_the_files() {
    let f = Folder::new("t02");
    let (mut s, code) = Storage::create(&f.0, &ME).unwrap();
    s.save_project(None, &project()).unwrap();
    s.save_profile(None, &profile(), Some(b"Hidden point")).unwrap();
    s.save_record("r1", &record("r1"), None).unwrap();
    let plain = code.replace('-', "");
    let secret: Vec<&str> = WORDS.iter().copied().chain([code.as_str(), plain.as_str(), "SQLite format"]).collect();
    assert!(holds(&f.0, &secret).is_empty(), "{:?}", holds(&f.0, &secret));
    drop(s);
    assert!(holds(&f.0, &secret).is_empty(), "{:?}", holds(&f.0, &secret));
    let normal = rusqlite::Connection::open(f.0.join(STORAGE_FILE)).unwrap();
    assert!(normal.query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get::<_, i64>(0)).is_err());
}

#[test]
fn t04_a_changed_file_is_refused_and_not_overwritten() {
    let f = Folder::new("t04");
    let (mut s, _) = Storage::create(&f.0, &ME).unwrap();
    for _ in 0..30 {
        s.save_project(None, &project()).unwrap();
    }
    drop(s);
    let file = f.0.join(STORAGE_FILE);
    let good = std::fs::read(&file).unwrap();
    for at in [3, good.len() / 2, good.len() - 40] {
        let mut bad = good.clone();
        bad[at] ^= 1;
        std::fs::write(&file, &bad).unwrap();
        let e = refused(Storage::open(&f.0, &ME), &[]);
        assert!(e.contains("damaged"), "{e}");
        assert_eq!(std::fs::read(&file).unwrap(), bad);
    }
    std::fs::write(&file, &good[..good.len() - 4096]).unwrap();
    refused(Storage::open(&f.0, &ME), &[]);
    // The key of another storage.
    let other = Folder::new("t04-other");
    drop(Storage::create(&other.0, &ME).unwrap());
    std::fs::write(&file, &good).unwrap();
    std::fs::copy(other.0.join(KEY_FILE), f.0.join(KEY_FILE)).unwrap();
    refused(Storage::open(&f.0, &ME), &[]);
    assert_eq!(std::fs::read(&file).unwrap(), good);
}

#[test]
fn t05_t06_t07_another_account_needs_the_recovery_code() {
    let f = Folder::new("t05");
    let (mut s, code) = Storage::create(&f.0, &ME).unwrap();
    let id = s.save_project(None, &project()).unwrap();
    drop(s);
    let new = Account(7);
    let e = refused(Storage::open(&f.0, &new), &[&code]);
    assert!(e.contains("recovery code"), "{e}");
    let before = bytes(&f.0);
    let mut nearly = code.as_bytes().to_vec();
    let last = nearly.len() - 1;
    nearly[last] = if nearly[last] == b'7' { b'8' } else { b'7' };
    let nearly = String::from_utf8(nearly).unwrap();
    let wrong = ["", "abc", "0000-0000-0000-0000-0000-0000-0000-0000", nearly.as_str(), "x'00'"];
    let said: Vec<String> = wrong.iter().map(|c| refused(Storage::recover(&f.0, &new, c), &[&code, &nearly])).collect();
    assert!(said.iter().all(|e| *e == said[0]), "{said:?}");
    assert_eq!(bytes(&f.0), before, "a wrong code changes nothing");
    // As people type it.
    let typed = format!(" {} ", code.to_lowercase().replace('-', " "));
    assert_eq!(Storage::recover(&f.0, &new, &typed).unwrap().project(&id).unwrap(), project());
    assert_eq!(Storage::open(&f.0, &new).unwrap().project(&id).unwrap(), project());
    // The key file can be lost as well.
    std::fs::remove_file(f.0.join(KEY_FILE)).unwrap();
    refused(Storage::open(&f.0, &new), &[&code]);
    Storage::recover(&f.0, &new, &code).unwrap();
}

#[test]
fn each_storage_has_its_own_code_and_is_never_replaced() {
    let (a, b) = (Folder::new("own-a"), Folder::new("own-b"));
    let (s, one) = Storage::create(&a.0, &ME).unwrap();
    drop(s);
    let (_, two) = Storage::create(&b.0, &ME).unwrap();
    assert!(one != two && one.len() == 39 && one.split('-').count() == 8, "8 groups of 4");
    let before = bytes(&a.0);
    refused(Storage::create(&a.0, &ME), &[&one]);
    std::fs::remove_file(a.0.join(KEY_FILE)).unwrap();
    refused(Storage::create(&a.0, &ME), &[&one]);
    assert_eq!(bytes(&a.0).len(), before.len() - 1);
    let empty = Folder::new("own-c");
    let e = refused(Storage::open(&empty.0, &ME), &[]);
    assert!(e.contains("no storage") && bytes(&empty.0).is_empty(), "{e}");
}

const PASSWORD: &str = "a long 'password' of 2026";

#[test]
fn t12_a_backup_opens_on_another_computer() {
    let (f, out, new) = (Folder::new("t12"), Folder::new("t12-out"), Folder::new("t12-new"));
    let (mut s, _) = Storage::create(&f.0, &ME).unwrap();
    let id = s.save_project(None, &project()).unwrap();
    let mut second = project();
    second["quantity"] = json!(5);
    s.save_project(Some(&id), &second).unwrap();
    let who = s.save_profile(None, &profile(), Some(b"logo")).unwrap();
    s.save_record("r1", &record("r1"), Some(&id)).unwrap();
    let file = out.0.join("all.nividbackup");
    s.backup(&file, PASSWORD, None).unwrap();
    assert!(holds(&out.0, &WORDS).is_empty() && bytes(&out.0).len() == 1, "one file, and nothing to read in it");
    refused(s.backup(&file, PASSWORD, None), &[PASSWORD]);
    let e = refused(s.backup(&out.0.join("b"), "short", None), &["short\""]);
    assert!(e.contains("characters") && bytes(&out.0).len() == 1, "{e}");

    let (mut t, _) = Storage::create(&new.0, &Account(9)).unwrap();
    let r = t.restore(&file, PASSWORD).unwrap();
    assert_eq!((r.projects, r.profiles, r.records), (1, 1, 1));
    assert_eq!(t.project(&id).unwrap(), second);
    assert_eq!(t.versions(&id).unwrap().len(), 2);
    assert_eq!(t.profile(&who).unwrap(), (profile(), Some(b"logo".to_vec())));
    assert_eq!(t.record("r1").unwrap(), Some(record("r1")));
    // Once more brings nothing new.
    let r = t.restore(&file, PASSWORD).unwrap();
    assert_eq!((r.projects, r.profiles, r.records, r.copies), (0, 0, 0, 0));
    // Changed here only: the backup has nothing that is not here.
    let mut mine = project();
    mine["quantity"] = json!(77);
    t.save_project(Some(&id), &mine).unwrap();
    assert_eq!(t.restore(&file, PASSWORD).unwrap(), Restored::default());
    // Changed in both places: nothing is overwritten, and the one of the backup stands beside it.
    let mut theirs = project();
    theirs["quantity"] = json!(88);
    s.save_project(Some(&id), &theirs).unwrap();
    let file = out.0.join("later.nividbackup");
    s.backup(&file, PASSWORD, None).unwrap();
    let r = t.restore(&file, PASSWORD).unwrap();
    assert_eq!((r.projects, r.copies), (1, 1));
    assert_eq!(t.project(&id).unwrap(), mine);
    assert_eq!(t.projects().unwrap().len(), 2);
    assert_eq!(t.restore(&file, PASSWORD).unwrap(), Restored::default(), "the copy is known");
    // Only the copy is left, and the records of the backup find it.
    t.delete(&id).unwrap();
    let r = t.restore(&file, PASSWORD).unwrap();
    assert_eq!((r.projects, r.records), (0, 1));
    assert_eq!(t.record_project("r1").unwrap(), Some(t.projects().unwrap()[0].id.clone()));
    assert_eq!(bytes(&new.0).len(), 3, "no file of the restore is left");
}

#[test]
fn one_project_can_go_to_another_officer() {
    let (f, out, new) = (Folder::new("one"), Folder::new("one-out"), Folder::new("one-new"));
    let (mut s, _) = Storage::create(&f.0, &ME).unwrap();
    let id = s.save_project(None, &project()).unwrap();
    let other = s.save_project(None, &json!({"quantity": 1})).unwrap();
    s.save_profile(None, &profile(), None).unwrap();
    s.save_record("r1", &record("r1"), Some(&id)).unwrap();
    s.save_record("r2", &record("r2"), Some(&other)).unwrap();
    let file = out.0.join("one");
    refused(s.backup(&file, PASSWORD, Some("nothing")), &[]);
    s.backup(&file, PASSWORD, Some(&id)).unwrap();
    let (mut t, _) = Storage::create(&new.0, &Account(9)).unwrap();
    t.restore(&file, PASSWORD).unwrap();
    assert_eq!(t.projects().unwrap().len(), 1);
    assert!(t.profiles().unwrap().is_empty() && t.record("r1").unwrap().is_some() && t.record("r2").unwrap().is_none());
}

#[test]
fn t13_a_bad_backup_does_not_touch_the_storage() {
    let (f, out) = (Folder::new("t13"), Folder::new("t13-out"));
    let (mut s, _) = Storage::create(&f.0, &ME).unwrap();
    s.save_project(None, &project()).unwrap();
    let file = out.0.join("b");
    s.backup(&file, PASSWORD, None).unwrap();
    let before = bytes(&f.0);
    refused(s.restore(&file, "another password"), &[PASSWORD, "another password"]);
    let good = std::fs::read(&file).unwrap();
    for cut in [0, 100, good.len() / 2, good.len() - 4096] {
        std::fs::write(&file, &good[..cut]).unwrap();
        refused(s.restore(&file, PASSWORD), &[PASSWORD]);
        assert_eq!(std::fs::read(&file).unwrap().len(), cut, "the backup itself is not changed");
    }
    refused(s.restore(&out.0.join("none"), PASSWORD), &[PASSWORD]);
    assert_eq!(bytes(&f.0), before);
    assert!(!out.0.join("none").exists());
}

#[test]
fn t14_a_deleted_project_is_gone_with_its_versions_and_records() {
    let f = Folder::new("t14");
    let (mut s, _) = Storage::create(&f.0, &ME).unwrap();
    let (id, other) = (s.save_project(None, &project()).unwrap(), s.save_project(None, &json!({"quantity": 1})).unwrap());
    s.save_record("r1", &record("r1"), Some(&id)).unwrap();
    s.delete(&id).unwrap();
    refused(s.project(&id), &[]);
    assert!(s.record("r1").unwrap().is_none() && s.versions(&id).unwrap().is_empty());
    assert_eq!(s.projects().unwrap().len(), 1);
    refused(s.delete(&id), &[]);
    refused(s.save_project(Some(&id), &project()), &[]);
    s.project(&other).unwrap();
}

#[test]
fn t15_two_at_once_lose_nothing() {
    let f = Folder::new("t15");
    drop(Storage::create(&f.0, &ME).unwrap());
    let one = |n: i64| {
        let dir = f.0.clone();
        std::thread::spawn(move || {
            let mut s = Storage::open(&dir, &ME).unwrap();
            for i in 0..20 {
                s.save_project(None, &json!({"quantity": n * 100 + i})).unwrap();
            }
        })
    };
    [one(1), one(2)].into_iter().for_each(|t| t.join().unwrap());
    assert_eq!(Storage::open(&f.0, &ME).unwrap().projects().unwrap().len(), 40);
}

#[test]
fn t17_t18_the_record_of_a_review_is_found_by_its_file() {
    let f = Folder::new("t17");
    let (mut s, _) = Storage::create(&f.0, &ME).unwrap();
    s.save_record("r1", &record("r1"), None).unwrap();
    assert_eq!(s.record("r1").unwrap(), Some(record("r1")));
    assert_eq!(s.record("r2").unwrap(), None);
}

#[test]
fn t19_folders_with_spaces_hindi_letters_and_long_names_work() {
    let f = Folder::new("t19");
    let long = "n".repeat(90);
    for dir in [f.0.join("My bids"), f.0.join("निविदा दस्तावेज़"), f.0.join(&long).join(&long).join(&long)] {
        let (mut s, code) = Storage::create(&dir, &ME).unwrap();
        let id = s.save_project(None, &project()).unwrap();
        s.backup(&dir.join("मेरा backup"), PASSWORD, None).unwrap();
        s.restore(&dir.join("मेरा backup"), PASSWORD).unwrap();
        drop(s);
        Storage::recover(&dir, &ME, &code).unwrap();
        assert_eq!(Storage::open(&dir, &ME).unwrap().project(&id).unwrap(), project());
    }
}

#[test]
fn t20_a_list_of_500_projects_opens_quickly() {
    let f = Folder::new("t20");
    let (mut s, _) = Storage::create(&f.0, &ME).unwrap();
    let mut p = project();
    p["document"]["values"]["scope"] = json!("word ".repeat(1500));
    s.save_projects(&vec![p; 500]).unwrap();
    drop(s);
    let start = Instant::now();
    assert_eq!(Storage::open(&f.0, &ME).unwrap().projects().unwrap().len(), 500);
    let took = start.elapsed();
    // A build for tests on a busy computer is slower than the program.
    assert!(took.as_secs_f64() < 1.0, "{took:?}");
}

#[cfg(windows)]
#[test]
fn t05_windows_protects_the_key_for_this_account() {
    let guard = WindowsAccount;
    let key = [7u8; 32];
    let kept = guard.protect(&key).unwrap();
    assert!(!kept.windows(32).any(|w| w == key));
    assert_eq!(guard.open(&kept).unwrap(), key);
    let mut bad = kept.clone();
    let last = bad.len() - 1;
    bad[last] ^= 1;
    assert!(guard.open(&bad).is_err());
}
