//! Preference for local content, and bidders from countries that share a land border. The
//! classes, limits and margins are rows in `terms.json`; this module only applies them.

use crate::precedence::{Government, Resolved};
use crate::terms::{Channel, Check, Choices, EPS, Row, Topic, applicable, row_finding};
use crate::{Data, Finding, Kind, Project};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
pub enum SupplierClass {
    #[serde(rename = "class_1")]
    Class1,
    #[serde(rename = "class_2")]
    Class2,
    #[serde(rename = "non_local")]
    NonLocal,
}

impl SupplierClass {
    pub(crate) fn label(self) -> &'static str {
        match self {
            SupplierClass::Class1 => "Class-I local supplier",
            SupplierClass::Class2 => "Class-II local supplier",
            SupplierClass::NonLocal => "Non-local supplier",
        }
    }
}

/// Whom a row binds, where that does not follow from its level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Binds {
    EveryBuyer,
    /// Central buyers, and a State buyer that has chosen to follow the policy where the portal allows it.
    CentralOrChosen,
}

impl Binds {
    pub(crate) fn holds(self, government: Government, c: &Choices) -> bool {
        match self {
            Binds::EveryBuyer => true,
            Binds::CentralOrChosen => government == Government::Central || (c.channel == Channel::Gem && follows(c) == Some(true)),
        }
    }
}

// ---------- input ----------

/// What the department says on local content.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct LocalContent {
    /// Whether a State buyer follows the policy. None: not decided yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follows: Option<bool>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub global_tender: bool,
    /// The approval that a small global tender needs is recorded.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub global_tender_approved: bool,
    /// Only to differ from the rows. Empty: the classes that the rows allow.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub may_bid: Vec<SupplierClass>,
    /// By item: what a nodal ministry has notified.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub items: BTreeMap<String, Notified>,
    /// Whether the quantity can be divided. None: not decided yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub divisible: Option<bool>,
    /// Only to differ from the row.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin_pct: Option<f64>,
    /// Asks Class-II bidders for an accountant's certificate with the bid.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub class_2_certificate: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class_2_reason: Option<String>,
    /// Cases for which a row has an exemption, by the id in the row.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cases: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Notified {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class_1_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class_2_pct: Option<f64>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub only_class_1: bool,
}

pub(crate) fn follows(c: &Choices) -> Option<bool> {
    c.local_content.as_ref().and_then(|l| l.follows)
}

// ---------- the policy for one purchase ----------

/// A value and the row that gives it.
#[derive(Debug, Clone, Serialize)]
pub struct FromRow {
    pub value: f64,
    /// None: the department chose the value.
    pub row: Option<String>,
    pub verified: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct LocalPolicy {
    /// False: the purchase is exempt, or a State buyer does not follow the policy.
    pub applies: bool,
    /// False: the rows are only guidance for this buyer.
    pub binding: bool,
    /// The row that exempts the purchase.
    pub exempt_by: Option<String>,
    pub may_bid: Vec<SupplierClass>,
    pub class_1: FromRow,
    pub class_2: FromRow,
    /// By item name: higher limits, or only the first class.
    pub items: BTreeMap<String, Notified>,
    pub margin: Option<FromRow>,
    /// What the lowest bidder gets if the quantity is divided.
    pub lowest_share: Option<FromRow>,
    pub divisible: Option<bool>,
    /// What can be charged if the class of the supplier falls.
    pub penalty: Option<FromRow>,
    /// An auditor or accountant certifies the local content during the contract.
    pub certificate_in_contract: bool,
    /// The department asks the second class for an accountant's certificate with the bid.
    pub class_2_certificate: bool,
}

impl LocalPolicy {
    /// The class of a supplier whose offer of this item has so much local content, in percent.
    pub fn class_of(&self, item: &str, pct: f64) -> SupplierClass {
        let own = self.items.get(item);
        let first = own.and_then(|n| n.class_1_pct).unwrap_or(self.class_1.value);
        let second = own.and_then(|n| n.class_2_pct).unwrap_or(self.class_2.value);
        if pct >= first - EPS {
            SupplierClass::Class1
        } else if pct >= second - EPS {
            SupplierClass::Class2
        } else {
            SupplierClass::NonLocal
        }
    }

    /// One sentence for each item with a notification.
    pub(crate) fn notified(&self) -> Option<String> {
        let one = |(item, n): (&String, &Notified)| {
            let limit = |class: SupplierClass, pct: Option<f64>| pct.map(|x| format!("a {} needs {x}% or more", class.label()));
            let limits: Vec<String> = [limit(SupplierClass::Class1, n.class_1_pct), limit(SupplierClass::Class2, n.class_2_pct.filter(|_| !n.only_class_1))].into_iter().flatten().collect();
            let only = n.only_class_1.then(|| format!("For {item}, only {}s may bid.", SupplierClass::Class1.label()));
            only.into_iter().chain((!limits.is_empty()).then(|| format!("For {item}, {}.", limits.join(", and ")))).collect::<Vec<_>>().join(" ")
        };
        let all: Vec<String> = self.items.iter().map(one).filter(|s| !s.is_empty()).collect();
        (!all.is_empty()).then(|| all.join(" "))
    }

    /// The classes that may bid and what each needs: "Class-I local supplier: 50% or more; ...".
    pub(crate) fn limits(&self) -> String {
        let one = |class: &SupplierClass| match class {
            SupplierClass::Class1 => format!("{}: {}% or more", class.label(), self.class_1.value),
            SupplierClass::Class2 => format!("{}: {}% or more", class.label(), self.class_2.value),
            SupplierClass::NonLocal => format!("{}: no minimum", class.label()),
        };
        let higher = self.items.values().any(|n| n.class_1_pct.is_some() || n.class_2_pct.is_some());
        self.may_bid.iter().map(one).collect::<Vec<_>>().join("; ") + if higher { ". A higher figure for an item is given below" } else { "" }
    }
}

/// The row with the lowest level number that fits, whether it binds the buyer or not.
fn first<'a, T>(rows: &[&'a Row], pick: impl Fn(&'a Check) -> Option<T>) -> Option<(&'a Row, T)> {
    rows.iter().find_map(|r| Some((*r, pick(&r.check)?)))
}

fn from_row<'a>(rows: &[&'a Row], pick: impl Fn(&'a Check) -> Option<f64>) -> Option<FromRow> {
    first(rows, pick).map(|(r, value)| FromRow { value, row: Some(r.id.clone()), verified: r.verified })
}

pub(crate) const CENTRAL_FOLLOWS: &str = "A central buyer cannot leave out the Make in India policy. Remove the answer 'not followed' from the project or the profile";

/// Refuses what no document can carry, whatever rows apply.
fn refuse(data: &Data, p: &Project, l: &LocalContent, government: Government) -> Result<(), String> {
    if government == Government::Central && l.follows == Some(false) {
        return Err(CENTRAL_FOLLOWS.into());
    }
    let case_of = |c: &Check| match c {
        Check::ExemptBelow { only_for, .. } => only_for.clone(),
        Check::ExemptCase { case } => Some(case.clone()),
        _ => None,
    };
    let known: Vec<String> = data.terms.rows.iter().filter_map(|r| case_of(&r.check)).collect();
    if let Some(c) = l.cases.iter().find(|c| !known.contains(c)) {
        return Err(format!("Unknown case '{c}' on local content. Known: {}", known.join(", ")));
    }
    if let Some(i) = l.items.keys().find(|i| !p.items.contains_key(*i)) {
        return Err(format!("'{i}' has a notification on local content, but is not in the list of items"));
    }
    let shares = l.items.values().flat_map(|n| [n.class_1_pct, n.class_2_pct]).chain([l.margin_pct]).flatten();
    if let Some(x) = shares.into_iter().find(|x| !(0.0..=100.0).contains(x)) {
        return Err(format!("{x} is not a percentage from 0 to 100"));
    }
    Ok(())
}

fn policy_of(data: &Data, p: &Project, resolved: &Resolved) -> Result<Option<LocalPolicy>, String> {
    let c = resolved.choices;
    let none = LocalContent::default();
    let l = c.local_content.as_ref().unwrap_or(&none);
    let government = data.terms.rule_set(&c.rule_set).map_or(Government::Central, |s| s.government);
    refuse(data, p, l, government)?;
    // For a buyer whom the rows do not bind, they still give the usual text.
    let rows: Vec<&Row> = resolved.binding.iter().chain(&resolved.guidance).copied().filter(|r| r.topic == Topic::LocalContent).collect();
    let minimum = |want: SupplierClass| from_row(&rows, |k| matches!(k, Check::LocalClass { class, .. } if *class == want).then(|| if let Check::LocalClass { min_pct, .. } = k { *min_pct } else { 0.0 }));
    let (Some(class_1), Some(class_2)) = (minimum(SupplierClass::Class1), minimum(SupplierClass::Class2)) else { return Ok(None) };
    for (item, n) in &l.items {
        let (one, two) = (n.class_1_pct.unwrap_or(class_1.value), n.class_2_pct.unwrap_or(class_2.value));
        if one < class_1.value - EPS || two < class_2.value - EPS {
            return Err(format!("{item}: a ministry can only set a higher local content than {}% and {}%", class_1.value, class_2.value));
        }
        if two >= one - EPS {
            return Err(format!("{item}: the local content of the second class must be below that of the first"));
        }
    }
    let exempt = rows.iter().find(|r| match &r.check {
        Check::ExemptBelow { below_cr, only_for } => p.value_cr < below_cr - EPS && only_for.as_ref().is_none_or(|x| l.cases.contains(x)),
        Check::ExemptCase { case } => l.cases.contains(case),
        _ => false,
    });
    let binding = resolved.binding.iter().any(|r| matches!(r.check, Check::LocalClass { .. }));
    let mut may_bid = expected(p, l, &rows).map_or_else(Vec::new, |(_, classes)| if l.may_bid.is_empty() { classes } else { l.may_bid.clone() });
    may_bid.sort();
    may_bid.dedup();
    let chosen = l.margin_pct.map(|value| FromRow { value, row: None, verified: true });
    let margin = from_row(&rows, |k| if let Check::PreferenceMargin { pct } = k { Some(*pct) } else { None });
    Ok(Some(LocalPolicy {
        applies: exempt.is_none() && l.follows != Some(false),
        binding,
        exempt_by: exempt.map(|r| r.id.clone()),
        class_2_certificate: l.class_2_certificate && may_bid.contains(&SupplierClass::Class2),
        may_bid,
        class_1,
        class_2,
        items: l.items.clone(),
        margin: match (chosen, margin) {
            (Some(own), Some(row)) if (own.value - row.value).abs() <= EPS => Some(row),
            (own, row) => own.or(row),
        },
        lowest_share: from_row(&rows, |k| if let Check::LowestShare { lowest_share_pct } = k { Some(*lowest_share_pct) } else { None }),
        divisible: l.divisible,
        penalty: from_row(&rows, |k| if let Check::ClassFalls { max_pct } = k { Some(*max_pct) } else { None }),
        certificate_in_contract: rows.iter().any(|r| matches!(r.check, Check::AccountantCertificate { above_cr } if p.value_cr > above_cr + EPS)),
    }))
}

/// The policy on local content for this purchase. None: no row covers the bid date.
pub fn local_policy(data: &Data, p: &Project) -> Result<Option<LocalPolicy>, String> {
    policy_of(data, p, &applicable(data, p)?)
}

/// The classes that the rows allow, and the row that says so.
fn expected<'a>(p: &Project, l: &LocalContent, rows: &[&'a Row]) -> Option<(&'a Row, Vec<SupplierClass>)> {
    let all_notified = !p.items.is_empty() && p.items.keys().all(|i| l.items.get(i).is_some_and(|n| n.only_class_1));
    first(rows, |k| match k {
        Check::WhoMayBid { classes, notified, .. } if *notified == all_notified => {
            let wider = if let Check::WhoMayBid { in_global_tender, .. } = k { in_global_tender } else { classes };
            Some(if l.global_tender && !wider.is_empty() { wider.clone() } else { classes.clone() })
        }
        _ => None,
    })
}

// ---------- checks ----------

pub(crate) fn check(data: &Data, p: &Project, resolved: &Resolved) -> Result<Vec<Finding>, String> {
    let c = resolved.choices;
    let policy = policy_of(data, p, resolved)?;
    let mut out = Vec::new();
    let exempt = policy.as_ref().is_some_and(|x| x.exempt_by.is_some());
    if follows(c).is_none() && !exempt {
        for r in resolved.binding.iter().filter(|r| matches!(r.check, Check::FollowByChoice)) {
            out.push(suggest(r, "It is not decided yet.".into()));
        }
    }
    let Some(policy) = policy.filter(|x| x.applies) else { return Ok(out) };
    let none = LocalContent::default();
    let l = c.local_content.as_ref().unwrap_or(&none);
    let mut say = |r: &Row, detail: String| out.push(if policy.binding { row_finding(r, &r.severity, &r.message, detail) } else { suggest(r, detail) });
    let rows: Vec<&Row> = resolved.binding.iter().chain(&resolved.guidance).copied().filter(|r| r.topic == Topic::LocalContent).collect();
    if let Some((r, classes)) = expected(p, l, &rows) {
        let sorted = |v: &[SupplierClass]| {
            let mut v = v.to_vec();
            v.sort();
            v.dedup();
            v
        };
        if !l.may_bid.is_empty() && sorted(&l.may_bid) != sorted(&classes) {
            let names = |v: &[SupplierClass]| v.iter().map(|x| x.label()).collect::<Vec<_>>().join(", ");
            say(r, format!("May bid now: {}. Allowed: {}.", names(&sorted(&l.may_bid)), names(&classes)));
        }
    }
    let on_choice = c.channel == Channel::Gem && follows(c).is_none();
    for r in rows {
        match &r.check {
            Check::GlobalTenderApproval { below_cr } if l.global_tender && !l.global_tender_approved && p.value_cr < below_cr - EPS => {
                say(r, format!("The value is Rs. {} Cr. No approval is recorded. Limit: Rs. {below_cr} Cr.", p.value_cr));
            }
            Check::PreferenceMargin { pct } if !c.approvals.contains(&Topic::LocalContent) => match l.margin_pct {
                Some(x) if (x - pct).abs() > EPS => say(r, format!("The margin is {x}%. The order says {pct}%.")),
                // On the portal, the choice itself is suggested. Outside it, this is the only word on the policy.
                None if !policy.binding && !on_choice && follows(c).is_none() => say(r, format!("Suggested: {pct}%.")),
                _ => {}
            },
            Check::ProofWithBid if policy.class_2_certificate => {
                let reason = l.class_2_reason.as_deref().map(str::trim).filter(|s| !s.is_empty());
                say(r, reason.map_or_else(|| "Class-II bidders are asked for an accountant's certificate with the bid. No reason is recorded.".into(), |x| format!("Class-II bidders are asked for an accountant's certificate with the bid. Reason: {x}")));
            }
            _ => {}
        }
    }
    Ok(out)
}

fn suggest(r: &Row, detail: String) -> Finding {
    row_finding(r, crate::strength::SUGGESTION, r.guidance.as_ref().unwrap_or(&r.message), detail).into_suggestion(&r.source.document, r.source_status)
}

/// The rows that ask for a declaration on land borders in the document, which has none.
pub(crate) fn no_declaration(data: &Data, p: &Project) -> Result<Vec<Finding>, String> {
    let resolved = applicable(data, p)?;
    // For a very small purchase on the portal, the portal takes the declaration from its sellers.
    if resolved.choices.channel == Channel::Gem && crate::tier(data, p).route_based {
        return Ok(Vec::new());
    }
    let asked = resolved.binding.iter().filter(|r| matches!(r.check, Check::Undertaking));
    let one = |r: &&Row| Finding { kind: Kind::Missing, blocks_publish: true, ..row_finding(r, &r.severity, &r.message, String::new()) };
    let mut out: Vec<Finding> = asked.map(one).collect();
    crate::precedence::name_levels(&data.terms, &mut out);
    Ok(out)
}

/// Items of the library whose sector the row on transfer of technology lists: item, sector and row.
pub(crate) fn sensitive_items<'a>(resolved: &Resolved<'a>, items: &'a [(String, String)]) -> Vec<(&'a str, &'a str, &'a Row)> {
    let listed = |sector: &String| resolved.binding.iter().copied().find(|r| matches!(&r.check, Check::TechnologyTransfer { sectors } if sectors.contains(sector)));
    items.iter().filter_map(|(item, sector)| Some((item.as_str(), sector.as_str(), listed(sector)?))).collect()
}
