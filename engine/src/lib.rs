//! Nivid AI engine core.
//!
//! Release 1 logic that needs no AI model: document tier selection, PQ formula
//! calculation, and the rule checker. All limits and ratios come from the JSON
//! files in `data/`; nothing is hard-coded here.

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::ops::Range;
use std::path::Path;
use std::sync::LazyLock;

mod answers;
pub mod compare;
mod contract;
pub mod desk;
mod document;
mod draft;
pub mod files;
mod intake;
mod items;
mod legal;
mod legal_place;
mod local;
mod precedence;
mod profile;
pub mod storage;
mod strength;
mod terms;
pub mod word;
pub use answers::*;
pub use contract::{Agrees, ContractPoint, ContractTerm, Cover, CoverRow, Input, TermFigure, cover};
pub use document::check_document;
pub use draft::*;
pub use intake::*;
pub use items::*;
pub use legal_place::{IssuingLevel, LegalCity, LegalDefaults, Location, LocationField, legal_city};
pub use legal::*;
pub use local::{Binds, FromRow, LocalContent, LocalPolicy, Notified, SupplierClass, local_policy};
pub use precedence::{Adoption, Conflict, EntitySetting, EntitySource, EntityType, Force, GemMandatory, Government, Layer, Level, Precedence, RuleSet};
pub use profile::*;
pub use strength::*;
pub use terms::*;
use word::CommentTable;

// ---------- data files ----------

#[derive(Debug, Clone, Deserialize)]
pub struct Tier {
    pub id: String,
    pub label: String,
    pub min_cr: Option<f64>,
    pub max_cr: Option<f64>,
    #[serde(default)]
    pub route_based: bool,
    pub pages: [u32; 2],
    pub output: String,
}

#[derive(Debug, Clone, Deserialize)]
struct TierFile {
    tiers: Vec<Tier>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Step {
    pub below: Option<f64>,
    pub step: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Rounding {
    pub value_cr: Vec<Step>,
    pub quantity: Vec<Step>,
    /// Optional round-down for crore values: go up only if the next step is the nearest one and within this share.
    pub round_down_margin: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Formula {
    pub id: String,
    pub label: String,
    pub base: String,
    /// None: no default, the ratio is set while the RFP is prepared.
    pub ratio: Option<f64>,
    /// The usual choices, shown when the ratio has no default.
    #[serde(default)]
    pub allowed_ratios: Vec<f64>,
    #[serde(default)]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct FormulaFile {
    rounding: Rounding,
    formulas: Vec<Formula>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Rule {
    pub id: String,
    pub check: String,
    #[serde(default)]
    pub target: Option<String>,
    #[serde(default)]
    pub targets: Vec<String>,
    #[serde(default)]
    pub limit: Option<f64>,
    #[serde(default)]
    pub pattern: Option<String>,
    /// Matches of `pattern` inside a match of `except` are not reported.
    #[serde(default)]
    pub except: Option<String>,
    /// `pattern` and `except`, compiled when the data is loaded.
    #[serde(skip)]
    regex: Option<Regex>,
    #[serde(skip)]
    except_regex: Option<Regex>,
    /// What a bidder fills in. A match of `pattern` that is only this is allowed inside a form.
    #[serde(default)]
    pub form_blank: Option<String>,
    #[serde(skip)]
    form_blank_regex: Option<Regex>,
    /// The second, milder finding of a rule that has two.
    #[serde(default)]
    pub minor: Option<Minor>,
    pub severity: String,
    #[serde(default)]
    pub kind: Kind,
    /// Why the point matters, and what the user can do about it. Shown in the comment.
    pub why: String,
    pub advice: String,
    pub level: RuleLevel,
    pub strength: Strength,
    pub source_status: SourceStatus,
    /// The document a suggestion is based on. Needed for an advisory rule.
    #[serde(default)]
    pub document: Option<String>,
    pub message: String,
    #[serde(default)]
    pub reference: Option<String>,
    #[serde(default)]
    pub blocks_publish: bool,
    /// It blocks the publish copy even if the officer gives a reason.
    #[serde(default)]
    pub always_blocks: bool,
    #[serde(default)]
    pub decision: bool,
}

/// What a finding is. The author name of its Word comment shows it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    #[default]
    Rule,
    Legal,
    Suggestion,
    /// Something that the document needs is not there.
    Missing,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Minor {
    #[serde(default)]
    pub kind: Kind,
    /// Only where they differ from the main finding.
    #[serde(default)]
    pub why: Option<String>,
    #[serde(default)]
    pub advice: Option<String>,
    pub severity: String,
    pub message: String,
    /// Which text gets this finding, for a check that decides by the text.
    #[serde(default)]
    pub patterns: Vec<String>,
    #[serde(skip)]
    regexes: Vec<Regex>,
}

/// Where a rule of `rules.json` comes from: a level of `terms.json`, or this product's own spec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum RuleLevel {
    Level(u8),
    Own(Own),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Own {
    Product,
}

const OWN_LABEL: &str = "Document check, not a government rule";

#[derive(Debug, Clone, Deserialize)]
struct RuleFile {
    rules: Vec<Rule>,
}

#[derive(Debug, Clone, Deserialize)]
struct TypeEntry {
    id: String,
    label: String,
    method: String,
}

#[derive(Debug, Clone, Deserialize)]
struct TagPattern {
    label: String,
    pattern: String,
    #[serde(default)]
    except: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct TypeFile {
    types: Vec<TypeEntry>,
    tag_patterns: BTreeMap<String, TagPattern>,
    excluded_tags: BTreeMap<String, Vec<String>>,
    /// Type id -> tag -> modules with which the clause is allowed.
    allowed_with: BTreeMap<String, BTreeMap<String, Vec<String>>>,
}

#[derive(Debug, Clone, Deserialize)]
struct ModuleFile {
    modules: Vec<ModuleEntry>,
}

/// A part that a bid can have, such as training. It brings its own clauses.
#[derive(Debug, Clone, Deserialize)]
struct ModuleEntry {
    id: String,
    label: String,
}

#[derive(Debug, Clone, Deserialize)]
struct ProfileFile {
    logo_max_kb: u64,
}

/// A kind of clause that does not belong to a procurement type.
#[derive(Debug, Clone)]
struct ExcludedClause {
    label: String,
    regex: Regex,
    except: Option<Regex>,
    /// Modules that make the clause fit after all.
    allowed_with: Vec<String>,
}

/// The same number for the same text, on every machine and in every version (FNV-1a).
pub(crate) fn fingerprint(text: &str) -> u64 {
    print_of(text.as_bytes())
}

/// A file as a number. It tells files apart. It is no protection against somebody who wants two alike.
pub fn print_of(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3))
}

/// Row id -> what the row says. Its wording, and whether the owner has verified it, do not count.
fn row_prints(json: &str, list: &str) -> BTreeMap<String, u64> {
    let v: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    let print = |r: &serde_json::Value| {
        let mut row = r.as_object()?.clone();
        for k in ["verified", "to_check", "why", "advice", "guidance", "message", "label", "source", "reference", "minor", "notes", "risk", "safer_wording", "checked_by_lawyer"] {
            row.remove(k);
        }
        Some((r["id"].as_str()?.to_string(), fingerprint(&serde_json::Value::Object(row).to_string())))
    };
    v[list].as_array().into_iter().flatten().filter_map(print).collect()
}

#[derive(Debug, Clone)]
pub struct Data {
    /// Rule or row id -> what it says, to see whether it has changed since a review.
    pub(crate) prints: BTreeMap<String, u64>,
    pub tiers: Vec<Tier>,
    pub rounding: Rounding,
    pub formulas: Vec<Formula>,
    pub rules: Vec<Rule>,
    /// EMD, PBG, payment and RA rules.
    pub terms: TermTable,
    /// The largest logo a department profile may use, in units of 1024 bytes.
    pub logo_max_kb: u64,
    /// The usual city for the seat of arbitration and the courts.
    pub legal_defaults: LegalDefaults,
    /// Questions, type rules, routes and document lists for the intake.
    pub(crate) intake: IntakeTable,
    types: Vec<TypeEntry>,
    /// Procurement type id -> clauses that do not belong to it (empty if none).
    excluded: BTreeMap<String, Vec<ExcludedClause>>,
    modules: Vec<ModuleEntry>,
    module_ids: Vec<String>,
    document: document::DocumentTable,
    /// Legal risks. They only add comments of their own.
    pub legal: LegalTable,
    /// How a finding reads as a Word comment.
    pub comments: CommentTable,
    /// Label of a blank in the templates -> the question to ask for it. Empty without templates.
    questions: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Questions {
    slots: Vec<BlankQuestion>,
}

#[derive(Deserialize)]
struct BlankQuestion {
    label: String,
    question: String,
}

impl Data {
    pub fn load(dir: &Path) -> Result<Data, String> {
        let read = |name: &str| -> Result<String, String> {
            fs::read_to_string(dir.join(name)).map_err(|e| format!("{name}: {e}"))
        };
        let t: TierFile = serde_json::from_str(&read("tiers.json")?).map_err(|e| e.to_string())?;
        let f: FormulaFile =
            serde_json::from_str(&read("formulas.json")?).map_err(|e| e.to_string())?;
        // A file can be reviewed without the templates. A draft needs them, and says so.
        let slots = "templates/slots.json";
        let questions: Questions = if dir.join(slots).exists() { serde_json::from_str(&read(slots)?).map_err(|e| format!("slots.json: {e}"))? } else { Questions { slots: Vec::new() } };
        let questions: BTreeMap<String, String> = questions.slots.into_iter().map(|q| (q.label, q.question)).collect();
        // The longest first, so that a label inside another one does not hide it.
        let mut labels: Vec<String> = questions.keys().map(|l| regex::escape(l)).collect();
        labels.sort_by_key(|l| std::cmp::Reverse(l.len()));
        let labels = if labels.is_empty() { r"[^\s\S]".to_string() } else { labels.join("|") };
        let mut r: RuleFile =
            serde_json::from_str(&read("rules.json")?).map_err(|e| e.to_string())?;
        for rule in &mut r.rules {
            // The labels of the blanks are in the templates.
            rule.pattern = rule.pattern.take().map(|p| p.replace("{labels}", &labels));
            let compile = |p: &Option<String>| -> Result<Option<Regex>, String> {
                p.as_deref()
                    .map(Regex::new)
                    .transpose()
                    .map_err(|e| format!("rules.json {}: {e}", rule.id))
            };
            let (regex, except_regex) = (compile(&rule.pattern)?, compile(&rule.except)?);
            rule.form_blank_regex = compile(&rule.form_blank)?;
            if let Some(m) = &mut rule.minor {
                m.regexes = m.patterns.iter().map(|p| Regex::new(p)).collect::<Result<_, _>>().map_err(|e| format!("rules.json {}: {e}", rule.id))?;
            }
            rule.regex = regex;
            rule.except_regex = except_regex;
            let document = rule.document.as_deref().unwrap_or("").trim();
            if rule.strength == Strength::Advisory && document.is_empty() {
                return Err(format!("rules.json {}: an advisory rule must name its document", rule.id));
            }
            strength::allowed(rule.strength, rule.source_status).map_err(|e| format!("rules.json {}: {e}", rule.id))?;
        }
        let k: TypeFile =
            serde_json::from_str(&read("procurement_types.json")?).map_err(|e| e.to_string())?;
        let mut excluded: BTreeMap<String, Vec<ExcludedClause>> =
            k.types.iter().map(|t| (t.id.clone(), Vec::new())).collect();
        for (kind, tags) in &k.excluded_tags {
            let list = excluded
                .get_mut(kind)
                .ok_or_else(|| format!("procurement_types.json: unknown type {kind}"))?;
            for tag in tags {
                let t = k
                    .tag_patterns
                    .get(tag)
                    .ok_or_else(|| format!("procurement_types.json: no pattern for {tag}"))?;
                let bad = |e| format!("procurement_types.json {tag}: {e}");
                list.push(ExcludedClause {
                    label: t.label.clone(),
                    regex: Regex::new(&t.pattern).map_err(bad)?,
                    except: t.except.as_deref().map(Regex::new).transpose().map_err(bad)?,
                    allowed_with: k.allowed_with.get(kind).and_then(|x| x.get(tag)).cloned().unwrap_or_default(),
                });
            }
        }
        let m: ModuleFile = serde_json::from_str(&read("modules.json")?).map_err(|e| format!("modules.json: {e}"))?;
        let module_ids: Vec<String> = m.modules.iter().map(|m| m.id.clone()).collect();
        for (kind, tags) in &k.allowed_with {
            for (tag, modules) in tags {
                let known = k.excluded_tags.get(kind).is_some_and(|t| t.contains(tag)) && modules.iter().all(|m| module_ids.contains(m));
                if !known {
                    return Err(format!("procurement_types.json: allowed_with {kind} {tag} names an unknown clause or module"));
                }
            }
        }
        let document = serde_json::from_str(&read("document.json")?).map_err(|e| format!("document.json: {e}"))?;
        let terms = TermTable::parse(&read("terms.json")?)?;
        for rule in &r.rules {
            let advisory = match rule.level {
                RuleLevel::Own(_) => false,
                RuleLevel::Level(n) => terms.level(n).ok_or_else(|| format!("rules.json {}: unknown level {n}", rule.id))?.advisory,
            };
            if advisory != (rule.strength == Strength::Advisory) {
                return Err(format!("rules.json {}: the strength does not fit the level", rule.id));
            }
        }
        let profile: ProfileFile = serde_json::from_str(&read("profile.json")?).map_err(|e| format!("profile.json: {e}"))?;
        let comments = CommentTable::parse(&read("comments.json")?)?;
        let types = k.types;
        let mut prints = row_prints(&read("rules.json")?, "rules");
        prints.extend(row_prints(&read("terms.json")?, "rows"));
        prints.extend(row_prints(&read("legal_risks.json")?, "rows"));
        let legal = {
            let rules = r.rules.iter().map(|r| r.id.as_str()).collect();
            let kinds = types.iter().map(|t| t.id.as_str()).collect();
            let modules = module_ids.iter().map(String::as_str).collect();
            LegalTable::parse(&read("legal_risks.json")?, &terms, &rules, &kinds, &modules)?
        };
        let intake = IntakeTable::parse(&read("intake.json")?, &types, &terms)?;
        Ok(Data { prints, legal, intake, types, tiers: t.tiers, rounding: f.rounding, formulas: f.formulas, rules: r.rules, terms, logo_max_kb: profile.logo_max_kb, legal_defaults: LegalDefaults::parse(&read("legal_defaults.json")?)?, excluded, modules: m.modules, module_ids, document, comments, questions })
    }

    pub fn formula(&self, id: &str) -> Option<&Formula> {
        self.formulas.iter().find(|f| f.id == id)
    }
}

// ---------- project input ----------

/// What the department enters. Values in Rs. crore.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Project {
    pub value_cr: f64,
    /// Main bid quantity (units, sites, people, vehicles).
    pub quantity: f64,
    /// Quantity per OEM item, e.g. {"office chair": 200}.
    #[serde(default)]
    pub items: BTreeMap<String, f64>,
    /// What is asked of each item, by the same name as in `items`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub specifications: BTreeMap<String, Specification>,
    /// Where the items go.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub places: Vec<Place>,
    /// Ratios set for this RFP, by formula id. They replace any default.
    #[serde(default)]
    pub ratio_overrides: BTreeMap<String, f64>,
    /// True for purchases within the direct / L1 limits (tier T0).
    #[serde(default)]
    pub small_purchase: bool,
    /// Optional: round crore values down instead of to the nearest step. Off by default.
    #[serde(default)]
    pub round_down: bool,
    /// EMD, PBG, payment and RA choices. None until they are entered.
    #[serde(default)]
    pub terms: Option<Choices>,
    /// The warranty of the whole project.
    #[serde(default)]
    pub warranty_months: Option<u32>,
    /// The warranty of single items, by item name.
    #[serde(default)]
    pub item_warranty_months: BTreeMap<String, u32>,
    /// Operation and maintenance after the supply, if the bid has it. Zero: it has none.
    #[serde(default)]
    pub om_months: Option<u32>,
    /// True: O&M starts when the warranty ends. False: both run at the same time.
    #[serde(default)]
    pub om_after_warranty: Option<bool>,
    /// From the award to the end of delivery, with installation if there is any.
    #[serde(default)]
    pub delivery_days: Option<u32>,
    /// Whether a help desk or staff is needed during the warranty. This is not O&M: it adds no
    /// period of its own, so the PBG does not run longer for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warranty_support: Option<bool>,
    /// Modules of `modules.json` in this bid. None: not entered yet.
    #[serde(default)]
    pub modules: Option<Vec<String>>,
    /// Type, answers and own clauses for the draft document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<DocumentChoices>,
}

impl Project {
    /// The modules that decide which clauses fit. Staff during the warranty count like the module for staff.
    pub fn clause_modules(&self) -> Option<Vec<String>> {
        if self.warranty_support != Some(true) {
            return self.modules.clone();
        }
        let mut all = self.modules.clone().unwrap_or_default();
        if !all.iter().any(|m| m == "manpower") {
            all.push("manpower".into());
        }
        Some(all)
    }
}

// ---------- tier ----------

pub fn tier<'a>(data: &'a Data, p: &Project) -> &'a Tier {
    if p.small_purchase
        && let Some(t) = data.tiers.iter().find(|t| t.route_based)
    {
        return t;
    }
    data.tiers
        .iter()
        .filter(|t| !t.route_based)
        .find(|t| {
            let lo = t.min_cr.unwrap_or(0.0);
            let above_lo = if lo == 0.0 { p.value_cr >= 0.0 } else { p.value_cr > lo };
            above_lo && t.max_cr.is_none_or(|hi| p.value_cr <= hi)
        })
        .expect("tiers.json must cover every value")
}

// ---------- formulas ----------

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Figure {
    pub id: String,
    /// For OEM item formulas, the item name.
    pub item: Option<String>,
    pub label: String,
    pub unit: Unit,
    pub ratio: f64,
    pub raw: f64,
    pub value: f64,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
pub enum Unit {
    Crore,
    Units,
}

fn step_for(x: f64, steps: &[Step]) -> f64 {
    steps
        .iter()
        .find(|s| s.below.is_none_or(|b| x < b))
        .map(|s| s.step)
        .unwrap_or(1.0)
}

/// Exact to the rupee: removes what is left over from counting in steps of a crore.
fn to_the_rupee(x: f64) -> f64 {
    (x * 1e7).round() / 1e7
}

fn round_step(x: f64, steps: &[Step]) -> f64 {
    let step = step_for(x, steps);
    to_the_rupee((x / step).round() * step)
}

/// Rounds down. Where the next step up is within `margin` of the figure, it rounds to the
/// nearest step, so the result is never above normal rounding.
fn round_step_down(x: f64, steps: &[Step], margin: f64) -> f64 {
    let step = step_for(x, steps);
    let low = (x / step + 1e-9).floor() * step;
    if low + step - x <= x * margin { round_step(x, steps) } else { to_the_rupee(low) }
}

/// Formulas whose ratio still has to be set for this RFP. They give no figure until then.
pub fn undecided<'a>(data: &'a Data, p: &Project) -> Vec<&'a Formula> {
    data.formulas.iter().filter(|f| ratio_for(f, p).is_none()).collect()
}

fn ratio_for(f: &Formula, p: &Project) -> Option<f64> {
    p.ratio_overrides.get(&f.id).copied().or(f.ratio)
}

pub fn compute(data: &Data, p: &Project) -> Vec<Figure> {
    let mut out = Vec::new();
    for f in &data.formulas {
        let Some(ratio) = ratio_for(f, p) else { continue };
        match f.base.as_str() {
            "value" => {
                let raw = p.value_cr * ratio;
                out.push(Figure {
                    id: f.id.clone(),
                    item: None,
                    label: f.label.clone(),
                    unit: Unit::Crore,
                    ratio,
                    raw,
                    value: if p.round_down {
                        round_step_down(raw, &data.rounding.value_cr, data.rounding.round_down_margin)
                    } else {
                        round_step(raw, &data.rounding.value_cr)
                    },
                });
            }
            "quantity" => {
                let raw = p.quantity * ratio;
                out.push(Figure {
                    id: f.id.clone(),
                    item: None,
                    label: f.label.clone(),
                    unit: Unit::Units,
                    ratio,
                    raw,
                    value: round_step(raw, &data.rounding.quantity),
                });
            }
            "item_quantity" => {
                for (item, qty) in &p.items {
                    let raw = qty * ratio;
                    out.push(Figure {
                        id: f.id.clone(),
                        item: Some(item.clone()),
                        label: format!("{} - {}", f.label, item),
                        unit: Unit::Units,
                        ratio,
                        raw,
                        value: round_step(raw, &data.rounding.quantity),
                    });
                }
            }
            _ => {}
        }
    }
    out
}

// ---------- rule checker ----------

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Finding {
    pub rule: String,
    pub severity: String,
    pub message: String,
    pub detail: String,
    pub reference: Option<String>,
    pub blocks_publish: bool,
    pub decision: bool,
    /// For rules from `terms.json`: whether the owner has verified the rule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verified: Option<bool>,
    /// Shown with a suggestion: what it is based on, and that it is not binding.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The level of the rule in the order of precedence, and its name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level_label: Option<String>,
    /// The document behind the rule. Para and page are in `reference`, once verified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    pub kind: Kind,
    /// Why it matters and what to do, for the checks of `rules.json`. The words for
    /// the other rules are in `comments.json`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advice: Option<String>,
    /// The row of `terms.json` that gave a check of `rules.json` its limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row: Option<String>,
    /// The words it is about, as bytes of the checked text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<Range<usize>>,
}

impl Finding {
    /// Turns the finding into a suggestion, which never warns or blocks.
    fn into_suggestion(self, document: &str, status: SourceStatus) -> Finding {
        Finding { severity: SUGGESTION.into(), kind: Kind::Suggestion, blocks_publish: false, decision: false, label: Some(suggestion_label(document, status)), ..self }
    }
}

fn finding(r: &Rule, detail: String) -> Finding {
    let f = Finding {
        rule: r.id.clone(),
        severity: r.severity.clone(),
        message: r.message.clone(),
        detail,
        reference: r.reference.clone(),
        blocks_publish: r.blocks_publish,
        decision: r.decision,
        verified: None,
        label: None,
        level: if let RuleLevel::Level(n) = r.level { Some(n) } else { None },
        level_label: if r.level == RuleLevel::Own(Own::Product) { Some(OWN_LABEL.into()) } else { None },
        source: r.document.clone(),
        kind: r.kind,
        why: Some(r.why.clone()),
        advice: Some(r.advice.clone()),
        row: None,
        at: None,
    };
    match r.strength {
        Strength::Binding => f,
        Strength::Advisory => f.into_suggestion(r.document.as_deref().unwrap_or(""), r.source_status),
    }
}

/// The same, on some words of a line. `line` must be a slice of `text`.
fn finding_at(r: &Rule, detail: String, text: &str, line: &str, words: Range<usize>) -> Finding {
    Finding { at: Some(place_in(text, line, words)), ..finding(r, detail) }
}

/// Where some bytes of `line` are in the whole text that `line` was cut from.
fn place_in(text: &str, line: &str, words: Range<usize>) -> Range<usize> {
    let start = line.as_ptr() as usize - text.as_ptr() as usize;
    start + words.start..start + words.end
}

/// Checks a set of PQ figures as they appear in a draft (computed or typed by the user).
/// `figures` maps formula id to the value in the draft; base values come from the project.
pub fn check_figures(data: &Data, p: &Project, figures: &BTreeMap<String, f64>) -> Vec<Finding> {
    let base_of = |id: &str| -> Option<(f64, &[Step])> {
        data.formula(id).map(|f| match f.base.as_str() {
            "value" => (p.value_cr, data.rounding.value_cr.as_slice()),
            _ => (p.quantity, data.rounding.quantity.as_slice()),
        })
    };
    // An advisory limit is dropped where the binding rules set another limit for the same figure.
    let overruled = |r: &Rule| {
        let mut binding = data.rules.iter().filter(|b| b.strength == Strength::Binding && b.target == r.target && b.limit.is_some()).peekable();
        r.strength == Strength::Advisory && r.limit.is_some() && binding.peek().is_some() && !binding.any(|b| b.limit == r.limit)
    };
    let mut out = Vec::new();
    for r in data.rules.iter().filter(|r| !overruled(r)) {
        match r.check.as_str() {
            "ratio_above" | "ratio_above_needs_reason" => {
                let (Some(t), Some(limit)) = (&r.target, r.limit) else { continue };
                let (Some(v), Some((base, steps))) = (figures.get(t), base_of(t)) else { continue };
                // The limit itself may round up, so a figure equal to the rounded limit is allowed.
                let exact = base * limit;
                let allowed = exact.max(round_step(exact, steps));
                if base > 0.0 && *v > allowed + 1e-9 {
                    out.push(finding(r, format!("{t} = {v} is {:.2} times the base of {base}", v / base)));
                }
            }
            "cumulative_below_single" => {
                if let [cum, single] = r.targets.as_slice()
                    && let (Some(c), Some(s)) = (figures.get(cum), figures.get(single))
                    && c < s
                {
                    out.push(finding(r, format!("{cum} = {c} is below {single} = {s}")));
                }
            }
            "work_orders_descending" => {
                let vals: Vec<f64> = r.targets.iter().filter_map(|t| figures.get(t).copied()).collect();
                if vals.len() == r.targets.len() && vals.windows(2).any(|w| w[1] > w[0]) {
                    out.push(finding(r, format!("{:?} = {:?}", r.targets, vals)));
                }
            }
            _ => {}
        }
    }
    out
}

/// Checks that need no procurement type: leftover notes, repeated words, hanging lists,
/// non-English script, and "and" between quantity and value tests.
pub fn check_text(data: &Data, text: &str) -> Vec<Finding> {
    let lines: Vec<&str> = text.lines().collect();
    let places = document::layout(data, &lines);
    let mut out = Vec::new();
    for r in &data.rules {
        match r.check.as_str() {
            "text_pattern" => {
                let Some(re) = &r.regex else { continue };
                for (line, place) in lines.iter().zip(&places) {
                    let blank = |m: &str| place.filler == document::Filler::Bidder && r.form_blank_regex.as_ref().is_some_and(|b| b.is_match(m));
                    if let Some(at) = first_hit_unless(line, re, r.except_regex.as_ref(), blank) {
                        out.push(finding_at(r, snippet(line, at.start), text, line, at));
                    }
                }
            }
            "blank_outside_form" => {
                let Some(re) = &r.regex else { continue };
                for (line, place) in lines.iter().zip(&places) {
                    if !place.in_form && let Some(m) = re.find(line) {
                        out.push(finding_at(r, snippet(line, m.start()), text, line, m.range()));
                    }
                }
            }
            "hanging_or" => {
                let Some(re) = &r.regex else { continue };
                for (i, line) in lines.iter().enumerate() {
                    if let Some(m) = re.find(line)
                        && !list_goes_on(&lines, i)
                    {
                        out.push(finding_at(r, snippet(line, m.start()), text, line, m.range()));
                    }
                }
            }
            "repeated_word" => {
                for line in text.lines() {
                    if let Some(at) = repeated_word(line) {
                        out.push(finding_at(r, snippet(line, at.start), text, line, at));
                    }
                }
            }
            "non_english" => {
                for line in text.lines() {
                    // The number or title of an order may stand as it is. All other text may not.
                    let mild: Vec<_> = r.minor.iter().flat_map(|m| &m.regexes).flat_map(|re| re.find_iter(line)).filter(|m| m.as_str().chars().any(is_foreign)).map(|m| m.range()).collect();
                    let bad = |i: &usize| !mild.iter().any(|m| m.contains(i));
                    let Some(i) = line.char_indices().filter(|(_, c)| is_foreign(*c)).map(|(i, _)| i).find(bad) else {
                        if let Some(at) = mild.into_iter().min_by_key(|m| m.start) {
                            let f = document::minor(r, snippet(line, at.start));
                            out.push(Finding { at: Some(place_in(text, line, at)), ..f });
                        }
                        continue;
                    };
                    {
                        let other = |c: char| c != '|' && (is_foreign(c) || !c.is_alphanumeric());
                        let end = line[i..].find(|c| !other(c)).map_or(line.len(), |n| i + n);
                        out.push(finding_at(r, snippet(line, i), text, line, i..end));
                    }
                }
            }
            "and_or_between_tests" => {
                for cell in CELL_END.split(text) {
                    for c in AND_BEFORE_B.captures_iter(cell) {
                        let (Some(m), Some(and)) = (c.get(0), c.get(1)) else { continue };
                        out.push(finding_at(r, snippet(&cell.replace('\n', " "), m.start()), text, cell, and.range()));
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// The marks that a draft leaves where something is still open: a missing value, a section
/// without text, and a clause or rule that nobody has verified. A mark that was changed only
/// in part, such as one without its brackets, still counts if it names a known blank or clause.
pub fn check_marks(data: &Data, text: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    for r in &data.rules {
        let Some(re) = &r.regex else { continue };
        let hits = || re.captures_iter(text).filter_map(|c| Some((c.get(0)?, c.iter().skip(1).flatten().next().map_or("", |m| m.as_str().trim()))));
        let on = |f: Finding, m: &regex::Match| Finding { at: Some(m.range()), ..f };
        match r.check.as_str() {
            // One value can be needed in many places. The question is asked once.
            "missing_value" => {
                let mut seen: Vec<(regex::Match, &str, usize)> = Vec::new();
                for (m, label) in hits() {
                    match seen.iter_mut().find(|(_, l, _)| *l == label) {
                        Some((.., n)) => *n += 1,
                        None => seen.push((m, label, 1)),
                    }
                }
                for (m, label, n) in seen {
                    let mut f = on(finding(r, m.as_str().into()), &m);
                    f.message.extend(data.questions.get(label).map(|q| format!(" {q}")));
                    if n > 1 {
                        f.message += &format!(" It is needed in {n} places.");
                    }
                    out.push(f);
                }
            }
            "open_mark" => out.extend(hits().map(|(m, _)| on(finding(r, m.as_str().into()), &m))),
            "open_marks" => {
                let mut labels: Vec<&str> = Vec::new();
                hits().for_each(|(_, l)| if !labels.contains(&l) { labels.push(l) });
                if let Some((m, _)) = hits().next() {
                    out.push(on(finding(r, labels.join("; ")), &m));
                }
            }
            _ => {}
        }
    }
    out
}

/// The places of all these marks.
pub(crate) fn marks_in(data: &Data, text: &str) -> Vec<Range<usize>> {
    let marks = data.rules.iter().filter(|r| ["missing_value", "open_mark", "open_marks"].contains(&r.check.as_str()));
    marks.filter_map(|r| r.regex.as_ref()).flat_map(|re| re.find_iter(text)).map(|m| m.range()).collect()
}

/// Checks a draft for clauses that do not belong to its procurement type,
/// such as EPF/ESIC in goods. Fails if the type id is not known.
pub fn check_clause_types(data: &Data, type_id: &str, text: &str) -> Result<Vec<Finding>, String> {
    check_clause_types_with(data, type_id, None, text)
}

/// The same, for a bid whose modules are known. Some clauses fit a type only with a module.
pub fn check_clause_types_with(data: &Data, type_id: &str, modules: Option<&[String]>, text: &str) -> Result<Vec<Finding>, String> {
    if let Some(m) = modules.unwrap_or_default().iter().find(|m| !data.module_ids.contains(m)) {
        return Err(format!("unknown module '{m}'. Use: {}", data.module_ids.join(", ")));
    }
    let excluded = data.excluded.get(type_id).ok_or_else(|| {
        let known: Vec<&str> = data.excluded.keys().map(String::as_str).collect();
        format!("unknown procurement type '{type_id}'. Use one of: {}", known.join(", "))
    })?;
    let mut out = Vec::new();
    for r in data.rules.iter().filter(|r| r.check == "excluded_tag_for_type") {
        for line in text.lines() {
            for c in excluded {
                if modules.is_some_and(|have| c.allowed_with.iter().any(|m| have.contains(m))) {
                    continue;
                }
                if let Some(at) = first_hit(line, &c.regex, c.except.as_ref()) {
                    let mut detail = format!("{}: {}", c.label, snippet(line, at.start));
                    if modules.is_none() && !c.allowed_with.is_empty() {
                        detail += &format!(" (allowed if the bid has the module {}; no modules are entered)", c.allowed_with.join(" or "));
                    }
                    out.push(finding_at(r, detail, text, line, at));
                }
            }
        }
    }
    Ok(out)
}

/// The first match of `re` that is not inside a match of `except`.
fn first_hit(line: &str, re: &Regex, except: Option<&Regex>) -> Option<Range<usize>> {
    first_hit_unless(line, re, except, |_| false)
}

/// The same, leaving out matches that `allowed` accepts.
fn first_hit_unless(line: &str, re: &Regex, except: Option<&Regex>, allowed: impl Fn(&str) -> bool) -> Option<Range<usize>> {
    let skip: Vec<_> = except.iter().flat_map(|e| e.find_iter(line)).collect();
    re.find_iter(line)
        .filter(|m| !allowed(m.as_str()))
        .find(|m| !skip.iter().any(|s| s.start() <= m.start() && m.end() <= s.end()))
        .map(|m| m.range())
}

/// A new part of the document: "Annexure-C", "Section II", "Form No. 5". It is at
/// the start of a line, or after a page header, which leaves a wide gap.
static PART_HEADING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:^|\s{2})\s*(?:annexure|annex|appendix|section|chapter|schedule|part|form|format)\b[\s.:\u{2013}\u{2014}-]*(?:no\.?\s*)?(?:[ivxlc]+|[a-z]|\d+)\b",
    )
    .expect("valid pattern")
});

/// Headings of forms that the bidder fills in.
static FORM_HEADING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i:fill in this form)",
        r"|(?:^|\s{2})\s*(?:FORM|Form|FORMAT|Format|PROFORMA|Proforma)\s*(?:No\b|NO\b|[\u{2013}-]|for\b|FOR\b|of\b|OF\b|\d)",
        r"|(?:^|\s{2})INTEGRITY PACT\s*(?:$|\s{2})",
        r"|^\s*(?:[A-Z][\w'\u{2019}/&-]*\s+){1,8}(?:Form|FORM|Format|FORMAT)\s*$",
    ))
    .expect("valid pattern")
});

/// An annexure whose title names a form, such as "Annexure-D  Bank Guarantee".
static FORM_ANNEXURE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:^|\s{2})\s*(?:annexure|annex|appendix|schedule)\b(.{0,60}?)\b(?:form|format|proforma|bank guarantee|surety bond|undertaking|affidavit|declaration|certificate|integrity pact|authori[sz]ation|power of attorney)\b",
    )
    .expect("valid pattern")
});
static SENTENCE_WORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(?:shall|should|must|will|may|is|are)\b").expect("valid pattern"));

/// Some(true) if a form for the bidder starts at line `at`, Some(false) if another
/// part of the document starts there, None if the current part goes on.
fn starts_form(lines: &[&str], at: usize) -> Option<bool> {
    const HEADING_CHARS: usize = 250;
    let mut head: String = lines[at].chars().take(HEADING_CHARS).collect();
    let is_part = PART_HEADING.is_match(&head);
    // The title is often on the line under "Annexure-IV".
    if is_part
        && head.trim().chars().count() < 40
        && let Some(title) = lines[at + 1..].iter().find(|l| !l.trim().is_empty())
    {
        head = format!("{}  {}", head.trim_end(), title.chars().take(HEADING_CHARS).collect::<String>());
    }
    let annexure = FORM_ANNEXURE.captures(&head).is_some_and(|c| !SENTENCE_WORD.is_match(&c[1]));
    if annexure || FORM_HEADING.is_match(&head) {
        return Some(true);
    }
    is_part.then_some(false)
}

static LIST_MARKER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:(\(?)([A-Za-z]|[ivxIVX]+|\d+(?:\.\d+)*)([).])|([-*\u{2022}\u{2013}]))\s").expect("valid pattern")
});

/// The style of a line's list marker: "a)" and "b)" share one, "1." has another.
fn marker_style(line: &str) -> Option<String> {
    let c = LIST_MARKER.captures(line)?;
    if let Some(bullet) = c.get(4) {
        return Some(bullet.as_str().to_string());
    }
    let kind = if c[2].starts_with(|x: char| x.is_ascii_digit()) { '1' } else { 'a' };
    Some(format!("{}{kind}{}", &c[1], &c[3]))
}

/// True if the "or" at the end of line `at` leads on to another list item, or to
/// the rest of the sentence. A table cell ("|") always ends the list.
fn list_goes_on(lines: &[&str], at: usize) -> bool {
    if lines[at].trim_end().ends_with('|') {
        return false;
    }
    let Some(next) = lines[at + 1..].iter().find(|l| !l.trim().is_empty()) else { return false };
    let here = lines[..=at].iter().rev().find_map(|l| marker_style(l));
    match marker_style(next) {
        Some(style) => here.is_none_or(|h| h == style),
        None => next.trim_start().starts_with(char::is_lowercase),
    }
}

/// The end of a table cell or of a block of text.
static CELL_END: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\||\n\s*\n").expect("valid pattern"));
static AND_BEFORE_B: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)quantit\w*.{0,400}?\b(and)\b\s*\(?b\).{0,250}?(?:\bvalu|\brs\b|\u{20b9}|\bamount|\bcost)").expect("valid pattern"));
static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\w+").expect("valid pattern"));

/// The first word written twice in a row, such as "any any".
/// Numbers and single letters are ignored: they repeat in tables.
fn repeated_word(line: &str) -> Option<Range<usize>> {
    let words: Vec<_> = WORD.find_iter(line).collect();
    words.windows(2).find_map(|w| {
        let (a, b) = (w[0], w[1]);
        let only_space_between = line[a.end()..b.start()].chars().all(char::is_whitespace);
        let is_word = a.len() > 1 && a.as_str().chars().all(char::is_alphabetic);
        (only_space_between && is_word && a.as_str().eq_ignore_ascii_case(b.as_str())).then_some(a.start()..b.end())
    })
}

/// A letter of a script that English does not use. Greek is left out, because signs such as
/// \u{3a9} and \u{3bc} stand in specifications.
pub(crate) fn is_foreign(c: char) -> bool {
    matches!(c,
        // Cyrillic, Armenian, Hebrew and Arabic; the scripts of India, and those after them.
        '\u{0400}'..='\u{1CFF}'
        // Japanese, Chinese and Korean, and more scripts of India.
        | '\u{2E80}'..='\u{2FDF}' | '\u{3005}'..='\u{3007}' | '\u{3021}'..='\u{318F}' | '\u{31A0}'..='\u{31FF}' | '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{A4CF}' | '\u{A640}'..='\u{A69F}'
        | '\u{A800}'..='\u{A82F}' | '\u{A840}'..='\u{AB2F}' | '\u{AB70}'..='\u{D7FF}' | '\u{F900}'..='\u{FAFF}' | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFC}' | '\u{FF66}'..='\u{FFDC}'
        | '\u{11000}'..='\u{11FFF}' | '\u{20000}'..='\u{3FFFF}')
}

fn snippet(line: &str, at: usize) -> String {
    let start = line[..at].char_indices().rev().nth(40).map(|(i, _)| i).unwrap_or(0);
    let s: String = line[start..].chars().take(120).collect();
    s.trim().replace('\n', " ")
}

/// Figures map from computed figures (formula id -> value). OEM item figures are keyed "id:item".
pub fn figures_map(figs: &[Figure]) -> BTreeMap<String, f64> {
    figs.iter()
        .map(|f| match &f.item {
            Some(i) => (format!("{}:{}", f.id, i), f.value),
            None => (f.id.clone(), f.value),
        })
        .collect()
}
