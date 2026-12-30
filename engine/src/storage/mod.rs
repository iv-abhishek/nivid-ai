//! The encrypted storage of one person: projects, department profiles and records of reviews.
//!
//! It is a folder with three files. The storage itself is a SQLite file that SQLCipher encrypts as
//! a whole. The key file holds the key, protected by the account of the person. The recovery file
//! holds the key again, in an encrypted file that the recovery code opens.
//!
//! No error message holds a value, a password, a code or a key.

mod keys;
#[cfg(test)]
mod tests;

use crate::word::Record;
use crate::Profile;
use keys::{KEY_BYTES, Secret, hex, new_code, password, private, random, read_code, too_weak, write_whole};
use rusqlite::{Connection, ErrorCode, OpenFlags, OptionalExtension, Transaction, TransactionBehavior, params};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;
use zeroize::Zeroizing;

pub(crate) use keys::same_group;
pub use keys::{CodeOnly, Guard, PASSWORD_LETTERS};
#[cfg(windows)]
pub use keys::WindowsAccount;

pub const STORAGE_FILE: &str = "nivid.storage";
pub const KEY_FILE: &str = "nivid.key";
pub const RECOVERY_FILE: &str = "nivid.recovery";

/// The names of files that are only there for a while.
const BEFORE: &str = "before-update-";
const RESTORE: &str = "nivid-restoring-";
const PART: &str = "part";
const PART_JOURNAL: &str = "part-journal";

/// Marks a file as one of ours: "Nivd".
const OURS: i32 = 0x4e69_7664;

/// The layout of the file, step by step. A step is never changed once it is in use; a new layout
/// is a new step at the end.
const LAYOUT: &[&str] = &["
    CREATE TABLE projects (id TEXT PRIMARY KEY, title TEXT NOT NULL, changed TEXT NOT NULL, copy_of TEXT);
    CREATE TABLE versions (project TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE, number INTEGER NOT NULL, saved TEXT NOT NULL, body TEXT NOT NULL, PRIMARY KEY (project, number));
    CREATE TABLE profiles (id TEXT PRIMARY KEY, title TEXT NOT NULL, changed TEXT NOT NULL, copy_of TEXT, body TEXT NOT NULL, logo BLOB);
    CREATE TABLE records (id TEXT PRIMARY KEY, title TEXT NOT NULL, changed TEXT NOT NULL, project TEXT REFERENCES projects(id) ON DELETE CASCADE, file TEXT UNIQUE, place TEXT, print TEXT, body TEXT NOT NULL);
    CREATE INDEX records_project ON records(project);
"];

const IN_USE: &str = "The storage is in use by another window of Nivid. Try again in a moment. Nothing was changed.";
const DAMAGED: &str = "The storage cannot be opened. The file is damaged, or it belongs to another key. Nothing was changed.";
const BAD_BACKUP: &str = "The backup cannot be opened. The password is wrong, or the file is damaged. Nothing was changed.";
/// Ends the message if the recovery code can still open the storage.
pub(crate) const USE_CODE: &str = "Open it with the recovery code.";
const WRONG_CODE: &str = "This recovery code does not open the storage. Nothing was changed.";

/// A project or a profile in a list.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub id: String,
    pub title: String,
    /// In UTC.
    pub changed: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Version {
    pub number: u32,
    pub saved: String,
}

/// What tells the storage which record belongs to a Word file.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileMarks {
    /// The id in a file copy of Nivid. A final draft has none.
    pub id: Option<String>,
    /// Where the file is on this computer. It finds a final draft that was changed.
    pub place: Option<String>,
    /// The whole file, as a number. It finds a final draft that was moved.
    pub print: Option<u64>,
}

/// The record of a review.
#[derive(Debug, Clone, PartialEq)]
pub struct Kept {
    pub record: Record,
    pub project: Option<String>,
    /// Only the place fits: the file was changed after Nivid made it, or it is another one.
    pub changed: bool,
}

/// What went into a backup, or came out of it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Moved {
    pub projects: usize,
    /// Projects that were here and got the later versions of the backup.
    pub updated: usize,
    pub profiles: usize,
    pub records: usize,
    /// Those of the new ones that differ from what is here. Both are kept.
    pub copies: usize,
}

pub struct Storage {
    db: Connection,
    folder: PathBuf,
}

/// The words for an error while something is saved. SQLite's own message is not passed on.
fn say(e: rusqlite::Error) -> String {
    match e.sqlite_error_code() {
        Some(ErrorCode::DiskFull) => "The disk is full. Nothing was saved, and the last saved state is still there.",
        Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => IN_USE,
        Some(ErrorCode::ReadOnly | ErrorCode::PermissionDenied | ErrorCode::CannotOpen) => "The storage cannot be written. The disk may be full, or you may have no right to write in the folder. Nothing was saved.",
        Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => DAMAGED,
        // The number says what went wrong, and nothing about the content.
        _ => return format!("The storage gave an error (number {}). Nothing was saved.", e.sqlite_error().map_or(0, |e| e.extended_code.get())),
    }
    .into()
}

/// The words for an error while a file is opened. `wrong`: what to say if the key does not fit.
fn say_open(e: &rusqlite::Error, wrong: &str) -> String {
    match e.sqlite_error_code() {
        Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => IN_USE,
        Some(ErrorCode::ReadOnly | ErrorCode::PermissionDenied | ErrorCode::CannotOpen) => "The file cannot be opened. You may have no right to read or write it. Nothing was changed.",
        _ => wrong,
    }
    .into()
}

fn say_file(e: &std::io::Error, what: &str) -> String {
    format!("{what}: {}.", e.kind())
}

fn no_such() -> String {
    "The storage has nothing with this id.".into()
}

/// An empty or a present file, with its key. Whether the key is right shows at the first reading.
fn connect(file: &Path, secret: &Secret, new: bool) -> Result<Connection, rusqlite::Error> {
    let mut flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    if new {
        flags |= OpenFlags::SQLITE_OPEN_CREATE;
    }
    // Paths of more than 260 letters need this on Windows.
    #[cfg(windows)]
    let db = Connection::open_with_flags_and_vfs(file, flags, "win32-longpath")?;
    #[cfg(not(windows))]
    let db = Connection::open_with_flags(file, flags)?;
    db.busy_timeout(if cfg!(test) { Duration::from_millis(300) } else { Duration::from_secs(10) })?;
    // SQLCipher would write technical lines to the screen.
    db.pragma_update(None, "cipher_log_level", "NONE")?;
    db.pragma_update(None, "key", secret.pragma().as_str())?;
    // A later SQLCipher with other defaults still reads the file.
    db.pragma_update(None, "cipher_compatibility", 4)?;
    db.execute_batch("PRAGMA foreign_keys = ON; PRAGMA secure_delete = ON; PRAGMA synchronous = EXTRA; PRAGMA temp_store = MEMORY; PRAGMA trusted_schema = OFF;")?;
    Ok(db)
}

fn number(db: &Connection, pragma: &str) -> Result<i64, rusqlite::Error> {
    db.query_row(&format!("PRAGMA {pragma}"), [], |r| r.get(0))
}

/// Whether the key is right, no page of the file was changed, and the file is ours. Gives its layout.
fn check(db: &Connection, layout: &[&str], wrong: &str) -> Result<usize, String> {
    let bad = |e| say_open(&e, wrong);
    let made = |db: &Connection| rows(db, "SELECT type, name, tbl_name, ifnull(sql, '') FROM sqlite_master ORDER BY type, name", [], |r| Ok([r.get::<_, String>(0)?, r.get(1)?, r.get(2)?, r.get(3)?]));
    // The first reading keeps other windows from writing until the end. A page that is half
    // written would look damaged.
    let db = db.unchecked_transaction().map_err(bad)?;
    let mut pages = db.prepare("PRAGMA cipher_integrity_check").map_err(bad)?;
    let faults = pages.query_map([], |_| Ok(())).map_err(bad)?.count();
    if faults > 0 || number(&db, "application_id").map_err(bad)? != i64::from(OURS) {
        return Err(wrong.into());
    }
    let has = usize::try_from(number(&db, "user_version").map_err(bad)?).map_err(|_| wrong.to_string())?;
    // A newer layout is not known here. The caller says so.
    let Some(steps) = layout.get(..has) else { return Ok(has) };
    // In the backup of somebody else, anything that we do not make could do things of its own.
    let ours = Connection::open_in_memory().map_err(say)?;
    ours.execute_batch(&steps.concat()).map_err(say)?;
    let whole: String = db.query_row("PRAGMA quick_check(1)", [], |r| r.get(0)).map_err(bad)?;
    if has == 0 || whole != "ok" || made(&db).map_err(|_| wrong.to_string())? != made(&ours)? {
        return Err(wrong.into());
    }
    Ok(has)
}

/// Brings the layout up to date in one step. If that fails, the file is as it was.
fn update(db: &mut Connection, layout: &[&str]) -> Result<(), rusqlite::Error> {
    let t = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    // Another window can have done it meanwhile.
    let has = usize::try_from(number(&t, "user_version")?).unwrap_or(0);
    for step in layout.iter().skip(has) {
        t.execute_batch(step)?;
    }
    t.pragma_update(None, "application_id", OURS)?;
    t.pragma_update(None, "user_version", layout.len() as i64)?;
    t.commit()
}

/// Opens a file of ours and updates its layout. A copy is kept until that has worked.
fn open_file(file: &Path, secret: &Secret, layout: &[&str], wrong: &str) -> Result<Connection, String> {
    let mut db = connect(file, secret, false).map_err(|e| say_open(&e, wrong))?;
    let has = check(&db, layout, wrong)?;
    if has > layout.len() {
        return Err("This file was made by a newer version of Nivid. Update Nivid to open it. Nothing was changed.".into());
    }
    if has < layout.len() {
        let before = file.with_extension(format!("{BEFORE}{has}"));
        copy_file(file, &before).map_err(|e| say_file(&e, "No copy could be made before the update of the storage, so it was not updated"))?;
        update(&mut db, layout).map_err(say)?;
        check(&db, layout, wrong)?;
        let _ = std::fs::remove_file(before);
    }
    Ok(db)
}

fn new_file(file: &Path, secret: &Secret, layout: &[&str]) -> Result<Connection, String> {
    let mut db = connect(file, secret, true).map_err(say)?;
    update(&mut db, layout).map_err(say)?;
    Ok(db)
}

/// A copy that only this person can read. An older copy with this name is replaced.
fn copy_file(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut old = std::fs::File::open(from)?;
    if to.symlink_metadata().is_ok() {
        std::fs::remove_file(to)?;
    }
    let mut new = private(to)?;
    std::io::copy(&mut old, &mut new)?;
    new.sync_all()
}

/// Whether Nivid gave this name to a file that is only there for a while.
fn is_ours_for_a_while(name: &str) -> bool {
    let update = |rest: &str| rest.strip_prefix(BEFORE).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    let own = STORAGE_FILE.split('.').next().unwrap_or_default();
    if let Some(rest) = name.strip_prefix(own).and_then(|r| r.strip_prefix('.')) {
        return update(rest);
    }
    let Some((id, rest)) = name.strip_prefix(RESTORE).and_then(|r| r.split_once('.')) else { return false };
    id.len() == 16 && id.bytes().all(|b| b.is_ascii_hexdigit()) && (rest == PART || rest == PART_JOURNAL || update(rest))
}

/// Removes what an update or a restore left behind when the power went. A restore can be running
/// in another window, so only old files go. Files of the user have other names.
fn tidy(folder: &Path) {
    let old = |f: &std::fs::DirEntry| f.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e > Duration::from_secs(3600)));
    for f in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        if is_ours_for_a_while(&f.file_name().to_string_lossy()) && old(&f) {
            let _ = std::fs::remove_file(f.path());
        }
    }
}

/// The folder in the form that also works for long paths on Windows.
fn whole_path(folder: &Path) -> Result<PathBuf, String> {
    folder.canonicalize().map_err(|e| say_file(&e, "The folder cannot be opened"))
}

/// What protects the key on this computer: the Windows account, or elsewhere only the recovery code.
#[cfg(windows)]
pub fn account() -> WindowsAccount {
    WindowsAccount
}

#[cfg(not(windows))]
pub fn account() -> CodeOnly {
    CodeOnly
}

/// What tells the storage which record belongs to this Word file.
pub fn marks(file: &Path, bytes: &[u8]) -> Result<FileMarks, String> {
    let id = crate::word::file_id(bytes)?;
    let place = file.canonicalize().map_err(|e| format!("The file cannot be opened: {}", e.kind()))?;
    Ok(FileMarks { id, place: Some(place.display().to_string()), print: Some(crate::print_of(bytes)) })
}

/// An id that no other project, record or file has.
pub fn new_id() -> Result<String, String> {
    Ok(hex(random::<8>()?.as_slice()).to_string())
}

/// The title that the project itself has. A list shows it.
fn title_of(p: &Value) -> String {
    p["document"]["values"]["bid_title"].as_str().unwrap_or_default().chars().filter(|c| !c.is_control()).collect::<String>().trim().to_string()
}

fn text(v: &Value) -> Result<String, String> {
    serde_json::to_string(v).map_err(|_| "The project cannot be saved.".into())
}

fn parse(body: &str) -> Result<Value, String> {
    serde_json::from_str(body).map_err(|_| DAMAGED.into())
}

/// The files that a step made. They are removed again if the step does not come to its end.
struct Made(Vec<PathBuf>);

impl Drop for Made {
    fn drop(&mut self) {
        for f in &self.0 {
            let _ = std::fs::remove_file(f);
        }
    }
}

impl Storage {
    /// A new storage in this folder, and its recovery code. The code is shown once and not kept.
    pub fn create(folder: &Path, guard: &dyn Guard) -> Result<(Storage, Zeroizing<String>), String> {
        let mut make = std::fs::DirBuilder::new();
        make.recursive(true);
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut make, 0o700);
        make.create(folder).map_err(|e| say_file(&e, "The folder of the storage cannot be made"))?;
        let folder = whole_path(folder)?;
        let [file, key_file, recovery] = [STORAGE_FILE, KEY_FILE, RECOVERY_FILE].map(|n| folder.join(n));
        const THERE: &str = "This folder already has a storage, or a part of one that was never finished. It was not changed. Use another folder for a new one.";
        if [&file, &key_file, &recovery].into_iter().any(|f| f.symlink_metadata().is_ok()) {
            return Err(THERE.into());
        }
        let key = random::<KEY_BYTES>()?;
        let code = new_code()?;
        let kept = guard.protect(key.as_slice())?;
        // Each name is taken before it is on the list. Another window may be doing the same.
        let mut made = Made(Vec::new());
        for f in [&file, &recovery] {
            private(f).map_err(|e| if e.kind() == std::io::ErrorKind::AlreadyExists { THERE.into() } else { say_file(&e, "The storage cannot be made") })?;
            made.0.push(f.clone());
        }
        let db = new_file(&file, &Secret::Key(Zeroizing::new(key.to_vec())), LAYOUT)?;
        let typed = read_code(&code).ok_or("The recovery code could not be made.")?;
        let second = connect(&recovery, &Secret::Words(typed), true).map_err(say)?;
        second.execute_batch("CREATE TABLE recovery (key BLOB NOT NULL);").map_err(say)?;
        second.execute("INSERT INTO recovery VALUES (?1)", [key.as_slice()]).map_err(say)?;
        second.close().map_err(|(_, e)| say(e))?;
        write_whole(&key_file, &kept).map_err(|e| say_file(&e, "The key file cannot be written"))?;
        made.0.clear();
        Ok((Storage { db, folder }, code))
    }

    pub fn open(folder: &Path, guard: &dyn Guard) -> Result<Storage, String> {
        if !folder.join(STORAGE_FILE).exists() {
            return Err("This folder has no storage yet.".into());
        }
        let folder = whole_path(folder)?;
        let ask = |why: &str| format!("{why} {USE_CODE}");
        let kept = std::fs::read(folder.join(KEY_FILE)).map_err(|_| ask("The key file of the storage is missing or cannot be read."))?;
        let key = Zeroizing::new(guard.open(&kept).map_err(|_| ask("This account cannot open the storage."))?);
        Storage::with_key(folder, key)
    }

    fn with_key(folder: PathBuf, key: Zeroizing<Vec<u8>>) -> Result<Storage, String> {
        if key.len() != KEY_BYTES {
            return Err(DAMAGED.into());
        }
        let db = open_file(&folder.join(STORAGE_FILE), &Secret::Key(key), LAYOUT, DAMAGED)?;
        tidy(&folder);
        Ok(Storage { db, folder })
    }

    /// Opens the storage with the recovery code. From then on, this account opens it.
    pub fn recover(folder: &Path, guard: &dyn Guard, code: &str) -> Result<Storage, String> {
        let s = Storage::open_with_code(folder, code)?;
        let kept = guard.protect(&s.1)?;
        write_whole(&s.0.folder.join(KEY_FILE), &kept).map_err(|e| say_file(&e, "The key file cannot be written"))?;
        Ok(s.0)
    }

    /// Opens the storage with the recovery code, and changes nothing.
    pub fn open_once(folder: &Path, code: &str) -> Result<Storage, String> {
        Ok(Storage::open_with_code(folder, code)?.0)
    }

    fn open_with_code(folder: &Path, code: &str) -> Result<(Storage, Zeroizing<Vec<u8>>), String> {
        if !folder.join(STORAGE_FILE).exists() {
            return Err("This folder has no storage yet.".into());
        }
        let folder = whole_path(folder)?;
        let file = folder.join(RECOVERY_FILE);
        if !file.exists() {
            return Err("The recovery file of the storage is missing.".into());
        }
        let words = read_code(code).ok_or(WRONG_CODE)?;
        let key = connect(&file, &Secret::Words(words), false).and_then(|c| c.query_row("SELECT key FROM recovery", [], |r| r.get::<_, Vec<u8>>(0)));
        let key = Zeroizing::new(key.map_err(|e| say_open(&e, WRONG_CODE))?);
        Ok((Storage::with_key(folder, key.clone())?, key))
    }

    /// The date on this computer, for the name of a file.
    pub fn today(&self) -> Result<String, String> {
        self.db.query_row("SELECT date('now', 'localtime')", [], |r| r.get(0)).map_err(say)
    }

    // ---------- projects ----------

    /// Saves a project: a new one, or a new version of the one with this id. Gives its id.
    pub fn save_project(&mut self, id: Option<&str>, project: &Value) -> Result<String, String> {
        self.change(|t| put_project(t, id, project))
    }

    /// Saves a project after each answer. `over` is the version that the last call gave: it is
    /// written again, so that typing does not make a version each time. If somebody else saved a
    /// later one meanwhile, or without `over`, it becomes a new version. Gives its number.
    pub fn autosave(&mut self, id: &str, over: Option<u32>, project: &Value) -> Result<u32, String> {
        self.change(|t| {
            let last = |t: &Transaction| t.query_row("SELECT max(number) FROM versions WHERE project = ?1", [id], |r| r.get::<_, Option<u32>>(0)).map_err(say);
            if let Some(n) = over.filter(|_| project.is_object())
                && last(t)? == over
            {
                t.execute("UPDATE versions SET body = ?3, saved = datetime('now') WHERE project = ?1 AND number = ?2", params![id, n, text(project)?]).map_err(say)?;
                t.execute("UPDATE projects SET title = ?2, changed = datetime('now') WHERE id = ?1", params![id, title_of(project)]).map_err(say)?;
                return Ok(n);
            }
            put_project(t, Some(id), project)?;
            last(t)?.ok_or_else(no_such)
        })
    }

    /// Saves several new projects, all or none.
    pub fn save_projects(&mut self, all: &[Value]) -> Result<Vec<String>, String> {
        self.change(|t| all.iter().map(|p| put_project(t, None, p)).collect())
    }

    /// The last version of a project.
    pub fn project(&self, id: &str) -> Result<Value, String> {
        let body: Option<String> = self.db.query_row("SELECT body FROM versions WHERE project = ?1 ORDER BY number DESC LIMIT 1", [id], |r| r.get(0)).optional().map_err(say)?;
        parse(&body.ok_or_else(no_such)?)
    }

    pub fn project_version(&self, id: &str, number: u32) -> Result<Value, String> {
        let body: Option<String> = self.db.query_row("SELECT body FROM versions WHERE project = ?1 AND number = ?2", params![id, number], |r| r.get(0)).optional().map_err(say)?;
        if body.is_none() && exists(&self.db, "projects", id)? {
            return Err("The project has no version with this number.".into());
        }
        parse(&body.ok_or_else(no_such)?)
    }

    pub fn has_project(&self, id: &str) -> Result<bool, String> {
        exists(&self.db, "projects", id)
    }

    pub fn versions(&self, id: &str) -> Result<Vec<Version>, String> {
        rows(&self.db, "SELECT number, saved FROM versions WHERE project = ?1 ORDER BY number", [id], |r| Ok(Version { number: r.get(0)?, saved: r.get(1)? }))
    }

    /// The projects, the last changed one first.
    pub fn projects(&self) -> Result<Vec<Entry>, String> {
        self.list("SELECT id, title, changed FROM projects ORDER BY changed DESC, title, id")
    }

    // ---------- profiles ----------

    pub fn save_profile(&mut self, id: Option<&str>, profile: &Profile, logo: Option<&[u8]>) -> Result<String, String> {
        let body = serde_json::to_string(profile).map_err(|_| "The profile cannot be saved.")?;
        if logo.is_some_and(|l| picture(l).is_none()) {
            return Err("The logo is not a PNG or JPEG picture. The profile was not saved.".into());
        }
        self.change(|t| {
            let title = profile.name.trim();
            if let Some(id) = id {
                let n = t.execute("UPDATE profiles SET title = ?2, body = ?3, logo = ?4, changed = datetime('now') WHERE id = ?1", params![id, title, body, logo]).map_err(say)?;
                return if n == 1 { Ok(id.into()) } else { Err(no_such()) };
            }
            let id = new_id()?;
            t.execute("INSERT INTO profiles (id, title, changed, body, logo) VALUES (?1, ?2, datetime('now'), ?3, ?4)", params![id, title, body, logo]).map_err(say)?;
            Ok(id)
        })
    }

    pub fn profile(&self, id: &str) -> Result<(Profile, Option<Vec<u8>>), String> {
        let found: Option<(String, Option<Vec<u8>>)> = self.db.query_row("SELECT body, logo FROM profiles WHERE id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?))).optional().map_err(say)?;
        let (body, logo) = found.ok_or_else(no_such)?;
        Ok((serde_json::from_str(&body).map_err(|_| DAMAGED)?, logo))
    }

    pub fn profiles(&self) -> Result<Vec<Entry>, String> {
        self.list("SELECT id, title, changed FROM profiles ORDER BY title, id")
    }

    // ---------- records of reviews ----------

    /// Keeps the record of a review. It goes with its project, if that is known: then it is deleted
    /// and moved together with it.
    pub fn save_record(&mut self, file: &FileMarks, record: &Record, project: Option<&str>) -> Result<(), String> {
        let body = serde_json::to_string(record).map_err(|_| "The record cannot be saved.")?;
        let title = record.project().map(title_of).unwrap_or_default();
        self.change(|t| {
            if project.map(|p| exists(t, "projects", p)).transpose()? == Some(false) {
                return Err(no_such());
            }
            // The file at this place is a new one now.
            t.execute("UPDATE records SET place = NULL WHERE place = ?1", [&file.place]).map_err(say)?;
            t.execute("DELETE FROM records WHERE file = ?1", [&file.id]).map_err(say)?;
            let put = "INSERT INTO records (id, title, changed, project, file, place, print, body) VALUES (?1, ?2, datetime('now'), ?3, ?4, ?5, ?6, ?7)";
            t.execute(put, params![new_id()?, title, project, file.id, file.place, file.print.map(|p| format!("{p:016x}")), body]).map_err(say).map(|_| ())
        })
    }

    /// None: this storage has no record of the file.
    pub fn record(&self, file: &FileMarks) -> Result<Option<Kept>, String> {
        let by = |which: &str, values: &[&str]| -> Result<Vec<(String, Option<String>)>, String> {
            let sql = format!("SELECT DISTINCT body, project FROM records WHERE {which}");
            rows(&self.db, &sql, rusqlite::params_from_iter(values), |r| Ok((r.get(0)?, r.get(1)?)))
        };
        let (mut found, mut changed) = (Vec::new(), false);
        if let Some(id) = &file.id {
            found = by("file = ?1", &[id])?;
        } else {
            let print = file.print.map(|p| format!("{p:016x}")).unwrap_or_default();
            let place = file.place.as_deref().unwrap_or_default();
            // The file as Nivid made it says more than its place: another file can stand there now.
            for (which, values) in [("file IS NULL AND print = ?1 AND place = ?2", vec![print.as_str(), place]), ("file IS NULL AND print = ?1", vec![&print]), ("file IS NULL AND place = ?1", vec![place])] {
                if found.is_empty() {
                    changed = which.ends_with("place = ?1");
                    found = by(which, &values)?;
                }
            }
        }
        let Some((body, project)) = found.first().cloned() else { return Ok(None) };
        // Two files that are the same can have different decisions. Nivid does not guess.
        if found.iter().any(|(b, _)| *b != body) {
            return Ok(None);
        }
        let project = project.filter(|_| found.len() == 1);
        Ok(Some(Kept { record: Record::parse(&body)?, project, changed }))
    }

    /// The records that belong to no project. They stay until somebody deletes them. One without a
    /// title has the name of its file, if that is known.
    pub fn loose_records(&self) -> Result<Vec<Entry>, String> {
        let file = |place: Option<String>| place.and_then(|p| Some(Path::new(&p).file_name()?.to_string_lossy().into_owned())).unwrap_or_default();
        rows(&self.db, "SELECT id, title, changed, place FROM records WHERE project IS NULL ORDER BY changed DESC, id", [], |r| {
            let title: String = r.get(1)?;
            Ok(Entry { id: r.get(0)?, title: if title.is_empty() { file(r.get(3)?) } else { title }, changed: r.get(2)? })
        })
    }

    // ---------- the whole storage ----------

    /// Deletes a project with its versions and records, a profile, or one record. Its place in the file is overwritten.
    pub fn delete(&mut self, id: &str) -> Result<(), String> {
        self.change(|t| {
            let mut n = 0;
            for table in ["projects", "profiles", "records"] {
                n += t.execute(&format!("DELETE FROM {table} WHERE id = ?1"), [id]).map_err(say)?;
            }
            if n == 1 { Ok(()) } else { Err(no_such()) }
        })?;
        // The pages that are free now leave the file. If another window reads, they stay in it, overwritten.
        let _ = self.db.execute_batch("VACUUM");
        Ok(())
    }

    /// Writes everything, or one project with its records, to a new file that this password opens.
    pub fn backup(&self, to: &Path, typed: &str, only: Option<&str>) -> Result<Moved, String> {
        if let Some(why) = password_problem(typed) {
            return Err(why);
        }
        let name = to.file_name().ok_or("The backup needs a file name.")?;
        let folder = whole_path(to.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new(".")))?;
        let to = folder.join(name);
        // The name is taken at once, so that no other program can put a file there.
        private(&to).map_err(|e| say_file(&e, "The backup cannot be written"))?;
        let mut made = Made(vec![to.clone()]);
        let mut target = new_file(&to, &Secret::Words(password(typed)), LAYOUT)?;
        let from = self.db.unchecked_transaction().map_err(say)?;
        if only.is_some() && !exists(&from, "projects", only.unwrap_or_default())? {
            return Err(no_such());
        }
        let t = target.transaction().map_err(say)?;
        let out = copy_all(&from, &t, only)?;
        t.commit().map_err(say)?;
        check(&target, LAYOUT, BAD_BACKUP)?;
        target.close().map_err(|(_, e)| say(e))?;
        made.0.clear();
        Ok(out)
    }

    /// Adds what a backup holds. Nothing that is here is lost: a project gets later versions, and
    /// what was changed in both places is kept twice.
    pub fn restore(&mut self, from: &Path, typed: &str) -> Result<Moved, String> {
        std::fs::File::open(from).map_err(|e| say_file(&e, "The backup cannot be read"))?;
        // The copy can be brought to the present layout. The backup itself is only read.
        let copy = self.folder.join(format!("{RESTORE}{}.{PART}", *hex(random::<8>()?.as_slice())));
        let befores = (0..LAYOUT.len()).map(|n| copy.with_extension(format!("{BEFORE}{n}")));
        let _made = Made(std::iter::once(copy.clone()).chain(befores).collect());
        copy_file(from, &copy).map_err(|e| say_file(&e, "The backup was not restored, because the folder of the storage cannot be written"))?;
        let db = open_file(&copy, &Secret::Words(password(typed)), LAYOUT, BAD_BACKUP)?;
        let out = self.change(|t| merge(&db, t));
        // An open file cannot be removed on Windows.
        drop(db);
        out
    }

    /// Does all of it or nothing.
    fn change<T>(&mut self, make: impl FnOnce(&Transaction) -> Result<T, String>) -> Result<T, String> {
        let t = self.db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(say)?;
        let out = make(&t)?;
        t.commit().map_err(say)?;
        Ok(out)
    }

    fn list(&self, sql: &str) -> Result<Vec<Entry>, String> {
        rows(&self.db, sql, [], |r| Ok(Entry { id: r.get(0)?, title: r.get(1)?, changed: r.get(2)? }))
    }
}

fn rows<T>(db: &Connection, sql: &str, with: impl rusqlite::Params, one: impl FnMut(&rusqlite::Row) -> rusqlite::Result<T>) -> Result<Vec<T>, String> {
    let mut q = db.prepare(sql).map_err(say)?;
    let all = q.query_map(with, one).map_err(say)?;
    all.collect::<Result<_, _>>().map_err(say)
}

fn exists(db: &Connection, table: &str, id: &str) -> Result<bool, String> {
    let sql = format!("SELECT 1 FROM {table} WHERE id = ?1");
    Ok(db.query_row(&sql, [id], |_| Ok(())).optional().map_err(say)?.is_some())
}

fn put_project(t: &Transaction, id: Option<&str>, project: &Value) -> Result<String, String> {
    if !project.is_object() {
        return Err("This is not a project.".into());
    }
    let (body, title) = (text(project)?, title_of(project));
    let id = match id {
        Some(id) if !exists(t, "projects", id)? => return Err(no_such()),
        Some(id) => id.to_string(),
        None => {
            let id = new_id()?;
            t.execute("INSERT INTO projects (id, title, changed) VALUES (?1, ?2, datetime('now'))", params![id, title]).map_err(say)?;
            id
        }
    };
    let last: Option<(i64, String)> = t.query_row("SELECT number, body FROM versions WHERE project = ?1 ORDER BY number DESC LIMIT 1", [&id], |r| Ok((r.get(0)?, r.get(1)?))).optional().map_err(say)?;
    if last.as_ref().is_some_and(|(_, b)| *b == body) {
        return Ok(id);
    }
    let next = last.map_or(1, |(n, _)| n + 1);
    t.execute("INSERT INTO versions VALUES (?1, ?2, datetime('now'), ?3)", params![id, next, body]).map_err(say)?;
    t.execute("UPDATE projects SET title = ?2, changed = datetime('now') WHERE id = ?1", params![id, title]).map_err(say)?;
    Ok(id)
}

/// Copies everything, or one project with its records, to an empty file, as it is. Places on this
/// computer stay out: they tell the names of people and folders.
fn copy_all(from: &Connection, to: &Transaction, only: Option<&str>) -> Result<Moved, String> {
    let all = |table: &str, fields: &str, which: &str| -> Result<usize, String> {
        let mut read = from.prepare(&format!("SELECT {fields} FROM {table} WHERE ?1 IS NULL OR {which} = ?1")).map_err(say)?;
        let count = read.column_count();
        let marks = vec!["?"; count].join(", ");
        let mut write = to.prepare(&format!("INSERT INTO {table} ({fields}) VALUES ({marks})")).map_err(say)?;
        let mut found = read.query([only]).map_err(say)?;
        let mut n = 0;
        while let Some(row) = found.next().map_err(say)? {
            let values = (0..count).map(|i| row.get::<_, rusqlite::types::Value>(i)).collect::<Result<Vec<_>, _>>().map_err(say)?;
            n += write.execute(rusqlite::params_from_iter(values)).map_err(say)?;
        }
        Ok(n)
    };
    let projects = all("projects", "id, title, changed, copy_of", "id")?;
    all("versions", "project, number, saved, body", "project")?;
    let profiles = if only.is_none() { all("profiles", "id, title, changed, copy_of, body, logo", "id")? } else { 0 };
    let records = all("records", "id, title, changed, project, file, print, body", "project")?;
    Ok(Moved { projects, profiles, records, ..Moved::default() })
}

/// The time as SQLite writes it. Anything else in a backup becomes now, and so does a later time
/// from a clock that was wrong. It is a moment ago, so that what is saved after this is newer.
const WHEN: &str = "min(coalesce(datetime(?), datetime('now')), datetime('now', '-1 second'))";

/// Adds a backup to the storage. A backup can come from somebody else, so nothing in it is trusted.
/// The ending for this picture. None: it is not one that a profile can have.
pub fn picture(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") { Some("png") } else { bytes.starts_with(&[0xff, 0xd8, 0xff]).then_some("jpg") }
}

fn merge(from: &Connection, to: &Transaction) -> Result<Moved, String> {
    let bad = |_| BAD_BACKUP.to_string();
    let mut out = Moved::default();
    let object = |body: &str| serde_json::from_str::<Value>(body).ok().filter(Value::is_object).ok_or_else(|| BAD_BACKUP.to_string());
    let id_ok = |id: &str| if id.len() == 16 && id.bytes().all(|b| b.is_ascii_hexdigit()) { Ok(()) } else { Err(BAD_BACKUP.to_string()) };
    let versions = |db: &Connection, id: &str| -> Result<Vec<(String, String)>, rusqlite::Error> {
        db.prepare("SELECT saved, body FROM versions WHERE project = ?1 ORDER BY number")?.query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))?.collect()
    };
    // Those with this id, the copies that an earlier restore made of it, and what it is a copy of.
    let known = |table: &str, id: &str, copy_of: &Option<String>| rows(to, &format!("SELECT id FROM {table} WHERE id = ?1 OR copy_of = ?1 OR id = ?2 OR copy_of = ?2 ORDER BY id <> ?1, copy_of IS NOT ?1"), params![id, copy_of], |r| r.get::<_, String>(0));
    let add = |project: &str, theirs: &[(String, String)], after: usize| -> Result<(), String> {
        for (n, (saved, body)) in theirs.iter().enumerate().skip(after) {
            to.execute(&format!("INSERT INTO versions (project, number, saved, body) VALUES (?, ?, {WHEN}, ?)"), params![project, n as i64 + 1, saved, body]).map_err(say)?;
        }
        Ok(())
    };

    // Two things with one id could not be deleted one by one.
    let only_in = |table: &str, id: &str| -> Result<(), String> {
        for other in ["projects", "profiles", "records"] {
            if other != table && exists(to, other, id)? {
                return Err(BAD_BACKUP.into());
            }
        }
        id_ok(id)
    };

    // The id that each project of the backup has here.
    let mut now: HashMap<String, String> = HashMap::new();
    let mut list = from.prepare("SELECT id, changed, copy_of FROM projects").map_err(bad)?;
    let projects: Vec<(String, String, Option<String>)> = list.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map_err(bad)?.collect::<Result<_, _>>().map_err(bad)?;
    for (id, changed, copy_of) in projects {
        only_in("projects", &id)?;
        let theirs = versions(from, &id).map_err(bad)?;
        let bodies = theirs.iter().map(|(_, b)| object(b)).collect::<Result<Vec<_>, _>>()?;
        let title = title_of(bodies.last().ok_or(BAD_BACKUP)?);
        let here = known("projects", &id, &copy_of)?;
        let mut place = None;
        for other in &here {
            let mine = versions(to, other).map_err(say)?;
            if mine.iter().zip(&theirs).any(|(a, b)| a.1 != b.1) {
                continue;
            }
            // One is the beginning of the other.
            if mine.len() < theirs.len() {
                // The numbers here have no gaps: a version is never deleted alone.
                add(other, &theirs, mine.len())?;
                to.execute(&format!("UPDATE projects SET title = ?, changed = {WHEN} WHERE id = ?"), params![title, changed, other]).map_err(say)?;
                out.updated += 1;
            }
            place = Some(other.clone());
            break;
        }
        let place = match place {
            Some(p) => p,
            None => {
                let taken = exists(to, "projects", &id)?;
                let (new, copy_of) = if taken { (new_id()?, Some(id.clone())) } else { (id.clone(), copy_of) };
                to.execute(&format!("INSERT INTO projects (id, title, changed, copy_of) VALUES (?, ?, {WHEN}, ?)"), params![new, title, changed, copy_of]).map_err(say)?;
                add(&new, &theirs, 0)?;
                out.projects += 1;
                out.copies += usize::from(!here.is_empty());
                new
            }
        };
        now.insert(id, place);
    }

    type Row = (String, String, Option<String>, String, Option<Vec<u8>>);
    let mut list = from.prepare("SELECT id, changed, copy_of, body, logo FROM profiles").map_err(bad)?;
    let profiles: Vec<Row> = list.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))).map_err(bad)?.collect::<Result<_, _>>().map_err(bad)?;
    for (id, changed, copy_of, body, logo) in profiles {
        only_in("profiles", &id)?;
        if logo.as_deref().is_some_and(|l| picture(l).is_none()) {
            return Err(BAD_BACKUP.into());
        }
        let title: String = object(&body)?["name"].as_str().unwrap_or_default().chars().filter(|c| !c.is_control()).collect();
        let here = known("profiles", &id, &copy_of)?;
        let mut same = false;
        for other in &here {
            same |= to.query_row("SELECT body = ?2 AND logo IS ?3 FROM profiles WHERE id = ?1", params![other, body, logo], |r| r.get::<_, bool>(0)).map_err(say)?;
        }
        if same {
            continue;
        }
        let taken = exists(to, "profiles", &id)?;
        let (new, copy_of) = if taken { (new_id()?, Some(id)) } else { (id, copy_of) };
        to.execute(&format!("INSERT INTO profiles (id, title, changed, copy_of, body, logo) VALUES (?, ?, {WHEN}, ?, ?, ?)"), params![new, title.trim(), changed, copy_of, body, logo]).map_err(say)?;
        out.profiles += 1;
        out.copies += usize::from(!here.is_empty());
    }

    type Review = (String, String, Option<String>, Option<String>, Option<String>, String);
    let mut list = from.prepare("SELECT id, changed, project, file, print, body FROM records").map_err(bad)?;
    let records: Vec<Review> = list.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?))).map_err(bad)?.collect::<Result<_, _>>().map_err(bad)?;
    for (id, changed, project, file, print, body) in records {
        only_in("records", &id)?;
        let title = title_of(&object(&body)?["project"]);
        let project = project.and_then(|p| now.get(&p));
        // A record is never changed later, so one with this id or of this file is the same one.
        out.records += to.execute(&format!("INSERT OR IGNORE INTO records (id, title, changed, project, file, print, body) VALUES (?, ?, {WHEN}, ?, ?, ?, ?)"), params![id, title, changed, project, file, print, body]).map_err(say)?;
    }
    Ok(out)
}

/// Why a backup cannot have this password.
pub fn password_problem(typed: &str) -> Option<String> {
    // One that reads like a recovery code is used in a shorter form.
    too_weak(typed).or_else(|| too_weak(&password(typed)))
}

/// A password for a backup that nobody can guess.
pub fn new_password() -> Result<Zeroizing<String>, String> {
    new_code()
}
