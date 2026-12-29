//! Where the values of a draft come from, so that the officer is asked as little as possible:
//! the places of the project, the usual answers of the department, and what must be known to begin.

use crate::draft::{From, SlotUnit, entered, one_line, plain};
use crate::legal_place::same_place;
use crate::*;
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// A place of delivery, with the quantity of each item that goes there.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub name: String,
    #[serde(default)]
    pub quantities: BTreeMap<String, f64>,
}

/// Who can answer an open question. The first ones are asked first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Ask {
    /// A field of the project. Other parts of the draft rest on it.
    First,
    ThisBid,
    /// The answer can be saved in the profile, for later bids.
    Usual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// Entered for this bid.
    Field,
    /// Read by the engine from other fields.
    WorkedOut,
    Profile,
    Rule,
    Formula,
    Library,
}

/// A value that the draft shows, and where it comes from.
#[derive(Debug, Clone, Serialize)]
pub struct FilledValue {
    pub slot: String,
    pub label: String,
    pub value: String,
    pub origin: Origin,
    /// The rule row, the formula, or what a figure rests on.
    pub detail: Option<String>,
    /// False: nobody has checked the row against its source yet.
    pub verified: bool,
}

/// Something that must be known before a draft can begin.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StartQuestion {
    /// Its place in the project file, such as "terms.channel".
    pub field: String,
    pub question: String,
    #[serde(default)]
    pub choices: Vec<String>,
    #[serde(default, skip_serializing)]
    pub(crate) choices_from: Option<ChoicesFrom>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ChoicesFrom {
    Types,
    RuleSets,
}

/// A project file as far as it goes.
#[derive(Debug)]
pub struct Reading {
    /// None: the questions come first.
    pub project: Option<Project>,
    pub questions: Vec<StartQuestion>,
}

/// Reads a project file that may still have gaps. The profile gives the rule set if the file does not.
pub fn read_project(data: &Data, t: &Templates, file: &Value, profile: Option<&Profile>) -> Result<Reading, String> {
    let mut file = file.clone();
    if !file.is_object() {
        return Err("This is not a project file. A project file holds the fields of one bid".into());
    }
    if file["terms"].is_null() {
        file["terms"] = json!({});
    }
    let empty = |v: Option<&Value>| v.is_none_or(|v| v.is_null() || v.as_str().is_some_and(|s| s.trim().is_empty()));
    let pointer = |field: &str| format!("/{}", field.replace('.', "/"));
    if let Some(who) = profile
        && empty(file.pointer("/terms/rule_set"))
        && let Some(terms) = file["terms"].as_object_mut()
    {
        terms.insert("rule_set".into(), json!(who.rule_set));
    }
    // With one item, its quantity is the quantity of the bid.
    let only = file["items"].as_object().filter(|i| i.len() == 1).and_then(|i| i.values().next().cloned());
    if let Some(quantity) = only.filter(|_| empty(file.pointer("/quantity"))) {
        file["quantity"] = quantity;
    }
    let mut questions: Vec<StartQuestion> = t.start.iter().filter(|q| empty(file.pointer(&pointer(&q.field)))).cloned().collect();
    for q in &mut questions {
        match q.choices_from {
            Some(ChoicesFrom::Types) => q.choices = data.types.iter().map(|x| x.id.clone()).collect(),
            Some(ChoicesFrom::RuleSets) => q.choices = data.terms.rule_sets.iter().map(|x| x.id.clone()).collect(),
            None => {}
        }
    }
    let project = if questions.is_empty() { Some(serde_json::from_value(file).map_err(|e| e.to_string())?) } else { None };
    Ok(Reading { project, questions })
}

// ---------- places ----------

pub(crate) fn check_places(p: &Project) -> Result<(), String> {
    let mut names = BTreeSet::new();
    for (n, place) in p.places.iter().enumerate() {
        let at = format!("Place {}", n + 1);
        let name = one_line(&place.name);
        if name.is_empty() || name.contains(['|', '[', ']']) {
            return Err(format!("{at}: a name cannot be empty or hold one of the signs | [ ]"));
        }
        if !names.insert(name.to_lowercase()) {
            return Err(format!("{at}: '{name}' is there twice"));
        }
        if let Some(item) = place.quantities.keys().find(|i| !p.items.contains_key(*i)) {
            return Err(format!("{at}: '{item}' is not in the list of items"));
        }
        if let Some((item, _)) = place.quantities.iter().find(|(_, q)| !q.is_finite() || **q < 0.0) {
            return Err(format!("{at}: the quantity of '{item}' cannot be below zero"));
        }
    }
    Ok(())
}

/// Items whose quantities at the places do not add up to the quantity of the project: name, sum, wanted.
pub(crate) fn differences(p: &Project) -> Vec<(String, f64, f64)> {
    let sum = |item: &String| p.places.iter().filter_map(|x| x.quantities.get(item)).sum::<f64>();
    p.items.iter().map(|(i, q)| (i.clone(), sum(i), *q)).filter(|(_, a, b)| (a - b).abs() > 1e-6).collect()
}

/// A row for each place and item. Empty: the quantities are not complete.
pub(crate) fn place_rows(p: &Project) -> Vec<Vec<String>> {
    if p.items.is_empty() || !differences(p).is_empty() {
        return Vec::new();
    }
    let row = |place: &Place, (item, q): (&String, &f64)| vec![one_line(&place.name), one_line(item), plain(*q, 4)];
    p.places.iter().flat_map(|x| x.quantities.iter().filter(|(_, q)| **q > 0.0).map(move |q| row(x, q))).collect()
}

/// Reads places from a table saved as CSV: the place in the first column, then a column for each item.
pub fn places_from_csv(text: &str) -> Result<Vec<Place>, String> {
    // Old files end a line with a carriage return only.
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n").replace('\r', "\n");
    let rows = csv(&text)?;
    let mut rows = rows.into_iter().filter(|(_, r)| r.iter().any(|c| !c.trim().is_empty()));
    let (_, head) = rows.next().ok_or("The file of places is empty")?;
    if head.len() == 1 && head[0].contains([';', '\t']) {
        return Err("The file of places has no commas between its columns. In your spreadsheet, save the table as CSV with commas".into());
    }
    let items: Vec<String> = head.iter().skip(1).map(|c| c.trim().to_string()).collect();
    if let Some(i) = items.iter().enumerate().find(|(n, i)| i.is_empty() || items[..*n].contains(i)).map(|(_, i)| i) {
        return Err(if i.is_empty() { "The file of places has a column without an item name".into() } else { format!("The file of places has the item '{i}' twice") });
    }
    let mut rows = rows.peekable();
    if rows.peek().is_none() {
        return Err("The file of places has a first line, but no place below it".into());
    }
    rows.map(|(line, cells)| {
        if cells.len() > head.len() {
            return Err(format!("The file of places, line {line}: more columns than the first line"));
        }
        let mut quantities = BTreeMap::new();
        for (item, cell) in items.iter().zip(cells.iter().skip(1)).filter(|(_, c)| !c.trim().is_empty()) {
            let q = cell.trim().parse().ok().filter(|q: &f64| q.is_finite()).ok_or_else(|| format!("The file of places, line {line}: the quantity of '{item}' is not a number"))?;
            quantities.insert(item.clone(), q);
        }
        Ok(Place { name: cells[0].trim().to_string(), quantities })
    })
    .collect()
}

/// The rows of a CSV text, each with the number of its first line.
fn csv(text: &str) -> Result<Vec<(usize, Vec<String>)>, String> {
    let (mut rows, mut row, mut cell) = (Vec::new(), Vec::new(), String::new());
    let (mut line, mut start, mut quoted, mut was_quoted) = (1, 1, false, false);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        line += usize::from(c == '\n');
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                cell.push('"');
            }
            '"' if quoted => quoted = false,
            _ if quoted => cell.push(c),
            '"' if cell.is_empty() && !was_quoted => (quoted, was_quoted) = (true, true),
            ',' => {
                row.push(std::mem::take(&mut cell));
                was_quoted = false;
            }
            '\n' => {
                row.push(std::mem::take(&mut cell));
                rows.push((start, std::mem::take(&mut row)));
                (start, was_quoted) = (line, false);
            }
            _ => cell.push(c),
        }
    }
    if quoted {
        return Err(format!("The file of places, line {start}: a quotation mark is not closed"));
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push((start, row));
    }
    Ok(rows)
}

// ---------- usual answers ----------

/// The project with what the profile usually answers.
pub(crate) struct Filled {
    pub project: Project,
    /// Blanks that the profile has filled.
    pub from_profile: BTreeSet<String>,
    pub notes: Vec<String>,
}

impl Profile {
    /// What is wrong with the usual answers. The answers themselves are not quoted.
    pub fn usual_errors(&self, t: &Templates) -> Vec<String> {
        let check = |(n, (id, value)): (usize, (&String, &Value))| {
            let Some(slot) = t.slots.iter().find(|s| s.id == *id) else { return Some(format!("Usual answer {}: it is not for a known blank", n + 1)) };
            if !slot.usual {
                return Some(format!("'{id}' belongs to one bid, so it cannot be a usual answer"));
            }
            put(&mut blank_project(), slot, value).err()
        };
        self.usual_answers.iter().enumerate().filter_map(check).collect()
    }

    /// Takes over the answer that the project gives for one blank. True: it replaces another one.
    pub fn remember(&mut self, t: &Templates, p: &Project, id: &str) -> Result<bool, String> {
        let slot = t.slots.iter().find(|s| s.id == id).ok_or_else(|| format!("Unknown blank '{id}'"))?;
        if !slot.usual {
            return Err(format!("'{id}' belongs to one bid, so it cannot be a usual answer"));
        }
        let value = given(p, slot).ok_or_else(|| format!("The project has no answer for '{id}'"))?;
        put(&mut blank_project(), slot, &value)?;
        // On GeM, this usual answer is the main place of business. Other courts must not turn into it.
        if slot.from == From::MainPlace
            && let Some(c) = p.terms.as_ref().filter(|c| c.channel != Channel::Gem)
            && !same_place(&c.main_place, &value.as_str().map(String::from))
        {
            return Err(format!("'{id}' is also the main place of business of a bid on GeM, and the project does not say that they are the same. Give the project its main place of business, or leave this answer with the project"));
        }
        Ok(self.usual_answers.insert(id.into(), value).is_some())
    }
}

fn blank_project() -> Project {
    Project { terms: Some(Choices::new("", Channel::OutsideGem, Method::Bid, "")), ..Project::default() }
}

/// The answer that the project itself gives.
fn given(p: &Project, slot: &Slot) -> Option<Value> {
    let c = p.terms.as_ref();
    let found = match &slot.from {
        From::Contract(id) => c?.contract.get(id).map(|x| json!(x)),
        From::PaymentDays => c?.payment_days.map(|x| json!(x)),
        From::BidValidity => c?.bid_validity_days.map(|x| json!(x)),
        From::Milestones => Some(json!(c?.milestones)),
        // Outside GeM, the department can choose the courts.
        From::MainPlace if c?.channel == Channel::Gem => c?.main_place.as_ref().map(|x| json!(x)),
        From::FollowsLocalPolicy => local::follows(c?).map(|x| json!(x.to_string())),
        _ => p.document.as_ref()?.values.get(&slot.id).cloned(),
    };
    found.filter(|v| !is_empty(v))
}

fn is_empty(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::String(s) => s.trim().is_empty(),
        Value::Array(a) => a.iter().all(is_empty),
        Value::Object(o) => o.values().all(is_empty),
        _ => false,
    }
}

/// What a draft has filled in: all that the project has and its file does not. Null: nothing.
pub fn filled_in(file: &Value, project: &Project) -> Value {
    fn more(file: &Value, all: &Value) -> Value {
        match (file, all) {
            (Value::Object(f), Value::Object(a)) => {
                let new: serde_json::Map<_, _> = a.iter().map(|(k, v)| (k.clone(), more(f.get(k).unwrap_or(&Value::Null), v))).filter(|(_, v)| !is_empty(v)).collect();
                if new.is_empty() { Value::Null } else { new.into() }
            }
            _ if is_empty(file) => all.clone(),
            _ => Value::Null,
        }
    }
    more(file, &json!(project))
}

/// Fills the gaps of a project with what a draft took from the profile. A later check of
/// that draft then sees what the draft saw.
pub(crate) fn complete(p: &Project, usual: &Value) -> Result<Project, String> {
    fn gaps(into: &mut Value, from: &Value) {
        let Some(from) = from.as_object() else { return };
        for (k, v) in from {
            match into.get_mut(k) {
                Some(there) if there.is_object() && v.is_object() => gaps(there, v),
                Some(there) if !is_empty(there) => {}
                _ => into[k] = v.clone(),
            }
        }
    }
    let mut all = json!(p);
    // Without terms, there is nothing that the answers on terms could complete.
    let mut usual = usual.clone();
    if p.terms.is_none() && let Some(u) = usual.as_object_mut() {
        u.remove("terms");
    }
    gaps(&mut all, &usual);
    serde_json::from_value(all).map_err(|e| e.to_string())
}

/// The project with the usual answers of the profile.
pub fn with_usual(t: &Templates, p: &Project, profile: &Profile) -> Result<Project, String> {
    Ok(fill(t, p, Some(profile))?.project)
}

/// Enters an answer where the project keeps it.
fn put(p: &mut Project, slot: &Slot, value: &Value) -> Result<(), String> {
    let wrong = |need: &str| format!("The answer for '{}' must be {need}", slot.id);
    let days = || value.as_u64().and_then(|x| u32::try_from(x).ok()).filter(|x| *x > 0).ok_or_else(|| wrong("a whole number above zero"));
    let share = |v: &Value| v.as_f64().filter(|x| (0.0..=100.0).contains(x));
    let outside = p.terms.as_ref().is_some_and(|c| c.channel != Channel::Gem);
    if slot.from.asked() || slot.from == From::MainPlace && outside {
        let one = BTreeMap::from([(slot.id.clone(), value.clone())]);
        entered(slot, &one)?;
        p.document.get_or_insert_default().values.extend(one);
        return Ok(());
    }
    let Some(c) = &mut p.terms else { return Ok(()) };
    match &slot.from {
        From::Contract(id) => {
            let most = if slot.unit == Some(SlotUnit::Percent) && !slot.above_whole { 100.0 } else { f64::MAX };
            let x = value.as_f64().filter(|x| *x > 0.0 && *x <= most).ok_or_else(|| wrong("a number above zero that a document can carry"))?;
            c.contract.insert(id.clone(), x);
        }
        From::PaymentDays => c.payment_days = Some(days()?),
        From::BidValidity => c.bid_validity_days = Some(days()?),
        From::Milestones => c.milestones = value.as_array().and_then(|a| a.iter().map(share).collect()).ok_or_else(|| wrong("a list of percentages"))?,
        From::MainPlace => c.main_place = Some(value.as_str().filter(|s| !s.trim().is_empty()).ok_or_else(|| wrong("text"))?.into()),
        From::FollowsLocalPolicy => {
            let yes = value.as_bool().or_else(|| value.as_str()?.parse().ok()).ok_or_else(|| wrong("true or false"))?;
            c.local_content.get_or_insert_default().follows = Some(yes);
        }
        _ => return Err(format!("'{}' has a field of its own, so it cannot be a usual answer", slot.id)),
    }
    Ok(())
}

/// Whether a usual answer can be kept for a blank from this source.
pub(crate) fn can_be_usual(from: &From) -> bool {
    from.asked() || matches!(from, From::Contract(_) | From::PaymentDays | From::BidValidity | From::Milestones | From::MainPlace | From::FollowsLocalPolicy)
}

static YEAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(?:19|20)\d\d\b").expect("valid pattern"));

/// Fills in the usual answers where the project gives none. The checks then see them as if they were typed.
pub(crate) fn fill(t: &Templates, p: &Project, profile: Option<&Profile>) -> Result<Filled, String> {
    let mut out = Filled { project: p.clone(), from_profile: BTreeSet::new(), notes: Vec::new() };
    if p.om_months == Some(0) {
        out.project.om_after_warranty = None;
        if let Some(m) = &mut out.project.modules {
            let before = m.len();
            m.retain(|m| m != "om");
            if m.len() < before {
                out.notes.push("The months of operation and maintenance are zero, so the module 'om' is not used.".into());
            }
        }
    }
    let Some(who) = profile else { return Ok(out) };
    let errors = who.usual_errors(t);
    if !errors.is_empty() {
        return Err(errors.iter().map(|e| format!("In the profile: {e}")).collect::<Vec<_>>().join("\n"));
    }
    for (id, value) in &who.usual_answers {
        let slot = t.slot(id);
        if given(p, slot).is_some() || !t.shows(slot, p) {
            continue;
        }
        // The rows of the profile may stand in another order than those of the project.
        if let Some(other) = t.beside(id).find(|s| given(p, s).is_some()) {
            out.notes.push(format!("{}: the usual answer is not used, because the project gives '{}' for the same table. Give both in the project, in the same order.", slot.label, other.label));
            continue;
        }
        put(&mut out.project, slot, value)?;
        out.from_profile.insert(id.clone());
        let words = value.to_string();
        if let Some(year) = YEAR.find(&words).filter(|_| slot.unit.is_none()) {
            out.notes.push(format!("{}: the usual answer names the year {}. Check that it still holds.", slot.label, year.as_str()));
        }
    }
    Ok(out)
}
