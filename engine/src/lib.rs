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
use std::sync::LazyLock;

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
    /// Optional round-down for crore values: go up only if the next step is within this share.
    pub round_down_margin: f64,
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
    /// `pattern`, compiled when the data is loaded.
    #[serde(skip)]
    regex: Option<Regex>,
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
        let mut r: RuleFile =
            serde_json::from_str(&read("rules.json")?).map_err(|e| e.to_string())?;
        for rule in &mut r.rules {
            if let Some(p) = &rule.pattern {
                let re = Regex::new(p).map_err(|e| format!("rules.json {}: {e}", rule.id))?;
                rule.regex = Some(re);
            }
        }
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
    /// Optional: round crore values down instead of to the nearest step. Off by default.
    #[serde(default)]
    pub round_down: bool,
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

fn step_for(x: f64, steps: &[Step]) -> f64 {
    steps
        .iter()
        .find(|s| s.below.is_none_or(|b| x < b))
        .map(|s| s.step)
        .unwrap_or(1.0)
}

fn two_places(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

fn round_step(x: f64, steps: &[Step]) -> f64 {
    let step = step_for(x, steps);
    two_places((x / step).round() * step)
}

/// Rounds down, unless the next step up is within `margin` of the figure.
/// A figure already on a step stays as it is.
fn round_step_down(x: f64, steps: &[Step], margin: f64) -> f64 {
    let step = step_for(x, steps);
    let low = (x / step + 1e-9).floor() * step;
    let on_step = (x - low).abs() < 1e-9;
    let next = low + step;
    two_places(if !on_step && next - x <= x * margin { next } else { low })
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
    let base_of = |id: &str| -> Option<(f64, &[Step])> {
        data.formula(id).map(|f| match f.base.as_str() {
            "value" => (p.value_cr, data.rounding.value_cr.as_slice()),
            _ => (p.quantity, data.rounding.quantity.as_slice()),
        })
    };
    let mut out = Vec::new();
    for r in &data.rules {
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

/// Checks document text: leftover notes, repeated words, hanging lists,
/// non-English script, and "and" between quantity and value tests.
pub fn check_text(data: &Data, text: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    for r in &data.rules {
        match r.check.as_str() {
            "text_pattern" => {
                let Some(re) = &r.regex else { continue };
                for line in text.lines() {
                    if let Some(m) = re.find(line) {
                        out.push(finding(r, snippet(line, m.start())));
                    }
                }
            }
            "repeated_word" => {
                for line in text.lines() {
                    if let Some(at) = repeated_word(line) {
                        out.push(finding(r, snippet(line, at)));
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
                for line in text.lines() {
                    if let Some(m) = AND_BEFORE_B.find(line) {
                        out.push(finding(r, snippet(line, m.start())));
                    }
                }
            }
            _ => {}
        }
    }
    out
}

static AND_BEFORE_B: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)quantit\w*.{0,400}?\b(and)\b\s*\(?b\)").expect("valid pattern"));
static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\w+").expect("valid pattern"));

/// Start of the first word written twice in a row, such as "any any".
/// Numbers and single letters are ignored: they repeat in tables.
fn repeated_word(line: &str) -> Option<usize> {
    let words: Vec<_> = WORD.find_iter(line).collect();
    words.windows(2).find_map(|w| {
        let (a, b) = (w[0], w[1]);
        let only_space_between = line[a.end()..b.start()].chars().all(char::is_whitespace);
        let is_word = a.len() > 1 && a.as_str().chars().all(char::is_alphabetic);
        (only_space_between && is_word && a.as_str().eq_ignore_ascii_case(b.as_str())).then_some(a.start())
    })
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
