//! How far a rule reaches. A binding rule may warn or block. An advisory one, from an
//! obsolete or guidance document, only suggests, and only where no binding rule disagrees.
//! Which documents are advisory is data.

use crate::terms::{Check, Choices, EPS, Row, Topic, not_due, range_text, row_finding, validity_text};
use crate::Finding;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Strength {
    Binding,
    Advisory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceStatus {
    InForce,
    Obsolete,
}

pub(crate) const SUGGESTION: &str = "suggestion";

pub(crate) fn allowed(strength: Strength, status: SourceStatus) -> Result<(), String> {
    match (strength, status) {
        (Strength::Binding, SourceStatus::Obsolete) => Err("an obsolete document cannot be binding".into()),
        _ => Ok(()),
    }
}

pub(crate) fn suggestion_label(document: &str, status: SourceStatus) -> String {
    let obsolete = if status == SourceStatus::Obsolete { " (obsolete)" } else { "" };
    format!("Suggestion \u{2013} based on {document}{obsolete}, for guidance only. Not a binding rule.")
}

/// The percentages a rate row accepts, lowest and highest.
fn rates(r: &Row) -> Option<(f64, f64)> {
    match r.check {
        Check::Range { min_pct, max_pct, .. } => Some((min_pct.unwrap_or(0.0), max_pct.unwrap_or(f64::MAX))),
        Check::UsualRate { pct, only_above } => Some((if only_above { 0.0 } else { pct }, pct)),
        _ => None,
    }
}

/// Whether following the advisory row `a` could break the binding row `b`, or cannot be compared with it.
fn conflicts(a: &Row, b: &Row, value_cr: f64) -> bool {
    if a.topic != b.topic {
        return false;
    }
    // Free text cannot be compared, so it gives way to any binding rule on the topic.
    if matches!(a.check, Check::Note) {
        return true;
    }
    if matches!(a.topic, Topic::Emd | Topic::Pbg) {
        if matches!(b.check, Check::Note) {
            return false;
        }
        if not_due(a, value_cr) != not_due(b, value_cr) {
            return true;
        }
    }
    if let (Some((lo, hi)), Some((min, max))) = (rates(a), rates(b)) {
        return lo < min - EPS || hi > max + EPS;
    }
    match (&a.check, &b.check) {
        (Check::Validity { days, months, beyond }, Check::Validity { days: d, months: m, beyond: y }) => beyond == y && (days, months) != (d, m),
        (Check::PayWithin { days }, Check::PayWithin { days: limit }) => days > limit,
        (Check::AdvanceLimit { payee, max_pct, max_months }, Check::AdvanceLimit { payee: to, max_pct: pct, max_months: months }) => {
            let over = |mine: &Option<f64>, limit: &Option<f64>| match (mine, limit) {
                (Some(x), Some(l)) => *x > l + EPS,
                (None, None) => false,
                _ => true,
            };
            payee == to && (over(max_pct, pct) || over(max_months, months))
        }
        (Check::RaRequiredAbove { above_cr }, Check::RaRequiredAbove { above_cr: limit }) => (above_cr - limit).abs() > EPS,
        (Check::RaConditions { conditions }, Check::RaConditions { conditions: known }) => conditions.iter().any(|c| known.iter().all(|k| k.id != c.id)),
        // Where RA is required, nothing may suggest that it does not suit.
        (Check::RaConditions { .. }, Check::RaRequiredAbove { above_cr }) => value_cr > above_cr + EPS,
        (
            Check::RaSelect { rule, all_up_to, share, drop_highest, .. },
            Check::RaSelect { rule: r, all_up_to: n, share: s, drop_highest: d, .. },
        ) => rule == r && (all_up_to, share, drop_highest) != (n, s, d),
        _ => false,
    }
}

/// What to say about the choices, or None if the row has nothing to add.
fn detail(r: &Row, c: &Choices, value_cr: f64) -> Option<String> {
    let name = if r.topic == Topic::Emd { "EMD" } else { "PBG" };
    match &r.check {
        Check::Note => Some(String::new()),
        Check::NotDue | Check::NoneBelow { .. } | Check::NoneUpTo { .. } => {
            not_due(r, value_cr).then(|| format!("Suggested: no {name} for Rs. {value_cr} Cr."))
        }
        Check::Range { .. } | Check::UsualRate { .. } => {
            let (lo, hi) = rates(r)?;
            let suggested = format!("Suggested: {}.", range_text((lo > 0.0).then_some(lo), (hi < f64::MAX).then_some(hi)));
            match c.pct(r.topic) {
                None => Some(suggested),
                Some(x) if x < lo - EPS || x > hi + EPS => Some(format!("{name} is {x}%. {suggested}")),
                Some(_) => None,
            }
        }
        Check::Validity { days, months, beyond } => Some(format!("Suggested: valid {}.", validity_text(*days, *months, *beyond, c.bid_validity_days))),
        Check::PayWithin { days } => match c.payment_days {
            None => Some(format!("Suggested: within {days} days.")),
            Some(x) if x > *days => Some(format!("Payment is set at {x} days. Suggested: within {days} days.")),
            Some(_) => None,
        },
        Check::AdvanceLimit { payee, max_pct, max_months } => {
            let a = c.advance.as_ref().filter(|a| a.payee == *payee)?;
            [(a.pct, max_pct, "%"), (a.months, max_months, " months' payment")].into_iter().find_map(|(asked, limit, unit)| {
                let limit = (*limit)?;
                match asked {
                    Some(x) if x <= limit + EPS => None,
                    Some(x) => Some(format!("Advance is {x}{unit}. Suggested: up to {limit}{unit}.")),
                    None => Some(format!("Suggested: up to {limit}{unit}.")),
                }
            })
        }
        Check::AdvanceGuarantee => c.advance.as_ref().filter(|a| !a.guarantee).map(|_| "No guarantee is recorded for the advance.".into()),
        Check::RaRequiredAbove { above_cr } => {
            (value_cr > above_cr + EPS && c.ra != Some(true) && !c.approvals.contains(&Topic::Ra)).then(|| format!("Suggested: RA above Rs. {above_cr} Cr."))
        }
        Check::RaConditions { conditions } => {
            let missing: Vec<&str> = conditions.iter().filter(|k| c.ra_conditions.get(&k.id) == Some(&false)).map(|k| k.label.as_str()).collect();
            (c.ra == Some(true) && !missing.is_empty()).then(|| format!("RA works best with {}.", missing.join("; ")))
        }
        Check::RaSelect { rule, .. } => (c.ra_rule == Some(*rule)).then(String::new),
    }
}

/// The suggestions left once the binding rows have had their say.
pub(crate) fn suggestions(c: &Choices, value_cr: f64, rows: &[&Row]) -> Vec<Finding> {
    let (binding, advisory): (Vec<&Row>, Vec<&Row>) = rows.iter().partition(|r| r.strength == Strength::Binding);
    let shown: Vec<&Row> = advisory.into_iter().filter(|a| !binding.iter().any(|b| conflicts(a, b, value_cr))).collect();
    let none_due = |t: Topic| shown.iter().any(|r| r.topic == t && not_due(r, value_cr));
    shown
        .iter()
        .filter(|r| not_due(r, value_cr) || !none_due(r.topic))
        .filter_map(|r| {
            let d = detail(r, c, value_cr)?;
            Some(row_finding(r, SUGGESTION, &r.message, d).into_suggestion(&r.source.document, r.source_status))
        })
        .collect()
}
