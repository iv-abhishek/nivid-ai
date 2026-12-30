//! What the app shows and does, without any window. The page sends the name of a function with its
//! values, and gets back what to show. Everything is decided here or deeper in the engine, so the
//! app and the command line always say the same.
//!
//! One person has one storage. Each answer is saved at once.

mod about;
mod backup;
mod department;
mod items;
mod paper;
mod project;
mod view;

pub use backup::BACKUP;
use crate::storage::{Guard, KEY_FILE, RECOVERY_FILE, STORAGE_FILE, Storage, USE_CODE, new_id, same_group};
use crate::{Data, Profile, Templates};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
pub use zeroize::Zeroizing;

/// There while the officer has not shown that the recovery code is kept. It holds no secret.
const UNCONFIRMED: &str = "nivid.unconfirmed";
const NOT_READY: &str = "The storage is not open yet.";
const NO_PROJECT: &str = "No project is open.";

enum State {
    New,
    /// The code was made, but nobody has confirmed it. With the code, it can still be confirmed.
    Unconfirmed(Option<(Storage, Zeroizing<String>)>),
    /// This account cannot open the storage. The recovery code can.
    Locked(String),
    Broken(String),
    Ready(Storage),
}

/// The project that the officer works on.
struct Open {
    id: String,
    value: Value,
    /// The version that these answers are saved in. None: the next answer starts a new version.
    version: Option<u32>,
    /// The chosen route no longer fits the answers, so the suggested one was taken.
    reset: bool,
}

/// The department, with its id in the storage and its logo.
struct Department {
    id: String,
    profile: Profile,
    logo: Option<Vec<u8>>,
    /// How many others the storage holds. The one that was changed last is used.
    others: usize,
}

pub struct Desk {
    data: Data,
    templates: Templates,
    data_folder: PathBuf,
    licences: PathBuf,
    folder: PathBuf,
    guard: Box<dyn Guard + Send>,
    state: State,
    open: Option<Open>,
    paper: Option<paper::Paper>,
    waiting: Option<paper::Waiting>,
    /// The backup that the officer chose.
    backup: Option<PathBuf>,
}

/// Everything that a page can ask for. Nothing else can be called.
#[derive(Deserialize)]
#[serde(tag = "name", content = "with", rename_all = "snake_case")]
enum Ask {
    Start,
    Begin,
    Confirm { typed: Vec<String> },
    Unlock { code: String },
    Projects,
    NewProject { title: String },
    OpenProject { id: String },
    DeleteProject { id: String },
    Project,
    Answer { question: String, value: Value },
    ChooseRoute { id: String },
    ChooseType { id: String },
    SetModule { id: String, on: bool },
    Set { slot: String, value: Value },
    SetRatio { formula: String, value: Value },
    RoundDown { on: bool },
    Remember { slot: String },
    Library,
    SaveItem(items::ItemForm),
    RemoveItem { name: String },
    Check,
    Paper,
    SetPaper { kind: Option<String>, project: Option<String> },
    LooseRecords,
    /// The backup itself was chosen in the window for files.
    Restore { password: String },
    DeleteRecord { id: String },
    Versions,
    GoBack { number: u32 },
    Department,
    SaveDepartment { profile: Value },
    RemoveLogo,
    ForgetUsual { slot: String },
    About,
    Licence { name: String },
}

impl Desk {
    /// `data`: the rule tables. `licences`: the licence texts of others. `folder`: the storage.
    pub fn new(data: &Path, licences: &Path, folder: &Path, guard: Box<dyn Guard + Send>) -> Result<Desk, String> {
        let tables = Data::load(data)?;
        let templates = Templates::load(&tables, data)?;
        Ok(Desk { data: tables, templates, data_folder: data.into(), licences: licences.into(), folder: folder.into(), guard, state: State::New, open: None, paper: None, waiting: None, backup: None }.looked())
    }

    fn looked(mut self) -> Desk {
        self.look();
        self
    }

    /// One call of the page: `{"name": …, "with": {…}}`.
    pub fn call(&mut self, ask: Value) -> Result<Value, String> {
        // The parser's own message is for programmers, and can quote what was typed.
        match serde_json::from_value(ask).map_err(|_| "The app asked for something that Nivid does not know. Nothing was changed.")? {
            Ask::Start => Ok(self.start()),
            Ask::Begin => self.begin(),
            Ask::Confirm { typed } => self.confirm(&typed),
            Ask::Unlock { code } => self.unlock(&Zeroizing::new(code)),
            Ask::Projects => self.projects(),
            Ask::NewProject { title } => self.new_project(&title),
            Ask::OpenProject { id } => self.open_project(&id),
            Ask::DeleteProject { id } => self.delete_project(&id),
            Ask::Project => self.view(),
            Ask::Answer { question, value } => self.answer(&question, &value),
            Ask::ChooseRoute { id } => self.answer("route", &json!(id)),
            Ask::ChooseType { id } => self.choose_type(&id),
            Ask::SetModule { id, on } => self.set_module(&id, on),
            Ask::Set { slot, value } => self.set(&slot, &value),
            Ask::SetRatio { formula, value } => self.set_ratio(&formula, &value),
            Ask::RoundDown { on } => self.round_down(on),
            Ask::Remember { slot } => self.remember(&slot),
            Ask::Library => Ok(self.library()),
            Ask::SaveItem(form) => self.save_item(&form),
            Ask::RemoveItem { name } => self.remove_item(&name),
            Ask::Check => self.check(),
            Ask::Paper => self.paper(),
            Ask::SetPaper { kind, project } => self.set_paper(kind, project),
            Ask::LooseRecords => self.loose_records(),
            Ask::Restore { password } => self.restore_chosen(&Zeroizing::new(password)),
            Ask::DeleteRecord { id } => self.delete_record(&id),
            Ask::Versions => self.versions(),
            Ask::GoBack { number } => self.go_back(number),
            Ask::Department => self.show_department(),
            Ask::SaveDepartment { profile } => self.save_department(profile),
            Ask::RemoveLogo => self.remove_logo(),
            Ask::ForgetUsual { slot } => self.forget_usual(&slot),
            Ask::About => self.about(),
            Ask::Licence { name } => self.licence(&name),
        }
    }

    // ---------- first start ----------

    /// Sees what is in the folder. Nothing is changed.
    fn look(&mut self) {
        let there = |name: &str| self.folder.join(name).symlink_metadata().is_ok();
        self.state = if there(UNCONFIRMED) {
            State::Unconfirmed(None)
        } else if there(STORAGE_FILE) {
            match Storage::open(&self.folder, self.guard.as_ref()) {
                Ok(s) => State::Ready(s),
                Err(e) if e.ends_with(USE_CODE) => State::Locked(e),
                Err(e) => State::Broken(e),
            }
        } else if there(KEY_FILE) || there(RECOVERY_FILE) {
            State::Broken(format!("A part of the storage is missing: the file {STORAGE_FILE}. If somebody moved it, put it back. Nothing was changed."))
        } else {
            State::New
        };
    }

    fn start(&mut self) -> Value {
        // Somebody can have put the file back, or closed the other window.
        if !matches!(self.state, State::Ready(_) | State::Unconfirmed(Some(_))) {
            self.look();
        }
        let (state, message) = match &self.state {
            State::New => ("new", None),
            State::Unconfirmed(_) => ("unconfirmed", None),
            State::Locked(e) => ("locked", Some(e)),
            State::Broken(e) => ("broken", Some(e)),
            State::Ready(_) => ("ready", None),
        };
        json!({"state": state, "message": message, "folder": self.folder.display().to_string()})
    }

    /// Makes the storage, and gives the recovery code. One that nobody confirmed is put aside first.
    fn begin(&mut self) -> Result<Value, String> {
        if !matches!(self.state, State::New | State::Unconfirmed(_)) {
            return Err("There is a storage already. Nothing was changed.".into());
        }
        let marker = self.folder.join(UNCONFIRMED);
        if matches!(self.state, State::Unconfirmed(_)) {
            // Closes the file, so that it can be moved.
            self.state = State::Unconfirmed(None);
            self.put_aside()?;
        }
        let cannot = |e: std::io::Error| format!("The folder of the storage cannot be written: {}.", e.kind());
        std::fs::create_dir_all(&self.folder).map_err(cannot)?;
        // First the marker: if the power goes now, the next start still knows that no code was confirmed.
        std::fs::write(&marker, "").map_err(cannot)?;
        self.state = State::Unconfirmed(None);
        let (storage, code) = Storage::create(&self.folder, self.guard.as_ref())?;
        let by_chance = u64::from_str_radix(&new_id()?, 16).unwrap_or(0);
        let first = by_chance % 8;
        let mut ask = [first, (first + 1 + (by_chance >> 8) % 7) % 8];
        ask.sort_unstable();
        let shown = json!({"code": *code, "ask": ask.map(|n| n + 1)});
        // The two groups to type stand before the code.
        self.state = State::Unconfirmed(Some((storage, Zeroizing::new(format!("{} {} {}", ask[0], ask[1], *code)))));
        Ok(shown)
    }

    /// A storage without a confirmed code has no project. It is moved, not deleted.
    fn put_aside(&self) -> Result<(), String> {
        let cannot = |e: std::io::Error| format!("The storage that was not finished cannot be moved: {}.", e.kind());
        let to = self.folder.join(format!("unused-{}", new_id()?));
        for f in std::fs::read_dir(&self.folder).map_err(cannot)? {
            let f = f.map_err(cannot)?;
            let name = f.file_name().to_string_lossy().into_owned();
            if [STORAGE_FILE, KEY_FILE, RECOVERY_FILE].iter().any(|n| name.starts_with(n)) {
                std::fs::create_dir_all(&to).map_err(cannot)?;
                std::fs::rename(f.path(), to.join(name)).map_err(cannot)?;
            }
        }
        Ok(())
    }

    fn confirm(&mut self, typed: &[String]) -> Result<Value, String> {
        let State::Unconfirmed(Some((_, kept))) = &self.state else {
            return Err("There is no recovery code to confirm. Start again.".into());
        };
        let mut parts = kept.splitn(3, ' ');
        let mut group = || parts.next().and_then(|n| n.parse::<usize>().ok()).unwrap_or(usize::MAX);
        let ask = [group(), group()];
        let code = parts.next().unwrap_or_default();
        if typed.len() != ask.len() || ask.iter().zip(typed).any(|(n, t)| !same_group(code, *n, t)) {
            return Err("This is not what the recovery code says. Look at your copy again.".into());
        }
        std::fs::remove_file(self.folder.join(UNCONFIRMED)).map_err(|e| format!("The folder of the storage cannot be written: {}.", e.kind()))?;
        if let State::Unconfirmed(Some((storage, _))) = std::mem::replace(&mut self.state, State::New) {
            self.state = State::Ready(storage);
        }
        Ok(self.start())
    }

    fn unlock(&mut self, code: &str) -> Result<Value, String> {
        if !matches!(self.state, State::Locked(_)) {
            return Err("The storage does not need the recovery code now.".into());
        }
        self.state = State::Ready(Storage::recover(&self.folder, self.guard.as_ref(), code)?);
        Ok(self.start())
    }

    fn storage(&mut self) -> Result<&mut Storage, String> {
        if let State::Ready(s) = &mut self.state { Ok(s) } else { Err(NOT_READY.into()) }
    }

    fn stored(&self) -> Result<&Storage, String> {
        if let State::Ready(s) = &self.state { Ok(s) } else { Err(NOT_READY.into()) }
    }

    // ---------- projects ----------

    fn projects(&self) -> Result<Value, String> {
        Ok(self.stored()?.projects()?.iter().map(|e| json!({"id": e.id, "title": e.title, "changed": e.changed})).collect())
    }

    fn new_project(&mut self, title: &str) -> Result<Value, String> {
        let title = title.trim();
        if title.is_empty() {
            return Err("Give the project a name.".into());
        }
        let value = json!({"intake": {}, "document": {"values": {"bid_title": title}}});
        let id = self.storage()?.save_project(None, &value)?;
        self.open = Some(Open { id, value, version: Some(1), reset: false });
        self.view()
    }

    fn open_project(&mut self, id: &str) -> Result<Value, String> {
        let value = self.stored()?.project(id)?;
        self.open = Some(Open { id: id.into(), value, version: None, reset: false });
        self.view()
    }

    fn delete_project(&mut self, id: &str) -> Result<Value, String> {
        self.storage()?.delete(id)?;
        self.open = self.open.take().filter(|o| o.id != id);
        self.forget_project(id);
        self.projects()
    }

    /// Saves the open project if it has changed, and shows it.
    fn keep(&mut self, value: Value, reset: bool) -> Result<Value, String> {
        let open = self.open.as_ref().ok_or(NO_PROJECT)?;
        let (id, over, same) = (open.id.clone(), open.version, open.value == value);
        let version = if same { over } else { Some(self.storage()?.autosave(&id, over, &value)?) };
        self.open = Some(Open { id, value, version, reset });
        self.view()
    }
}
