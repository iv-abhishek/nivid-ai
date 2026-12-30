//! Templates by tier: from a project, its tier, type and modules to a structured draft.
//!
//! The engine writes no text of its own. Sections, blanks and clauses come from
//! `data/templates/` and `data/clauses.json`. A value that is not known is shown as
//! missing and listed, never guessed.

use crate::*;
use std::collections::BTreeSet;
use std::ops::Range;

// ---------- data files ----------

/// The sections, blanks and clauses of the templates. Loaded next to `Data`.
#[derive(Debug, Clone)]
pub struct Templates {
    sections: SectionFile,
    /// What must be known before a draft can begin.
    pub(crate) start: Vec<StartQuestion>,
    pub slots: Vec<Slot>,
    pub clauses: Vec<Clause>,
    pub library: Library,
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
    /// At the foot of each page of the Word file, with `{page}` and `{pages}`.
    page: String,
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
    /// Also used, without its modules, if a help desk or staff is needed during the warranty.
    #[serde(default)]
    warranty_support: bool,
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
    /// The section is used only in this case.
    #[serde(default)]
    when: Option<When>,
    /// Points of the GeM terms that the section's own text deals with.
    #[serde(default)]
    covers: Vec<String>,
    /// The section is used only together with one of these.
    #[serde(default)]
    only_with: Vec<String>,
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
    /// A percentage that can be more than the whole.
    #[serde(default)]
    pub(crate) above_whole: bool,
    /// With specifications in the project, the list of items gives the answer.
    #[serde(default)]
    from_items: Option<ItemTable>,
    /// A department may keep its answer in the profile.
    #[serde(default)]
    pub usual: bool,
    /// Asked before the others.
    #[serde(default)]
    first: bool,
    /// Without an answer, a row that binds this buyer on the bid date gives the value.
    #[serde(default)]
    rule: Option<RuleValue>,
    /// Points to a section in place of the value, if the document has that section.
    #[serde(default)]
    see: Option<See>,
    /// Without an answer, it is put together from these blanks.
    #[serde(default)]
    made_of: Vec<PartOf>,
    /// The question of another blank also answers this one, so only that one is asked.
    #[serde(default)]
    asked_as: Option<String>,
    /// The columns of the table of places.
    #[serde(default)]
    columns: Vec<String>,
    /// Its answers stand below each other in a table, one for each row.
    #[serde(skip)]
    in_table: bool,
    #[serde(skip)]
    pub(crate) from: From,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum RuleValue {
    EmdValidity,
    PayWithin,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct See {
    section: String,
    /// With `{section}` for its number.
    text: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct PartOf {
    slot: String,
    /// Only if the document has this section.
    #[serde(default)]
    with: Option<String>,
    /// GeM shows it. On GeM it is printed only if it was entered.
    #[serde(default)]
    gem_shows: bool,
}

/// What the engine reads from other fields if the blank has no answer of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Known {
    BidDate,
    PlaceCount,
    PlaceNames,
    PlaceQuantities,
    ItemNames,
    /// The items have a specification.
    Requirements,
    DeliveryPeriod,
    OmService,
}

/// What a blank shows of the items.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ItemTable {
    Boq,
    Specification,
    Price,
    /// Nothing more: it is in the specification of each item.
    Included,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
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
pub(crate) enum From {
    #[default]
    User,
    Known(Known),
    Department,
    Title,
    Value,
    Items,
    Warranty,
    ItemWarranty,
    Delivery,
    BidValidity,
    PaymentDays,
    Milestones,
    EmdPct,
    EmdAmount,
    PbgPct,
    /// Worked out from the periods of the project, unless the department asks for another.
    PbgValidity,
    OmPeriod,
    OmStart,
    Ra,
    RaRule,
    /// The main place of business on GeM. Elsewhere, the place of the courts.
    MainPlace,
    /// The usual city, unless the department enters another.
    Seat,
    Contract(String),
    Formula(String),
    Local(Local),
    FollowsLocalPolicy,
    Divisible,
    TechnologyTransfer,
    WarrantySupport,
}

/// What kind of answer a blank takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Takes {
    Text,
    Number,
    Whole,
    YesNo,
    Choice,
    /// Kept as yes or no: whether one period starts after the other.
    AfterOrAlongside,
    /// One text, or one number, for each row of a table.
    Lines,
    Numbers,
}

/// What the policy on local content gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Local {
    Minimum,
    Notified,
    Margin,
    Share,
    Penalty,
}

impl From {
    fn parse(data: &Data, s: &str) -> Result<From, String> {
        Ok(match s {
            "user" => From::User,
            "bid_date" => From::Known(Known::BidDate),
            "place_count" => From::Known(Known::PlaceCount),
            "place_names" => From::Known(Known::PlaceNames),
            "place_quantities" => From::Known(Known::PlaceQuantities),
            "item_names" => From::Known(Known::ItemNames),
            "requirements" => From::Known(Known::Requirements),
            "delivery_period" => From::Known(Known::DeliveryPeriod),
            "om_service" => From::Known(Known::OmService),
            "department" => From::Department,
            "title" => From::Title,
            "value" => From::Value,
            "items" => From::Items,
            "warranty" => From::Warranty,
            "item_warranty" => From::ItemWarranty,
            "delivery" => From::Delivery,
            "bid_validity" => From::BidValidity,
            "payment_days" => From::PaymentDays,
            "milestones" => From::Milestones,
            "emd_pct" => From::EmdPct,
            "emd_amount" => From::EmdAmount,
            "pbg_pct" => From::PbgPct,
            "pbg_validity" => From::PbgValidity,
            "om_period" => From::OmPeriod,
            "om_start" => From::OmStart,
            "ra" => From::Ra,
            "ra_rule" => From::RaRule,
            "main_place" => From::MainPlace,
            "seat" => From::Seat,
            "local_minimum" => From::Local(Local::Minimum),
            "local_notified" => From::Local(Local::Notified),
            "local_margin" => From::Local(Local::Margin),
            "local_share" => From::Local(Local::Share),
            "local_penalty" => From::Local(Local::Penalty),
            "follows_local_policy" => From::FollowsLocalPolicy,
            "divisible" => From::Divisible,
            "technology_transfer" => From::TechnologyTransfer,
            "warranty_support" => From::WarrantySupport,
            _ => match s.split_once(':') {
                Some(("formula", id)) if data.formula(id).is_some() => From::Formula(id.into()),
                Some(("contract", id)) if contract::figure_label(data, id).is_some() => From::Contract(id.into()),
                _ => return Err(format!("unknown source '{s}'")),
            },
        })
    }

    /// Whether the answer is given in the project's document values.
    pub(crate) fn asked(&self) -> bool {
        matches!(self, From::User | From::Known(_) | From::Title | From::PbgValidity | From::Seat)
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
    OnGem,
    OutsideGem,
    StateBuyer,
    /// The policy on local content applies, or a State buyer has not decided yet.
    LocalPolicy,
    /// More than one class of supplier may bid, so one of them can be preferred.
    LocalPreference,
    /// The quantity is divided, or that is not decided yet.
    LocalSplit,
    /// An accountant certifies the local content during the contract.
    LocalCertificate,
    #[serde(rename = "class_2_certificate")]
    Class2Certificate,
    /// Some services are billed at regular intervals.
    BillingCycle,
    /// A help desk or staff is needed during the warranty.
    WarrantySupport,
}

/// A paragraph or table of a clause. With a condition, it is used only if that holds.
#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "ParagraphEntry")]
pub struct Paragraph {
    pub text: String,
    when: Option<When>,
    /// Only for these types of purchase. Empty: for every type of its clause.
    types: Vec<String>,
    /// Blank and answer.
    answer: Option<(String, String)>,
    /// Used in place of the text if an optional blank in it has no value.
    pub without: Option<String>,
    /// The columns of a table that has a row for each requirement of each item, if the project gives them.
    per_requirement: Vec<String>,
    /// The blanks of a table that has a row for each of their answers. The first one names the rows.
    per_answer: Vec<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ParagraphEntry {
    Always(String),
    Sometimes(Conditional),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Conditional {
    #[serde(default)]
    text: Option<String>,
    /// Column names of a table, in place of text.
    #[serde(default)]
    columns: Vec<String>,
    /// The first cell of each row. The bidder fills in the others.
    #[serde(default)]
    rows: Vec<String>,
    /// Empty, numbered rows, in place of `rows`.
    #[serde(default)]
    blank_rows: u8,
    /// A row for each requirement of each item, in place of the empty ones. The first two
    /// columns are the item and the requirement.
    #[serde(default)]
    per_requirement: bool,
    /// A blank for each column, in place of `rows`. The table has a row for each answer.
    #[serde(default)]
    answers: Vec<String>,
    /// Used in place of the text if an optional blank in it has no value.
    #[serde(default)]
    without: Option<String>,
    #[serde(default)]
    when: Option<When>,
    #[serde(default)]
    types: Vec<String>,
    #[serde(default)]
    answer: Option<(String, String)>,
}

impl TryFrom<ParagraphEntry> for Paragraph {
    type Error = String;

    fn try_from(p: ParagraphEntry) -> Result<Paragraph, String> {
        let c = match p {
            ParagraphEntry::Always(text) => return Ok(Paragraph { text, when: None, types: Vec::new(), answer: None, without: None, per_requirement: Vec::new(), per_answer: Vec::new() }),
            ParagraphEntry::Sometimes(c) => c,
        };
        if c.per_requirement && (c.columns.len() < 3 || c.blank_rows == 0) {
            return Err("a table with a row for each requirement needs its two columns, more for the bidder, and blank_rows".into());
        }
        let per_requirement = if c.per_requirement { c.columns.clone() } else { Vec::new() };
        let text = match c.text {
            Some(text) if c.columns.is_empty() && c.rows.is_empty() && c.blank_rows == 0 => text,
            Some(_) => return Err("a paragraph is text or a table, not both".into()),
            None if !c.answers.is_empty() => {
                if !c.rows.is_empty() || c.blank_rows > 0 {
                    return Err("a table has either answers or rows".into());
                }
                answer_table(c.columns, &c.answers)?
            }
            None => table(c.columns, c.rows, c.blank_rows)?,
        };
        if c.without.as_ref().is_some_and(|w| w.trim().is_empty() || w.contains('{')) {
            return Err("the text in 'without' cannot be empty or hold a blank".into());
        }
        Ok(Paragraph { text, when: c.when, types: c.types, answer: c.answer, without: c.without, per_requirement, per_answer: c.answers })
    }
}

/// A table with a blank in each column but the number, as Markdown. The draft repeats its last line.
fn answer_table(mut columns: Vec<String>, blanks: &[String]) -> Result<String, String> {
    if blanks.len() < 2 || columns.len() != blanks.len() {
        return Err("a table of answers needs at least two columns, and one blank for each".into());
    }
    if let Some(name) = columns.iter().find(|c| c.trim().is_empty() || c.contains(['|', '{', '\n'])) {
        return Err(format!("a column name cannot be empty, or hold a bar, a blank or a line break: '{name}'"));
    }
    columns.insert(0, "No.".into());
    let row = blanks.iter().map(|b| format!("{{{b}}}"));
    Ok(items::table(&columns, [std::iter::once("1".to_string()).chain(row).collect()]))
}

/// A table for the bidder to fill in, as Markdown.
fn table(mut columns: Vec<String>, rows: Vec<String>, blank_rows: u8) -> Result<String, String> {
    if columns.is_empty() || (columns.len() == 1 && !rows.is_empty()) || rows.is_empty() == (blank_rows == 0) {
        return Err("a table needs columns for the bidder to fill in, and either rows or blank_rows".into());
    }
    // An answer could hold a bar or a line break, which would break the row.
    let breaks = |c: char| c.is_control() || ['|', '{', '\u{2028}', '\u{2029}'].contains(&c);
    if let Some(cell) = columns.iter().chain(&rows).find(|c| c.trim().is_empty() || c.contains(breaks)) {
        return Err(format!("a table cell cannot be empty, or hold a bar, a blank or a line break: '{cell}'"));
    }
    let first: Vec<String> = if rows.is_empty() {
        columns.insert(0, "No.".into());
        (1..=blank_rows).map(|n| n.to_string()).collect()
    } else {
        rows
    };
    let empty = "  |".repeat(columns.len() - 1);
    let mut lines = vec![format!("| {} |", columns.join(" | ")), format!("|{}", " --- |".repeat(columns.len()))];
    lines.extend(first.iter().map(|c| format!("| {c} |{empty}")));
    Ok(lines.join("\n"))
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
    pub text: Vec<Paragraph>,
    #[serde(default)]
    when: Option<When>,
    /// On GeM, one line points to the GeM terms on these points instead of the text.
    #[serde(default)]
    gem_points: Vec<String>,
    #[serde(default)]
    gem_fields: Vec<String>,
    /// On GeM, the buyer cannot replace the GeM terms on these points.
    #[serde(default)]
    gem_fixed: bool,
    /// Set to true only by the owner.
    pub verified: bool,
    pub reference: Option<String>,
}

#[derive(Deserialize)]
struct SlotFile {
    start: Vec<StartQuestion>,
    slots: Vec<Slot>,
}

#[derive(Deserialize)]
struct ClauseFile {
    clauses: Vec<serde_json::Value>,
}

/// `{slot}`, `{section:id}` and `{form:id}` in a clause.
static BLANK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{(?:(section|form):)?([^{}]*)\}").expect("valid pattern"));

pub(crate) fn unique<'a>(what: &str, ids: impl Iterator<Item = &'a String>) -> Result<BTreeSet<&'a str>, String> {
    let mut seen = BTreeSet::new();
    for id in ids {
        if !seen.insert(id.as_str()) {
            return Err(format!("{what}: '{id}' is there twice"));
        }
    }
    Ok(seen)
}

impl Templates {
    /// Id and title of every section and form.
    pub(crate) fn section_titles(&self) -> impl Iterator<Item = (&str, &str)> {
        self.sections.parts.iter().flat_map(|p| &p.sections).map(|s| (s.id.as_str(), s.title.as_str()))
    }

    pub fn load(data: &Data, dir: &Path) -> Result<Templates, String> {
        let read = |name: &str| fs::read_to_string(dir.join(name)).map_err(|e| format!("{name}: {e}"));
        let bad = |name: &str, e: serde_json::Error| format!("{name}: {e}");
        let sections: SectionFile = serde_json::from_str(&read("templates/sections.json")?).map_err(|e| bad("sections.json", e))?;
        let SlotFile { start, mut slots } = serde_json::from_str(&read("templates/slots.json")?).map_err(|e| bad("slots.json", e))?;
        for s in &mut slots {
            s.from = From::parse(data, &s.source).map_err(|e| format!("slots.json {}: {e}", s.id))?;
        }
        let clauses = serde_json::from_str::<ClauseFile>(&read("clauses.json")?).map_err(|e| bad("clauses.json", e))?.clauses;
        let clauses = clauses.into_iter().map(|c| {
            let id = c["id"].as_str().unwrap_or("without an id").to_string();
            serde_json::from_value(c).map_err(|e| format!("clauses.json {id}: {e}"))
        });
        let clauses = clauses.collect::<Result<Vec<Clause>, String>>()?;
        for s in &mut slots {
            s.in_table = clauses.iter().flat_map(|c| &c.text).any(|p| p.per_answer.contains(&s.id));
        }
        let library = Library::parse(&read("items.json")?).map_err(|e| format!("items.json {e}"))?;
        let out = Templates { sections, start, slots, clauses, library };
        out.check(data)?;
        Ok(out)
    }

    /// The foot of a page: the words before the number, between it and the number of pages, and after.
    pub(crate) fn page_words(&self) -> Option<(&str, &str, &str)> {
        let (before, rest) = self.sections.texts.page.split_once("{page}")?;
        let (between, after) = rest.split_once("{pages}")?;
        Some((before, between, after))
    }

    fn entries(&self) -> impl Iterator<Item = &SectionEntry> {
        self.sections.parts.iter().flat_map(|p| &p.sections)
    }

    /// Every id that one file uses must exist in the file that defines it.
    fn check(&self, data: &Data) -> Result<(), String> {
        if self.page_words().is_none() {
            return Err("sections.json: the text 'page' needs {page} and then {pages}".into());
        }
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
            known(&at, "contract point", &s.covers, &points)?;
            known(&at, "section", &s.only_with, &sections)?;
            known(&at, "form or schedule", &s.refers, &annexed)?;
            known(&at, "rule", &s.rules, &rules)?;
        }
        for s in &self.slots {
            let at = format!("slots.json {}", s.id);
            if s.usual && !answers::can_be_usual(&s.from) {
                return Err(format!("{at}: this source cannot have a usual answer"));
            }
            known(&at, "slot", s.asked_as.as_slice(), &slots)?;
            for x in &s.made_of {
                known(&at, "slot", std::slice::from_ref(&x.slot), &slots)?;
                known(&at, "section", x.with.as_slice(), &sections)?;
            }
            if let Some(see) = &s.see {
                known(&at, "section", std::slice::from_ref(&see.section), &sections)?;
            }
            if s.from == From::Known(Known::PlaceQuantities) && s.columns.len() != 3 {
                return Err(format!("{at}: the table of places needs three columns"));
            }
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
            for p in &c.text {
                known(&at, "type", &p.types, &types)?;
            }
            for (slot, answer) in c.text.iter().filter_map(|t| t.answer.as_ref()) {
                known(&at, "slot", std::slice::from_ref(slot), &slots)?;
                if !self.slot(slot).choices.contains_key(answer) {
                    return Err(format!("{at}: '{answer}' is not an answer of '{slot}'"));
                }
            }
            for m in c.text.iter().flat_map(|t| BLANK.captures_iter(&t.text)) {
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
            // The other text is used only when an optional blank has no value.
            let optional = |p: &Paragraph| BLANK.captures_iter(&p.text).any(|m| m.get(1).is_none() && self.slot(&m[2]).optional);
            if let Some(w) = c.text.iter().filter(|p| !optional(p)).find_map(|p| p.without.as_ref()) {
                return Err(format!("{at}: '{w}' can never be used, because its paragraph has no optional blank"));
            }
        }
        Ok(())
    }

    fn parts_numbered(&self, n: Numbering) -> impl Iterator<Item = &SectionEntry> {
        self.sections.parts.iter().filter(move |p| p.number == n).flat_map(|p| &p.sections)
    }

    /// Whether a draft can show this blank. On GeM, a contract figure is not shown where the
    /// draft points to GeM's own terms.
    pub(crate) fn shows(&self, slot: &Slot, p: &Project) -> bool {
        let From::Contract(_) = slot.from else { return true };
        if p.terms.as_ref().is_none_or(|c| c.channel != Channel::Gem) {
            return true;
        }
        let own = |s: &SectionEntry| p.document.as_ref().is_some_and(|d| d.own_clauses.contains(&s.id));
        let names = |t: &Paragraph| t.when != Some(When::OutsideGem) && BLANK.captures_iter(&t.text).any(|m| m.get(1).is_none() && m[2] == slot.id);
        let used = |s: &SectionEntry, c: &Clause| if c.gem_points.is_empty() || own(s) { c.text.iter().any(names) } else { c.gem_fields.contains(&slot.id) };
        self.entries().filter(|s| s.channel.is_none_or(|c| c == Channel::Gem)).any(|s| s.slots.contains(&slot.id) || s.clauses.iter().any(|c| self.clause(c).when != Some(When::OutsideGem) && used(s, self.clause(c))))
    }

    /// The other blanks whose answers stand in the same rows as those of this one.
    pub(crate) fn beside(&self, id: &str) -> impl Iterator<Item = &Slot> {
        self.clauses.iter().flat_map(|c| &c.text).filter(move |p| p.per_answer.iter().any(|x| x == id)).flat_map(|p| &p.per_answer).filter(move |x| *x != id).map(|x| self.slot(x))
    }

    /// Where the project keeps the answer for a blank, as a JSON pointer, and what the answer is.
    /// None: it is worked out, or entered with the items or the department.
    pub(crate) fn home(&self, slot: &Slot, channel: Option<Channel>) -> Option<(String, Takes)> {
        let own = || format!("/document/values/{}", slot.id);
        let choice = !slot.choices.is_empty();
        let whole = |s: &str| (s.to_string(), Takes::Whole);
        let number = |s: &str| (s.to_string(), Takes::Number);
        let yes_no = |s: &str| (s.to_string(), Takes::YesNo);
        Some(match &slot.from {
            From::User | From::Known(_) | From::Title | From::PbgValidity | From::Seat => (own(), match (choice, slot.in_table, slot.unit) {
                (true, ..) => Takes::Choice,
                (_, true, Some(_)) => Takes::Numbers,
                (_, true, None) => Takes::Lines,
                (_, _, Some(_)) => Takes::Number,
                _ => Takes::Text,
            }),
            From::MainPlace if channel == Some(Channel::Gem) => ("/terms/main_place".into(), Takes::Text),
            From::MainPlace => (own(), Takes::Text),
            From::Value => number("/value_cr"),
            From::Warranty => whole("/warranty_months"),
            From::Delivery => whole("/delivery_days"),
            From::BidValidity => whole("/terms/bid_validity_days"),
            From::PaymentDays => whole("/terms/payment_days"),
            From::Milestones => ("/terms/milestones".into(), Takes::Numbers),
            From::EmdPct => number("/terms/emd_pct"),
            From::PbgPct => number("/terms/pbg_pct"),
            From::OmPeriod => whole("/om_months"),
            From::OmStart => ("/om_after_warranty".into(), Takes::AfterOrAlongside),
            From::Ra => yes_no("/terms/ra"),
            From::RaRule => ("/terms/ra_rule".into(), Takes::Choice),
            From::Contract(id) => number(&format!("/terms/contract/{id}")),
            From::Formula(id) => number(&format!("/ratio_overrides/{id}")),
            From::Local(Local::Margin) => number("/terms/local_content/margin_pct"),
            From::FollowsLocalPolicy => yes_no("/terms/local_content/follows"),
            From::Divisible => yes_no("/terms/local_content/divisible"),
            From::TechnologyTransfer => yes_no("/terms/technology_transfer"),
            From::WarrantySupport => yes_no("/warranty_support"),
            // The amount of the EMD follows from its percentage.
            From::EmdAmount | From::Department | From::Items | From::ItemWarranty | From::Local(_) => return None,
        })
    }

    /// The formula whose ratio this blank asks for.
    pub(crate) fn formula_of<'a>(&self, slot: &'a Slot) -> Option<&'a str> {
        if let From::Formula(id) = &slot.from { Some(id) } else { None }
    }

    /// The page where the officer enters a blank that has no place of its own in the project.
    pub(crate) fn entered_on(&self, slot: Option<&Slot>) -> &'static str {
        match slot.map(|s| (&s.from, s.from_items.is_some())) {
            None | Some((From::Department, _)) => "department",
            Some((From::Items | From::ItemWarranty, _) | (_, true)) => "items",
            _ => "word",
        }
    }

    /// Blanks that the sections of this draft can show, but do not need.
    pub(crate) fn optional_in(&self, d: &Draft) -> Vec<&Slot> {
        let mut ids: BTreeSet<&str> = BTreeSet::new();
        for s in d.sections() {
            ids.extend(self.entries().filter(|e| e.id == s.id).flat_map(|e| &e.slots).map(String::as_str));
            for c in &s.clauses {
                ids.extend(self.clause(&c.id).text.iter().flat_map(|p| BLANK.captures_iter(&p.text)).filter(|m| m.get(1).is_none()).filter_map(|m| m.get(2)).map(|m| m.as_str()));
            }
        }
        self.slots.iter().filter(|s| s.optional && ids.contains(s.id.as_str())).collect()
    }

    pub(crate) fn slot(&self, id: &str) -> &Slot {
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
    /// Sorted: the fields first, then what belongs to this bid, then the usual answers.
    pub missing: Vec<MissingSlot>,
    /// Every value that the draft shows, with its origin.
    pub filled: Vec<FilledValue>,
    /// The project with the usual answers of the profile. The checks of the document need it.
    #[serde(skip)]
    pub project: Project,
    /// Sections without text, by id.
    pub not_written: Vec<String>,
    /// Points of the GeM terms that no rule row confirms.
    pub not_confirmed: Vec<String>,
    pub findings: Vec<Finding>,
    pub notes: Vec<String>,
    /// Why the publish copy cannot be made. Empty: nothing stops it.
    pub blocked: Vec<String>,
    /// Words of the body with its schedules. The bidder forms are counted apart.
    pub words: usize,
    pub form_words: usize,
    /// The words of the body that fit the most pages of this tier. A stand-in until pages can be counted.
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
    /// Where the body names another section. The Word file makes links of them.
    #[serde(skip)]
    pub(crate) links: Vec<Reference>,
    /// How many of the last lines of the body are the contents list.
    #[serde(skip)]
    pub(crate) entries: usize,
}

/// The number of another section, in one paragraph of a body.
#[derive(Debug, Clone)]
pub(crate) struct Reference {
    pub paragraph: usize,
    pub at: Range<usize>,
    /// The number of the section.
    pub to: String,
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
    pub ask: Ask,
    /// Numbers of the sections that need it.
    pub sections: Vec<String>,
}

impl DraftSection {
    fn heading(&self) -> String {
        match self.number.as_str() {
            "" => self.title.clone(),
            n if n.contains(' ') => format!("{n}. {}", self.title),
            n => format!("{n} {}", self.title),
        }
    }
}

impl Draft {
    pub fn sections(&self) -> impl Iterator<Item = &DraftSection> {
        self.parts.iter().flat_map(|p| &p.sections)
    }

    /// Small documents have no contents list.
    pub fn has_contents(&self) -> bool {
        self.sections().any(|s| s.entries > 0)
    }

    /// The draft as plain text. The checks read this.
    pub fn text(&self) -> String {
        lines(&self.parts, "", "")
    }

    pub fn markdown(&self) -> String {
        lines(&self.parts, "## ", "### ")
    }
}

fn lines(parts: &[DraftPart], part: &str, section: &str) -> String {
    let mut out = Vec::new();
    for p in parts {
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

/// The lines for the bidder and the frame of a table are not words.
fn words(text: &str) -> usize {
    text.split_whitespace().filter(|w| w.chars().any(char::is_alphanumeric)).count()
}

// ---------- the draft ----------

enum Answer {
    Text(String),
    Missing,
    /// The rules ask for none, so there is nothing to enter.
    NotDue,
    /// The question does not come up.
    NotAsked,
}

/// What decides whether a clause, paragraph or form is used.
#[derive(Clone, Copy)]
struct Facts {
    emd_due: bool,
    pbg_due: bool,
    ra: Option<bool>,
    channel: Channel,
    state_buyer: bool,
    local_policy: bool,
    local_preference: bool,
    local_split: bool,
    local_certificate: bool,
    class_2_certificate: bool,
    billing_cycle: bool,
    warranty_support: bool,
}

impl Facts {
    fn hold(&self, when: Option<When>) -> bool {
        match when {
            None => true,
            Some(When::EmdDue) => self.emd_due,
            Some(When::EmdNotDue) => !self.emd_due,
            Some(When::PbgDue) => self.pbg_due,
            Some(When::PbgNotDue) => !self.pbg_due,
            Some(When::RaYes) => self.ra == Some(true),
            Some(When::RaNo) => self.ra == Some(false),
            Some(When::OnGem) => self.channel == Channel::Gem,
            Some(When::OutsideGem) => self.channel != Channel::Gem,
            Some(When::StateBuyer) => self.state_buyer,
            Some(When::LocalPolicy) => self.local_policy,
            Some(When::LocalPreference) => self.local_preference,
            Some(When::LocalSplit) => self.local_split,
            Some(When::LocalCertificate) => self.local_certificate,
            Some(When::Class2Certificate) => self.class_2_certificate,
            Some(When::BillingCycle) => self.billing_cycle,
            Some(When::WarrantySupport) => self.warranty_support,
        }
    }
}

/// Everything needed to fill the blanks of one project.
struct Filler<'a> {
    data: &'a Data,
    templates: &'a Templates,
    project: &'a Project,
    kind: &'a str,
    choices: &'a Choices,
    local: Option<LocalPolicy>,
    document: &'a DocumentChoices,
    profile: Option<&'a Profile>,
    figures: Vec<Figure>,
    /// The items with their requirements. Empty: the project gives none.
    items: Vec<ItemSpec>,
    facts: Facts,
    /// Blanks that the draft uses.
    used: BTreeSet<String>,
    missing: Vec<MissingSlot>,
    filled: Vec<FilledValue>,
    from_profile: BTreeSet<String>,
    /// Topics for which the rules ask for nothing, with their rows, and whether all are verified.
    not_due: Vec<(Topic, String, bool)>,
    /// What a rule row gives: value, row, and whether it is verified.
    rule_values: Vec<(RuleValue, f64, String, bool)>,
    /// The row from which the engine works out the PBG period.
    pbg_row: Option<crate::document::PbgRow>,
    not_confirmed: Vec<String>,
    unverified_rows: BTreeSet<String>,
    /// Rows of values that were printed and not marked yet.
    marks: Vec<String>,
    notes: Vec<String>,
    /// Section id -> number, for every section that is used.
    numbers: BTreeMap<&'a str, String>,
}

/// One line without control characters, so that an answer cannot add a heading or a row,
/// or a character that a Word file cannot hold.
pub(crate) fn one_line(s: &str) -> String {
    let unseen = |c: char| (c.is_control() && !c.is_whitespace()) || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fffe}' | '\u{ffff}');
    s.replace(unseen, "").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A number without needless zeros, exact to `places`.
pub(crate) fn plain(x: f64, places: usize) -> String {
    let s = format!("{x:.places$}");
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

/// Exact to the rupee, so that the checks find no difference from the project's own figure.
pub fn money(crore: f64) -> String {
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

/// An answer from a list of answers by blank.
pub(crate) fn entered(slot: &Slot, values: &BTreeMap<String, serde_json::Value>) -> Result<Option<String>, String> {
    use serde_json::Value;
    let Some(v) = values.get(&slot.id) else { return Ok(None) };
    if matches!(slot.from, From::MainPlace | From::Seat)
        && let Some(e) = crate::legal_place::place_error(&Some(v.as_str().map_or_else(|| if v.is_null() { String::new() } else { "0".into() }, String::from)))
    {
        return Err(format!("{}: {e}", slot.id));
    }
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
        (Value::Number(n), unit) => match (n.as_f64(), unit) {
            (Some(x), Some(SlotUnit::Percent)) if !(0.0..=100.0).contains(&x) => wrong("a percentage from 0 to 100"),
            (Some(x), Some(SlotUnit::Days | SlotUnit::Months | SlotUnit::Years)) if x <= 0.0 => wrong("more than zero"),
            // Nothing of something that is optional is the same as leaving it out.
            (Some(x), Some(_)) if x == 0.0 && slot.optional => Ok(None),
            (Some(x), Some(SlotUnit::Number)) if slot.in_table && x.fract() != 0.0 => wrong("a whole number"),
            (Some(x), _) if x >= 0.0 => Ok(Some(with_unit(x, unit))),
            _ => wrong("a number that is not below zero"),
        },
        (Value::String(s), _) if s.trim().is_empty() => Ok(None),
        // One number for each row of a table.
        (Value::Array(a), Some(_)) if slot.in_table => {
            let one = |x: &Value| if x.is_array() { wrong("a list of numbers") } else { entered(slot, &BTreeMap::from([(slot.id.clone(), x.clone())])) };
            let all: Vec<String> = a.iter().map(one).collect::<Result<Vec<_>, _>>()?.into_iter().flatten().collect();
            Ok((!all.is_empty()).then(|| all.join("; ")))
        }
        (_, Some(_)) => wrong(if slot.in_table { "a number, or a list of numbers" } else { "a number" }),
        (Value::String(s), None) => Ok(Some(s.clone())),
        (Value::Array(a), None) if a.iter().all(Value::is_string) => {
            let items: Vec<String> = a.iter().filter_map(Value::as_str).map(one_line).filter(|x| !x.is_empty()).collect();
            Ok(Some(items.join("; ")))
        }
        _ => wrong("text or a list of texts"),
    }
}

impl<'a> Filler<'a> {
    fn answer(&self, slot: &Slot) -> Result<Answer, String> {
        let number = |x: Option<f64>| x.map(|x| with_unit(x, slot.unit));
        let whole = |x: Option<u32>| number(x.map(f64::from));
        let choice = |key: &str| slot.choices.get(key).cloned().unwrap_or_else(|| key.to_string());
        let c = self.choices;
        let text = match &slot.from {
            From::User => self.entered(slot)?,
            From::Known(k) => match self.entered(slot)? {
                None => self.known(*k, slot),
                entered => entered,
            },
            From::Title => self.entered(slot)?.map(|t| self.profile.and_then(|p| p.title(&t, self.project)).unwrap_or(t)),
            From::Department => self.profile.map(|p| p.name.clone()),
            From::Value => Some(money(self.project.value_cr)),
            From::Items if self.project.items.is_empty() => None,
            From::Items => Some(self.project.items.iter().map(|(i, q)| format!("{i}: {}", plain(*q, 4))).collect::<Vec<_>>().join("; ")),
            From::Warranty => whole(self.project.warranty_months),
            From::ItemWarranty => {
                let own = self.project.item_warranty_months.iter().filter(|(_, m)| Some(**m) != self.project.warranty_months);
                Some(own.map(|(i, m)| format!("{i}: {}", with_unit(f64::from(*m), Some(SlotUnit::Months)))).collect::<Vec<_>>().join("; "))
            }
            From::Delivery => whole(self.project.delivery_days),
            From::BidValidity => whole(c.bid_validity_days),
            From::PaymentDays => whole(c.payment_days),
            From::Milestones if c.milestones.is_empty() => None,
            From::Milestones => Some(c.milestones.iter().map(|x| with_unit(*x, Some(SlotUnit::Percent))).collect::<Vec<_>>().join("; ")),
            From::EmdPct | From::EmdAmount if !self.facts.emd_due => return Ok(Answer::NotDue),
            From::PbgPct | From::PbgValidity if !self.facts.pbg_due => return Ok(Answer::NotDue),
            From::EmdPct => c.emd_pct.map(|x| with_unit(x, Some(SlotUnit::Percent))),
            From::EmdAmount => c.emd_pct.map(|x| money(self.project.value_cr * x / 100.0)),
            From::PbgPct => c.pbg_pct.map(|x| with_unit(x, Some(SlotUnit::Percent))),
            From::PbgValidity => match self.entered(slot)? {
                None => whole(crate::document::pbg_months(self.data, self.project)?),
                entered => entered,
            },
            From::OmPeriod | From::OmStart if !crate::document::needs_om(self.project) => return Ok(Answer::NotAsked),
            From::OmPeriod => whole(self.project.om_months),
            From::OmStart => self.project.om_after_warranty.map(|x| choice(if x { "after" } else { "alongside" })),
            From::Ra => c.ra.map(|x| choice(&x.to_string())),
            From::RaRule if c.ra != Some(true) => return Ok(Answer::NotAsked),
            From::RaRule => c.ra_rule.map(|x| choice(match x {
                RaRule::Half => "half",
                RaRule::H1 => "h1",
            })),
            From::MainPlace if c.channel == Channel::Gem => c.main_place.clone(),
            From::MainPlace | From::Seat => match self.entered(slot)? {
                None => legal_city(self.data, c).city,
                entered => entered,
            },
            From::Contract(id) => number(c.contract.get(id).copied()),
            From::Formula(id) => self.figure(id),
            From::Local(what) => self.local.as_ref().and_then(|l| match what {
                Local::Minimum => Some(l.limits()),
                Local::Notified => l.notified(),
                Local::Margin => number(l.margin.as_ref().map(|x| x.value)),
                Local::Share => number(l.lowest_share.as_ref().map(|x| x.value)),
                Local::Penalty => number(l.penalty.as_ref().map(|x| x.value)),
            }),
            From::FollowsLocalPolicy => local::follows(c).map(|x| choice(&x.to_string())),
            From::Divisible => c.local_content.as_ref().and_then(|l| l.divisible).map(|x| choice(&x.to_string())),
            From::TechnologyTransfer => c.technology_transfer.map(|x| choice(&x.to_string())),
            From::WarrantySupport => self.project.warranty_support.map(|x| choice(&x.to_string())),
        };
        Ok(match text.map(|t| one_line(&t)).filter(|t| !t.is_empty()) {
            Some(t) => Answer::Text(t),
            None => match self.rule_value(slot) {
                Some((x, ..)) => Answer::Text(with_unit(*x, slot.unit)),
                None => Answer::Missing,
            },
        })
    }

    fn rule_value(&self, slot: &Slot) -> Option<(&f64, &str, bool)> {
        self.rule_values.iter().find(|(r, ..)| Some(*r) == slot.rule).map(|(_, x, row, verified)| (x, row.as_str(), *verified))
    }

    /// What the other fields of the project say on this blank.
    fn known(&self, k: Known, slot: &Slot) -> Option<String> {
        let p = self.project;
        let names = |all: Vec<&String>| (!all.is_empty()).then(|| all.into_iter().map(|n| one_line(n)).collect::<Vec<_>>().join("; "));
        let found = match k {
            Known::BidDate => {
                let mut day: Vec<&str> = self.choices.bid_date.split('-').collect();
                day.reverse();
                Some(day.join("."))
            }
            Known::PlaceCount => (!p.places.is_empty()).then(|| p.places.len().to_string()),
            Known::PlaceNames => names(p.places.iter().map(|x| &x.name).collect()),
            // It is a table.
            Known::PlaceQuantities => None,
            Known::ItemNames => names(p.items.keys().collect()),
            Known::Requirements => (!self.items.is_empty()).then(String::new),
            Known::DeliveryPeriod => p.delivery_days.map(|d| with_unit(d.into(), Some(SlotUnit::Days))),
            Known::OmService => p.om_months.filter(|m| *m > 0).map(|m| with_unit(m.into(), Some(SlotUnit::Months))),
        }?;
        match slot.see.as_ref().and_then(|s| Some(s.text.replace("{section}", self.numbers.get(s.section.as_str())?))) {
            Some(there) => Some(there),
            None => Some(found),
        }
    }

    /// Where a printed value comes from, what it rests on, and whether that is verified.
    fn origin(&self, slot: &Slot) -> (Origin, Option<String>, bool) {
        let topic = match slot.from {
            From::EmdPct | From::EmdAmount if !self.facts.emd_due => Some(Topic::Emd),
            From::PbgPct | From::PbgValidity if !self.facts.pbg_due => Some(Topic::Pbg),
            _ => None,
        };
        if let Some(t) = topic {
            return match self.not_due.iter().find(|(x, ..)| *x == t) {
                Some((_, rows, verified)) => (Origin::Rule, Some(rows.clone()), *verified),
                None => (Origin::Field, None, true),
            };
        }
        if self.from_profile.contains(&slot.id) || slot.from == From::Department {
            return (Origin::Profile, None, true);
        }
        let typed = self.document.values.get(&slot.id).is_some_and(|v| !v.is_null() && v != "");
        match &slot.from {
            From::Formula(id) => (Origin::Formula, Some(id.clone()), true),
            From::EmdAmount => (Origin::Formula, None, true),
            From::PbgValidity if !typed => match &self.pbg_row {
                Some(row) if row.binding => (Origin::Formula, Some(format!("with rule {}", row.id)), row.verified),
                Some(row) => (Origin::Formula, Some("with the usual time after the last obligation, not a rule for this buyer".into()), row.verified),
                None => (Origin::Formula, None, true),
            },
            From::Local(what) => self.local_origin(*what),
            From::PaymentDays if self.choices.payment_days.is_some() => (Origin::Field, None, true),
            From::Known(_) if !typed => (Origin::WorkedOut, None, true),
            From::MainPlace | From::Seat if !typed && (slot.from == From::Seat || self.choices.channel != Channel::Gem) => {
                (Origin::WorkedOut, Some(legal_city(self.data, self.choices).rests_on), true)
            }
            _ => match self.rule_value(slot).filter(|_| !typed) {
                Some((_, row, verified)) => (Origin::Rule, Some(row.into()), verified),
                None => (Origin::Field, None, true),
            },
        }
    }

    /// The rows behind a value of the policy on local content.
    fn local_origin(&self, what: Local) -> (Origin, Option<String>, bool) {
        let Some(l) = &self.local else { return (Origin::Field, None, true) };
        let from: Vec<&local::FromRow> = match what {
            Local::Minimum => vec![&l.class_1, &l.class_2],
            Local::Margin => l.margin.iter().collect(),
            Local::Share => l.lowest_share.iter().collect(),
            Local::Penalty => l.penalty.iter().collect(),
            Local::Notified => Vec::new(),
        };
        let rows: Vec<&str> = from.iter().filter_map(|x| x.row.as_deref()).collect();
        if rows.is_empty() { (Origin::Field, None, true) } else { (Origin::Rule, Some(rows.join(", ")), from.iter().all(|x| x.verified)) }
    }

    fn list_filled(&mut self, slot: &Slot, value: &str, origin: (Origin, Option<String>, bool)) {
        if !self.filled.iter().any(|f| f.slot == slot.id) {
            self.filled.push(FilledValue { slot: slot.id.clone(), label: slot.label.clone(), value: value.into(), origin: origin.0, detail: origin.1, verified: origin.2 });
        }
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
        entered(slot, &self.document.values)
    }

    /// The value to print, or its mark. A missing one is listed.
    fn value(&mut self, id: &str, at: &str) -> Result<String, String> {
        let slot = self.templates.slot(id);
        let new = self.used.insert(id.to_string());
        Ok(match self.answer(slot)? {
            Answer::Text(t) => {
                let origin = self.origin(slot);
                self.list_filled(slot, &t, origin.clone());
                // The mark stands once, below the paragraph that first uses the value.
                let row = if slot.from == From::PbgValidity { self.pbg_row.as_ref().map(|r| r.id.clone()) } else { origin.1 };
                for row in row.iter().filter(|_| !origin.2).flat_map(|r| r.split(", ")) {
                    if new && !self.marks.iter().any(|m| m == row) {
                        self.marks.push(row.into());
                    }
                    self.unverified_rows.insert(row.into());
                }
                t
            }
            Answer::NotDue | Answer::NotAsked => {
                let words = self.templates.sections.texts.not_due.clone();
                let origin = self.origin(slot);
                self.list_filled(slot, &words, origin);
                words
            }
            Answer::Missing => {
                // Only while the other one is open too.
                let slot = match slot.asked_as.as_ref().map(|id| self.templates.slot(id)) {
                    Some(other) if matches!(self.answer(other)?, Answer::Missing) => other,
                    _ => slot,
                };
                if matches!(slot.from, From::MainPlace | From::Seat) {
                    self.list_missing_place(at);
                } else {
                    self.list_missing(slot, at);
                }
                if slot.from == From::PbgValidity {
                    self.list_missing_periods(at);
                }
                fill(&self.templates.sections.texts.missing, &slot.label)
            }
        })
    }

    /// The PBG period is worked out from other answers, so those are asked for as well.
    fn list_missing_periods(&mut self, at: &str) {
        let p = self.project;
        let om = crate::document::needs_om(p);
        let open = [
            (From::Delivery, p.delivery_days.is_none()),
            (From::Warranty, crate::document::warranty_open(p)),
            (From::OmPeriod, om && p.om_months.is_none()),
            (From::OmStart, om && p.om_after_warranty.is_none()),
        ];
        for from in open.into_iter().filter(|(_, open)| *open).map(|(from, _)| from) {
            if let Some(slot) = self.templates.slots.iter().find(|s| s.from == from) {
                self.list_missing(slot, at);
            }
        }
    }

    /// The note on a usual city that is only a suggestion. It names what the city was filled in for.
    fn note_suggested_city(&mut self) {
        let usual = legal_city(self.data, self.choices);
        let ours = |id: &str| matches!(self.templates.slot(id).from, From::MainPlace | From::Seat);
        let labels: Vec<&str> = self.filled.iter().filter(|f| f.origin == Origin::WorkedOut && ours(&f.slot)).map(|f| f.label.as_str()).collect();
        if let Some(city) = usual.city.filter(|_| usual.confirm && !labels.is_empty()) {
            let note = self.data.legal_defaults.note(&labels.join(" and "), &one_line(&city), &usual.rests_on);
            self.notes.push(note);
        }
        // On GeM, the same usual answer is the main place of business, which decides nothing here.
        let courts = self.filled.iter().find(|f| f.origin == Origin::Profile && self.templates.slot(&f.slot).from == From::MainPlace);
        if let Some(f) = courts.filter(|_| self.choices.channel != Channel::Gem) {
            let city = legal_city(self.data, self.choices).city;
            if !city.is_some_and(|c| self.data.legal_defaults.same_city(&c, &f.value)) {
                self.notes.push(format!("{}: {} is the usual answer in the profile. On GeM, that answer is the main place of business. Confirm that the courts of this bid are there.", f.label, f.value));
            }
        }
    }

    /// The seat and the courts follow from where the office is, so that is asked for.
    fn list_missing_place(&mut self, at: &str) {
        for f in legal_city(self.data, self.choices).missing {
            let q = self.data.legal_defaults.question(f);
            self.list_open(f.id(), &q.label, &q.question, true, Ask::First, at);
        }
        // On GeM, the main place of business is asked for.
        if self.choices.channel == Channel::Gem
            && let Some(slot) = self.templates.slots.iter().find(|s| s.from == From::MainPlace)
        {
            self.list_missing(slot, at);
        }
    }

    fn list_missing(&mut self, slot: &Slot, at: &str) {
        let from_project = !slot.from.asked();
        let ask = match slot {
            Slot { usual: true, .. } => Ask::Usual,
            Slot { first: true, .. } => Ask::First,
            // A ratio is set for each bid.
            Slot { from: From::Formula(_) | From::Divisible | From::TechnologyTransfer, .. } => Ask::ThisBid,
            _ if from_project => Ask::First,
            _ => Ask::ThisBid,
        };
        self.list_open(&slot.id, &slot.label, &slot.question, from_project, ask, at);
    }

    fn list_open(&mut self, slot: &str, label: &str, question: &str, from_project: bool, ask: Ask, at: &str) {
        let place = if at.is_empty() { "Title" } else { at }.to_string();
        match self.missing.iter_mut().find(|m| m.label == label) {
            Some(m) if m.sections.contains(&place) => {}
            Some(m) => m.sections.push(place),
            None => self.missing.push(MissingSlot { slot: slot.into(), label: label.into(), question: question.into(), from_project, ask, sections: vec![place] }),
        }
    }

    /// The words on a point of an item, or its mark. An open one is listed.
    fn of_item(&mut self, slot: &str, words: &Result<String, OpenPoint>, at: &str) -> String {
        match words {
            Ok(t) => t.clone(),
            Err(open) => {
                self.list_open(slot, &open.label, &open.question, true, Ask::First, at);
                fill(&self.templates.sections.texts.missing, &open.label)
            }
        }
    }

    /// The items as this blank shows them.
    fn item_tables(&mut self, slot: &str, kind: ItemTable, at: &str) -> Vec<String> {
        let texts = &self.templates.library.texts;
        let items = self.items.clone();
        if kind == ItemTable::Included {
            return Vec::new();
        }
        if kind != ItemTable::Specification {
            let columns = if kind == ItemTable::Price { texts.price_columns.as_slice() } else { texts.boq_columns.as_slice() };
            let rows: Vec<Vec<String>> = items.iter().enumerate().map(|(n, i)| vec![(n + 1).to_string(), i.name.clone(), i.quantity.clone(), self.of_item(slot, &i.unit, at)]).collect();
            return vec![items::table(columns, rows)];
        }
        let mut out = Vec::new();
        for (n, i) in items.iter().enumerate() {
            let mut line = texts.item.replace("{n}", &(n + 1).to_string()).replace("{quantity}", &i.quantity).replace("{unit}", &self.of_item(slot, &i.unit, at)).replace("{item}", &i.name);
            if i.unconfirmed {
                line += &format!(" {}", texts.not_confirmed.replace("{item}", &i.name));
            }
            out.push(line);
            match i.rows.as_slice() {
                // There is nothing yet to put in a table.
                [(label, words)] if label.is_empty() => out.push(self.of_item(slot, words, at)),
                rows => {
                    let rows: Vec<Vec<String>> = rows.iter().enumerate().map(|(n, (label, words))| vec![(n + 1).to_string(), label.clone(), self.of_item(slot, words, at)]).collect();
                    out.push(items::table(&texts.specification_columns, rows));
                }
            }
        }
        out
    }

    /// The table in which the bidder answers each requirement.
    fn requirement_table(&mut self, columns: &[String], at: &str) -> String {
        let mut rows = Vec::new();
        for i in self.items.clone() {
            for (label, words) in &i.rows {
                let words = self.of_item("item_specification", words, at);
                rows.push(vec![i.name.clone(), if label.is_empty() { words } else { format!("{label}: {words}") }]);
            }
        }
        items::table(columns, rows)
    }

    /// The answers for one column of a table. An empty one keeps its place.
    fn column(&self, slot: &Slot) -> Result<Vec<String>, String> {
        use serde_json::Value;
        let list: Vec<String> = match self.document.values.get(&slot.id).filter(|_| slot.from == From::User) {
            Some(Value::Array(a)) => {
                let one = |x: &Value| entered(slot, &BTreeMap::from([(slot.id.clone(), x.clone())])).map(|x| x.map_or_else(String::new, |t| one_line(&t)));
                a.iter().map(one).collect::<Result<_, _>>()?
            }
            _ if slot.from == From::Milestones => self.choices.milestones.iter().map(|x| with_unit(*x, Some(SlotUnit::Percent))).collect(),
            _ => match self.answer(slot)? {
                Answer::Text(t) => vec![t],
                _ => Vec::new(),
            },
        };
        if list.iter().any(|x| x.contains('|')) {
            return Err(format!("The answer for '{}' goes into a table, so it cannot hold the sign '|'", slot.id));
        }
        Ok(if list.iter().all(String::is_empty) { Vec::new() } else { list })
    }

    /// A table with a row for each answer. An answer that does not fit the rows is asked again:
    /// nothing is moved to another row or used twice.
    fn answers_table(&mut self, p: &Paragraph, at: &str) -> Result<String, String> {
        let slots: Vec<&Slot> = p.per_answer.iter().map(|id| self.templates.slot(id)).collect();
        let mut columns: Vec<Vec<String>> = slots.iter().map(|s| self.column(s)).collect::<Result<_, _>>()?;
        // The names of the rows can be typed as one text. An empty part keeps its row. The other
        // columns need a list, because a semicolon can also stand inside one answer.
        if self.document.values.get(&slots[0].id).is_some_and(serde_json::Value::is_string) {
            let typed = columns[0].join("; ");
            columns[0] = typed.trim_end_matches([';', ' ']).split(';').map(|x| x.trim().to_string()).collect();
            if columns[0].iter().all(String::is_empty) {
                columns[0].clear();
            }
        }
        let rows = match columns[0].len() {
            0 => columns.iter().map(Vec::len).max().unwrap_or(0).max(1),
            n => n,
        };
        let mut cells = Vec::new();
        for (slot, mut list) in slots.iter().zip(columns) {
            if list.len() == 1 && rows > 1 && matches!(slot.unit, Some(SlotUnit::Days | SlotUnit::Months | SlotUnit::Years)) {
                list = vec![list[0].clone(); rows];
            }
            if list.len() == rows && list.iter().all(|x| !x.is_empty()) {
                self.value(&slot.id, at)?;
                cells.push(list);
                continue;
            }
            self.used.insert(slot.id.clone());
            self.list_missing(slot, at);
            let mark = fill(&self.templates.sections.texts.missing, &slot.label);
            if list.len() == rows {
                cells.push(list.into_iter().map(|x| if x.is_empty() { mark.clone() } else { x }).collect());
                continue;
            }
            if !list.is_empty() {
                let answers = if list.len() == 1 { "answer" } else { "answers" };
                let of = if rows == 1 { "row" } else { "rows" };
                let line = format!("{}: {} {answers} for {rows} {of} of the table. Give a list with one for each row.", slot.label, list.len());
                if !self.notes.contains(&line) {
                    self.notes.push(line);
                }
            }
            cells.push(vec![mark; rows]);
        }
        let mut lines: Vec<String> = p.text.lines().take(2).map(String::from).collect();
        lines.extend((0..rows).map(|n| format!("| {} | {} |", n + 1, cells.iter().map(|c| c[n].as_str()).collect::<Vec<_>>().join(" | "))));
        Ok(lines.join("\n"))
    }

    fn fields(&mut self, ids: &[String], at: &str) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for id in ids {
            let slot = self.templates.slot(id);
            let own = !matches!(self.entered(slot), Ok(None));
            if !own && matches!(slot.from, From::Known(Known::PlaceNames | Known::PlaceQuantities)) && slot.see.is_none() {
                let rows = answers::place_rows(self.project);
                if !rows.is_empty() {
                    self.used.insert(id.clone());
                    self.list_filled(slot, &count(self.project.places.len(), "place", "places").unwrap_or_default(), (Origin::Field, None, true));
                    if !slot.columns.is_empty() {
                        out.push(items::table(&slot.columns, rows));
                    }
                    continue;
                }
            }
            if !own && !slot.made_of.is_empty() {
                self.used.insert(id.clone());
                let mut parts = Vec::new();
                for x in &slot.made_of {
                    let settled = x.gem_shows && self.choices.channel == Channel::Gem && matches!(self.answer(self.templates.slot(&x.slot))?, Answer::Missing);
                    if !settled && x.with.as_ref().is_none_or(|s| self.numbers.contains_key(s.as_str())) {
                        parts.push(format!("{}: {}", self.templates.slot(&x.slot).label, self.value(&x.slot, at)?));
                    }
                }
                let line = parts.join("; ");
                // With an open part, it is still a question.
                if !slot.made_of.iter().any(|x| self.missing.iter().any(|m| m.slot == x.slot)) {
                    self.list_filled(slot, &line, (Origin::WorkedOut, None, true));
                }
                out.push(format!("{}: {line}", slot.label));
                continue;
            }
            if let Some(kind) = slot.from_items.filter(|_| !self.items.is_empty()) {
                out.extend(self.item_tables(id, kind, at));
                let library = kind != ItemTable::Boq && self.project.specifications.values().any(|s| s.item.is_some());
                self.list_filled(slot, &count(self.items.len(), "item", "items").unwrap_or_default(), (if library { Origin::Library } else { Origin::Field }, None, true));
                // An answer of the officer's own is an addition to the list.
                if !slot.from.asked() || matches!(self.answer(slot)?, Answer::Missing) {
                    self.used.insert(id.clone());
                    continue;
                }
            }
            match self.answer(slot)? {
                Answer::NotAsked => continue,
                Answer::Missing if slot.optional => continue,
                _ => {}
            }
            out.push(format!("{}: {}", slot.label, self.value(id, at)?));
        }
        out.extend(self.mark(Vec::new()));
        Ok(out)
    }

    /// One mark for what is not verified: these ids, and the rows of the values printed since the last mark.
    fn mark(&mut self, mut ids: Vec<String>) -> Option<String> {
        ids.append(&mut self.marks);
        (!ids.is_empty()).then(|| fill(&self.templates.sections.texts.not_verified, &ids.join(", ")))
    }

    fn applies(&self, c: &Clause, kind: &str) -> bool {
        self.facts.hold(c.when) && c.types.iter().any(|t| t == kind)
    }

    /// The clause text with every blank filled. A paragraph that names a section which is
    /// not in this document is left out, and the user is told. So is one with an optional
    /// blank that has no value.
    fn clause_text(&mut self, c: &Clause, at: &str, refers: &mut Vec<String>, links: &mut Vec<Reference>) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for p in &c.text {
            if !self.facts.hold(p.when) || !(p.types.is_empty() || p.types.iter().any(|t| t == self.kind)) {
                continue;
            }
            if let Some((slot, want)) = &p.answer {
                let given = self.value(slot, at)?;
                if matches!(self.answer(self.templates.slot(slot))?, Answer::Missing) {
                    // The question is shown once, not at every paragraph that depends on it.
                    if out.last() != Some(&given) {
                        out.push(given);
                    }
                    continue;
                }
                if self.templates.slot(slot).choices.get(want) != Some(&given) {
                    continue;
                }
            }
            if !p.per_requirement.is_empty() && !self.items.is_empty() {
                out.push(self.requirement_table(&p.per_requirement, at));
                continue;
            }
            if !p.per_answer.is_empty() {
                out.push(self.answers_table(p, at)?);
                continue;
            }
            let paragraph = &p.text;
            let mut empty = false;
            for m in BLANK.captures_iter(paragraph).filter(|m| m.get(1).is_none()) {
                let slot = self.templates.slot(&m[2]);
                empty |= slot.optional && matches!(self.answer(slot)?, Answer::Missing);
            }
            if empty {
                out.extend(p.without.clone());
                continue;
            }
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
                    links.push(Reference { paragraph: out.len(), at: text.len()..text.len() + number.len(), to: number.clone() });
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

    /// Sets the GeM terms beside the department's own clause. Only figures can be compared
    /// by the engine, so the user compares the words.
    fn compare(&mut self, c: &Clause) -> Result<(), String> {
        for point in &c.gem_points {
            let found = cover(self.data, self.project, point)?;
            for r in found.rows.iter().filter(|r| self.data.terms.level(r.level).is_some_and(|l| l.channel == Some(Channel::Gem))) {
                self.notes.push(format!("Compare your own clause '{}' with the GeM terms ({}): {}", c.title, r.id, r.message));
            }
        }
        Ok(())
    }

    /// Tells the user about an own figure that the draft does not show, because it points to the GeM terms.
    fn unused_figures(&mut self, c: &Clause, section: &str) {
        for id in c.text.iter().flat_map(|t| BLANK.captures_iter(&t.text)).filter(|m| m.get(1).is_none()).map(|m| m[2].to_string()) {
            let slot = self.templates.slot(&id);
            if let From::Contract(figure) = &slot.from
                && self.choices.contract.contains_key(figure)
                && !self.from_profile.contains(&slot.id)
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
    is_forms: bool,
    number: String,
    title: &'a str,
    sections: Vec<Chosen<'a>>,
}

/// The sections of this document, numbered. A dropped section leaves no gap.
fn choose<'a>(t: &'a Templates, tier: &str, kind: &str, modules: &[String], facts: Facts) -> Vec<ChosenPart<'a>> {
    let fits_alone = |s: &SectionEntry| {
        let has = |m: &String| modules.contains(m);
        let modules_fit = s.modules.is_empty() || if s.all_modules { s.modules.iter().all(has) } else { s.modules.iter().any(has) };
        let asked_for = modules_fit || (s.warranty_support && facts.warranty_support);
        s.tiers.iter().any(|x| x == tier) && s.types.iter().any(|x| x == kind) && s.channel.is_none_or(|c| c == facts.channel) && facts.hold(s.when) && asked_for
    };
    let fits = |s: &SectionEntry| fits_alone(s) && (s.only_with.is_empty() || t.entries().any(|o| s.only_with.contains(&o.id) && fits_alone(o)));
    if let Some(order) = t.sections.fixed_order.get(tier) {
        let entries: Vec<&SectionEntry> = order.iter().filter_map(|id| t.entries().find(|s| s.id == *id)).filter(|s| fits(s)).collect();
        let is_form = |s: &SectionEntry| t.parts_numbered(Numbering::Annexure).any(|f| f.id == s.id);
        let wanted = |s: &SectionEntry| entries.iter().any(|o| o.refers.contains(&s.id));
        let (forms, body): (Vec<&SectionEntry>, Vec<&SectionEntry>) = entries.iter().copied().filter(|s| !is_form(s) || wanted(s)).partition(|s| is_form(s));
        let mut n = 0;
        let mut part = |is_forms: bool, entries: Vec<&'a SectionEntry>| {
            let sections = entries.into_iter().map(|entry| {
                n += 1;
                Chosen { entry, number: n.to_string() }
            });
            ChosenPart { is_forms, number: String::new(), title: "", sections: sections.collect() }
        };
        return [part(false, body), part(true, forms)].into_iter().filter(|p| !p.sections.is_empty()).collect();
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
        out.push(ChosenPart { is_forms: p.number == Numbering::Annexure, number: if p.number == Numbering::Plain { part_no.to_string() } else { String::new() }, title: &p.title, sections });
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

static DAY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(?:(\d{1,2})[./-](\d{1,2})[./-](\d{4})|(\d{4})[./-](\d{1,2})[./-](\d{1,2}))\s*$").expect("valid pattern"));

/// Notes where an answer typed for a blank does not agree with the field that also gives it.
fn contradictions(t: &Templates, filler: &mut Filler) {
    let mut notes = Vec::new();
    for slot in t.slots.iter().filter(|s| filler.used.contains(&s.id)) {
        let From::Known(k @ (Known::BidDate | Known::PlaceCount)) = slot.from else { continue };
        let (Ok(Some(typed)), Some(known)) = (filler.entered(slot), filler.known(k, slot)) else { continue };
        let same = match (k, DAY.captures(&typed)) {
            (Known::BidDate, Some(d)) => {
                let part = |a: usize, b: usize| d.get(a).or(d.get(b)).map_or("", |m| m.as_str());
                format!("{:0>2}.{:0>2}.{}", part(1, 6), part(2, 5), part(3, 4)) == known
            }
            // A date in words is not compared.
            (Known::BidDate, None) => true,
            _ => typed == known,
        };
        if !same {
            notes.push(format!("{}: the answer is {typed}, but the project also says {known}. Correct one of them.", slot.label));
        }
    }
    filler.notes.extend(notes);
}

/// The values that rows binding on this buyer give. Of several, the one that asks for the longest EMD,
/// and the earliest payment.
fn rule_values(resolved: &precedence::Resolved) -> Vec<(RuleValue, f64, String, bool)> {
    let of = |what: RuleValue, better: fn(f64, f64) -> bool| {
        let mut best: Option<(f64, &Row)> = None;
        for r in &resolved.binding {
            let days = match (what, &r.check) {
                (RuleValue::EmdValidity, Check::Validity { days: Some(d), beyond: Beyond::BidValidity, .. }) if r.topic == Topic::Emd => *d,
                (RuleValue::PayWithin, Check::PayWithin { days }) => *days,
                _ => continue,
            };
            if best.is_none_or(|(b, _)| better(days.into(), b)) {
                best = Some((days.into(), r));
            }
        }
        best.map(|(x, r)| (what, x, r.id.clone(), r.verified))
    };
    [of(RuleValue::EmdValidity, |a, b| a > b), of(RuleValue::PayWithin, |a, b| a < b)].into_iter().flatten().collect()
}

fn count(n: usize, one: &str, many: &str) -> Option<String> {
    (n > 0).then(|| format!("{n} {}", if n == 1 { one } else { many }))
}

/// A value that no document can carry. The rules check limits; this only stops nonsense.
fn refuse_impossible(t: &Templates, p: &Project) -> Result<(), String> {
    let c = p.terms.as_ref();
    let contract = |id: &String| c.and_then(|c| c.contract.get(id)).copied();
    for s in &t.slots {
        if let From::Contract(id) = &s.from
            && let Some(x) = contract(id)
            && (x <= 0.0 || (s.unit == Some(SlotUnit::Percent) && x > 100.0 && !s.above_whole))
        {
            return Err(format!("{x} is not a value that a document can carry for '{id}'"));
        }
    }
    if let Some((id, x)) = p.ratio_overrides.iter().find(|(_, x)| x.is_nan() || **x <= 0.0) {
        return Err(format!("{x} is not a valid ratio for '{id}'"));
    }
    let above_zero = [("value_cr", Some(p.value_cr)), ("quantity", Some(p.quantity))];
    let periods = [("warranty_months", p.warranty_months), ("om_months", p.om_months.filter(|m| *m > 0)), ("delivery_days", p.delivery_days), ("payment_days", c.and_then(|c| c.payment_days)), ("bid_validity_days", c.and_then(|c| c.bid_validity_days))];
    let shares = [("emd_pct", c.and_then(|c| c.emd_pct)), ("pbg_pct", c.and_then(|c| c.pbg_pct))];
    let milestones = c.map(|c| c.milestones.as_slice()).unwrap_or_default();
    let low = above_zero.into_iter().chain(periods.map(|(k, v)| (k, v.map(f64::from)))).find(|(_, v)| v.is_some_and(|v| v.is_nan() || v <= 0.0)).map(|(k, _)| k.to_string());
    let low = low.or_else(|| p.items.iter().find(|(_, q)| q.is_nan() || **q <= 0.0).map(|(i, _)| format!("items: {i}")));
    let low = low.or_else(|| p.item_warranty_months.iter().find(|(_, m)| **m == 0).map(|(i, _)| format!("item_warranty_months: {i}")));
    if let Some(field) = low {
        return Err(format!("'{field}' must be more than zero"));
    }
    match shares.into_iter().chain(milestones.iter().map(|m| ("milestones", Some(*m)))).find(|(_, v)| v.is_some_and(|v| !(0.0..=100.0).contains(&v))) {
        Some((field, _)) => Err(format!("'{field}' must be a percentage from 0 to 100")),
        None => Ok(()),
    }
}

/// Puts the draft together. The project must already hold what the profile fills in.
pub fn draft(data: &Data, t: &Templates, p: &Project, profile: Option<&Profile>) -> Result<Draft, String> {
    let filled = answers::fill(t, p, profile)?;
    let p = &filled.project;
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
    if p.value_cr.is_nan() || p.value_cr <= 0.0 {
        return Err("'value_cr' must be more than zero".into());
    }
    let tier = tier(data, p);
    let mut out = Draft {
        tier: tier.id.clone(),
        kind: kind.into(),
        title: String::new(),
        not_covered: None,
        parts: Vec::new(),
        missing: Vec::new(),
        filled: Vec::new(),
        project: p.clone(),
        not_written: Vec::new(),
        not_confirmed: Vec::new(),
        findings: Vec::new(),
        notes: Vec::new(),
        blocked: Vec::new(),
        words: 0,
        form_words: 0,
        page_words: (tier.pages[1] * t.sections.words_per_page) as usize,
    };
    if !t.sections.types.iter().any(|x| x == kind) {
        out.not_covered = Some(t.sections.no_template.clone());
        out.blocked.push(t.sections.no_template.clone());
        return Ok(out);
    }
    refuse_impossible(t, p)?;
    for id in document.values.keys() {
        match t.slots.iter().find(|s| s.id == *id) {
            None => return Err(format!("Unknown blank '{id}' in the document's values")),
            // Outside GeM, the department may choose other courts than the usual ones.
            Some(s) if s.from == From::MainPlace && p.terms.as_ref().is_some_and(|c| c.channel != Channel::Gem) => {}
            Some(s) if !s.from.asked() => return Err(format!("'{id}' has a field of its own in the project or profile. Enter it there.")),
            _ => {}
        }
    }
    let has_gem_clause = |id: &String| t.entries().find(|s| s.id == *id).is_some_and(|s| s.clauses.iter().any(|c| !t.clause(c).gem_points.is_empty()));
    if let Some(id) = document.own_clauses.iter().find(|id| !has_gem_clause(id)) {
        return Err(format!("'{id}' is not a section where the GeM terms can be replaced by an own clause"));
    }

    answers::check_places(p)?;
    let items = t.library.list(p)?;
    let resolved = applicable(data, p)?;
    let choices = resolved.choices;
    let gem = choices.channel == Channel::Gem;
    let is_fixed = |id: &String| t.entries().find(|s| s.id == *id).is_some_and(|s| s.clauses.iter().any(|c| t.clause(c).gem_fixed));
    if let Some(id) = document.own_clauses.iter().find(|id| gem && is_fixed(id)) {
        return Err(format!("'{id}': on GeM, the buyer cannot replace the GeM terms on this point"));
    }
    let securities = securities(data, p)?;
    // No rule covers it, the purchase is not a bid, and none is entered: none is taken.
    // A rate of zero says the same; the checks report it if a rule asks for one.
    let left_out = |s: &Security| s.pct == Some(0.0) || (s.status == Status::NoRule && s.pct.is_none() && choices.method != Method::Bid);
    let due = |topic: Topic| !securities.iter().any(|s| s.topic == topic && (s.status == Status::NotDue || left_out(s)));
    let local = local::local_policy(data, p)?;
    let applies = local.as_ref().filter(|l| l.applies);
    let facts = Facts {
        emd_due: due(Topic::Emd),
        pbg_due: due(Topic::Pbg),
        ra: choices.ra,
        channel: choices.channel,
        state_buyer: data.terms.rule_set(&choices.rule_set).is_some_and(|s| s.government == precedence::Government::State),
        local_policy: applies.is_some(),
        local_preference: applies.is_some_and(|l| l.may_bid.len() > 1),
        local_split: applies.is_some_and(|l| l.may_bid.len() > 1 && l.divisible != Some(false)),
        local_certificate: applies.is_some_and(|l| l.certificate_in_contract),
        class_2_certificate: applies.is_some_and(|l| l.class_2_certificate),
        billing_cycle: modules.iter().any(|m| m == "om" || m == "recurring"),
        warranty_support: p.warranty_support == Some(true),
    };
    let rule_values = rule_values(&resolved);
    let pbg_row = crate::document::pbg_row(data, p)?;
    // "At least zero" is no condition. A figure that rounds to zero is used as it is.
    let mut figures = compute(data, p);
    let mut unrounded = Vec::new();
    for f in figures.iter_mut().filter(|f| f.value == 0.0 && f.raw > 0.0) {
        f.value = if f.unit == Unit::Units { f.raw.ceil() } else { f.raw };
        unrounded.push((f.id.clone(), f.label.clone()));
    }
    let chosen = choose(t, &tier.id, kind, modules, facts);
    let all = || chosen.iter().flat_map(|p| &p.sections);
    let mut filler = Filler {
        data,
        templates: t,
        project: p,
        kind,
        choices,
        local,
        document,
        profile,
        figures,
        items,
        facts,
        used: BTreeSet::from(["bid_title".to_string()]),
        missing: Vec::new(),
        filled: Vec::new(),
        from_profile: filled.from_profile.clone(),
        not_due: securities.iter().filter(|s| s.status == Status::NotDue).map(|s| (s.topic, s.rows.join(", "), s.verified)).collect(),
        rule_values,
        pbg_row,
        not_confirmed: Vec::new(),
        unverified_rows: BTreeSet::new(),
        marks: Vec::new(),
        notes: filled.notes.clone(),
        numbers: all().map(|c| (c.entry.id.as_str(), c.number.clone())).collect(),
    };
    // A wrong answer is refused even if this draft does not use it.
    for id in document.values.keys() {
        filler.entered(t.slot(id))?;
    }
    for (s, section) in securities.iter().filter_map(|s| Some((s, all().find(|c| c.entry.clauses.iter().any(|id| matches!((s.topic, t.clause(id).when), (Topic::Emd, Some(When::EmdNotDue)) | (Topic::Pbg, Some(When::PbgNotDue)))))?))) {
        if s.status == Status::NotDue {
            // The draft says that none is asked for, on the word of these rows.
            if !s.verified {
                filler.unverified_rows.extend(s.rows.iter().cloned());
            }
        } else if s.pct == Some(0.0) {
            filler.notes.push(format!("{}: the rate entered is zero. The draft says that none is asked for.", section.entry.title));
        } else if left_out(s) {
            filler.notes.push(format!("{}: no rule in the table covers it for this way of buying, and no rate is entered. The draft says that none is asked for.", section.entry.title));
        }
    }
    for id in document.own_clauses.iter().filter(|id| !all().any(|c| c.entry.id == **id)) {
        filler.notes.push(format!("Your own clause for '{id}' is not used: this draft has no such section."));
    }
    for item in p.item_warranty_months.keys().filter(|i| !p.items.is_empty() && !p.items.contains_key(*i)) {
        filler.notes.push(format!("'{item}' has a warranty of its own, but is not in the list of items. Check the name."));
    }
    let about_items: Vec<String> = filler.items.iter().flat_map(|i| i.notes.clone()).chain(gem.then(|| t.library.categories(p)).into_iter().flatten()).collect();
    filler.notes.extend(about_items);
    if let Some(l) = &filler.local {
        if let Some(row) = &l.exempt_by {
            filler.notes.push(format!("The purchase is exempt from the policy on local content ({row}), so the draft has no section on it."));
        }
        let wants = choices.local_content.as_ref().is_some_and(|c| c.class_2_certificate);
        if l.applies && wants && !l.class_2_certificate {
            filler.notes.push("Only Class-I local suppliers may bid, so the draft does not ask Class-II bidders for a certificate.".into());
        }
        if l.applies && l.binding && !all().any(|c| c.entry.when == Some(When::LocalPolicy)) {
            filler.notes.push("The policy on local content applies to this purchase, but a document of this size has no section on it. State the conditions in the bid or the order.".into());
        }
    } else {
        filler.notes.push("No rule on local content covers this bid date, so the draft has no section on it.".into());
    }
    if choices.technology_transfer.is_none() {
        let sectors = t.library.sectors(p);
        for (item, sector, row) in local::sensitive_items(&resolved, &sectors) {
            filler.notes.push(format!("{item}: the order on land borders lists its sector, '{sector}' ({}). Find out whether a bidder could depend on a transfer of technology from such a country.", row.id));
        }
    }
    if p.warranty_support.is_none() {
        let with = choose(t, &tier.id, kind, modules, Facts { warranty_support: true, ..facts });
        // It is a question only if the answer changes the document.
        if with.iter().map(|x| x.sections.len()).sum::<usize>() > all().count()
            && let Some(slot) = t.slots.iter().find(|s| s.from == From::WarrantySupport)
        {
            let at = filler.numbers.get("warranty").cloned().unwrap_or_default();
            filler.list_missing(slot, &at);
        }
    }
    if p.warranty_support == Some(true) {
        let without = |id: &str| !filler.numbers.contains_key(id);
        if without("helpdesk") {
            filler.notes.push("A help desk or staff is asked for during the warranty, but a document of this type and size has no section on a help desk or staff. State in the bid or the order what is needed.".into());
        } else if without("manpower") {
            filler.notes.push("A help desk or staff is asked for during the warranty. The draft has a help desk, but a document of this type has no section on staff.".into());
        }
    }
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
                links: Vec::new(),
                entries: 0,
            };
            section.body = filler.fields(&entry.slots, number)?;
            // A choice that is still open is a missing value, not a missing text.
            let open = |id: &String| matches!(t.clause(id).when, Some(When::RaYes | When::RaNo)) && choices.ra.is_none();
            let mut written = entry.layout != Layout::Clauses || entry.clauses.iter().any(open);
            if entry.layout == Layout::Contents {
                section.body.extend(contents.iter().cloned());
                section.entries = contents.len();
            }
            let clauses: Vec<&Clause> = entry.clauses.iter().map(|id| t.clause(id)).filter(|c| filler.applies(c, kind)).collect();
            for c in clauses {
                written = true;
                let own = document.own_clauses.contains(&entry.id);
                if gem && own {
                    filler.compare(c)?;
                }
                if gem && !c.gem_points.is_empty() && !own {
                    let line = filler.pointer(&c.gem_points)?;
                    section.body.extend(line);
                    section.body.extend(filler.fields(&c.gem_fields, number)?);
                    filler.unused_figures(c, &entry.id);
                    continue;
                }
                let mut links = Vec::new();
                let before = section.body.len();
                section.body.extend(filler.clause_text(c, number, &mut section.refers_to, &mut links)?);
                section.links.extend(links.into_iter().map(|l| Reference { paragraph: before + l.paragraph, ..l }));
                section.body.extend(filler.mark(if c.verified { Vec::new() } else { vec![c.id.clone()] }));
                if !c.verified {
                    unverified_clauses.insert(c.id.as_str());
                }
                section.clauses.push(UsedClause { id: c.id.clone(), verified: c.verified, reference: c.reference.clone().filter(|_| c.verified) });
            }
            if !written {
                section.body.push(t.sections.texts.not_written.clone());
                out.not_written.push(entry.id.clone());
            }
            if gem && !entry.gem_adds.is_empty() {
                section.body.extend(filler.pointer(&entry.gem_adds)?);
            }
            let named: Vec<(&String, &str)> = entry.refers.iter().filter_map(|id| all().find(|c| c.entry.id == *id)).map(|c| (&c.number, c.entry.title.as_str())).filter(|(n, _)| !section.refers_to.contains(n)).collect();
            if !named.is_empty() {
                let word = if part.number.is_empty() && part.title.is_empty() { "section " } else { "" };
                let mut labels = String::new();
                let start = t.sections.texts.see.find("{labels}").unwrap_or(0);
                for (n, title) in &named {
                    labels += if labels.is_empty() { "" } else { "; " };
                    labels += word;
                    let at = start + labels.len();
                    section.links.push(Reference { paragraph: section.body.len(), at: at..at + n.len(), to: n.to_string() });
                    labels += &format!("{n} ({title})");
                }
                section.body.push(fill(&t.sections.texts.see, &labels));
                section.refers_to.extend(named.into_iter().map(|(n, _)| n.clone()));
            }
            filler.notes.extend(entry.note.clone());
            sections.push(section);
        }
        out.parts.push(DraftPart { number: part.number.clone(), title: part.title.into(), sections });
        if part.is_forms {
            out.form_words = out.parts.last().map_or(0, |p| words(&lines(std::slice::from_ref(p), "", "")));
        }
    }

    if !gem {
        let dealt_with: BTreeSet<&String> = all().flat_map(|c| c.entry.covers.iter().chain(c.entry.clauses.iter().flat_map(|id| &t.clause(id).gem_points))).collect();
        let open: BTreeSet<&String> = all().flat_map(|c| &c.entry.gem_adds).filter(|p| !dealt_with.contains(p)).collect();
        let labels: Vec<&str> = data.terms.contract_points.iter().filter(|p| open.contains(&p.id)).map(|p| p.label.as_str()).collect();
        if !labels.is_empty() {
            filler.notes.push(format!("Outside GeM, no text in this draft deals with: {}. Decide whether the document needs it.", labels.join("; ")));
        }
    }
    let shown = |id: &String| t.slots.iter().any(|s| s.from == From::Formula(id.clone()) && filler.used.contains(&s.id));
    let unrounded: Vec<String> = unrounded.into_iter().filter(|(id, _)| shown(id)).map(|(_, label)| label).collect();
    if !unrounded.is_empty() {
        filler.notes.push(format!("These figures round to zero, so the draft shows them without rounding: {}.", unrounded.join("; ")));
    }
    if filler.pbg_row.as_ref().is_some_and(|r| !r.binding) && filler.filled.iter().any(|f| f.origin == Origin::Formula && t.slot(&f.slot).from == From::PbgValidity) {
        filler.notes.push("PBG period: no rule in force on the bid date sets the time after the last obligation for this buyer. The usual time is used. Check it.".into());
    }
    contradictions(t, &mut filler);
    filler.note_suggested_city();
    if !p.places.is_empty() {
        for (item, there, wanted) in answers::differences(p).iter().filter(|_| p.places.iter().any(|x| !x.quantities.is_empty())) {
            filler.notes.push(format!("The places have {} of '{item}', but the list of items has {}. Correct one of them.", plain(*there, 4), plain(*wanted, 4)));
        }
        if p.places.len() > 1 && !t.slots.iter().any(|s| s.from == From::Known(Known::PlaceQuantities) && filler.used.contains(&s.id)) {
            filler.notes.push(format!("The project has {} places, but no section of this draft lists what goes where. Choose the module for many places.", p.places.len()));
        }
    }
    for id in document.values.keys().filter(|id| !filler.used.contains(*id) && !filler.from_profile.contains(*id)) {
        if filler.entered(t.slot(id))?.is_none() {
            continue;
        }
        filler.notes.push(format!("{}: your answer is not used in this draft.", t.slot(id).label));
    }

    let text = out.text();
    out.words = words(&text) - out.form_words;
    if out.words > out.page_words {
        filler.notes.push(format!("The body has about {} words. That is about {} more than fit the pages of tier {}.", out.words, out.words - out.page_words, tier.id));
    }
    out.findings = check_figures(data, p, &figures_map(&filler.figures));
    out.findings.extend(check_terms(data, p)?);
    out.findings.extend(check_text(data, &text));
    out.findings.extend(check_document(data, Some(p), &text)?);
    out.findings.extend(check_clause_types_with(data, kind, p.clause_modules().as_deref(), &text)?);
    let legal = check_legal(data, &text, &LegalContext { project: Some(p), kind: Some(kind), whole: true, findings: &out.findings })?;
    out.findings.extend(legal);
    filler.missing.sort_by_key(|m| m.ask);
    out.missing = filler.missing;
    out.filled = filler.filled;
    out.not_confirmed = filler.not_confirmed;
    out.notes = filler.notes;
    let mut blocking: Vec<&str> = out.findings.iter().filter(|f| f.blocks_publish).map(|f| f.rule.as_str()).collect();
    blocking.dedup();
    out.blocked = [
        count(out.missing.len(), "value is missing", "values are missing"),
        count(filler.items.iter().filter(|i| i.unconfirmed).count(), "specification from the library is not confirmed", "specifications from the library are not confirmed"),
        count(out.not_written.len(), "section has no text yet", "sections have no text yet"),
        count(unverified_clauses.len(), "clause is not verified", "clauses are not verified"),
        count(filler.unverified_rows.len(), "rule that the draft rests on is not verified", "rules that the draft rests on are not verified"),
        count(out.not_confirmed.len(), "point of the GeM terms is not confirmed", "points of the GeM terms are not confirmed"),
        (!blocking.is_empty()).then(|| format!("Findings that block publishing: {}", blocking.join(", "))),
    ]
    .into_iter()
    .flatten()
    .collect();
    Ok(out)
}
