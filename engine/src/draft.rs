//! Templates by tier: from a project, its tier, type and modules to a structured draft.
//!
//! The engine writes no text of its own. Sections, blanks and clauses come from
//! `data/templates/` and `data/clauses.json`. A value that is not known is shown as
//! missing and listed, never guessed.

use crate::*;
use std::collections::BTreeSet;

// ---------- data files ----------

/// The sections, blanks and clauses of the templates. Loaded next to `Data`.
#[derive(Debug, Clone)]
pub struct Templates {
    sections: SectionFile,
    pub slots: Vec<Slot>,
    pub clauses: Vec<Clause>,
}

#[derive(Debug, Clone, Deserialize)]
struct SectionFile {
    types: Vec<String>,
    no_template: String,
    words_per_page: u32,
    texts: Texts,
    /// A tier with its own short list of sections, in order.
    fixed_order: BTreeMap<String, Vec<String>>,
    parts: Vec<PartEntry>,
}

/// The engine's own lines. `{labels}` is filled in.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Texts {
    pointer: String,
    not_confirmed: String,
    not_verified: String,
    not_written: String,
    missing: String,
    not_due: String,
    see: String,
}

fn fill(text: &str, labels: &str) -> String {
    text.replace("{labels}", labels)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Numbering {
    #[default]
    Plain,
    Schedule,
    Annexure,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct PartEntry {
    id: String,
    title: String,
    #[serde(default)]
    number: Numbering,
    sections: Vec<SectionEntry>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Layout {
    Title,
    Contents,
    /// The values are the whole text.
    Fields,
    Clauses,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct SectionEntry {
    id: String,
    title: String,
    layout: Layout,
    tiers: Vec<String>,
    types: Vec<String>,
    /// Empty: needs no module.
    #[serde(default)]
    modules: Vec<String>,
    #[serde(default)]
    all_modules: bool,
    #[serde(default)]
    channel: Option<Channel>,
    /// Shown as "label: value".
    #[serde(default)]
    slots: Vec<String>,
    #[serde(default)]
    clauses: Vec<String>,
    #[serde(default)]
    gem_adds: Vec<String>,
    /// Forms and schedules this section names.
    #[serde(default)]
    refers: Vec<String>,
    rules: Vec<String>,
    /// Something for the user to check. It is not printed in the document.
    #[serde(default)]
    note: Option<String>,
    #[serde(default)]
    from_spec: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slot {
    pub id: String,
    pub label: String,
    /// With a unit, the answer is a number.
    #[serde(default)]
    pub unit: Option<SlotUnit>,
    source: String,
    pub question: String,
    /// Left out without a mark if it has no value.
    #[serde(default)]
    pub optional: bool,
    /// The only answers, with the words to print.
    #[serde(default)]
    pub choices: BTreeMap<String, String>,
    #[serde(skip)]
    from: From,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SlotUnit {
    Number,
    Days,
    Months,
    Years,
    Percent,
}

/// Where the value of a blank comes from.
#[derive(Debug, Clone, PartialEq, Default)]
enum From {
    #[default]
    User,
    Department,
    Title,
    Value,
    Items,
    Warranty,
    Delivery,
    BidValidity,
    PaymentDays,
    Milestones,
    EmdPct,
    EmdAmount,
    PbgPct,
    Ra,
    RaRule,
    MainPlace,
    Contract(String),
    Formula(String),
}

impl From {
    fn parse(data: &Data, s: &str) -> Result<From, String> {
        Ok(match s {
            "user" => From::User,
            "department" => From::Department,
            "title" => From::Title,
            "value" => From::Value,
            "items" => From::Items,
            "warranty" => From::Warranty,
            "delivery" => From::Delivery,
            "bid_validity" => From::BidValidity,
            "payment_days" => From::PaymentDays,
            "milestones" => From::Milestones,
            "emd_pct" => From::EmdPct,
            "emd_amount" => From::EmdAmount,
            "pbg_pct" => From::PbgPct,
            "ra" => From::Ra,
            "ra_rule" => From::RaRule,
            "main_place" => From::MainPlace,
            _ => match s.split_once(':') {
                Some(("formula", id)) if data.formula(id).is_some() => From::Formula(id.into()),
                Some(("contract", id)) if contract::figure_label(data, id).is_some() => From::Contract(id.into()),
                _ => return Err(format!("unknown source '{s}'")),
            },
        })
    }

    /// Whether the answer is given in the project's document values.
    fn asked(&self) -> bool {
        matches!(self, From::User | From::Title)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum When {
    EmdDue,
    EmdNotDue,
    PbgDue,
    PbgNotDue,
    RaYes,
    RaNo,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clause {
    pub id: String,
    pub title: String,
    /// The entry in the research file it was written from, if any.
    pub candidate: Option<String>,
    pub basis: String,
    pub version: String,
    types: Vec<String>,
    pub text: Vec<String>,
    #[serde(default)]
    when: Option<When>,
    /// On GeM, one line points to the GeM terms on these points instead of the text.
    #[serde(default)]
    gem_points: Vec<String>,
    #[serde(default)]
    gem_fields: Vec<String>,
    /// Set to true only by the owner.
    pub verified: bool,
    pub reference: Option<String>,
}

#[derive(Deserialize)]
struct SlotFile {
    slots: Vec<Slot>,
}

#[derive(Deserialize)]
struct ClauseFile {
    clauses: Vec<Clause>,
}

/// `{slot}`, `{section:id}` and `{form:id}` in a clause.
static BLANK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{(?:(section|form):)?([^{}]*)\}").expect("valid pattern"));

fn unique<'a>(what: &str, ids: impl Iterator<Item = &'a String>) -> Result<BTreeSet<&'a str>, String> {
    let mut seen = BTreeSet::new();
    for id in ids {
        if !seen.insert(id.as_str()) {
            return Err(format!("{what}: '{id}' is there twice"));
        }
    }
    Ok(seen)
}

impl Templates {
    pub fn load(data: &Data, dir: &Path) -> Result<Templates, String> {
        let read = |name: &str| fs::read_to_string(dir.join(name)).map_err(|e| format!("{name}: {e}"));
        let bad = |name: &str, e: serde_json::Error| format!("{name}: {e}");
        let sections: SectionFile = serde_json::from_str(&read("templates/sections.json")?).map_err(|e| bad("sections.json", e))?;
        let mut slots = serde_json::from_str::<SlotFile>(&read("templates/slots.json")?).map_err(|e| bad("slots.json", e))?.slots;
        for s in &mut slots {
            s.from = From::parse(data, &s.source).map_err(|e| format!("slots.json {}: {e}", s.id))?;
        }
        let clauses = serde_json::from_str::<ClauseFile>(&read("clauses.json")?).map_err(|e| bad("clauses.json", e))?.clauses;
        let out = Templates { sections, slots, clauses };
        out.check(data)?;
        Ok(out)
    }

    fn entries(&self) -> impl Iterator<Item = &SectionEntry> {
        self.sections.parts.iter().flat_map(|p| &p.sections)
    }

    /// Every id that one file uses must exist in the file that defines it.
    fn check(&self, data: &Data) -> Result<(), String> {
        unique("sections.json parts", self.sections.parts.iter().map(|p| &p.id))?;
        let sections = unique("sections.json", self.entries().map(|s| &s.id))?;
        let slots = unique("slots.json", self.slots.iter().map(|s| &s.id))?;
        let clauses = unique("clauses.json", self.clauses.iter().map(|c| &c.id))?;
        let types: BTreeSet<&str> = data.types.iter().map(|t| t.id.as_str()).collect();
        let tiers: BTreeSet<&str> = data.tiers.iter().map(|t| t.id.as_str()).collect();
        let modules: BTreeSet<&str> = data.module_ids.iter().map(String::as_str).collect();
        let points: BTreeSet<&str> = data.terms.contract_points.iter().map(|p| p.id.as_str()).collect();
        let rules: BTreeSet<&str> = data.rules.iter().map(|r| r.id.as_str()).chain(data.terms.rows.iter().map(|r| r.id.as_str())).collect();
        // Forms and schedules: what another section can bring in or name.
        let annexed: BTreeSet<&str> = self.parts_numbered(Numbering::Annexure).chain(self.parts_numbered(Numbering::Schedule)).map(|s| s.id.as_str()).collect();
        let known = |at: &str, what: &str, ids: &[String], set: &BTreeSet<&str>| match ids.iter().find(|i| !set.contains(i.as_str())) {
            Some(i) => Err(format!("{at}: unknown {what} '{i}'")),
            None => Ok(()),
        };
        known("sections.json", "type", &self.sections.types, &types)?;
        for (tier, ids) in &self.sections.fixed_order {
            known("sections.json fixed_order", "tier", std::slice::from_ref(tier), &tiers)?;
            known("sections.json fixed_order", "section", ids, &sections)?;
        }
        for s in self.entries() {
            let at = format!("sections.json {}", s.id);
            known(&at, "tier", &s.tiers, &tiers)?;
            known(&at, "type", &s.types, &types)?;
            known(&at, "module", &s.modules, &modules)?;
            known(&at, "slot", &s.slots, &slots)?;
            known(&at, "clause", &s.clauses, &clauses)?;
            known(&at, "contract point", &s.gem_adds, &points)?;
            known(&at, "form or schedule", &s.refers, &annexed)?;
            known(&at, "rule", &s.rules, &rules)?;
        }
        for form in self.parts_numbered(Numbering::Annexure) {
            if !self.entries().any(|s| s.refers.contains(&form.id)) {
                return Err(format!("sections.json {}: no section refers to this form", form.id));
            }
        }
        for c in &self.clauses {
            let at = format!("clauses.json {}", c.id);
            known(&at, "type", &c.types, &types)?;
            known(&at, "contract point", &c.gem_points, &points)?;
            known(&at, "slot", &c.gem_fields, &slots)?;
            if c.text.is_empty() {
                return Err(format!("{at}: no text"));
            }
            for m in c.text.iter().flat_map(|t| BLANK.captures_iter(t)) {
                let id = m[2].to_string();
                match m.get(1).map(|k| k.as_str()) {
                    None => known(&at, "slot", &[id], &slots)?,
                    Some("section") => known(&at, "section", &[id], &sections)?,
                    // The form is only in the document if the section brings it in.
                    _ => {
                        let users = || self.entries().filter(|s| s.clauses.contains(&c.id));
                        if !annexed.contains(id.as_str()) || users().any(|s| !s.refers.contains(&id)) {
                            return Err(format!("{at}: '{id}' is not a form its section refers to"));
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn parts_numbered(&self, n: Numbering) -> impl Iterator<Item = &SectionEntry> {
        self.sections.parts.iter().filter(move |p| p.number == n).flat_map(|p| &p.sections)
    }

    fn slot(&self, id: &str) -> &Slot {
        self.slots.iter().find(|s| s.id == id).expect("checked when the data was loaded")
    }

    fn clause(&self, id: &str) -> &Clause {
        self.clauses.iter().find(|c| c.id == id).expect("checked when the data was loaded")
    }
}

// ---------- input ----------

/// What the user enters for the document itself.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct DocumentChoices {
    /// Procurement type, by id in `procurement_types.json`.
    #[serde(rename = "type")]
    pub kind: Option<String>,
    /// Answers for the blanks that no other field of the project gives.
    pub values: BTreeMap<String, serde_json::Value>,
    /// Sections where the department wants its own clause although the GeM terms cover the point.
    pub own_clauses: Vec<String>,
}

// ---------- result ----------

#[derive(Debug, Clone, Serialize)]
pub struct Draft {
    pub tier: String,
    /// Procurement type.
    #[serde(rename = "type")]
    pub kind: String,
    pub title: String,
    /// Set if there is no template for this type. The draft is then empty.
    pub not_covered: Option<String>,
    pub parts: Vec<DraftPart>,
    pub missing: Vec<MissingSlot>,
    /// Sections without text, by id.
    pub not_written: Vec<String>,
    /// Points of the GeM terms that no rule row confirms.
    pub not_confirmed: Vec<String>,
    pub findings: Vec<Finding>,
    pub notes: Vec<String>,
    /// Why the publish copy cannot be made. Empty: nothing stops it.
    pub blocked: Vec<String>,
    pub words: usize,
    /// The words that fit the most pages of this tier. A stand-in until pages can be counted.
    pub page_words: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct DraftPart {
    /// Empty for schedules, annexures and a tier with a short list.
    pub number: String,
    pub title: String,
    pub sections: Vec<DraftSection>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DraftSection {
    pub id: String,
    /// "3.2", "Schedule A" or "Annexure 4". Empty for the title.
    pub number: String,
    pub title: String,
    pub body: Vec<String>,
    pub clauses: Vec<UsedClause>,
    /// Rules that touch this section and apply to this buyer and route.
    pub rules: Vec<RuleRef>,
    pub refers_to: Vec<String>,
    pub from_spec: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct UsedClause {
    pub id: String,
    pub verified: bool,
    /// Only for a verified clause.
    pub reference: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RuleRef {
    pub id: String,
    /// None: a check of this product, not a government rule.
    pub verified: Option<bool>,
    /// Only for a verified rule.
    pub reference: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MissingSlot {
    pub slot: String,
    pub label: String,
    pub question: String,
    /// True: it is entered in its own field of the project or profile, not with the document's answers.
    pub from_project: bool,
    /// Numbers of the sections that need it.
    pub sections: Vec<String>,
}

impl DraftSection {
    fn heading(&self) -> String {
        match self.number.as_str() {
            "" => self.title.clone(),
            n if n.contains(' ') => format!("{n}: {}", self.title),
            n => format!("{n} {}", self.title),
        }
    }
}

impl Draft {
    pub fn sections(&self) -> impl Iterator<Item = &DraftSection> {
        self.parts.iter().flat_map(|p| &p.sections)
    }

    fn lines(&self, part: &str, section: &str) -> String {
        let mut out = Vec::new();
        for p in &self.parts {
            let mut heading = (!p.number.is_empty()).then(|| format!("{part}{}. {}", p.number, p.title));
            for s in &p.sections {
                // The document's title comes before the first part.
                let is_title = s.number.is_empty();
                out.extend(heading.take_if(|_| !is_title));
                let mark = if is_title && !section.is_empty() { "# " } else { section };
                out.push(format!("{mark}{}", s.heading()));
                out.extend(s.body.iter().cloned());
            }
        }
        out.join("\n\n") + "\n"
    }

    /// The draft as plain text. The checks read this.
    pub fn text(&self) -> String {
        self.lines("", "")
    }

    pub fn markdown(&self) -> String {
        self.lines("## ", "### ")
    }
}

// ---------- the draft ----------

enum Answer {
    Text(String),
    Missing,
    /// The rules ask for none, so there is nothing to enter.
    NotDue,
}

/// Everything needed to fill the blanks of one project.
struct Filler<'a> {
    data: &'a Data,
    templates: &'a Templates,
    project: &'a Project,
    choices: &'a Choices,
    document: &'a DocumentChoices,
    profile: Option<&'a Profile>,
    figures: Vec<Figure>,
    emd_due: bool,
    pbg_due: bool,
    missing: Vec<MissingSlot>,
    not_confirmed: Vec<String>,
    unverified_rows: BTreeSet<String>,
    notes: Vec<String>,
    /// Section id -> number, for every section that is used.
    numbers: BTreeMap<&'a str, String>,
}

/// One line without control characters, so that an answer cannot add a heading or a row.
fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A number without needless zeros, exact to `places`.
fn plain(x: f64, places: usize) -> String {
    let s = format!("{x:.places$}");
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

/// Exact to the rupee, so that the checks find no difference from the project's own figure.
fn money(crore: f64) -> String {
    let (amount, unit, places) = if crore >= 1.0 { (crore, "crore", 7) } else { (crore * 100.0, "lakh", 5) };
    format!("Rs. {} {unit}", plain(amount, places))
}

fn with_unit(x: f64, unit: Option<SlotUnit>) -> String {
    let n = plain(x, 4);
    let name = match unit {
        None | Some(SlotUnit::Number) => return n,
        Some(SlotUnit::Percent) => return format!("{n}%"),
        Some(SlotUnit::Days) => "day",
        Some(SlotUnit::Months) => "month",
        Some(SlotUnit::Years) => "year",
    };
    format!("{n} {name}{}", if n == "1" { "" } else { "s" })
}

impl<'a> Filler<'a> {
    fn answer(&self, slot: &Slot) -> Result<Answer, String> {
        let number = |x: Option<f64>| x.map(|x| with_unit(x, slot.unit));
        let whole = |x: Option<u32>| number(x.map(f64::from));
        let choice = |key: &str| slot.choices.get(key).cloned().unwrap_or_else(|| key.to_string());
        let c = self.choices;
        let text = match &slot.from {
            From::User => self.entered(slot)?,
            From::Title => self.entered(slot)?.map(|t| self.profile.and_then(|p| p.title(&t, self.project)).unwrap_or(t)),
            From::Department => self.profile.map(|p| p.name.clone()),
            From::Value => Some(money(self.project.value_cr)),
            From::Items if self.project.items.is_empty() => None,
            From::Items => Some(self.project.items.iter().map(|(i, q)| format!("{i}: {}", plain(*q, 4))).collect::<Vec<_>>().join("; ")),
            From::Warranty => whole(self.project.warranty_months),
            From::Delivery => whole(self.project.delivery_days),
            From::BidValidity => whole(c.bid_validity_days),
            From::PaymentDays => whole(c.payment_days),
            From::Milestones if c.milestones.is_empty() => None,
            From::Milestones => Some(c.milestones.iter().map(|x| with_unit(*x, Some(SlotUnit::Percent))).collect::<Vec<_>>().join("; ")),
            From::EmdPct | From::EmdAmount if !self.emd_due => return Ok(Answer::NotDue),
            From::PbgPct if !self.pbg_due => return Ok(Answer::NotDue),
            From::EmdPct => c.emd_pct.map(|x| with_unit(x, Some(SlotUnit::Percent))),
            From::EmdAmount => c.emd_pct.map(|x| money(self.project.value_cr * x / 100.0)),
            From::PbgPct => c.pbg_pct.map(|x| with_unit(x, Some(SlotUnit::Percent))),
            From::Ra => c.ra.map(|x| choice(&x.to_string())),
            From::RaRule if c.ra == Some(false) => return Ok(Answer::NotDue),
            From::RaRule => c.ra_rule.map(|x| choice(match x {
                RaRule::Half => "half",
                RaRule::H1 => "h1",
            })),
            From::MainPlace => c.main_place.clone(),
            From::Contract(id) => number(c.contract.get(id).copied()),
            From::Formula(id) => self.figure(id),
        };
        Ok(match text.map(|t| one_line(&t)).filter(|t| !t.is_empty()) {
            Some(t) => Answer::Text(t),
            None => Answer::Missing,
        })
    }

    fn figure(&self, id: &str) -> Option<String> {
        let show = |f: &Figure| match f.unit {
            Unit::Crore => money(f.value),
            Unit::Units => plain(f.value, 4),
        };
        let all: Vec<String> = self.figures.iter().filter(|f| f.id == id).map(|f| f.item.as_ref().map_or_else(|| show(f), |i| format!("{i}: {}", show(f)))).collect();
        (!all.is_empty()).then(|| all.join("; "))
    }

    /// An answer from the project's document values.
    fn entered(&self, slot: &Slot) -> Result<Option<String>, String> {
        use serde_json::Value;
        let Some(v) = self.document.values.get(&slot.id) else { return Ok(None) };
        let wrong = |need: &str| Err(format!("The answer for '{}' must be {need}", slot.id));
        if !slot.choices.is_empty() {
            let keys = || slot.choices.keys().cloned().collect::<Vec<_>>().join(" or ");
            return match v.as_str().and_then(|k| slot.choices.get(k)) {
                Some(t) => Ok(Some(t.clone())),
                None if v.is_null() || v == "" => Ok(None),
                None => wrong(&keys()),
            };
        }
        match (v, slot.unit) {
            (Value::Null, _) => Ok(None),
            (Value::Number(n), unit) => match n.as_f64().filter(|x| *x >= 0.0) {
                Some(x) => Ok(Some(with_unit(x, unit))),
                None => wrong("a number that is not below zero"),
            },
            (Value::String(s), _) if s.trim().is_empty() => Ok(None),
            (_, Some(_)) => wrong("a number"),
            (Value::String(s), None) => Ok(Some(s.clone())),
            (Value::Array(a), None) if a.iter().all(Value::is_string) => {
                let items: Vec<String> = a.iter().filter_map(Value::as_str).map(one_line).filter(|x| !x.is_empty()).collect();
                Ok(Some(items.join("; ")))
            }
            _ => wrong("text or a list of texts"),
        }
    }

    /// The value to print, or its mark. A missing one is listed.
    fn value(&mut self, id: &str, at: &str) -> Result<String, String> {
        let slot = self.templates.slot(id);
        Ok(match self.answer(slot)? {
            Answer::Text(t) => t,
            Answer::NotDue => self.templates.sections.texts.not_due.clone(),
            Answer::Missing => {
                self.list_missing(slot, at);
                fill(&self.templates.sections.texts.missing, &slot.label)
            }
        })
    }

    fn list_missing(&mut self, slot: &Slot, at: &str) {
        let place = if at.is_empty() { "Title" } else { at }.to_string();
        match self.missing.iter_mut().find(|m| m.slot == slot.id) {
            Some(m) if m.sections.contains(&place) => {}
            Some(m) => m.sections.push(place),
            None => self.missing.push(MissingSlot { slot: slot.id.clone(), label: slot.label.clone(), question: slot.question.clone(), from_project: !slot.from.asked(), sections: vec![place] }),
        }
    }

    fn fields(&mut self, ids: &[String], at: &str) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for id in ids {
            let slot = self.templates.slot(id);
            if slot.optional && matches!(self.answer(slot)?, Answer::Missing) {
                continue;
            }
            out.push(format!("{}: {}", slot.label, self.value(id, at)?));
        }
        Ok(out)
    }

    fn applies(&self, c: &Clause, kind: &str) -> bool {
        let fits = match c.when {
            None => true,
            Some(When::EmdDue) => self.emd_due,
            Some(When::EmdNotDue) => !self.emd_due,
            Some(When::PbgDue) => self.pbg_due,
            Some(When::PbgNotDue) => !self.pbg_due,
            Some(When::RaYes) => self.choices.ra == Some(true),
            Some(When::RaNo) => self.choices.ra == Some(false),
        };
        fits && c.types.iter().any(|t| t == kind)
    }

    /// The clause text with every blank filled. A paragraph that names a section which is
    /// not in this document is left out, and the user is told.
    fn clause_text(&mut self, c: &Clause, at: &str, refers: &mut Vec<String>) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for paragraph in &c.text {
            let named: Vec<String> = BLANK.captures_iter(paragraph).filter(|m| m.get(1).is_some()).map(|m| m[2].to_string()).collect();
            if named.iter().any(|id| !self.numbers.contains_key(id.as_str())) {
                self.notes.push(format!("{} {}: a paragraph is left out, because it names a part that is not in this document.", c.id, c.title));
                continue;
            }
            let mut text = String::new();
            let mut end = 0;
            for m in BLANK.captures_iter(paragraph) {
                let whole = m.get(0).expect("the whole match");
                text += &paragraph[end..whole.start()];
                end = whole.end();
                if m.get(1).is_some() {
                    let number = self.numbers[&m[2]].clone();
                    text += &number;
                    if !refers.contains(&number) {
                        refers.push(number);
                    }
                } else {
                    text += &self.value(&m[2], at)?;
                }
            }
            text += &paragraph[end..];
            out.push(text);
        }
        Ok(out)
    }

    /// The line that points to the GeM terms on some points, and its marks.
    fn pointer(&mut self, points: &[String]) -> Result<Vec<String>, String> {
        let texts = &self.templates.sections.texts;
        let (mut covered, mut open, mut unverified) = (Vec::new(), Vec::new(), Vec::new());
        for point in points {
            let c = cover(self.data, self.project, point)?;
            let on_gem = |level: u8| self.data.terms.level(level).is_some_and(|l| l.channel == Some(Channel::Gem));
            let rows: Vec<&CoverRow> = c.rows.iter().filter(|r| on_gem(r.level)).collect();
            if rows.is_empty() {
                open.push(c.label);
                continue;
            }
            let references: Vec<&str> = rows.iter().filter_map(|r| r.reference.as_deref()).collect();
            let label = if references.is_empty() { c.label } else { format!("{} ({})", c.label, references.join("; ")) };
            covered.push(label);
            unverified.extend(rows.iter().filter(|r| !r.verified).map(|r| r.id.clone()));
        }
        let mut out = Vec::new();
        if !covered.is_empty() {
            out.push(fill(&texts.pointer, &covered.join("; ")));
        }
        if !unverified.is_empty() {
            out.push(fill(&texts.not_verified, &unverified.join(", ")));
        }
        if !open.is_empty() {
            out.push(fill(&texts.not_confirmed, &open.join("; ")));
        }
        self.unverified_rows.extend(unverified);
        for label in open {
            if !self.not_confirmed.contains(&label) {
                self.not_confirmed.push(label);
            }
        }
        Ok(out)
    }

    /// Tells the user about an own figure that the draft does not show, because it points to the GeM terms.
    fn unused_figures(&mut self, c: &Clause, section: &str) {
        for id in c.text.iter().flat_map(|t| BLANK.captures_iter(t)).filter(|m| m.get(1).is_none()).map(|m| m[2].to_string()) {
            let slot = self.templates.slot(&id);
            if let From::Contract(figure) = &slot.from
                && self.choices.contract.contains_key(figure)
            {
                self.notes.push(format!("{}: the project gives its own figure, but the draft points to the GeM terms. To use the figure, choose your own clause for '{section}'.", slot.label));
            }
        }
    }
}

struct Chosen<'a> {
    entry: &'a SectionEntry,
    number: String,
}

struct ChosenPart<'a> {
    number: String,
    title: &'a str,
    sections: Vec<Chosen<'a>>,
}

/// The sections of this document, numbered. A dropped section leaves no gap.
fn choose<'a>(t: &'a Templates, tier: &str, kind: &str, modules: &[String], channel: Channel) -> Vec<ChosenPart<'a>> {
    let fits = |s: &SectionEntry| {
        let has = |m: &String| modules.contains(m);
        let modules_fit = s.modules.is_empty() || if s.all_modules { s.modules.iter().all(has) } else { s.modules.iter().any(has) };
        s.tiers.iter().any(|x| x == tier) && s.types.iter().any(|x| x == kind) && s.channel.is_none_or(|c| c == channel) && modules_fit
    };
    if let Some(order) = t.sections.fixed_order.get(tier) {
        let entries = order.iter().filter_map(|id| t.entries().find(|s| s.id == *id)).filter(|s| fits(s));
        let sections = entries.enumerate().map(|(n, entry)| Chosen { entry, number: (n + 1).to_string() }).collect();
        return vec![ChosenPart { number: String::new(), title: "", sections }];
    }
    // A form is brought in by a section that refers to it.
    let wanted: BTreeSet<&str> = t.entries().filter(|s| fits(s)).flat_map(|s| &s.refers).map(String::as_str).collect();
    let (mut part_no, mut schedule, mut annexure) = (0, 0u8, 0);
    let mut out = Vec::new();
    for p in &t.sections.parts {
        let entries: Vec<&SectionEntry> = p.sections.iter().filter(|s| fits(s) && (p.number != Numbering::Annexure || wanted.contains(s.id.as_str()))).collect();
        if entries.is_empty() {
            continue;
        }
        if p.number == Numbering::Plain {
            part_no += 1;
        }
        let mut n = 0;
        let mut sections = Vec::new();
        for entry in entries {
            let number = match p.number {
                _ if entry.layout == Layout::Title => String::new(),
                Numbering::Plain => {
                    n += 1;
                    format!("{part_no}.{n}")
                }
                Numbering::Schedule => {
                    schedule += 1;
                    format!("Schedule {}", char::from(b'A' + schedule - 1))
                }
                Numbering::Annexure => {
                    annexure += 1;
                    format!("Annexure {annexure}")
                }
            };
            sections.push(Chosen { entry, number });
        }
        out.push(ChosenPart { number: if p.number == Numbering::Plain { part_no.to_string() } else { String::new() }, title: &p.title, sections });
    }
    out
}

/// The rules of a section that apply to this buyer and route.
fn rule_refs(data: &Data, resolved: &precedence::Resolved, ids: &[String]) -> Vec<RuleRef> {
    let rows = || resolved.binding.iter().chain(&resolved.guidance);
    let mut out = Vec::new();
    for id in ids {
        if let Some(r) = rows().find(|r| r.id == *id) {
            out.push(RuleRef { id: id.clone(), verified: Some(r.verified), reference: citation(r) });
        } else if data.rules.iter().any(|r| r.id == *id) {
            out.push(RuleRef { id: id.clone(), verified: None, reference: None });
        }
    }
    out
}

fn count(n: usize, one: &str, many: &str) -> Option<String> {
    (n > 0).then(|| format!("{n} {}", if n == 1 { one } else { many }))
}

/// Puts the draft together. The project must already hold what the profile fills in.
pub fn draft(data: &Data, t: &Templates, p: &Project, profile: Option<&Profile>) -> Result<Draft, String> {
    let none = DocumentChoices::default();
    let document = p.document.as_ref().unwrap_or(&none);
    let known = || data.types.iter().map(|x| x.id.as_str()).collect::<Vec<_>>().join(", ");
    let kind = document.kind.as_deref().ok_or_else(|| format!("The project has no procurement type. Use one of: {}", known()))?;
    if !data.types.iter().any(|x| x.id == kind) {
        return Err(format!("Unknown procurement type '{kind}'. Use one of: {}", known()));
    }
    let modules = p.modules.as_deref().unwrap_or_default();
    if let Some(m) = modules.iter().find(|m| !data.module_ids.contains(m)) {
        return Err(format!("Unknown module '{m}'. Use: {}", data.module_ids.join(", ")));
    }
    let tier = tier(data, p);
    let mut out = Draft {
        tier: tier.id.clone(),
        kind: kind.into(),
        title: String::new(),
        not_covered: None,
        parts: Vec::new(),
        missing: Vec::new(),
        not_written: Vec::new(),
        not_confirmed: Vec::new(),
        findings: Vec::new(),
        notes: Vec::new(),
        blocked: Vec::new(),
        words: 0,
        page_words: (tier.pages[1] * t.sections.words_per_page) as usize,
    };
    if !t.sections.types.iter().any(|x| x == kind) {
        out.not_covered = Some(t.sections.no_template.clone());
        out.blocked.push(t.sections.no_template.clone());
        return Ok(out);
    }
    for id in document.values.keys() {
        match t.slots.iter().find(|s| s.id == *id) {
            None => return Err(format!("Unknown blank '{id}' in the document's values")),
            Some(s) if !s.from.asked() => return Err(format!("'{id}' has a field of its own in the project or profile. Enter it there.")),
            _ => {}
        }
    }
    let has_gem_clause = |id: &String| t.entries().find(|s| s.id == *id).is_some_and(|s| s.clauses.iter().any(|c| !t.clause(c).gem_points.is_empty()));
    if let Some(id) = document.own_clauses.iter().find(|id| !has_gem_clause(id)) {
        return Err(format!("'{id}' is not a section where the GeM terms can be replaced by an own clause"));
    }

    let resolved = applicable(data, p)?;
    let choices = resolved.choices;
    let due = |topic: Topic| -> Result<bool, String> { Ok(!securities(data, p)?.iter().any(|s| s.topic == topic && s.status == Status::NotDue)) };
    let chosen = choose(t, &tier.id, kind, modules, choices.channel);
    let all = || chosen.iter().flat_map(|p| &p.sections);
    let mut filler = Filler {
        data,
        templates: t,
        project: p,
        choices,
        document,
        profile,
        figures: compute(data, p),
        emd_due: due(Topic::Emd)?,
        pbg_due: due(Topic::Pbg)?,
        missing: Vec::new(),
        not_confirmed: Vec::new(),
        unverified_rows: BTreeSet::new(),
        notes: Vec::new(),
        numbers: all().map(|c| (c.entry.id.as_str(), c.number.clone())).collect(),
    };
    if p.modules.is_none() {
        filler.notes.push("No modules are entered, so no module section is in the draft.".into());
    }
    for m in modules.iter().filter(|m| !all().any(|c| c.entry.modules.contains(m))) {
        filler.notes.push(format!("The module '{m}' adds no section for this type and tier."));
    }

    out.title = match filler.answer(t.slot("bid_title"))? {
        Answer::Text(x) => x,
        _ => fill(&t.sections.texts.missing, &t.slot("bid_title").label),
    };
    let contents: Vec<String> = all().filter(|c| c.entry.layout != Layout::Title).map(|c| format!("{} {}", c.number, c.entry.title)).collect();
    let mut unverified_clauses = BTreeSet::new();
    for part in &chosen {
        let mut sections = Vec::new();
        for Chosen { entry, number } in &part.sections {
            let mut section = DraftSection {
                id: entry.id.clone(),
                number: number.clone(),
                title: if entry.layout == Layout::Title { out.title.clone() } else { entry.title.clone() },
                body: Vec::new(),
                clauses: Vec::new(),
                rules: rule_refs(data, &resolved, &entry.rules),
                refers_to: Vec::new(),
                from_spec: entry.from_spec,
            };
            section.body = filler.fields(&entry.slots, number)?;
            let mut written = entry.layout != Layout::Clauses;
            if entry.layout == Layout::Contents {
                section.body.extend(contents.iter().cloned());
            }
            let clauses: Vec<&Clause> = entry.clauses.iter().map(|id| t.clause(id)).filter(|c| filler.applies(c, kind)).collect();
            for c in clauses {
                written = true;
                if choices.channel == Channel::Gem && !c.gem_points.is_empty() && !document.own_clauses.contains(&entry.id) {
                    let line = filler.pointer(&c.gem_points)?;
                    section.body.extend(line);
                    section.body.extend(filler.fields(&c.gem_fields, number)?);
                    filler.unused_figures(c, &entry.id);
                    continue;
                }
                section.body.extend(filler.clause_text(c, number, &mut section.refers_to)?);
                if !c.verified {
                    section.body.push(fill(&t.sections.texts.not_verified, &c.id));
                    unverified_clauses.insert(c.id.as_str());
                }
                section.clauses.push(UsedClause { id: c.id.clone(), verified: c.verified, reference: c.reference.clone().filter(|_| c.verified) });
            }
            if !written {
                section.body.push(t.sections.texts.not_written.clone());
                out.not_written.push(entry.id.clone());
            }
            if choices.channel == Channel::Gem && !entry.gem_adds.is_empty() {
                section.body.extend(filler.pointer(&entry.gem_adds)?);
            }
            let named: Vec<(&String, &str)> = entry.refers.iter().filter_map(|id| all().find(|c| c.entry.id == *id)).map(|c| (&c.number, c.entry.title.as_str())).filter(|(n, _)| !section.refers_to.contains(n)).collect();
            if !named.is_empty() {
                let labels: Vec<String> = named.iter().map(|(n, title)| if part.number.is_empty() && part.title.is_empty() { format!("section {n} ({title})") } else { format!("{n} ({title})") }).collect();
                section.body.push(fill(&t.sections.texts.see, &labels.join("; ")));
                section.refers_to.extend(named.into_iter().map(|(n, _)| n.clone()));
            }
            filler.notes.extend(entry.note.clone());
            sections.push(section);
        }
        out.parts.push(DraftPart { number: part.number.clone(), title: part.title.into(), sections });
    }

    let text = out.text();
    out.words = text.split_whitespace().count();
    out.findings = check_figures(data, p, &figures_map(&filler.figures));
    out.findings.extend(check_terms(data, p)?);
    out.findings.extend(check_text(data, &text));
    out.findings.extend(check_document(data, Some(p), &text)?);
    out.findings.extend(check_clause_types_with(data, kind, p.modules.as_deref(), &text)?);
    out.missing = filler.missing;
    out.not_confirmed = filler.not_confirmed;
    out.notes = filler.notes;
    let mut blocking: Vec<&str> = out.findings.iter().filter(|f| f.blocks_publish).map(|f| f.rule.as_str()).collect();
    blocking.dedup();
    out.blocked = [
        count(out.missing.len(), "value is missing", "values are missing"),
        count(out.not_written.len(), "section has no text yet", "sections have no text yet"),
        count(unverified_clauses.len(), "clause is not verified", "clauses are not verified"),
        count(filler.unverified_rows.len(), "GeM rule that the draft points to is not verified", "GeM rules that the draft points to are not verified"),
        count(out.not_confirmed.len(), "point of the GeM terms is not confirmed", "points of the GeM terms are not confirmed"),
        (!blocking.is_empty()).then(|| format!("Findings that block publishing: {}", blocking.join(", "))),
    ]
    .into_iter()
    .flatten()
    .collect();
    Ok(out)
}
