//! A Word file that comes back from the officer, or from somebody else: what was decided on each
//! point, and the files that follow from it. The file that was opened is only read, never written.

use super::project::{OF_ROUTE, SHARED, put};
use super::{Desk, NO_PROJECT};
use crate::files::{Follow, name_after};
use crate::storage::{self, FileMarks};
use crate::word::{self, Options, Record};
use crate::{Finding, Project};
use serde_json::{Value, json};
use std::io::Read;
use std::path::{Path, PathBuf};

const NO_FILE: &str = "No Word file is open.";
/// A bid document with many pictures stays far below this.
const MOST_MB: u64 = 100;

/// The Word file that the officer chose. It is read again for each step, because the officer works
/// on it in Word at the same time.
pub(super) struct Paper {
    place: PathBuf,
    /// What the officer says about a file that Nivid does not know.
    kind: Option<String>,
    project: Option<String>,
}

/// A file that is made, and waits for its place.
pub(super) struct Waiting {
    from: PathBuf,
    file: Vec<u8>,
    /// What Nivid keeps about it, and the project that this belongs to.
    record: Option<(Record, Option<String>)>,
    /// What the officer should look at in the new file.
    notes: Vec<String>,
}

/// The file as it is now, with all that is known about it.
struct Looked {
    bytes: Vec<u8>,
    record: Option<Record>,
    id: Option<String>,
    kind: Option<String>,
    project: Option<Project>,
    notes: Vec<String>,
}

impl Looked {
    fn options(&self) -> Options<'_> {
        Options { kind: self.kind.as_deref(), project: self.project.as_ref(), record: self.record.as_ref() }
    }
}

fn read(place: &Path) -> Result<Vec<u8>, String> {
    let cannot = |e: std::io::Error| match e.kind() {
        std::io::ErrorKind::NotFound => format!("{} is not there any more. Choose the file again.", place.display()),
        kind => format!("{} cannot be read: {kind}.", place.display()),
    };
    let mut bytes = Vec::new();
    std::fs::File::open(place).map_err(cannot)?.take(MOST_MB * 1024 * 1024 + 1).read_to_end(&mut bytes).map_err(cannot)?;
    if bytes.len() as u64 > MOST_MB * 1024 * 1024 {
        return Err(format!("The file is larger than {MOST_MB} MB."));
    }
    Ok(bytes)
}

impl Desk {
    /// Takes the Word file that the officer chose.
    pub fn open_paper(&mut self, place: &Path) -> Result<Value, String> {
        let new = Paper { place: place.into(), kind: None, project: None };
        let shown = self.show_paper(&new)?;
        (self.paper, self.waiting) = (Some(new), None);
        Ok(shown)
    }

    /// The file that is open, as it is now. Null: there is none.
    pub(super) fn paper(&self) -> Result<Value, String> {
        self.stored()?;
        self.paper.as_ref().map_or(Ok(Value::Null), |p| self.show_paper(p))
    }

    /// The folder of the open file, where the save window starts.
    pub fn paper_folder(&self) -> Option<PathBuf> {
        self.paper.as_ref().and_then(|p| p.place.parent()).map(Path::to_path_buf)
    }

    /// A project that was deleted can have no file any more.
    pub(super) fn forget_project(&mut self, id: &str) {
        self.waiting = None;
        if let Some(p) = &mut self.paper {
            p.project = p.project.take().filter(|p| p != id);
        }
    }

    /// For a file that Nivid does not know: what it is, and the project that it belongs to.
    pub(super) fn set_paper(&mut self, kind: Option<String>, project: Option<String>) -> Result<Value, String> {
        if kind.as_ref().is_some_and(|k| self.data.types.iter().all(|t| t.id != *k)) {
            return Err("Choose one of the types.".into());
        }
        let place = self.paper.as_ref().ok_or(NO_FILE)?.place.clone();
        let new = Paper { place, kind, project };
        let shown = self.show_paper(&new)?;
        (self.paper, self.waiting) = (Some(new), None);
        Ok(shown)
    }

    fn look_at(&self, paper: &Paper) -> Result<Looked, String> {
        let bytes = read(&paper.place)?;
        let marks: FileMarks = storage::marks(&paper.place, &bytes)?;
        let mut notes = Vec::new();
        let mut kept = self.stored()?.record(&marks)?;
        if let Some(k) = kept.as_ref().filter(|k| k.changed) {
            if k.record.fits(&bytes)? {
                notes.push("This file was changed after Nivid made it. The decisions of the file that Nivid made at this place are used.".to_string());
            } else {
                notes.push("Another document was at this place before. Its decisions are not used.".to_string());
                kept = None;
            }
        }
        if let Some(k) = kept {
            return Ok(Looked { bytes, record: Some(k.record), id: k.project, kind: None, project: None, notes });
        }
        let (mut kind, mut project) = (paper.kind.clone(), None);
        if let Some(id) = &paper.project {
            let d = self.made(&self.stored()?.project(id)?)?.draft.ok_or("The first questions of this project are not answered yet. Choose another one.")?;
            project = Some(self.as_drafted(&d)?);
            kind = kind.or(Some(d.kind));
        }
        Ok(Looked { bytes, record: None, id: paper.project.clone(), kind, project, notes })
    }

    /// The answers of the project are not the ones that the file was made from.
    fn old_answers(&self, l: &Looked) -> bool {
        let Some((id, then)) = l.id.as_ref().zip(l.record.as_ref().and_then(Record::project)) else { return false };
        let now = self.stored().and_then(|s| s.project(id)).and_then(|v| self.made(&v)).map(|m| m.draft.map(|d| json!(d.project)));
        !matches!(now, Ok(Some(now)) if now == *then)
    }

    fn show_paper(&self, paper: &Paper) -> Result<Value, String> {
        let l = self.look_at(paper)?;
        let options = l.options();
        let words = &self.data.comments;
        let state = word::decisions(&self.data, &l.bytes, &options)?;
        let stops = word::publish(&self.data, &l.bytes, &options, false).err().unwrap_or_default();
        let points: Vec<Value> = state.points.iter().map(|p| json!({
            "rule": p.rule, "severity": p.severity, "message": p.message, "detail": p.detail, "source": p.source, "clause": p.clause,
            "status": p.status, "decision": words.status(p.status), "reason": p.reason, "words": p.words,
        })).collect();
        let notes: Vec<&String> = l.notes.iter().chain(&state.notes).collect();
        Ok(json!({
            "file": paper.place.display().to_string(),
            "name": paper.place.file_name().unwrap_or_default().to_string_lossy(),
            "known": l.record.is_some(),
            "project": l.id,
            "kind": l.kind,
            "types": self.data.types.iter().map(|t| json!({"id": t.id, "label": t.label})).collect::<Vec<_>>(),
            "old_answers": self.old_answers(&l),
            "points": points,
            "comments": state.open_comments.iter().map(|c| &c.text).collect::<Vec<_>>(),
            "changes": state.changes.iter().map(|c| json!({"kind": words.change(c.kind), "words": c.words})).collect::<Vec<_>>(),
            "notes": notes,
            "stops": stops,
        }))
    }

    /// Makes the next file, and gives the name that the save window suggests. For the public copy
    /// it can give what must be settled first. Nothing is written yet.
    /// `agreed`: the own open comments that the officer agreed to leave out. If the file has others
    /// now, they stop the public copy.
    pub fn make_paper(&mut self, what: &str, agreed: &[String]) -> Result<Value, String> {
        self.waiting = None;
        let follow: Follow = serde_json::from_value(json!(what)).map_err(|_| "Nivid does not make such a file.")?;
        let paper = self.paper.as_ref().ok_or(NO_FILE)?;
        let l = self.look_at(paper)?;
        let options = l.options();
        let (file, record, notes) = match follow {
            Follow::Review => {
                let made = word::review_apart(&self.data, &l.bytes, &options, Some(&storage::new_id()?)).map_err(|e| match l.record {
                    // The words for the command line name a file that the app does not have.
                    None if word::file_id(&l.bytes).is_ok_and(|id| id.is_some()) => "This file has comments of Nivid, but this computer has no record of that review. Go on where the file was made, or restore a backup from there. You can also choose the file from before the comments were added.".to_string(),
                    _ => e,
                })?;
                (made.file, Some(made.record), Vec::new())
            }
            Follow::Final => word::final_draft(&self.data, &l.bytes, &options).map(|m| (m.file, Some(m.record), m.state.notes))?,
            Follow::Summary => word::summary(&self.data, &l.bytes, &options).map(|m| (m.file, None, m.state.notes))?,
            Follow::Public => {
                let mut there: Vec<String> = word::decisions(&self.data, &l.bytes, &options)?.open_comments.into_iter().map(|c| c.text).collect();
                let mut agreed = agreed.to_vec();
                there.sort();
                agreed.sort();
                match word::publish(&self.data, &l.bytes, &options, there == agreed) {
                    Ok(m) => (m.file, None, m.state.notes),
                    Err(stops) => return Ok(json!({"name": null, "stops": stops})),
                }
            }
        };
        let name = name_after(&paper.place, follow);
        let waiting = Waiting { from: paper.place.clone(), file, record: record.map(|r| (r, l.id.clone())), notes };
        self.waiting = Some(waiting);
        Ok(json!({"name": name, "stops": []}))
    }

    /// Writes the file that was made last. `replace`: the officer has said yes to replacing one.
    pub fn write_paper(&mut self, to: &Path, replace: bool) -> Result<Value, String> {
        let w = self.waiting.as_ref().ok_or("There is no file to write. Start again.")?;
        if to.canonicalize().is_ok_and(|t| w.from.canonicalize().is_ok_and(|f| f == t)) {
            return Err("This is the file that you opened. Give the new file another name. Nothing was changed.".into());
        }
        let w = self.waiting.take().ok_or(NO_FILE)?;
        let record = w.record.as_ref().map(|(r, p)| (r, p.as_deref()));
        self.put_file(to, &w.file, record, replace)?;
        Ok(json!({"file": to.display().to_string(), "notes": w.notes}))
    }

    /// Writes a Word file and keeps its record, or neither.
    pub(super) fn put_file(&mut self, to: &Path, file: &[u8], record: Option<(&Record, Option<&str>)>, replace: bool) -> Result<(), String> {
        let before = match std::fs::read(to) {
            Ok(old) if replace => Some(old),
            Err(e) if replace && e.kind() != std::io::ErrorKind::NotFound => return Err(format!("{} cannot be read, so it is not replaced. Give another name. Nothing was changed.", to.display())),
            _ => None,
        };
        crate::files::write_whole(to, file, replace)?;
        let Some((record, project)) = record else { return Ok(()) };
        let kept = storage::marks(to, file).and_then(|m| self.storage()?.save_record(&m, record, project));
        let Err(e) = kept else { return Ok(()) };
        // Without its record, the file could not be reviewed later. What was there comes back.
        let back = match &before {
            Some(old) => crate::files::write_whole(to, old, true),
            None => std::fs::remove_file(to).map_err(|e| e.kind().to_string()),
        };
        Err(if back.is_ok() { e } else { format!("{e} The file {} was written, but Nivid has no record of it.", to.display()) })
    }

    // ---------- reviews that belong to no project ----------

    pub(super) fn loose_records(&self) -> Result<Value, String> {
        Ok(self.stored()?.loose_records()?.iter().map(|e| json!({"id": e.id, "title": e.title, "changed": e.changed})).collect())
    }

    pub(super) fn delete_record(&mut self, id: &str) -> Result<Value, String> {
        // The storage deletes whatever has this id. Here it can only be such a review.
        if self.stored()?.loose_records()?.iter().all(|e| e.id != id) {
            return Err("There is no such review.".into());
        }
        self.storage()?.delete(id)?;
        self.loose_records()
    }

    pub(super) fn finding(&self, f: &Finding) -> Value {
        json!({"rule": f.rule, "severity": f.severity, "message": f.message, "detail": f.detail, "source": self.data.comments.source(f), "verified": f.verified, "blocks": f.blocks_publish})
    }
}

/// How many values differ between two projects.
fn differences(a: &Value, b: &Value) -> usize {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            let names: std::collections::BTreeSet<&String> = x.keys().chain(y.keys()).collect();
            names.into_iter().map(|k| differences(&a[k.as_str()], &b[k.as_str()])).sum()
        }
        (Value::Object(x), other) | (other, Value::Object(x)) if other.is_null() => x.values().map(|v| differences(v, &Value::Null)).sum(),
        _ => usize::from(a != b),
    }
}

// ---------- earlier versions of a project ----------

impl Desk {
    /// The saved versions of the open project, the last one first.
    pub(super) fn versions(&self) -> Result<Value, String> {
        let open = self.open.as_ref().ok_or(NO_PROJECT)?;
        let s = self.stored()?;
        let mut all = s.versions(&open.id)?;
        all.reverse();
        // The first questions keep a copy of some answers. An answer counts once.
        let plain = |mut v: Value| {
            if v["intake"].is_object() {
                SHARED.iter().map(|(p, _)| *p).chain(OF_ROUTE).for_each(|p| put(&mut v, p, Value::Null));
            }
            v
        };
        let now = plain(open.value.clone());
        all.iter().enumerate().map(|(n, v)| {
            let body = s.project_version(&open.id, v.number)?;
            // Whatever is not the same can be taken back, also if it cannot be counted.
            let least = usize::from(body != open.value);
            Ok(json!({"number": v.number, "saved": v.saved, "now": n == 0, "differs": differences(&plain(body), &now).max(least)}))
        }).collect()
    }

    /// Takes an earlier version again. It becomes a new version, so nothing is lost.
    pub(super) fn go_back(&mut self, number: u32) -> Result<Value, String> {
        let open = self.open.as_ref().ok_or(NO_PROJECT)?;
        let value = self.stored()?.project_version(&open.id, number)?;
        if let Some(o) = &mut self.open {
            o.version = None;
        }
        self.keep(value, false)
    }
}
