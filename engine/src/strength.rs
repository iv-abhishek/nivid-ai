//! How far a rule reaches. A binding rule may warn or block. An advisory one, from an
//! obsolete or guidance document, only suggests, and only where no binding rule disagrees.
//! Which documents are advisory is data.

use crate::Finding;
use crate::precedence::{Resolved, rates};
use crate::terms::{Check, Choices, EPS, Row, Topic, not_due, range_text, row_finding, validity_text};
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

/// What to say about the choices, or None if the row has nothing to add.
fn detail(r: &Row, c: &Choices, value_cr: f64) -> Option<String> {
    let name = if r.topic == Topic::Emd { "EMD" } else { "PBG" };
    match &r.check {
        Check::Note => Some(String::new()),
        Check::NotDue | Check::NoneBelow { .. } | Check::NoneUpTo { .. } => {
            not_due(r, value_cr).then(|| format!("Suggested: no {name} for Rs. {value_cr} Cr."))
        }
        Check::Range { .. } | Check::UsualRate { .. } => {
            let (lo, hi) = rates(r, value_cr)?;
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
        // The intake shows the rules on purchase routes.
        Check::RouteLimit(_) | Check::RouteConditions { .. } | Check::CustomBid { .. } | Check::NoSplitting | Check::ContractTerm(_) => None,
        Check::Protected { .. } | Check::ApprovalRequired => None,
        // The module on local content says what there is to say.
        Check::Background
        | Check::LocalClass { .. }
        | Check::WhoMayBid { .. }
        | Check::GlobalTenderApproval { .. }
        | Check::PreferenceMargin { .. }
        | Check::LowestShare { .. }
        | Check::ExemptBelow { .. }
        | Check::ExemptCase { .. }
        | Check::ProofWithBid
        | Check::AccountantCertificate { .. }
        | Check::ClassFalls { .. }
        | Check::FollowByChoice
        | Check::TechnologyTransfer { .. }
        | Check::Undertaking => None,
        Check::RaSelect { rule, .. } => (c.ra_rule == Some(*rule)).then(String::new),
    }
}

/// The suggestions left once every higher level has had its say.
pub(crate) fn suggestions(r: &Resolved, value_cr: f64) -> Vec<Finding> {
    let none_due = |t: Topic| r.guidance.iter().any(|g| g.topic == t && not_due(g, value_cr));
    r.guidance
        .iter()
        .filter(|g| not_due(g, value_cr) || !none_due(g.topic))
        .filter_map(|g| {
            let d = detail(g, r.choices, value_cr)?;
            Some(row_finding(g, SUGGESTION, g.guidance.as_ref().unwrap_or(&g.message), d).into_suggestion(&g.source.document, g.source_status))
        })
        .collect()
}
