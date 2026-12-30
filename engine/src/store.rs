//! The commands of the encrypted storage.

use crate::{Keep, fail, load_profile, read_file, write_private};
use nivid_engine::storage::{Entry, FileMarks, Guard, STORAGE_FILE, Storage, new_password, picture};
use nivid_engine::{Data, print_of, word};
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

#[derive(clap::Subcommand)]
pub enum StoreCmd {
    /// Make a new storage. The recovery code is shown once
    New,
    /// List the projects, the department profiles, and the records that belong to no project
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
    /// Delete a project with its versions and records, a profile, or a record. This cannot be undone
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

/// What tells the storage which record belongs to this Word file.
pub fn marks(file: &Path, bytes: &[u8]) -> Result<FileMarks, String> {
    let id = word::file_id(bytes)?;
    let place = file.canonicalize().map_err(|e| format!("The file cannot be opened: {}", e.kind()))?;
    Ok(FileMarks { id, place: Some(place.display().to_string()), print: Some(print_of(bytes)) })
}

#[cfg(windows)]
fn guard() -> impl Guard {
    nivid_engine::storage::WindowsAccount
}

#[cfg(not(windows))]
fn guard() -> impl Guard {
    nivid_engine::storage::CodeOnly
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
    if !folder.join(STORAGE_FILE).exists() {
        fail("This folder has no storage yet.");
    }
    let made = if cfg!(windows) { Storage::open(folder, &guard()) } else { Storage::open_once(folder, &ask("Recovery code")) };
    made.unwrap_or_else(|e| fail(&e))
}

pub fn keep(folder: Option<&Path>, project: Option<String>) -> Keep {
    let Some(folder) = folder else { return Keep::Beside };
    let s = open(folder);
    if let Some(p) = &project
        && !s.has_project(p).unwrap_or_else(|e| fail(&e))
    {
        fail("The storage has no project with this id.");
    }
    Keep::Storage(Box::new(s), project)
}

fn print(what: &str, all: &[Entry]) {
    println!("{what}: {}", all.len());
    // A title from an old file can hold signs that the screen would obey.
    let plain = |t: &str| t.chars().filter(|c| !c.is_control()).collect::<String>();
    for e in all {
        let title = if e.title.is_empty() { "(no title)".to_string() } else { plain(&e.title) };
        println!("  {}  {} UTC  {title}", e.id, e.changed);
    }
}

pub fn run(data: &Data, folder: Option<&Path>, cmd: StoreCmd) {
    let folder = folder.unwrap_or_else(|| fail("Give the folder of the storage with --store."));
    let stop = |e: String| -> ! { fail(&e) };
    match cmd {
        StoreCmd::New => {
            let (_, code) = Storage::create(folder, &guard()).unwrap_or_else(|e| stop(e));
            println!("The storage is ready. This is the recovery code. It is shown only now:\n\n    {}\n", *code);
            println!("Print it or write it down, and lock it away. Without {}this code, nobody can open the storage.", if cfg!(windows) { "this Windows account and without " } else { "" });
        }
        StoreCmd::Recover => {
            Storage::recover(folder, &guard(), &ask("Recovery code")).unwrap_or_else(|e| stop(e));
            println!("The code is right. {}", if cfg!(windows) { "From now on, this Windows account opens the storage." } else { "On this computer, the code is asked for each time." });
        }
        StoreCmd::List => {
            let s = open(folder);
            print("Projects", &s.projects().unwrap_or_else(|e| stop(e)));
            print("Profiles", &s.profiles().unwrap_or_else(|e| stop(e)));
            print("Records of reviews that belong to no project", &s.loose_records().unwrap_or_else(|e| stop(e)));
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
            let mut logo = None;
            let found = match version {
                Some(n) => s.project_version(&id, n),
                None if s.has_project(&id).unwrap_or_else(|e| stop(e)) => s.project(&id),
                None => s.profile(&id).map(|(mut p, l)| {
                    // The name in the profile is not used. It can come from the backup of somebody else.
                    let of = out.as_deref().and_then(Path::file_stem).map_or("profile".into(), |n| n.to_string_lossy());
                    logo = l.and_then(|l| Some((format!("{of} logo.{}", picture(&l)?), l)));
                    p.logo = logo.as_ref().map(|(name, _)| name.clone());
                    serde_json::json!(p)
                }),
            };
            let text = Zeroizing::new(format!("{:#}", found.unwrap_or_else(|e| stop(e))));
            match out {
                Some(to) => {
                    let logo = logo.map(|(name, picture)| (to.with_file_name(name), picture));
                    if let Some((name, _)) = logo.as_ref().filter(|(n, _)| n.symlink_metadata().is_ok()) {
                        fail(&format!("{} is already there. Nothing was written. Use another folder.", name.display()));
                    }
                    write_private(&to, text.as_bytes()).unwrap_or_else(|e| stop(e));
                    println!("Written to {}. This file is not encrypted. Delete it when you are done.", to.display());
                    if let Some((name, picture)) = logo {
                        write_private(&name, &picture).unwrap_or_else(|e| stop(e));
                        println!("The logo is in {}.", name.display());
                    }
                }
                None => println!("{}", *text),
            }
        }
        StoreCmd::Delete { id } => {
            open(folder).delete(&id).unwrap_or_else(|e| stop(e));
            println!("Deleted here. Backups, and copies that Windows made, can still have it.");
        }
        StoreCmd::Backup { file, only } => {
            let s = open(folder);
            let mut password = ask("Password for the backup. Leave it empty, and Nivid makes a good one");
            let made = password.is_empty();
            if made {
                password = new_password().unwrap_or_else(|e| stop(e));
            } else if *ask("The same password again") != *password {
                fail("The two passwords are not the same. No backup was written.");
            }
            let b = s.backup(&file, &password, only.as_deref()).unwrap_or_else(|e| stop(e));
            println!("Written to {}: {} project(s) with their earlier versions, {} profile(s), {} record(s).", file.display(), b.projects, b.profiles, b.records);
            if made {
                println!("This is the password. It is shown only now:\n\n    {}\n", *password);
            }
            println!("Without the password, nobody can open the backup. Do not send both the same way.");
        }
        StoreCmd::Restore { file } => {
            let mut s = open(folder);
            let r = s.restore(&file, &ask("Password of the backup")).unwrap_or_else(|e| stop(e));
            println!("New here: {} project(s), {} profile(s), {} record(s).", r.projects, r.profiles, r.records);
            if r.updated > 0 {
                println!("{} project(s) that were here got later versions.", r.updated);
            }
            if r.copies > 0 {
                println!("{} of the new ones differ from what is here. Both are kept, under two ids.", r.copies);
            }
        }
    }
}
