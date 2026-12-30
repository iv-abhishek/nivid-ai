//! What this copy of Nivid is made of: its version, the dates of its rules, and the licences.

use super::Desk;
use serde_json::{Value, json};
use std::path::Path;

/// The files with this ending in a folder, by name.
fn named(folder: &Path, ending: &str) -> Vec<String> {
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|f| f.path());
    let mut out: Vec<String> = files.filter(|p| p.extension().is_some_and(|e| e == ending)).filter_map(|p| Some(p.file_stem()?.to_str()?.to_string())).collect();
    out.sort();
    out
}

impl Desk {
    pub(super) fn about(&self) -> Result<Value, String> {
        let mut rules = Vec::new();
        for folder in [self.data_folder.clone(), self.data_folder.join("templates")] {
            for name in named(&folder, "json") {
                let text = std::fs::read_to_string(folder.join(format!("{name}.json"))).map_err(|_| "A rule table cannot be read.")?;
                let table: Value = serde_json::from_str(&text).map_err(|_| "A rule table cannot be read.")?;
                if let Some(date) = table["version"].as_str() {
                    rules.push(json!({"name": name, "date": date}));
                }
            }
        }
        Ok(json!({"version": env!("CARGO_PKG_VERSION"), "rules": rules, "licences": named(&self.licences, "txt")}))
    }

    /// The text of one licence. Only a name from the list is read, never a path.
    pub(super) fn licence(&self, name: &str) -> Result<Value, String> {
        if !named(&self.licences, "txt").iter().any(|n| n == name) {
            return Err("There is no such licence text.".into());
        }
        std::fs::read_to_string(self.licences.join(format!("{name}.txt"))).map(Value::from).map_err(|_| "The licence text cannot be read.".into())
    }
}
