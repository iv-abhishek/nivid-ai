//! The commands of the encrypted storage.

use crate::{Keep, fail, load_profile, read_file, write_new};
use nivid_engine::storage::{CodeOnly, Entry, Guard, Storage};
use nivid_engine::{Data, word};
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

#[derive(clap::Subcommand)]
pub enum StoreCmd {
    /// Make a new storage. The recovery code is shown once
    New,
    /// List the projects and the department profiles
    List,
    /// Save a project file (JSON) in the storage
    Save {
        file: PathBuf,
        /// Save it as a new version of the project with this id
        #[arg(long)]
        id: Option<String>,
        /// The file is a department profile, not a project
        #[arg(long)]
        profile: bool,
    },
    /// Show a project or a profile, or write it to a file that is not encrypted
    Open {
        id: String,
        #[arg(long)]
        out: Option<PathBuf>,
        /// An earlier version of the project
        #[arg(long)]
        version: Option<u32>,
    },
    /// Delete a project with its versions and records, or a profile. This cannot be undone
    Delete { id: String },
    /// Write everything, or one project, to an encrypted file with a password
    Backup {
        file: PathBuf,
        /// Only the project with this id, for another officer
        #[arg(long)]
        only: Option<String>,
    },
    /// Add what a backup holds. Nothing that is here is changed
    Restore { file: PathBuf },
    /// Open the storage with the recovery code, for a new Windows account
    Recover,
}

/// The name under which the storage keeps the record of a Word file: the id in the file copy. A
/// final draft has none, so its place on the disk is used.
pub fn record_key(file: &Path, bytes: &[u8]) -> Result<String, String> {
    if let Some(id) = word::file_id(bytes)? {
        return Ok(format!("copy {id}"));
    }
    let place = file.canonicalize().map_err(|e| format!("The file cannot be opened: {}", e.kind()))?;
    Ok(format!("place {}", place.display()))
}

fn guard() -> Box<dyn Guard> {
    #[cfg(windows)]
    return Box::new(nivid_engine::storage::WindowsAccount);
    #[cfg(not(windows))]
    Box::new(CodeOnly)
}

/// What somebody types is not shown. Without a keyboard, it is a line of the input.
fn ask(what: &str) -> Zeroizing<String> {
    let typed = if std::io::stdin().is_terminal() {
        rpassword::prompt_password(format!("{what}: "))
    } else {
        let mut line = String::new();
        std::io::stdin().read_line(&mut line).map(|_| line)
    };
    let typed = Zeroizing::new(typed.unwrap_or_else(|_| fail("Nothing could be read from the keyboard.")));
    Zeroizing::new(typed.trim_end_matches(['\r', '\n']).to_string())
}

/// Opens the storage. Where no account protects the key, the recovery code is asked for.
pub fn open(folder: &Path) -> Storage {
    let made = if cfg!(windows) { Storage::open(folder, &*guard()) } else { Storage::open_once(folder, &ask("Recovery code")) };
    made.unwrap_or_else(|e| fail(&e))
}

pub fn keep(folder: Option<&Path>, project: Option<String>) -> Keep {
    folder.map_or(Keep::Beside, |f| Keep::Storage(Box::new(open(f)), project))
}

fn print(what: &str, all: &[Entry]) {
    println!("{what}: {}", all.len());
    for e in all {
        let title = if e.title.is_empty() { "(no title)" } else { &e.title };
        println!("  {}  {} UTC  {title}", e.id, e.changed);
    }
}

pub fn run(data: &Data, folder: Option<&Path>, cmd: StoreCmd) {
    let folder = folder.unwrap_or_else(|| fail("Give the folder of the storage with --store."));
    let stop = |e: String| -> ! { fail(&e) };
    match cmd {
        StoreCmd::New => {
            let (_, code) = Storage::create(folder, &*guard()).unwrap_or_else(|e| stop(e));
            println!("The storage is ready. This is the recovery code. It is shown only now:\n\n    {}\n", *code);
            println!("Print it or write it down, and lock it away. Without this Windows account and without this code, nobody can open the storage.");
        }
        StoreCmd::Recover => {
            Storage::recover(folder, &*guard(), &ask("Recovery code")).unwrap_or_else(|e| stop(e));
            println!("The storage is open. From now on, this account opens it.");
        }
        StoreCmd::List => {
            let s = open(folder);
            print("Projects", &s.projects().unwrap_or_else(|e| stop(e)));
            print("Profiles", &s.profiles().unwrap_or_else(|e| stop(e)));
        }
        StoreCmd::Save { file, id, profile: true } => {
            let profile = load_profile(data, &file);
            let logo = profile.read_logo(&file).unwrap_or_else(|e| stop(e));
            let id = open(folder).save_profile(id.as_deref(), &profile, logo.as_deref()).unwrap_or_else(|e| stop(e));
            println!("Saved as {id}. Your file {} is not encrypted. Delete it if you do not need it.", file.display());
        }
        StoreCmd::Save { file, id, .. } => {
            // The parser's own message can quote the file, so only the place is passed on.
            let project = serde_json::from_slice(&read_file(&file)).unwrap_or_else(|e| stop(format!("The project is not in the right form, at line {}, column {}", e.line(), e.column())));
            let id = open(folder).save_project(id.as_deref(), &project).unwrap_or_else(|e| stop(e));
            println!("Saved as {id}. Your file {} is not encrypted. Delete it if you do not need it.", file.display());
        }
        StoreCmd::Open { id, out, version } => {
            let s = open(folder);
            let found = match version {
                Some(n) => s.project_version(&id, n),
                None => s.project(&id).or_else(|e| s.profile(&id).map_err(|_| e).map(|(p, _)| serde_json::json!(p))),
            };
            let text = Zeroizing::new(format!("{:#}", found.unwrap_or_else(|e| stop(e))));
            match out {
                Some(to) => {
                    write_new(&to, text.as_bytes()).unwrap_or_else(|e| stop(e));
                    println!("Written to {}. This file is not encrypted. Delete it when you are done.", to.display());
                }
                None => println!("{}", *text),
            }
        }
        StoreCmd::Delete { id } => {
            open(folder).delete(&id).unwrap_or_else(|e| stop(e));
            println!("Deleted. Backups, and copies that Windows made, can still have it.");
        }
        StoreCmd::Backup { file, only } => {
            let s = open(folder);
            let password = ask("Password for the backup");
            if *ask("The same password again") != *password {
                fail("The two passwords are not the same. No backup was written.");
            }
            s.backup(&file, &password, only.as_deref()).unwrap_or_else(|e| stop(e));
            println!("Written to {}. Without the password, nobody can open it.", file.display());
        }
        StoreCmd::Restore { file } => {
            let mut s = open(folder);
            let r = s.restore(&file, &ask("Password of the backup")).unwrap_or_else(|e| stop(e));
            println!("New here: {} project(s), {} profile(s), {} record(s).", r.projects, r.profiles, r.records);
            if r.copies > 0 {
                println!("{} of them were also changed here. Both are kept, under two ids.", r.copies);
            }
        }
    }
}
