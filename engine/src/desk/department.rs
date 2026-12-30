//! The department that the officer works for: one profile, with its logo and its usual answers.

use super::{Department, Desk};
use crate::draft::Takes;
use crate::profile::refuse;
use crate::storage::{new_id, picture};
use crate::{Profile, SignatureBlock};
use serde_json::{Value, json};

/// What the page shows, but does not change with the rest of the form.
const KEPT_APART: [&str; 3] = ["logo", "usual_answers", "signature_blocks"];

/// For the picture on the page, which can load no files.
fn base64(bytes: &[u8]) -> String {
    const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = c.iter().enumerate().fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= c.len() { SIGNS[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

/// Without spaces around it. An empty text is no answer.
fn tidy(v: Value) -> Value {
    match v {
        Value::String(s) => Some(s.trim()).filter(|s| !s.is_empty()).map_or(Value::Null, |s| json!(s)),
        Value::Object(o) => o.into_iter().map(|(k, v)| (k, tidy(v))).collect(),
        other => other,
    }
}

impl Desk {
    pub(super) fn department(&self) -> Result<Option<Department>, String> {
        let s = self.stored()?;
        let all = s.profiles()?;
        let Some(last) = all.iter().max_by(|a, b| a.changed.cmp(&b.changed).then(b.id.cmp(&a.id))) else { return Ok(None) };
        let (profile, logo) = s.profile(&last.id)?;
        Ok(Some(Department { id: last.id.clone(), profile, logo, others: all.len() - 1 }))
    }

    pub(super) fn keep_department(&mut self, d: &Department) -> Result<(), String> {
        self.storage()?.save_profile(Some(&d.id), &d.profile, d.logo.as_deref()).map(|_| ())
    }

    pub(super) fn show_department(&self) -> Result<Value, String> {
        let table = &self.data.terms;
        let label = |id: &str, label: &str| json!({"id": id, "label": label});
        let mut out = json!({
            "profile": null, "logo": null, "missing": [], "notes": [], "findings": [], "usual": [], "others": 0,
            "rule_sets": table.rule_sets.iter().map(|s| label(&s.id, &s.label)).collect::<Vec<_>>(),
            "entity_types": table.entity_types.iter().map(|e| label(&e.id, &e.label)).collect::<Vec<_>>(),
            "states": self.data.legal_defaults.states.iter().map(|s| &s.name).collect::<Vec<_>>(),
        });
        let Some(d) = self.department()? else { return Ok(out) };
        let review = d.profile.review(&self.data);
        let signs = |id: &str| d.profile.signature_blocks.iter().any(|b| b.officer == id);
        let mut profile = json!(d.profile);
        for (o, shown) in d.profile.officers.iter().zip(profile["officers"].as_array_mut().into_iter().flatten()) {
            shown["signs"] = json!(signs(&o.id));
        }
        for name in KEPT_APART {
            profile.as_object_mut().and_then(|p| p.remove(name));
        }
        let usual = d.profile.usual_answers.iter().map(|(id, v)| {
            let slot = self.templates.slots.iter().find(|s| s.id == *id);
            let takes = slot.and_then(|s| self.templates.home(s, None)).map_or(Takes::Text, |(_, t)| t);
            json!({"slot": id, "label": slot.map_or(id, |s| &s.label), "value": slot.map_or_else(|| v.clone(), |s| super::project::shown(s, takes, v))})
        });
        out["usual"] = usual.collect();
        out["profile"] = profile;
        out["logo"] = json!(d.logo.as_deref().and_then(|l| Some(format!("data:image/{};base64,{}", if picture(l)? == "png" { "png" } else { "jpeg" }, base64(l)))));
        out["missing"] = json!(review.missing);
        out["notes"] = json!(review.notes);
        out["findings"] = review.findings.iter().map(|f| self.finding(f)).collect();
        out["others"] = json!(d.others);
        Ok(out)
    }

    pub(super) fn save_department(&mut self, typed: Value) -> Result<Value, String> {
        const FORM: &str = "The form of the department is not complete. Nothing was changed.";
        let before = self.department()?;
        let mut all = json!(before.as_ref().map(|d| d.profile.clone()).unwrap_or_default());
        let mut blocks = Vec::new();
        for (key, value) in typed.as_object().ok_or(FORM)? {
            if KEPT_APART.contains(&key.as_str()) || all.get(key).is_none() {
                continue;
            }
            all[key] = match key.as_str() {
                "officers" => {
                    let mut officers = Vec::new();
                    for o in value.as_array().ok_or(FORM)? {
                        let mut o = tidy(o.clone());
                        let fields = o.as_object_mut().ok_or(FORM)?;
                        let signs = fields.remove("signs") == Some(json!(true));
                        // An officer keeps the id, so that the signature lines still find the person.
                        let id = match fields.get("id").and_then(Value::as_str) { Some(id) => id.to_string(), None => new_id()? };
                        fields.insert("id".into(), json!(id));
                        if fields.get("designation").is_none_or(Value::is_null) {
                            fields.insert("designation".into(), json!(""));
                        }
                        if signs {
                            blocks.push(SignatureBlock { officer: id });
                        }
                        officers.push(o);
                    }
                    officers.into()
                }
                "name" | "rule_set" => json!(value.as_str().unwrap_or_default().trim()),
                // One of the two alone gets a message of its own.
                "gfr_adoption" if value.is_object() => json!({"document": value["document"].as_str().unwrap_or_default().trim(), "date": value["date"].as_str().unwrap_or_default().trim()}),
                _ => tidy(value.clone()),
            };
        }
        let mut profile: Profile = serde_json::from_value(all).map_err(|_| FORM)?;
        if typed.get("officers").is_some() {
            profile.signature_blocks = blocks;
        }
        if profile.rule_set.is_empty() {
            return Err("Choose whose purchase rules the department follows.".into());
        }
        refuse(profile.field_errors(&self.data))?;
        match before {
            Some(d) => self.keep_department(&Department { profile, ..d })?,
            None => {
                self.storage()?.save_profile(None, &profile, None)?;
            }
        }
        self.show_department()
    }

    /// Takes over the picture that the officer chose.
    pub fn set_logo(&mut self, bytes: &[u8]) -> Result<Value, String> {
        let mut d = self.department()?.ok_or("Save the department first. Then add its logo.")?;
        let ending = picture(bytes).ok_or("Choose a PNG or JPEG picture.")?;
        let most = self.data.logo_max_kb;
        if bytes.len() as u64 > most * 1024 {
            return Err(format!("The picture is too large. Choose one of at most {most} KB."));
        }
        d.profile.logo = Some(format!("logo.{ending}"));
        d.logo = Some(bytes.to_vec());
        self.keep_department(&d)?;
        self.show_department()
    }

    pub(super) fn remove_logo(&mut self) -> Result<Value, String> {
        if let Some(mut d) = self.department()? {
            (d.logo, d.profile.logo) = (None, None);
            self.keep_department(&d)?;
        }
        self.show_department()
    }

    pub(super) fn forget_usual(&mut self, slot: &str) -> Result<Value, String> {
        if let Some(mut d) = self.department()? {
            d.profile.usual_answers.remove(slot);
            self.keep_department(&d)?;
        }
        self.show_department()
    }
}
