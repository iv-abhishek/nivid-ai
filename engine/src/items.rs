//! The item library, and what the project asks for in each of its items. The specification,
//! the BoQ, the price schedule and the compliance sheet all come from this one list.

use crate::draft::{one_line, plain};
use crate::*;
use std::collections::BTreeSet;

/// The words of the engine around the items.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ItemTexts {
    /// Above the table of an item, with `{n}`, `{item}`, `{quantity}` and `{unit}`.
    pub item: String,
    pub not_confirmed: String,
    /// Names an open point of an item.
    label: String,
    question: String,
    unit: String,
    unit_question: String,
    rows: String,
    rows_question: String,
    pub(crate) standards: String,
    pub specification_columns: [String; 3],
    pub boq_columns: [String; 4],
    /// After the same four columns come those for the bidder.
    pub price_columns: Vec<String>,
    compare: BTreeMap<Compare, String>,
    changed: String,
    one_source: String,
    gem_category: String,
    no_gem_category: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Compare {
    AtLeast,
    AtMost,
    Range,
}

/// What an item must have. Text is printed as it is.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum SpecValue {
    Figure(f64),
    Range([f64; 2]),
    Text(String),
    /// Of no use. It is kept so that the error can name the item.
    Other(serde_json::Value),
}

/// `data/items.json`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Library {
    #[serde(rename = "_about")]
    pub about: String,
    pub version: String,
    #[serde(skip_serializing)]
    pub(crate) texts: ItemTexts,
    pub groups: BTreeMap<String, String>,
    pub units: Vec<String>,
    pub items: Vec<LibraryItem>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LibraryItem {
    pub id: String,
    pub name: String,
    pub group: String,
    pub kind: ItemKind,
    /// The sector as the order on land borders names it, if it lists one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sector: Option<String>,
    pub unit: String,
    pub version: String,
    /// What the officer gives to confirm the entry. It is made from the content, so it changes with each change.
    #[serde(skip_deserializing)]
    pub confirm: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gem_category: Option<GemCategory>,
    pub sources: Sources,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub standards: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub parameters: Vec<Parameter>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    Hardware,
    Software,
}

/// The name of a category in stored GeM bids.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GemCategory {
    pub name: String,
    pub read_on: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Sources {
    pub files: u32,
    pub independent: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Parameter {
    pub id: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compare: Option<Compare>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// A suggestion. None: the officer is asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<SpecValue>,
    /// What the sources ask for, where they differ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen: Option<String>,
}

// ---------- input ----------

/// What the project says about one of its items.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Specification {
    /// The id in the library. None: an item of the officer's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<String>,
    /// The unit in which the item is counted, if it is not that of the library.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// The code of the library entry that the officer has confirmed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmed: Option<String>,
    /// By parameter: the officer's value in place of the suggestion.
    pub values: BTreeMap<String, SpecValue>,
    /// Parameters that this purchase does not need.
    pub leave_out: Vec<String>,
    /// Lines of the officer's own.
    pub rows: Vec<OwnRow>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OwnRow {
    pub label: String,
    #[serde(default)]
    pub value: Option<SpecValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compare: Option<Compare>,
}

// ---------- the list of a project ----------

/// Something that the officer still has to say about an item.
#[derive(Debug, Clone)]
pub(crate) struct OpenPoint {
    pub label: String,
    pub question: String,
}

/// An item of the project with everything that is asked of it.
#[derive(Debug, Clone)]
pub(crate) struct ItemSpec {
    pub name: String,
    pub quantity: String,
    pub unit: Result<String, OpenPoint>,
    pub rows: Vec<(String, Result<String, OpenPoint>)>,
    /// The values of the library still wait for the officer.
    pub unconfirmed: bool,
    pub notes: Vec<String>,
}

fn named(text: &str, item: &str, label: &str) -> String {
    text.replace("{label}", label).replace("{item}", item)
}

/// A bar would break the row of a table.
fn cell(at: &str, text: &str) -> Result<String, String> {
    if text.contains('|') { Err(format!("{at}: the text cannot hold the sign '|'")) } else { Ok(one_line(text)) }
}

impl LibraryItem {
    /// The id, and a number from all that a document would show of the entry (FNV-1a, the same on every machine).
    fn code(&self) -> String {
        let lines: Vec<_> = self.parameters.iter().map(|p| (&p.id, &p.label, p.compare, &p.unit, &p.value)).collect();
        let shown = serde_json::json!([self.unit, self.standards, lines]).to_string();
        let sum = shown.bytes().fold(0x811c_9dc5_u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193));
        format!("{}@{sum:08x}", self.id)
    }
}

impl Library {
    pub(crate) fn parse(json: &str) -> Result<Library, String> {
        let mut lib: Library = serde_json::from_str(json).map_err(|e| e.to_string())?;
        draft::unique("items", lib.items.iter().map(|i| &i.id))?;
        for c in [Compare::AtLeast, Compare::AtMost, Compare::Range] {
            if !lib.texts.compare.get(&c).is_some_and(|t| t.contains("{value}")) {
                return Err(format!("texts: 'compare' has no words for {c:?}"));
            }
        }
        if !lib.texts.price_columns.starts_with(&lib.texts.boq_columns) {
            return Err("texts: the price schedule starts with the columns of the BoQ".into());
        }
        for i in &lib.items {
            let at = &i.id;
            if !lib.groups.contains_key(&i.group) {
                return Err(format!("{at}: unknown group '{}'", i.group));
            }
            lib.known_unit(at, Some(&i.unit))?;
            if i.parameters.is_empty() {
                return Err(format!("{at}: no parameter"));
            }
            draft::unique(at, i.parameters.iter().map(|p| &p.id))?;
            draft::unique(at, i.parameters.iter().map(|p| &p.label))?;
            for p in &i.parameters {
                lib.words(at, &p.label, p.value.as_ref(), p.compare, p.unit.as_deref())?;
            }
        }
        for i in &mut lib.items {
            i.confirm = i.code();
        }
        Ok(lib)
    }

    fn known_unit(&self, at: &str, unit: Option<&str>) -> Result<(), String> {
        match unit.filter(|u| !self.units.iter().any(|k| k == u)) {
            Some(u) => Err(format!("{at}: unknown unit '{u}'. Use one of: {}", self.units.join(", "))),
            None => Ok(()),
        }
    }

    /// The requirement as it is printed. None: there is no value.
    fn words(&self, at: &str, label: &str, value: Option<&SpecValue>, compare: Option<Compare>, unit: Option<&str>) -> Result<Option<String>, String> {
        let at = format!("{at}, '{label}'");
        self.known_unit(&at, unit)?;
        if label.trim().is_empty() || label.contains(['|', '[', ']']) {
            return Err(format!("{at}: a label cannot be empty or hold one of the signs | [ ]"));
        }
        let figure = match (value, compare) {
            (None, _) => return Ok(None),
            (Some(SpecValue::Other(v)), _) => return Err(format!("{at}: '{v}' is not a value. Give a text, a figure or two figures")),
            (Some(SpecValue::Text(t)), Some(_)) if t.trim().parse::<f64>().is_ok() => return Err(format!("{at}: give the figure {} without quotation marks, so that its limit and unit are printed", t.trim())),
            (Some(SpecValue::Text(t)), _) => return Ok(Some(cell(&at, t)?).filter(|t| !t.is_empty())),
            (Some(SpecValue::Figure(x)), Some(Compare::AtLeast | Compare::AtMost)) if *x > 0.0 && plain(*x, 4) != "0" => plain(*x, 4),
            (Some(SpecValue::Range([from, to])), Some(Compare::Range)) if from < to && [from, to].iter().all(|x| **x == 0.0 || plain(x.abs(), 4) != "0") => format!("{} to {}", plain(*from, 4), plain(*to, 4)),
            _ => return Err(format!("{at}: a figure needs 'compare' (at_least or at_most) and is more than zero; a range needs 'compare': 'range' and two figures, the lower one first")),
        };
        let gap = if unit == Some("%") { "" } else { " " };
        let figure = unit.map_or(figure.clone(), |u| format!("{figure}{gap}{u}"));
        Ok(compare.map(|c| self.texts.compare[&c].replace("{value}", &figure)))
    }

    /// Every item of the project, in the order of the project's own list. Empty: the project
    /// gives no specification at all, as in files from before there was a library.
    pub(crate) fn list(&self, p: &Project) -> Result<Vec<ItemSpec>, String> {
        if p.specifications.is_empty() {
            return Ok(Vec::new());
        }
        if let Some(name) = p.specifications.keys().find(|n| !p.items.contains_key(*n)) {
            return Err(format!("The specification of '{name}' has no item with this name in the list of items"));
        }
        // Names that look the same would give lines that the bidder cannot tell apart.
        let mut names: BTreeMap<String, &String> = BTreeMap::new();
        for name in p.items.keys() {
            if let Some(other) = names.insert(one_line(name).to_lowercase(), name) {
                return Err(format!("The items '{other}' and '{name}' have the same name. Give each its own name"));
            }
        }
        let none = Specification::default();
        p.items.iter().map(|(name, quantity)| self.item(name, *quantity, p.specifications.get(name).unwrap_or(&none))).collect()
    }

    fn item(&self, name: &str, quantity: f64, spec: &Specification) -> Result<ItemSpec, String> {
        let t = &self.texts;
        if name.trim().is_empty() || name.contains(['|', '[', ']']) {
            return Err(format!("The item '{name}': a name cannot be empty or hold one of the signs | [ ]"));
        }
        let entry = match &spec.item {
            Some(id) => Some(self.items.iter().find(|i| i.id == *id).ok_or_else(|| format!("'{name}': unknown item '{id}'. The command 'items' lists the library."))?),
            None => None,
        };
        let known = |id: &&String| entry.is_some_and(|e| e.parameters.iter().any(|p| p.id == **id) || (id.as_str() == STANDARDS && !e.standards.is_empty()));
        if let Some(id) = spec.values.keys().chain(&spec.leave_out).find(|id| !known(id)) {
            return Err(format!("'{name}': unknown parameter '{id}'. Add a line of your own under 'rows'."));
        }
        self.known_unit(name, spec.unit.as_deref())?;
        let open = |label: &str, question: &str| OpenPoint { label: named(&t.label, &one_line(name), label), question: named(question, &one_line(name), label) };
        let mut rows: Vec<(String, Result<String, OpenPoint>)> = Vec::new();
        let mut add = |label: &str, value: Option<&SpecValue>, compare, unit| -> Result<(), String> {
            let label = one_line(label);
            let words = self.words(name, &label, value, compare, unit)?;
            if rows.iter().any(|(l, _)| l.eq_ignore_ascii_case(&label)) {
                return Err(format!("'{name}': the line '{label}' is there twice"));
            }
            let words = words.ok_or_else(|| open(&label, &t.question));
            rows.push((label, words));
            Ok(())
        };
        let wanted = |id: &str| !spec.leave_out.iter().any(|x| x == id);
        if let Some(e) = entry {
            for p in e.parameters.iter().filter(|p| wanted(&p.id)) {
                add(&p.label, spec.values.get(&p.id).or(p.value.as_ref()), p.compare, p.unit.as_deref())?;
            }
            if !e.standards.is_empty() && wanted(STANDARDS) {
                let own = SpecValue::Text(e.standards.join("; "));
                add(&t.standards, Some(spec.values.get(STANDARDS).unwrap_or(&own)), None, None)?;
            }
        }
        for r in &spec.rows {
            add(&r.label, r.value.as_ref(), r.compare, r.unit.as_deref())?;
        }
        if rows.is_empty() {
            rows.push((String::new(), Err(open(&t.rows, &t.rows_question))));
        }
        let unit = spec.unit.clone().or_else(|| entry.map(|e| e.unit.clone())).ok_or_else(|| open(&t.unit, &t.unit_question));
        let mut notes = Vec::new();
        let unconfirmed = entry.is_some_and(|e| spec.confirmed.as_ref() != Some(&e.confirm));
        if unconfirmed && spec.confirmed.is_some() {
            notes.push(named(&t.changed, name, ""));
        }
        if unconfirmed && entry.is_some_and(|e| e.sources.independent == 1) {
            notes.push(named(&t.one_source, name, ""));
        }
        Ok(ItemSpec { name: one_line(name), quantity: plain(quantity, 4), unit, rows, unconfirmed, notes })
    }

    /// Refuses an item that could not stand in the document.
    pub(crate) fn check(&self, name: &str, quantity: f64, spec: &Specification) -> Result<(), String> {
        self.item(name, quantity, spec).map(|_| ())
    }

    /// What is known about the GeM category of each item. It is for the officer, not for the document.
    pub(crate) fn categories(&self, p: &Project) -> Vec<String> {
        let one = |(name, spec): (&String, &Specification)| {
            let entry = self.items.iter().find(|i| Some(&i.id) == spec.item.as_ref());
            match entry.and_then(|e| e.gem_category.as_ref()) {
                Some(c) => named(&self.texts.gem_category, name, "").replace("{category}", &c.name).replace("{date}", &c.read_on),
                None => named(&self.texts.no_gem_category, name, ""),
            }
        };
        p.specifications.iter().map(one).collect()
    }

    /// Item of the project and its sector, where the library knows one.
    pub(crate) fn sectors(&self, p: &Project) -> Vec<(String, String)> {
        let sector = |s: &Specification| self.items.iter().find(|i| Some(&i.id) == s.item.as_ref())?.sector.clone();
        p.specifications.iter().filter_map(|(name, s)| Some((name.clone(), sector(s)?))).collect()
    }

    /// The groups in their order, each with its items.
    pub fn by_group(&self) -> impl Iterator<Item = (&str, Vec<&LibraryItem>)> {
        let mut seen = BTreeSet::new();
        self.items.iter().filter(move |i| seen.insert(&i.group)).map(|i| (self.groups[&i.group].as_str(), self.items.iter().filter(|x| x.group == i.group).collect()))
    }

    /// The suggestion as the document would print it.
    pub fn suggestion(&self, p: &Parameter) -> Option<String> {
        self.words("", &p.label, p.value.as_ref(), p.compare, p.unit.as_deref()).ok().flatten()
    }
}

/// The parameter that holds the standards of a library entry.
pub(crate) const STANDARDS: &str = "standards";

/// A table as Markdown, from its cells.
pub(crate) fn table(columns: &[String], rows: impl IntoIterator<Item = Vec<String>>) -> String {
    let mut lines = vec![format!("| {} |", columns.join(" | ")), format!("|{}", " --- |".repeat(columns.len()))];
    lines.extend(rows.into_iter().map(|r| {
        let empty = "  |".repeat(columns.len() - r.len());
        format!("| {} |{empty}", r.join(" | "))
    }));
    lines.join("\n")
}
