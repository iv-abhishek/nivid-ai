//! Nivid AI engine core.
//!
//! Release 1 logic that needs no AI model: document tier selection, PQ formula
//! calculation, and the rule checker. All limits and ratios come from the JSON
//! files in `data/`; nothing is hard-coded here.

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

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
}

#[derive(Debug, Clone, Deserialize)]
pub struct Formula {
    pub id: String,
    pub label: String,
    pub base: String,
    pub ratio: f64,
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
    pub severity: String,
    pub message: String,
    #[serde(default)]
    pub reference: Option<String>,
    #[serde(default)]
    pub blocks_publish: bool,
    #[serde(default)]
    pub decision: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct RuleFile {
    rules: Vec<Rule>,
}

#[derive(Debug, Clone)]
pub struct Data {
    pub tiers: Vec<Tier>,
    pub rounding: Rounding,
    pub formulas: Vec<Formula>,
    pub rules: Vec<Rule>,
}

impl Data {
    pub fn load(dir: &Path) -> Result<Data, String> {
        let read = |name: &str| -> Result<String, String> {
            fs::read_to_string(dir.join(name)).map_err(|e| format!("{name}: {e}"))
        };
        let t: TierFile = serde_json::from_str(&read("tiers.json")?).map_err(|e| e.to_string())?;
        let f: FormulaFile =
            serde_json::from_str(&read("formulas.json")?).map_err(|e| e.to_string())?;
        let r: RuleFile = serde_json::from_str(&read("rules.json")?).map_err(|e| e.to_string())?;
        Ok(Data { tiers: t.tiers, rounding: f.rounding, formulas: f.formulas, rules: r.rules })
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
    /// Main bid quantity (labs, classrooms, units).
    pub quantity: f64,
    /// Quantity per OEM item, e.g. {"desktop": 3500, "ifp": 500}.
    #[serde(default)]
    pub items: BTreeMap<String, f64>,
    /// Department overrides of formula ratios, by formula id.
    #[serde(default)]
    pub ratio_overrides: BTreeMap<String, f64>,
    /// True for purchases within the direct / L1 limits (tier T0).
    #[serde(default)]
    pub small_purchase: bool,
}

// ---------- tier ----------

pub fn tier<'a>(data: &'a Data, p: &Project) -> &'a Tier {
    if p.small_purchase {
        if let Some(t) = data.tiers.iter().find(|t| t.route_based) {
            return t;
        }
    }
    data.tiers
        .iter()
        .filter(|t| !t.route_based)
        .find(|t| {
            let lo = t.min_cr.unwrap_or(0.0);
            let above_lo = if lo == 0.0 { p.value_cr >= 0.0 } else { p.value_cr > lo };
            above_lo && t.max_cr.map_or(true, |hi| p.value_cr <= hi)
        })
        .expect("tiers.json must cover every value")
}

// ---------- formulas ----------

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Figure {
    pub id: String,
    /// For OEM item formulas, the item name ("desktop", "ifp").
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

fn round_step(x: f64, steps: &[Step]) -> f64 {
    let step = steps
        .iter()
        .find(|s| s.below.map_or(true, |b| x < b))
        .map(|s| s.step)
        .unwrap_or(1.0);
    let r = (x / step).round() * step;
    (r * 100.0).round() / 100.0
}

pub fn compute(data: &Data, p: &Project) -> Vec<Figure> {
    let mut out = Vec::new();
    for f in &data.formulas {
        let ratio = *p.ratio_overrides.get(&f.id).unwrap_or(&f.ratio);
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
                    value: round_step(raw, &data.rounding.value_cr),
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
}

fn finding(r: &Rule, detail: String) -> Finding {
    Finding {
        rule: r.id.clone(),
        severity: r.severity.clone(),
        message: r.message.clone(),
        detail,
        reference: r.reference.clone(),
        blocks_publish: r.blocks_publish,
        decision: r.decision,
    }
}

/// Checks a set of PQ figures as they appear in a draft (computed or typed by the user).
/// `figures` maps formula id to the value in the draft; base values come from the project.
pub fn check_figures(data: &Data, p: &Project, figures: &BTreeMap<String, f64>) -> Vec<Finding> {
    let base_of = |id: &str| -> Option<f64> {
        data.formula(id).map(|f| match f.base.as_str() {
            "value" => p.value_cr,
            _ => p.quantity,
        })
    };
    let mut out = Vec::new();
    for r in &data.rules {
        match r.check.as_str() {
            "ratio_above" | "ratio_above_needs_reason" => {
                let (Some(t), Some(limit)) = (&r.target, r.limit) else { continue };
                let (Some(v), Some(base)) = (figures.get(t), base_of(t)) else { continue };
                if base > 0.0 {
                    let ratio = v / base;
                    let hit = if r.check == "ratio_above" { ratio > limit + 1e-9 } else { ratio > limit + 1e-9 };
                    if hit {
                        out.push(finding(r, format!("{t} = {v} is {:.2} times the base of {base}", ratio)));
                    }
                }
            }
            "cumulative_below_single" => {
                if let [cum, single] = r.targets.as_slice() {
                    if let (Some(c), Some(s)) = (figures.get(cum), figures.get(single)) {
                        if c < s {
                            out.push(finding(r, format!("{cum} = {c} is below {single} = {s}")));
                        }
                    }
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

/// Checks document text: leftover notes, repeated words, hanging lists,
/// non-English script, and "and" between quantity and value tests.
pub fn check_text(data: &Data, text: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    for r in &data.rules {
        match r.check.as_str() {
            "text_pattern" => {
                let Some(pat) = &r.pattern else { continue };
                let re = Regex::new(pat).expect("valid rule pattern");
                for line in text.lines() {
                    if let Some(m) = re.find(line) {
                        if r.id == "R010" && !is_true_repeat(m.as_str()) {
                            continue;
                        }
                        out.push(finding(r, snippet(line, m.start())));
                    }
                }
            }
            "non_english" => {
                for line in text.lines() {
                    if let Some((i, _)) = line.char_indices().find(|(_, c)| is_indic(*c)) {
                        out.push(finding(r, snippet(line, i)));
                    }
                }
            }
            "and_or_between_tests" => {
                let re = Regex::new(r"(?is)quantit\w*.{0,400}?\b(and)\b\s*\(?b\)").unwrap();
                for line in text.lines() {
                    if let Some(m) = re.find(line) {
                        out.push(finding(r, snippet(line, m.start())));
                    }
                }
            }
            _ => {}
        }
    }
    out
}

fn is_true_repeat(s: &str) -> bool {
    let w: Vec<&str> = s.split_whitespace().collect();
    // Ignore numbers and common legitimate repeats in tables.
    w.len() == 2 && w[0].eq_ignore_ascii_case(w[1]) && w[0].chars().all(|c| c.is_alphabetic()) && w[0].len() > 1
}

fn is_indic(c: char) -> bool {
    // Devanagari through Malayalam, plus Odia, Gurmukhi etc. (U+0900–U+0DFF), and Urdu/Arabic.
    ('\u{0900}'..='\u{0DFF}').contains(&c) || ('\u{0600}'..='\u{06FF}').contains(&c)
}

fn snippet(line: &str, at: usize) -> String {
    let start = line[..at].char_indices().rev().nth(40).map(|(i, _)| i).unwrap_or(0);
    let s: String = line[start..].chars().take(120).collect();
    s.trim().to_string()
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
