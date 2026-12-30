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

/// The marks of a file copy.
fn copy(id: &str) -> FileMarks {
    FileMarks { id: Some(id.into()), ..FileMarks::default() }
}

/// The marks of a final draft.
fn draft(place: &str, print: u64) -> FileMarks {
    FileMarks { id: None, place: Some(place.into()), print: Some(print) }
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
    let id = s.save_profile(None, &profile(), Some(b"\x89PNG\r\n\x1a\nbytes")).unwrap();
    assert_eq!(s.profile(&id).unwrap(), (profile(), Some(b"\x89PNG\r\n\x1a\nbytes".to_vec())));
    assert_eq!(s.profiles().unwrap()[0].title, "Department of Tests");
}

#[test]
fn t02_t03_nothing_can_be_read_in_the_files() {
    let f = Folder::new("t02");
    let (mut s, code) = Storage::create(&f.0, &ME).unwrap();
    s.save_project(None, &project()).unwrap();
    s.save_profile(None, &profile(), Some(b"\x89PNG\r\n\x1a\nHidden point")).unwrap();
    s.save_record(&copy("r1"), &record("r1"), None).unwrap();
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

fn pair(name: &str) -> (Folder, Folder, Folder) {
    (Folder::new(name), Folder::new(&format!("{name}-out")), Folder::new(&format!("{name}-new")))
}

#[test]
fn t12_a_backup_opens_on_another_computer() {
    let (f, out, new) = (Folder::new("t12"), Folder::new("t12-out"), Folder::new("t12-new"));
    let (mut s, _) = Storage::create(&f.0, &ME).unwrap();
    let id = s.save_project(None, &project()).unwrap();
    let mut second = project();
    second["quantity"] = json!(5);
    s.save_project(Some(&id), &second).unwrap();
    let who = s.save_profile(None, &profile(), Some(b"\x89PNG\r\n\x1a\nlogo")).unwrap();
    s.save_record(&copy("r1"), &record("r1"), Some(&id)).unwrap();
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
    assert_eq!(t.profile(&who).unwrap(), (profile(), Some(b"\x89PNG\r\n\x1a\nlogo".to_vec())));
    assert_eq!(t.record(&copy("r1")).unwrap().unwrap().record, record("r1"));
    // Once more brings nothing new.
    let r = t.restore(&file, PASSWORD).unwrap();
    assert_eq!((r.projects, r.profiles, r.records, r.copies), (0, 0, 0, 0));
    // Changed here only: the backup has nothing that is not here.
    let mut mine = project();
    mine["quantity"] = json!(77);
    t.save_project(Some(&id), &mine).unwrap();
    assert_eq!(t.restore(&file, PASSWORD).unwrap(), Moved::default());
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
    assert_eq!(t.restore(&file, PASSWORD).unwrap(), Moved::default(), "the copy is known");
    // Only the copy is left, and the records of the backup find it.
    t.delete(&id).unwrap();
    let r = t.restore(&file, PASSWORD).unwrap();
    assert_eq!((r.projects, r.records), (0, 1));
    assert_eq!(t.record(&copy("r1")).unwrap().unwrap().project, Some(t.projects().unwrap()[0].id.clone()));
    assert_eq!(bytes(&new.0).len(), 3, "no file of the restore is left");
}

#[test]
fn a_backup_has_every_project_even_if_they_look_alike() {
    let (f, out, new) = pair("alike");
    let (mut s, _) = Storage::create(&f.0, &ME).unwrap();
    let v = |n: i64| json!({"quantity": n});
    // Two started from the same file, and one of them went the way of a third.
    let ids: Vec<String> = [1, 1, 2, 2].iter().map(|n| s.save_project(None, &v(*n)).unwrap()).collect();
    s.save_project(Some(&ids[0]), &v(2)).unwrap();
    ids.iter().enumerate().for_each(|(n, id)| s.save_record(&copy(&format!("r{n}")), &record("r"), Some(id)).unwrap());
    let file = out.0.join("b");
    let b = s.backup(&file, PASSWORD, None).unwrap();
    assert_eq!((b.projects, b.records), (4, 4));
    let (mut t, _) = Storage::create(&new.0, &ME).unwrap();
    let r = t.restore(&file, PASSWORD).unwrap();
    assert_eq!((r.projects, r.records, r.copies), (4, 4, 0));
    for (n, id) in ids.iter().enumerate() {
        assert_eq!(t.project(id).unwrap(), s.project(id).unwrap());
        assert_eq!(t.record(&copy(&format!("r{n}"))).unwrap().unwrap().project.as_ref(), Some(id));
    }
}

#[test]
fn a_backup_with_later_versions_brings_the_project_up_to_date() {
    let (f, out, new) = pair("later");
    let (mut s, _) = Storage::create(&f.0, &ME).unwrap();
    let (mut t, _) = Storage::create(&new.0, &ME).unwrap();
    let id = s.save_project(None, &json!({"quantity": 1})).unwrap();
    s.backup(&out.0.join("1"), PASSWORD, None).unwrap();
    t.restore(&out.0.join("1"), PASSWORD).unwrap();
    s.save_project(Some(&id), &project()).unwrap();
    s.backup(&out.0.join("2"), PASSWORD, None).unwrap();
    let r = t.restore(&out.0.join("2"), PASSWORD).unwrap();
    assert_eq!((r.projects, r.updated, r.copies), (0, 1, 0));
    assert_eq!((t.project(&id).unwrap(), t.versions(&id).unwrap().len()), (project(), 2));
    assert_eq!(t.projects().unwrap()[0].title, "Secret laboratory");
    // The older backup takes nothing back.
    assert_eq!(t.restore(&out.0.join("1"), PASSWORD).unwrap(), Moved::default());
}

#[test]
fn two_officers_who_exchange_a_project_have_it_twice_at_most() {
    let (f, out, new) = pair("both");
    let (mut u, _) = Storage::create(&f.0, &ME).unwrap();
    let (mut v, _) = Storage::create(&new.0, &ME).unwrap();
    let n = std::cell::Cell::new(0);
    let send = |a: &Storage, b: &mut Storage| {
        n.set(n.get() + 1);
        let file = out.0.join(n.get().to_string());
        a.backup(&file, PASSWORD, None).unwrap();
        b.restore(&file, PASSWORD).unwrap()
    };
    let id = u.save_project(None, &json!({"quantity": 1})).unwrap();
    let who = u.save_profile(None, &profile(), None).unwrap();
    send(&u, &mut v);
    u.save_project(Some(&id), &json!({"quantity": 2})).unwrap();
    v.save_project(Some(&id), &json!({"quantity": 3})).unwrap();
    v.save_profile(Some(&who), &profile(), Some(b"\x89PNG\r\n\x1a\nlogo")).unwrap();
    let r = send(&u, &mut v);
    assert_eq!((r.projects, r.profiles, r.copies), (1, 1, 2));
    let r = send(&v, &mut u);
    assert_eq!((r.projects, r.profiles, r.copies), (1, 1, 2));
    for _ in 0..2 {
        assert_eq!((send(&u, &mut v), send(&v, &mut u)), (Moved::default(), Moved::default()));
    }
    for s in [&u, &v] {
        let mut all: Vec<i64> = s.projects().unwrap().iter().map(|p| s.project(&p.id).unwrap()["quantity"].as_i64().unwrap()).collect();
        all.sort();
        assert_eq!((all, s.profiles().unwrap().len()), (vec![2, 3], 2));
    }
}

#[test]
fn passwords_that_are_easy_to_guess_are_refused_and_one_can_be_made() {
    let f = Folder::new("weak");
    let (s, _) = Storage::create(&f.0, &ME).unwrap();
    for weak in ["", "short", "            ", "aaaaaaaaaaaa", "abcabcabcabc", "123456789012", "abcdefghijkl", "Password123456", "tender20tender20", "India@123456", "newdelhi2026", "Government@123", "adminadmin12", "1qaz2wsx3edc", "qwertyuiopas", "oO0iI1lLoO0iI1lLoO0iI1lLoO0iI1lL"] {
        let e = s.backup(&f.0.join("b"), weak, None).unwrap_err();
        assert!(weak.is_empty() || !e.contains(weak), "{e}");
        assert!(!f.0.join("b").exists(), "{weak}");
    }
    for good in ["green rabbit table magnet", "x7#Kp9$wQ2!z", "monsoon42harbour"] {
        s.backup(&f.0.join(good), good, None).unwrap();
    }
    let made = new_password().unwrap();
    s.backup(&f.0.join("b"), &made, None).unwrap();
    let mut s = s;
    s.restore(&f.0.join("b"), &made.to_lowercase()).unwrap();
    // The same accent, as one sign and as two.
    s.backup(&f.0.join("c"), "caf\u{e9} by the river", None).unwrap();
    s.restore(&f.0.join("c"), "cafe\u{301} by the river").unwrap();
}

#[test]
fn one_project_can_go_to_another_officer() {
    let (f, out, new) = (Folder::new("one"), Folder::new("one-out"), Folder::new("one-new"));
    let (mut s, _) = Storage::create(&f.0, &ME).unwrap();
    let id = s.save_project(None, &project()).unwrap();
    let other = s.save_project(None, &json!({"quantity": 1})).unwrap();
    s.save_profile(None, &profile(), None).unwrap();
    s.save_record(&copy("r1"), &record("r1"), Some(&id)).unwrap();
    s.save_record(&copy("r2"), &record("r2"), Some(&other)).unwrap();
    let file = out.0.join("one");
    refused(s.backup(&file, PASSWORD, Some("nothing")), &[]);
    s.backup(&file, PASSWORD, Some(&id)).unwrap();
    let (mut t, _) = Storage::create(&new.0, &Account(9)).unwrap();
    t.restore(&file, PASSWORD).unwrap();
    assert_eq!(t.projects().unwrap().len(), 1);
    assert!(t.profiles().unwrap().is_empty() && t.record(&copy("r1")).unwrap().is_some() && t.record(&copy("r2")).unwrap().is_none());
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
    s.save_record(&copy("r1"), &record("r1"), Some(&id)).unwrap();
    s.delete(&id).unwrap();
    refused(s.project(&id), &[]);
    assert!(s.record(&copy("r1")).unwrap().is_none() && s.versions(&id).unwrap().is_empty());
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
    s.save_record(&copy("r1"), &record("r1"), None).unwrap();
    assert_eq!(s.record(&copy("r1")).unwrap().unwrap().record, record("r1"));
    assert!(s.record(&copy("r2")).unwrap().is_none());
}

#[test]
fn t18_a_final_draft_is_found_wherever_it_is_or_by_its_place() {
    let f = Folder::new("t18");
    let (mut s, _) = Storage::create(&f.0, &ME).unwrap();
    let has = |s: &Storage, m: &FileMarks| s.record(m).unwrap().map(|k| k.record);
    s.save_record(&draft("/a", 1), &record("one"), None).unwrap();
    assert_eq!(has(&s, &draft("/a", 9)), Some(record("one")), "changed");
    assert_eq!(has(&s, &draft("/b", 1)), Some(record("one")), "moved");
    assert_eq!(has(&s, &draft("/b", 9)), None);
    // A new file at the same place.
    s.save_record(&draft("/a", 2), &record("two"), None).unwrap();
    assert_eq!(has(&s, &draft("/a", 2)), Some(record("two")));
    assert!(s.record(&draft("/a", 9)).unwrap().is_some_and(|k| k.changed && k.record == record("two")), "and it is told");
    // The first one comes back to its old place: it keeps its own record.
    assert!(s.record(&draft("/a", 1)).unwrap().is_some_and(|k| !k.changed && k.record == record("one")));
    // Made twice with the same decisions, and moved.
    s.save_record(&draft("/a", 2), &record("two"), None).unwrap();
    assert_eq!(has(&s, &draft("/e", 2)), Some(record("two")));
    // Two files that are the same, with different decisions: no guess, unless the place tells.
    s.save_record(&draft("/c", 1), &record("three"), None).unwrap();
    assert_eq!(has(&s, &draft("/d", 1)), None);
    assert_eq!(has(&s, &draft("/c", 1)), Some(record("three")));
    // A file copy is only found by its id.
    assert_eq!(has(&s, &FileMarks { id: Some("x".into()), ..draft("/a", 2) }), None);
    // They belong to no project. They are listed, and each can be deleted.
    let loose = s.loose_records().unwrap();
    assert!(loose.len() == 4 && loose.iter().all(|r| r.title == "Secret laboratory"));
    loose.iter().for_each(|r| s.delete(&r.id).unwrap());
    assert!(s.loose_records().unwrap().is_empty() && has(&s, &draft("/a", 2)).is_none());
}

#[test]
fn places_on_this_computer_stay_out_of_a_backup() {
    let (f, out, new) = pair("places");
    let (mut s, _) = Storage::create(&f.0, &ME).unwrap();
    s.save_record(&draft("/Users/officer/x.docx", 1), &record("one"), None).unwrap();
    s.backup(&out.0.join("b"), PASSWORD, None).unwrap();
    let (mut t, _) = Storage::create(&new.0, &ME).unwrap();
    t.restore(&out.0.join("b"), PASSWORD).unwrap();
    assert!(t.record(&draft("/Users/officer/x.docx", 9)).unwrap().is_none());
    assert!(t.record(&draft("/elsewhere", 1)).unwrap().is_some());
}

#[test]
fn two_windows_that_make_a_storage_do_not_harm_each_other() {
    for n in 0..60 {
        let f = Folder::new(&format!("race-{n}"));
        let one = || {
            let dir = f.0.clone();
            std::thread::spawn(move || Storage::create(&dir, &ME).ok().map(|(_, code)| code))
        };
        let codes: Vec<_> = [one(), one()].into_iter().filter_map(|t| t.join().unwrap()).collect();
        assert_eq!(codes.len(), 1, "one of them makes it");
        Storage::open(&f.0, &ME).unwrap();
        Storage::open_once(&f.0, &codes[0]).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn others_cannot_read_the_files_and_links_are_not_followed() {
    use std::os::unix::fs::PermissionsExt;
    let f = Folder::new("rights");
    let dir = f.0.join("new");
    let (mut s, code) = Storage::create(&dir, &ME).unwrap();
    s.backup(&dir.join("b"), PASSWORD, None).unwrap();
    s.save_project(None, &project()).unwrap();
    let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&dir), 0o700);
    for (p, _) in bytes(&dir) {
        assert_eq!(mode(&p), 0o600, "{}", p.display());
    }
    drop(s);
    // No right to read: the message does not blame the code or the file.
    for name in [RECOVERY_FILE, STORAGE_FILE] {
        std::fs::set_permissions(dir.join(name), std::fs::Permissions::from_mode(0o000)).unwrap();
        let e = refused(Storage::open_once(&dir, &code), &[&code]);
        assert!(e.contains("no right"), "{e}");
        std::fs::set_permissions(dir.join(name), std::fs::Permissions::from_mode(0o600)).unwrap();
    }
    let trap = f.0.join("trap");
    std::fs::create_dir(&trap).unwrap();
    std::os::unix::fs::symlink(f.0.join("target"), trap.join(STORAGE_FILE)).unwrap();
    refused(Storage::create(&trap, &ME), &[]);
    assert!(!f.0.join("target").exists());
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
