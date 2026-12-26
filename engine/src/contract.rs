//! The contract points that a set of terms already covers, so that a draft can point to them
//! and the department's own figures can be compared with them. The points, the figures and what
//! may differ are data in `terms.json`.

use crate::terms::{Check, EPS, Row, TermTable, Topic, applicable, citation, row_finding};
use crate::{Data, Finding, Project};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// A point a contract has to settle, whether or not a rule covers it.
#[derive(Debug, Clone, Deserialize)]
pub struct ContractPoint {
    pub id: String,
    pub label: String,
}

/// Which figures of the department agree with the one in the terms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Agrees {
    Same,
    AtLeast,
    AtMost,
}

/// A figure that has a field of its own in the project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Input {
    WarrantyMonths,
    BidValidityDays,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TermFigure {
    pub id: String,
    pub label: String,
    pub value: f64,
    /// Written straight after the number, such as "%" or " days".
    pub unit: String,
    pub agrees: Agrees,
    #[serde(default)]
    pub input: Option<Input>,
}

impl TermFigure {
    fn asked(&self, p: &Project) -> Option<f64> {
        let c = p.terms.as_ref()?;
        match self.input {
            Some(Input::WarrantyMonths) => p.warranty_months.map(f64::from),
            Some(Input::BidValidityDays) => c.bid_validity_days.map(f64::from),
            None => c.contract.get(&self.id).copied(),
        }
    }

    fn accepts(&self, x: f64) -> bool {
        match self.agrees {
            Agrees::Same => (x - self.value).abs() <= EPS,
            Agrees::AtLeast => x >= self.value - EPS,
            Agrees::AtMost => x <= self.value + EPS,
        }
    }
}

/// What the terms say on one point.
#[derive(Debug, Clone, Deserialize)]
pub struct ContractTerm {
    #[serde(default)]
    pub figures: Vec<TermFigure>,
    /// True only where the terms let the buyer set something else. Must be said.
    pub may_differ: bool,
    /// This point follows the buyer's main place of business.
    #[serde(default)]
    pub main_place: bool,
}

/// The fields a contract term may have. A misspelt one would otherwise be left out without a word.
const FIELDS: [&str; 24] = [
    "id", "topic", "level", "layer", "kind", "point", "may_differ", "figures", "main_place", "rule_sets", "government", "channel", "methods", "supply",
    "effective_from", "effective_to", "source", "strength", "source_status", "verified", "severity", "message", "guidance", "to_check",
];

/// The same for rows on local content and land borders, which have these too.
const LOCAL_FIELDS: [&str; 14] = [
    "binds", "class", "min_pct", "max_pct", "pct", "classes", "in_global_tender", "notified", "below_cr", "above_cr", "only_for", "case", "lowest_share_pct", "sectors",
];

pub(crate) fn unknown_field(row: &serde_json::Value) -> Option<&str> {
    let local = row["topic"] == "local_content" || row["topic"] == "land_border";
    row.as_object()?.keys().map(String::as_str).find(|k| (local && !FIELDS.contains(k) && !LOCAL_FIELDS.contains(k)) || (row["kind"] == "contract_term" && !FIELDS.contains(k)))
}

/// Checks that belong to contract terms, when the table is loaded.
pub(crate) fn check_table(t: &TermTable) -> Result<(), String> {
    let mut points = BTreeSet::new();
    if let Some(p) = t.contract_points.iter().find(|p| !points.insert(&p.id)) {
        return Err(format!("terms.json: the contract point {} is listed twice", p.id));
    }
    let mut used = BTreeMap::new();
    for r in &t.rows {
        let bad = |what: &str| Err(format!("terms.json {}: {what}", r.id));
        let Check::ContractTerm(term) = &r.check else {
            if r.topic == Topic::Contract {
                return bad("a row of this topic must be a contract term");
            }
            continue;
        };
        if r.topic != Topic::Contract {
            return bad("a contract term needs the topic contract");
        }
        match &r.point {
            None => return bad("a contract term needs a point"),
            Some(p) if !points.contains(p) => return bad(&format!("unknown point {p}")),
            _ => {}
        }
        let mut ids = BTreeSet::new();
        if !term.figures.iter().all(|f| ids.insert(&f.id) && f.value.is_finite() && f.value >= 0.0) {
            return bad("a figure is negative, or its id is used twice");
        }
        let shape = |f: &TermFigure| (r.point.clone(), f.unit.clone(), f.input);
        if term.figures.iter().any(|f| *used.entry(&f.id).or_insert(shape(f)) != shape(f)) {
            return bad("a figure has another point, unit or input in another row");
        }
    }
    Ok(())
}

fn terms_of<'a>(a: &'a Row, b: &'a Row) -> Option<(&'a ContractTerm, &'a ContractTerm)> {
    match (&a.check, &b.check) {
        (Check::ContractTerm(x), Check::ContractTerm(y)) if a.point == b.point => Some((x, y)),
        _ => None,
    }
}

/// Whether two rows are terms on the same point.
pub(crate) fn same_point(a: &Row, b: &Row) -> bool {
    terms_of(a, b).is_some()
}

/// Whether following term `a` could break term `b`. A tighter figure does not.
pub(crate) fn breaks(a: &Row, b: &Row) -> bool {
    terms_of(a, b).is_some_and(|(x, y)| {
        let against = |f: &TermFigure| y.figures.iter().any(|g| g.id == f.id && !g.accepts(f.value));
        x.main_place != y.main_place || (!y.may_differ && x.figures.iter().any(against))
    })
}

fn gives(t: &ContractTerm, id: &str) -> bool {
    t.figures.iter().any(|f| f.id == id)
}

/// Whether another row of the same level, from a higher layer or of a later date, gives the figure instead of `r`.
fn superseded(r: &Row, id: &str, rows: &[&Row]) -> bool {
    let above = |b: &Row| b.layer < r.layer || (b.layer == r.layer && b.effective_from > r.effective_from);
    rows.iter().any(|b| b.level == r.level && above(b) && terms_of(r, b).is_some_and(|(_, y)| gives(y, id)))
}

/// Whether the lower row `a` loosens the higher row `b`, leaving out figures that other rows replace.
pub(crate) fn loosens(a: &Row, b: &Row, rows: &[&Row]) -> bool {
    terms_of(a, b).is_some_and(|(x, y)| {
        let live = |f: &TermFigure| !superseded(a, &f.id, rows) && !superseded(b, &f.id, rows);
        let against = |f: &TermFigure| live(f) && y.figures.iter().any(|g| g.id == f.id && !g.accepts(f.value));
        x.main_place != y.main_place || (!y.may_differ && x.figures.iter().any(against))
    })
}

/// Whether two rows of one level, layer and date cannot both be followed.
pub(crate) fn disagree(a: &Row, b: &Row) -> bool {
    terms_of(a, b).is_some_and(|(x, y)| {
        let clash = |f: &TermFigure| y.figures.iter().any(|g| g.id == f.id && !g.accepts(f.value) && !f.accepts(g.value));
        a.effective_from == b.effective_from && (x.main_place != y.main_place || x.figures.iter().any(clash))
    })
}

/// Whether `b`, of a higher layer or a later date at the same level, leaves nothing of `a` to apply.
pub(crate) fn replaces(b: &Row, a: &Row) -> bool {
    terms_of(a, b).is_some_and(|(x, y)| x.figures.iter().all(|f| gives(y, &f.id)))
}

fn trimmed(s: Option<&String>) -> Option<&str> {
    s.map(|x| x.trim()).filter(|x| !x.is_empty())
}

/// Refuses a figure the table does not know, or that is entered somewhere else.
pub(crate) fn refuse(data: &Data, p: &Project) -> Result<(), String> {
    let Some(c) = &p.terms else { return Ok(()) };
    for (id, x) in &c.contract {
        let figures = data.terms.rows.iter().filter_map(|r| if let Check::ContractTerm(t) = &r.check { Some(&t.figures) } else { None });
        match figures.flatten().find(|f| f.id == *id) {
            None => return Err(format!("Unknown contract figure '{id}'")),
            Some(f) if f.input.is_some() => return Err(format!("'{id}' has a field of its own. Enter it there.")),
            _ => {}
        }
        if !x.is_finite() || *x < 0.0 {
            return Err(format!("{x} is not a valid value for '{id}'"));
        }
    }
    Ok(())
}

/// The name of a contract figure, if the table has it.
pub(crate) fn figure_label<'a>(data: &'a Data, id: &str) -> Option<&'a str> {
    let figures = data.terms.rows.iter().filter_map(|r| if let Check::ContractTerm(t) = &r.check { Some(&t.figures) } else { None });
    figures.flatten().find(|f| f.id == id).map(|f| f.label.as_str())
}

/// "1 month", "12 months", "5%".
fn amount(x: f64, unit: &str) -> String {
    format!("{x}{}", if x == 1.0 { unit.strip_suffix('s').unwrap_or(unit) } else { unit })
}

/// The figures the department gives that no deciding term covers.
pub(crate) fn uncovered<'a>(data: &'a Data, p: &Project, rows: &[&Row]) -> Vec<&'a str> {
    let covered = |id: &str| rows.iter().any(|r| matches!(&r.check, Check::ContractTerm(t) if gives(t, id)));
    let asked = p.terms.iter().flat_map(|c| c.contract.keys()).filter(|id| !covered(id));
    let known = || data.terms.rows.iter().filter_map(|r| if let Check::ContractTerm(t) = &r.check { Some(&t.figures) } else { None }).flatten();
    asked.filter_map(|id| known().find(|f| f.id == *id)).map(|f| f.label.as_str()).collect()
}

/// Where the department's own choices differ from a term. It never blocks.
pub(crate) fn compare(r: &Row, term: &ContractTerm, p: &Project, rows: &[&Row]) -> Vec<Finding> {
    let severity = if term.may_differ { "advisory" } else { &r.severity };
    let mut out: Vec<Finding> = Vec::new();
    for f in term.figures.iter().filter(|f| !superseded(r, &f.id, rows)) {
        if let Some(x) = f.asked(p).filter(|x| !f.accepts(*x)) {
            let detail = format!("{}: {} in the draft, {} in the rule.", f.label, amount(x, &f.unit), amount(f.value, &f.unit));
            out.push(row_finding(r, severity, &r.message, detail));
        }
    }
    if let (true, Some(c)) = (term.main_place, &p.terms)
        && let (Some(main), Some(office)) = (trimmed(c.main_place.as_ref()), trimmed(c.registered_place.as_ref()))
        && main.to_lowercase() != office.to_lowercase()
    {
        out.push(row_finding(r, severity, &r.message, format!("The main place of business is {main}. The registered address is in {office}. The draft follows {main}.")));
    }
    out
}

#[derive(Debug, Clone, Serialize)]
pub struct CoverRow {
    pub id: String,
    pub level: u8,
    pub message: String,
    pub may_differ: bool,
    /// Figures in the message that another row gives instead.
    pub replaced: Vec<String>,
    pub verified: bool,
    /// Only for a verified row.
    pub reference: Option<String>,
}

/// Whether the rules in force already cover a contract point for this buyer, route and date.
#[derive(Debug, Clone, Serialize)]
pub struct Cover {
    pub point: String,
    pub label: String,
    /// False: no rule is known. A draft must not claim that the point is covered.
    pub confirmed: bool,
    pub rows: Vec<CoverRow>,
    /// The place the point follows, where it follows one.
    pub place: Option<String>,
    /// What the user still has to give.
    pub missing: Vec<String>,
}

pub fn cover(data: &Data, p: &Project, point: &str) -> Result<Cover, String> {
    let known = data.terms.contract_points.iter().find(|x| x.id == point).ok_or_else(|| format!("Unknown contract point '{point}'"))?;
    let resolved = applicable(data, p)?;
    let mut out = Cover { point: known.id.clone(), label: known.label.clone(), confirmed: false, rows: Vec::new(), place: None, missing: Vec::new() };
    for r in resolved.binding.iter().filter(|r| r.point.as_deref() == Some(point)) {
        let Check::ContractTerm(term) = &r.check else { continue };
        if term.main_place {
            out.place = trimmed(resolved.choices.main_place.as_ref()).map(Into::into);
            if out.place.is_none() {
                out.missing.push("Main place of business".into());
            }
        }
        let replaced = term.figures.iter().filter(|f| superseded(r, &f.id, &resolved.binding)).map(|f| f.label.clone()).collect();
        out.rows.push(CoverRow { id: r.id.clone(), level: r.level, message: r.message.clone(), may_differ: term.may_differ, replaced, verified: r.verified, reference: citation(r) });
    }
    out.confirmed = !out.rows.is_empty();
    Ok(out)
}
