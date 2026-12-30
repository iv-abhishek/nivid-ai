//! Backup and restore, as the app does them.

use super::Desk;
use crate::storage::new_password;
use serde_json::{Value, json};
use std::path::Path;
use zeroize::Zeroizing;

/// The ending of a backup.
pub const BACKUP: &str = "nivid";

impl Desk {
    /// The name that the save window suggests.
    pub fn backup_name(&self) -> Result<String, String> {
        Ok(format!("Nivid backup {}.{BACKUP}", self.stored()?.today()?))
    }

    /// Writes everything, or one project, to a new encrypted file. Without a password, Nivid makes
    /// one and gives it this one time.
    pub fn backup(&mut self, to: &Path, typed: &str, again: &str, only: Option<&str>) -> Result<Value, String> {
        if typed != again {
            return Err("The two passwords are not the same. No backup was written.".into());
        }
        if to.exists() {
            return Err("There is already a file with this name. A backup never replaces another file. Choose another name.".into());
        }
        let made = if typed.is_empty() { Some(new_password()?) } else { None };
        let password = made.clone().unwrap_or_else(|| Zeroizing::new(typed.into()));
        let b = self.stored()?.backup(to, &password, only)?;
        // The version in the backup stays as it is. The next answer starts a new one, so that a
        // restore finds the same version again and not another one with its number.
        if let Some(o) = &mut self.open {
            o.version = None;
        }
        Ok(json!({"file": to.display().to_string(), "projects": b.projects, "profiles": b.profiles, "records": b.records, "password": made.as_deref()}))
    }

    /// Takes the backup that the officer chose. It is opened only with its password.
    pub fn choose_backup(&mut self, from: &Path) -> Result<Value, String> {
        self.stored()?;
        self.backup = Some(from.into());
        Ok(json!({"file": from.display().to_string()}))
    }

    pub(super) fn restore_chosen(&mut self, typed: &str) -> Result<Value, String> {
        let from = self.backup.clone().ok_or("Choose the backup first.")?;
        let done = self.restore(&from, typed)?;
        self.backup = None;
        Ok(done)
    }

    /// Adds what a backup holds. Nothing that is here is lost.
    pub fn restore(&mut self, from: &Path, typed: &str) -> Result<Value, String> {
        let before = self.department()?;
        let r = self.storage()?.restore(from, typed)?;
        // The department that changed last is used. One from a backup does not take its place.
        if let Some(mine) = before
            && self.department()?.is_some_and(|d| d.id != mine.id)
        {
            self.keep_department(&mine)?;
        }
        // The open project can have later versions now.
        if let Some(id) = self.open.as_ref().map(|o| o.id.clone()) {
            self.open_project(&id)?;
        }
        Ok(json!({"projects": r.projects, "updated": r.updated, "profiles": r.profiles, "records": r.records, "copies": r.copies}))
    }
}
