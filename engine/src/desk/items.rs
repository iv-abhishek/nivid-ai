//! The items of the open project, and the library of items.

use super::project::number;
use super::Desk;
use crate::draft::plain;
use crate::{Compare, LibraryItem, OwnRow, SpecValue, Specification};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// One line of the officer's own, as it was typed.
#[derive(Deserialize)]
pub(super) struct TypedRow {
    label: String,
    #[serde(default)]
    value: Value,
    #[serde(default)]
    unit: Option<String>,
    #[serde(default)]
    compare: Option<Compare>,
}

/// The whole form of one item.
#[derive(Deserialize)]
pub(super) struct ItemForm {
    /// The name before this change. None: a new item.
    #[serde(default)]
    old: Option<String>,
    name: String,
    quantity: Value,
    /// The id in the library. None: an item of the officer's own.
    #[serde(default)]
    library: Option<String>,
    #[serde(default)]
    unit: Option<String>,
    /// The officer has looked at the values of the library.
    #[serde(default)]
    confirmed: bool,
    /// The officer's values in place of the suggestions, by line.
    #[serde(default)]
    values: BTreeMap<String, Value>,
    #[serde(default)]
    leave_out: Vec<String>,
    #[serde(default)]
    rows: Vec<TypedRow>,
}

fn filled(s: Option<&String>) -> Option<String> {
    s.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// What the officer typed for one line: a text, a number, or two numbers such as "10 to 20".
fn spec_value(label: &str, compare: Option<Compare>, typed: &Value) -> Result<Option<SpecValue>, String> {
    let text = match typed {
        Value::Null => return Ok(None),
        Value::String(s) => s.trim().to_string(),
        other => other.to_string(),
    };
    if text.is_empty() {
        return Ok(None);
    }
    let one = |s: &str| number(&json!(s)).ok().flatten().and_then(|v| v.as_f64());
    match compare {
        None => Ok(Some(SpecValue::Text(text))),
        Some(Compare::Range) => {
            let (a, b) = text.split_once("to").or_else(|| text.split_once('-')).ok_or_else(|| format!("{label}: write two numbers, such as 10 to 20."))?;
            match (one(a), one(b)) {
                (Some(a), Some(b)) => Ok(Some(SpecValue::Range([a, b]))),
                _ => Err(format!("{label}: write two numbers, such as 10 to 20.")),
            }
        }
        Some(_) => one(&text).map(|x| Some(SpecValue::Figure(x))).ok_or_else(|| format!("{label}: write a number, such as 12.5.")),
    }
}

fn shown(v: Option<&SpecValue>) -> Value {
    match v {
        None | Some(SpecValue::Other(_)) => Value::Null,
        Some(SpecValue::Figure(x)) => json!(plain(*x, 4)),
        Some(SpecValue::Range([a, b])) => json!(format!("{} to {}", plain(*a, 4), plain(*b, 4))),
        Some(SpecValue::Text(s)) => json!(s),
    }
}

impl Desk {
    /// The lines that the library suggests for an item, with the officer's changes.
    fn lines(&self, entry: &LibraryItem, spec: &Specification) -> Vec<Value> {
        let used = |id: &str| !spec.leave_out.iter().any(|x| x == id);
        let mut out: Vec<Value> = entry.parameters.iter().map(|p| {
            json!({"id": p.id, "label": p.label, "suggestion": shown(p.value.as_ref()), "words": self.templates.library.suggestion(p), "value": shown(spec.values.get(&p.id)), "unit": p.unit, "compare": p.compare, "seen": p.seen, "used": used(&p.id)})
        }).collect();
        if !entry.standards.is_empty() {
            let (id, all) = (crate::items::STANDARDS, entry.standards.join("; "));
            out.push(json!({"id": id, "label": self.templates.library.texts.standards, "suggestion": all, "words": all, "value": shown(spec.values.get(id)), "unit": null, "compare": null, "seen": null, "used": used(id)}));
        }
        out
    }

    fn entry(&self, id: &str) -> Option<&LibraryItem> {
        self.templates.library.items.iter().find(|i| i.id == id)
    }

    pub(super) fn library(&self) -> Value {
        let none = Specification::default();
        let one = |i: &&LibraryItem| json!({"id": i.id, "name": i.name, "unit": i.unit, "note": i.note, "one_source": i.sources.independent == 1, "gem_category": i.gem_category, "lines": self.lines(i, &none)});
        let groups: Vec<Value> = self.templates.library.by_group().map(|(label, items)| json!({"label": label, "items": items.iter().map(one).collect::<Vec<_>>()})).collect();
        json!({"groups": groups, "units": self.templates.library.units})
    }

    pub(super) fn items(&self, value: &Value) -> Vec<Value> {
        let kept: BTreeMap<String, f64> = serde_json::from_value(value["items"].clone()).unwrap_or_default();
        let mut specs: BTreeMap<String, Specification> = serde_json::from_value(value["specifications"].clone()).unwrap_or_default();
        kept.iter().map(|(name, quantity)| {
            let spec = specs.remove(name).unwrap_or_default();
            let entry = spec.item.as_deref().and_then(|id| self.entry(id));
            json!({
                "name": name, "quantity": plain(*quantity, 4), "unit": spec.unit, "library": spec.item, "library_name": entry.map(|e| &e.name), "library_unit": entry.map(|e| &e.unit),
                "confirmed": entry.is_none_or(|e| spec.confirmed.as_ref() == Some(&e.confirm)),
                "changed": entry.is_some_and(|e| spec.confirmed.as_ref().is_some_and(|c| *c != e.confirm)),
                "one_source": entry.is_some_and(|e| e.sources.independent == 1), "note": entry.and_then(|e| e.note.as_ref()), "gem_category": entry.and_then(|e| e.gem_category.as_ref()),
                "lines": entry.map(|e| self.lines(e, &spec)).unwrap_or_default(),
                "rows": spec.rows.iter().map(|r| json!({"label": r.label, "value": shown(r.value.as_ref()), "unit": r.unit, "compare": r.compare})).collect::<Vec<_>>(),
            })
        }).collect()
    }

    pub(super) fn save_item(&mut self, form: &ItemForm) -> Result<Value, String> {
        let name = form.name.split_whitespace().collect::<Vec<_>>().join(" ");
        let quantity = number(&form.quantity)?.filter(|q| q.as_f64().is_some_and(|q| q > 0.0)).ok_or("Write how many are needed, such as 25.")?;
        let entry = match filled(form.library.as_ref()) {
            Some(id) => Some(self.entry(&id).ok_or("Choose an item from the library.")?),
            None => None,
        };
        let mut spec = Specification { item: entry.map(|e| e.id.clone()), unit: filled(form.unit.as_ref()).filter(|u| entry.is_none_or(|e| e.unit != *u)), leave_out: form.leave_out.clone(), ..Specification::default() };
        spec.confirmed = entry.filter(|_| form.confirmed).map(|e| e.confirm.clone());
        for (id, typed) in &form.values {
            let line = entry.and_then(|e| e.parameters.iter().find(|p| p.id == *id));
            let label = line.map_or(id.as_str(), |p| p.label.as_str());
            if let Some(v) = spec_value(label, line.and_then(|p| p.compare), typed)? {
                spec.values.insert(id.clone(), v);
            }
        }
        for r in &form.rows {
            let label = r.label.trim();
            let value = spec_value(label, r.compare, &r.value)?;
            if label.is_empty() && value.is_none() {
                continue;
            }
            if label.is_empty() {
                return Err("Give each line of your own a name.".into());
            }
            spec.rows.push(OwnRow { label: label.into(), value, unit: filled(r.unit.as_ref()), compare: r.compare });
        }
        self.templates.library.check(&name, quantity.as_f64().unwrap_or(0.0), &spec)?;
        let mut value = self.value()?.clone();
        let old = form.old.as_deref();
        let names: BTreeSet<String> = value["items"].as_object().into_iter().flatten().map(|(k, _)| k.clone()).collect();
        if old.is_some_and(|o| !names.contains(o)) {
            return Err("This item is no longer in the list.".into());
        }
        if let Some(there) = names.iter().find(|n| Some(n.as_str()) != old && n.to_lowercase() == name.to_lowercase()) {
            return Err(format!("There is an item '{there}' already. Give each item its own name."));
        }
        for list in ["items", "specifications", "item_warranty_months"] {
            if !value[list].is_object() {
                value[list] = json!({});
            }
        }
        if let Some(o) = old {
            let warranty = take(&mut value, "item_warranty_months", o);
            take(&mut value, "items", o);
            take(&mut value, "specifications", o);
            if let Some(w) = warranty {
                value["item_warranty_months"][&name] = w;
            }
        }
        value["items"][&name] = quantity;
        value["specifications"][&name] = json!(spec);
        self.checked(value, false)
    }

    pub(super) fn remove_item(&mut self, name: &str) -> Result<Value, String> {
        let mut value = self.value()?.clone();
        for list in ["items", "specifications", "item_warranty_months"] {
            take(&mut value, list, name);
        }
        self.checked(value, false)
    }
}

fn take(value: &mut Value, list: &str, name: &str) -> Option<Value> {
    value.get_mut(list)?.as_object_mut()?.remove(name)
}
