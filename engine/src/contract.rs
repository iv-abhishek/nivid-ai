//! The contract points that a set of terms already covers, so that a draft can point to them
//! and the department's own figures can be compared with them. The points, the figures and what
//! may differ are data in `terms.json`.

use crate::terms::{Check, EPS, Row, TermTable, Topic, applicable, citation, row_finding};
use crate::{Data, Finding, Project};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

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

/// Checks that belong to contract terms, when the table is loaded.
pub(crate) fn check_table(t: &TermTable) -> Result<(), String> {
    let mut points = BTreeSet::new();
    if let Some(p) = t.contract_points.iter().find(|p| !points.insert(&p.id)) {
        return Err(format!("terms.json: the contract point {} is listed twice", p.id));
    }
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
    }
    Ok(())
}

/// Whether two rows on one point give different figures.
pub(crate) fn differ(a: &ContractTerm, b: &ContractTerm) -> bool {
    let values = |t: &ContractTerm| t.figures.iter().map(|f| (f.id.clone(), f.value.to_bits())).collect::<BTreeSet<_>>();
    values(a) != values(b)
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

/// Where the department's own choices differ from a term. It never blocks.
pub(crate) fn compare(r: &Row, term: &ContractTerm, p: &Project) -> Vec<Finding> {
    let severity = if term.may_differ { "advisory" } else { &r.severity };
    let mut out: Vec<Finding> = Vec::new();
    for f in &term.figures {
        if let Some(x) = f.asked(p).filter(|x| !f.accepts(*x)) {
            let detail = format!("{}: {x}{u} in the draft, {}{u} in the rule.", f.label, f.value, u = f.unit);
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
        out.rows.push(CoverRow { id: r.id.clone(), level: r.level, message: r.message.clone(), may_differ: term.may_differ, verified: r.verified, reference: citation(r) });
    }
    out.confirmed = !out.rows.is_empty();
    Ok(out)
}
