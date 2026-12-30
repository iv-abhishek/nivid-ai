//! The answers of the open project, and its Word draft.

use super::{Desk, NO_PROJECT};
use crate::draft::{Slot, Takes};
use crate::{Applied, Channel, Draft, Finding, Intake, IntakeResult, Profile, Project, draft, files, intake, read_project, storage, with_usual, word};
use serde_json::{Map, Value, json};
use std::path::Path;

/// Answers of the intake that the project keeps too: where, and under which name.
const SHARED: [(&str, &str); 8] = [
    ("/value_cr", "value_cr"), ("/quantity", "quantity"), ("/delivery_days", "delivery_days"), ("/om_after_warranty", "om_after_warranty"),
    ("/terms/bid_date", "date"), ("/terms/ra", "ra"), ("/terms/rule_set", "rule_set"), ("/terms/entity_type", "entity_type"),
];
/// What follows from the route.
const OF_ROUTE: [&str; 5] = ["/terms/channel", "/terms/method", "/terms/supply", "/terms/approvals", "/small_purchase"];

/// Sets a value in a project, or takes it out with null. The way to it is made if it is not there.
fn put(at: &mut Value, pointer: &str, value: Value) {
    let mut names: Vec<&str> = pointer.split('/').skip(1).collect();
    let Some(last) = names.pop() else { return };
    let mut at = at;
    for n in names {
        if value.is_null() && at.get(n).is_none_or(Value::is_null) {
            return;
        }
        if !at.is_object() {
            *at = Value::Object(Map::new());
        }
        at = &mut at[n];
    }
    if !at.is_object() {
        *at = Value::Object(Map::new());
    }
    if let Some(o) = at.as_object_mut() {
        if value.is_null() { o.remove(last); } else { o.insert(last.into(), value); }
    }
}

/// A number as officers type it: "1,200", "12.5" or "Rs. 3".
pub(super) fn number(typed: &Value) -> Result<Option<Value>, String> {
    let wrong = || "Write a number, such as 12.5.".to_string();
    let text = match typed {
        Value::Null => return Ok(None),
        Value::Number(n) => return Ok(Some(json!(n))),
        Value::String(s) => s.trim().trim_start_matches("Rs.").replace([',', ' ', '\u{a0}'], ""),
        _ => return Err(wrong()),
    };
    if text.is_empty() {
        return Ok(None);
    }
    if !text.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '-')) {
        return Err(wrong());
    }
    let x: f64 = text.parse().map_err(|_| wrong())?;
    Ok(Some(if x.fract() == 0.0 && x.abs() < 9e15 { json!(x as i64) } else { json!(x) }))
}

fn whole(typed: &Value) -> Result<Option<Value>, String> {
    match number(typed)? {
        Some(x) if x.as_u64().is_some_and(|x| x <= u64::from(u32::MAX)) => Ok(Some(x)),
        None => Ok(None),
        _ => Err("Write a whole number, such as 30.".into()),
    }
}

fn yes_no(typed: &Value) -> Result<Option<Value>, String> {
    match typed {
        Value::Null => Ok(None),
        Value::Bool(b) => Ok(Some(json!(b))),
        _ => match typed.as_str() {
            Some("") => Ok(None),
            Some("yes" | "true") => Ok(Some(json!(true))),
            Some("no" | "false") => Ok(Some(json!(false))),
            _ => Err("Choose yes or no.".into()),
        },
    }
}

fn words(typed: &Value) -> Result<Option<Value>, String> {
    match typed {
        Value::Null => Ok(None),
        Value::String(s) => Ok(Some(s.trim()).filter(|s| !s.is_empty()).map(|s| json!(s))),
        _ => Err("Write a text.".into()),
    }
}

/// The lines of a text, or a list. Empty lines at the end are not counted.
fn lines(typed: &Value) -> Vec<Value> {
    let mut all: Vec<Value> = match typed {
        Value::String(s) => s.lines().map(|l| json!(l.trim())).collect(),
        Value::Array(a) => a.clone(),
        _ => Vec::new(),
    };
    while all.last().is_some_and(|l| l.is_null() || l == "") {
        all.pop();
    }
    all
}

/// What a page typed, as the project keeps it.
fn read(slot: &Slot, takes: Takes, typed: &Value) -> Result<Option<Value>, String> {
    let some = |a: Vec<Value>| Some(a).filter(|a| !a.is_empty()).map(Value::from);
    match takes {
        Takes::Text => words(typed),
        Takes::Number => number(typed),
        Takes::Whole => whole(typed),
        Takes::YesNo => yes_no(typed),
        Takes::AfterOrAlongside => Ok(match typed.as_str() {
            _ if typed.is_null() => None,
            Some("") => None,
            Some(k) if slot.choices.contains_key(k) => Some(json!(k == "after")),
            _ => return Err("Choose one of the answers.".into()),
        }),
        Takes::Choice => match words(typed)? {
            Some(k) if !k.as_str().is_some_and(|k| slot.choices.contains_key(k)) => Err("Choose one of the answers.".into()),
            k => Ok(k),
        },
        Takes::Lines => Ok(some(lines(typed))),
        Takes::Numbers => Ok(some(lines(typed).iter().map(|l| number(l)?.ok_or_else(|| "Write a number on every line.".into())).collect::<Result<_, String>>()?)),
    }
}

/// The answer in the form that the page shows and sends back.
pub(super) fn shown(slot: &Slot, takes: Takes, kept: &Value) -> Value {
    let one = |v: &Value| v.as_str().map_or_else(|| v.to_string().trim_end_matches(".0").to_string(), String::from);
    match (takes, kept) {
        (_, Value::Null) => Value::Null,
        (Takes::AfterOrAlongside, Value::Bool(b)) => json!(slot.choices.keys().find(|k| (k.as_str() == "after") == *b)),
        (_, Value::Array(a)) => json!(a.iter().map(one).collect::<Vec<_>>().join(if matches!(takes, Takes::Lines | Takes::Numbers) { "\n" } else { "; " })),
        (_, v) => json!(one(v)),
    }
}

/// The project as far as it goes, with what the department and the rules add to it.
pub(super) struct Made {
    /// None: the first questions come first.
    pub draft: Option<Draft>,
    pub notes: Vec<String>,
}

impl Desk {
    pub(super) fn value(&self) -> Result<&Value, String> {
        Ok(&self.open.as_ref().ok_or(NO_PROJECT)?.value)
    }

    /// The answers of the intake. A project from the command line has none, so its own fields are read.
    pub(super) fn intake_of(&self, value: &Value) -> Intake {
        let mut kept = value["intake"].clone();
        if !kept.is_object() {
            kept = json!({});
            for (pointer, name) in SHARED {
                if let Some(x) = value.pointer(pointer) {
                    kept[name] = x.clone();
                }
            }
        }
        serde_json::from_value(kept).unwrap_or_default()
    }

    pub(super) fn asked(&self, a: &Intake) -> Result<IntakeResult, String> {
        match self.department()? {
            Some(d) => intake(&self.data, &d.profile.apply_to_intake(&self.data, a)?),
            None => intake(&self.data, a),
        }
    }

    pub(super) fn made(&self, value: &Value) -> Result<Made, String> {
        self.made_for(value, self.department()?.map(|d| d.profile))
    }

    fn made_for(&self, value: &Value, who: Option<Profile>) -> Result<Made, String> {
        let read = read_project(&self.data, &self.templates, value, who.as_ref()).map_err(|_| "The project has an answer that Nivid cannot read.")?;
        let Some(p) = read.project else { return Ok(Made { draft: None, notes: Vec::new() }) };
        let Applied { project, notes } = match &who {
            Some(w) => w.apply(&self.data, &p)?,
            None => Applied { notes: crate::project_notes(&self.data, &p).unwrap_or_default(), project: p },
        };
        Ok(Made { draft: Some(draft(&self.data, &self.templates, &project, who.as_ref())?), notes })
    }

    /// Refuses a change that makes the project worse than it was. An error from before does not
    /// stop the officer from giving other answers.
    pub(super) fn checked(&mut self, value: Value, reset: bool) -> Result<Value, String> {
        if let Err(e) = self.made(&value) {
            let before = self.value()?;
            if self.made(before).is_ok() {
                return Err(e);
            }
            // The project and the department already disagreed. The answer itself must still be right.
            if let Err(e) = self.made_for(&value, None)
                && self.made_for(before, None).is_ok()
            {
                return Err(e);
            }
        }
        self.keep(value, reset)
    }

    // ---------- the first questions ----------

    pub(super) fn answer(&mut self, question: &str, typed: &Value) -> Result<Value, String> {
        let mut value = self.value()?.clone();
        let given = match question {
            "quantity" | "value_cr" | "yearly_value_cr" => number(typed)?,
            "delivery_days" => whole(typed)?,
            "om_after_warranty" | "sanctioned" | "ra" | "one_make" => yes_no(typed)?,
            // No part is an answer too.
            "parts" => typed.as_array().map(|a| json!(a)),
            _ => words(typed)?,
        };
        let mut kept = json!(self.intake_of(&value));
        if kept.get(question).is_none() || question == "approvals" {
            return Err("Nivid does not ask this.".into());
        }
        kept[question] = given.unwrap_or(Value::Null);
        let reset = self.follow(&mut value, kept)?;
        if question == "parts" {
            self.take_modules(&mut value);
        }
        self.checked(value, reset)
    }

    /// Takes over the answers of the intake, and what follows from them. True: the chosen route no
    /// longer fits, so the suggested one is taken.
    fn follow(&self, value: &mut Value, kept: Value) -> Result<bool, String> {
        let mut a: Intake = serde_json::from_value(kept).map_err(|_| "Choose one of the answers.")?;
        let mut reset = false;
        let before = self.intake_of(self.value()?);
        let known = self.asked(&before);
        let without = Intake { route: None, ..a.clone() };
        let r = match self.asked(&a) {
            Ok(r) => r,
            Err(e) => match self.asked(&without) {
                // The route itself was the answer, and it is not one of the routes.
                Ok(_) if before.route != a.route => return Err(e),
                Ok(r) => {
                    (a, reset) = (without, true);
                    r
                }
                Err(e) if known.is_ok() => return Err(e),
                // The answers and the department already disagreed. The officer can correct them one
                // by one, and the answer itself must still be right.
                Err(_) => {
                    if let Err(e) = intake(&self.data, &a)
                        && intake(&self.data, &before).is_ok()
                    {
                        return Err(e);
                    }
                    IntakeResult::default()
                }
            },
        };
        let all = json!(a);
        for (pointer, name) in SHARED {
            put(value, pointer, all[name].clone());
        }
        let next = json!(r.project);
        // Without a route now and before, these fields come from the command line, or wait.
        let waits = r.project.is_none() && !known.is_ok_and(|k| k.project.is_some());
        for pointer in OF_ROUTE.into_iter().filter(|_| !waits) {
            put(value, pointer, next.pointer(pointer).filter(|v| **v != json!(false) && **v != json!([])).cloned().unwrap_or(Value::Null));
        }
        let kind = value["document"]["type"].as_str();
        if let Some(first) = r.types.first().filter(|_| r.types.iter().all(|t| Some(t.id.as_str()) != kind)) {
            put(value, "/document/type", json!(first.id));
        }
        let answers: Map<String, Value> = all.as_object().into_iter().flatten().filter(|(_, v)| !v.is_null() && **v != json!([])).map(|(k, v)| (k.clone(), v.clone())).collect();
        value["intake"] = answers.into();
        if a.parts.is_some() {
            value["intake"]["parts"] = json!(a.parts);
        }
        Ok(reset)
    }

    /// The parts that are needed too bring their modules. Other modules stay.
    fn take_modules(&self, value: &mut Value) {
        let parts = self.intake_of(value).parts.unwrap_or_default();
        let mut now: Vec<String> = serde_json::from_value(value["modules"].clone()).unwrap_or_default();
        for c in self.data.intake.questions.iter().filter(|q| q.id == "parts").flat_map(|q| &q.choices) {
            let Some(m) = &c.module else { continue };
            now.retain(|x| x != m);
            if parts.contains(&c.id) {
                now.push(m.clone());
            }
        }
        value["modules"] = json!(now);
    }

    pub(super) fn choose_type(&mut self, id: &str) -> Result<Value, String> {
        if self.data.types.iter().all(|t| t.id != id) {
            return Err("Choose one of the types.".into());
        }
        let mut value = self.value()?.clone();
        put(&mut value, "/document/type", json!(id));
        self.checked(value, false)
    }

    pub(super) fn set_module(&mut self, id: &str, on: bool) -> Result<Value, String> {
        if !self.data.modules.iter().any(|m| m.id == id) {
            return Err("Choose one of the parts.".into());
        }
        let mut value = self.value()?.clone();
        let mut now: Vec<String> = serde_json::from_value(value["modules"].clone()).unwrap_or_default();
        now.retain(|m| m != id);
        if on {
            now.push(id.into());
        }
        value["modules"] = json!(now);
        self.checked(value, false)
    }

    // ---------- blanks and figures ----------

    pub(super) fn channel(&self, value: &Value) -> Option<Channel> {
        serde_json::from_value(value["terms"]["channel"].clone()).ok()
    }

    pub(super) fn set(&mut self, slot: &str, typed: &Value) -> Result<Value, String> {
        let mut value = self.value()?.clone();
        let slot = self.templates.slots.iter().find(|s| s.id == slot).ok_or("The draft has no such blank.")?;
        let (pointer, takes) = self.templates.home(slot, self.channel(&value)).ok_or("This is not entered here.")?;
        let given = read(slot, takes, typed)?.unwrap_or(Value::Null);
        put(&mut value, &pointer, given.clone());
        // The first questions ask for some of these too. Both places then say the same.
        let mut reset = false;
        if let Some((_, name)) = SHARED.iter().find(|(p, _)| *p == pointer)
            && value["intake"].is_object()
        {
            let mut kept = json!(self.intake_of(&value));
            kept[name] = given;
            reset = self.follow(&mut value, kept)?;
        }
        self.checked(value, reset)
    }

    pub(super) fn set_ratio(&mut self, formula: &str, typed: &Value) -> Result<Value, String> {
        let known = self.data.formula(formula).ok_or("There is no such figure.")?;
        let pointer = format!("/ratio_overrides/{}", known.id);
        let given = number(typed)?;
        if given.as_ref().is_some_and(|x| x.as_f64().is_none_or(|x| x <= 0.0)) {
            return Err("The ratio must be more than zero.".into());
        }
        let mut value = self.value()?.clone();
        put(&mut value, &pointer, given.unwrap_or(Value::Null));
        self.checked(value, false)
    }

    pub(super) fn round_down(&mut self, on: bool) -> Result<Value, String> {
        let mut value = self.value()?.clone();
        put(&mut value, "/round_down", if on { json!(true) } else { Value::Null });
        self.checked(value, false)
    }

    /// Keeps an answer of this project as the usual one of the department.
    pub(super) fn remember(&mut self, slot: &str) -> Result<Value, String> {
        let mut d = self.department()?.ok_or("Fill in the department first.")?;
        let read = read_project(&self.data, &self.templates, self.value()?, Some(&d.profile))?;
        let p: Project = read.project.ok_or("Answer the first questions first.")?;
        d.profile.remember(&self.templates, &p, slot)?;
        self.keep_department(&d)?;
        self.view()
    }

    // ---------- the draft ----------

    /// The Word file as it would be written now.
    fn copy(&self) -> Result<(word::Reviewed, Draft), String> {
        const FIRST: &str = "Answer the first questions first. Then Nivid can write the draft.";
        let value = self.value()?;
        let who = self.department()?;
        let d = self.made(value)?.draft.ok_or(FIRST)?;
        let (profile, logo) = who.as_ref().map_or((None, None), |w| (Some(&w.profile), w.logo.as_deref()));
        let r = word::draft_copy(&self.data, &self.templates, &d, value, profile, logo, Some(&storage::new_id()?))?;
        Ok((r, d))
    }

    /// The points that Nivid finds in the draft. No file is written.
    pub(super) fn check(&self) -> Result<Value, String> {
        let (r, d) = self.copy()?;
        let found: Vec<Value> = r.findings.iter().map(|f| self.finding(f)).collect();
        Ok(json!({"findings": found, "open": d.blocked, "notes": d.notes}))
    }

    pub(super) fn finding(&self, f: &Finding) -> Value {
        json!({"rule": f.rule, "severity": f.severity, "message": f.message, "detail": f.detail, "source": self.data.comments.source(f), "verified": f.verified, "blocks": f.blocks_publish})
    }

    /// Writes the draft as a Word file, and keeps its record in the storage. `replace`: the officer
    /// has said yes to replacing the file that is there.
    pub fn save_word(&mut self, to: &Path, replace: bool) -> Result<Value, String> {
        let id = self.open.as_ref().ok_or(NO_PROJECT)?.id.clone();
        let (r, _) = self.copy()?;
        let before = match std::fs::read(to) {
            Ok(old) if replace => Some(old),
            Err(e) if replace && e.kind() != std::io::ErrorKind::NotFound => return Err(format!("{} cannot be read, so it is not replaced. Give another name. Nothing was changed.", to.display())),
            _ => None,
        };
        files::write_whole(to, &r.file, replace)?;
        let kept = storage::marks(to, &r.file).and_then(|m| self.storage()?.save_record(&m, &r.record, Some(&id)));
        if let Err(e) = kept {
            // Without its record, the file could not be reviewed later. What was there comes back.
            let back = match &before {
                Some(old) => files::write_whole(to, old, true),
                None => std::fs::remove_file(to).map_err(|e| e.kind().to_string()),
            };
            return Err(if back.is_ok() { e } else { format!("{e} The file {} was written, but Nivid has no record of it.", to.display()) });
        }
        // The version that this draft was made from stays as it is.
        if let Some(o) = &mut self.open {
            o.version = None;
        }
        Ok(json!({"file": to.display().to_string(), "comments": r.comments.len()}))
    }

    /// The name that the save window suggests.
    pub fn file_name(&self) -> String {
        let title = self.value().ok().and_then(|v| v["document"]["values"]["bid_title"].as_str()).unwrap_or_default();
        let plain: String = title.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { ' ' } else { c }).collect();
        let short: String = plain.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(80).collect();
        let short = short.trim_matches(['.', ' ']);
        format!("{} - Nivid file copy.docx", if short.is_empty() { "Draft" } else { short })
    }

    /// The usual answers that the draft uses, as if they were typed.
    pub(super) fn as_drafted(&self, d: &Draft) -> Result<Project, String> {
        match self.department()? {
            Some(w) => with_usual(&self.templates, &d.project, &w.profile),
            None => Ok(d.project.clone()),
        }
    }
}
