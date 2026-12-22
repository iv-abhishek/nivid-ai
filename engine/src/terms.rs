//! EMD, PBG, payment and RA rules. Every limit is a dated row in `data/terms.json`;
//! this module knows only the kinds of rule, never the values.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Topic {
    Emd,
    Pbg,
    Payment,
    Ra,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    Gem,
    OutsideGem,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    Direct,
    L1,
    Bid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Supply {
    Goods,
    Services,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Payee {
    Private,
    Government,
    Maintenance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Beyond {
    BidValidity,
    Obligations,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RaRule {
    Half,
    H1,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Condition {
    pub id: String,
    pub label: String,
}

/// What a row says. The kind decides the check; the row carries the values.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Check {
    NotDue,
    NoneBelow { below_cr: f64 },
    NoneUpTo { up_to_cr: f64 },
    Range { min_pct: Option<f64>, max_pct: Option<f64>, recommended_pct: Option<f64> },
    /// Any other rate needs a recorded approval.
    UsualRate { pct: f64 },
    Validity { days: Option<u32>, months: Option<u32>, beyond: Beyond },
    Note,
    PayWithin { days: u32 },
    AdvanceLimit { payee: Payee, max_pct: Option<f64>, max_months: Option<f64> },
    AdvanceGuarantee,
    RaRequiredAbove { above_cr: f64 },
    RaConditions { conditions: Vec<Condition> },
    RaSelect { rule: RaRule, all_up_to: u32, share: Option<f64>, drop_highest: Option<u32>, notes: Vec<String> },
}

#[derive(Debug, Clone, Deserialize)]
pub struct Source {
    pub document: String,
    pub date: String,
    pub para: String,
    pub page: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Row {
    pub id: String,
    pub topic: Topic,
    #[serde(flatten)]
    pub check: Check,
    /// Empty: every buyer.
    #[serde(default)]
    pub rule_sets: Vec<String>,
    #[serde(default)]
    pub channel: Option<Channel>,
    /// Empty: every method.
    #[serde(default)]
    pub methods: Vec<Method>,
    #[serde(default)]
    pub supply: Option<Supply>,
    pub effective_from: String,
    pub effective_to: Option<String>,
    pub source: Source,
    /// Set to true only by the owner.
    pub verified: bool,
    pub severity: String,
    pub message: String,
}

impl Row {
    /// Dates are YYYY-MM-DD, so they compare as text.
    pub fn in_force(&self, date: &str) -> bool {
        self.effective_from.as_str() <= date && self.effective_to.as_deref().is_none_or(|to| date <= to)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct RuleSet {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TermTable {
    pub rule_sets: Vec<RuleSet>,
    pub rows: Vec<Row>,
}

impl TermTable {
    pub(crate) fn parse(text: &str) -> Result<TermTable, String> {
        let table: TermTable = serde_json::from_str(text).map_err(|e| format!("terms.json: {e}"))?;
        let mut ids = BTreeSet::new();
        for r in &table.rows {
            let bad = |what: &str| Err(format!("terms.json {}: {what}", r.id));
            if !ids.insert(&r.id) {
                return bad("the id is used twice");
            }
            let dates = [Some(&r.effective_from), r.effective_to.as_ref(), Some(&r.source.date)];
            if !dates.into_iter().flatten().all(|d| is_date(d)) {
                return bad("dates must be real dates, as YYYY-MM-DD");
            }
            if r.effective_to.as_ref().is_some_and(|to| *to < r.effective_from) {
                return bad("it ends before it starts");
            }
            if r.source.document.trim().is_empty() || r.source.para.trim().is_empty() || r.source.page == 0 {
                return bad("the source needs a document, para and page");
            }
            if let Some(s) = r.rule_sets.iter().find(|s| table.rule_set(s).is_none()) {
                return bad(&format!("unknown rule set {s}"));
            }
            match &r.check {
                Check::Range { min_pct, max_pct, .. } if min_pct.unwrap_or(0.0) > max_pct.unwrap_or(f64::MAX) => {
                    return bad("the range is upside down");
                }
                Check::Validity { days: None, months: None, .. } => return bad("the validity needs days or months"),
                Check::AdvanceLimit { max_pct: None, max_months: None, .. } => return bad("the advance needs a limit"),
                Check::RaSelect { share: None, drop_highest: None, .. } => return bad("the RA rule needs a share or a number"),
                _ => {}
            }
        }
        Ok(table)
    }

    pub fn rule_set(&self, id: &str) -> Option<&RuleSet> {
        self.rule_sets.iter().find(|s| s.id == id)
    }
}

/// A real calendar date written as YYYY-MM-DD.
pub(crate) fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' || !s.bytes().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit()) {
        return false;
    }
    let num = |from: usize, to: usize| s[from..to].parse::<u32>().unwrap_or(0);
    let (y, m, d) = (num(0, 4), num(5, 7), num(8, 10));
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let last = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    (1..=last).contains(&d)
}
