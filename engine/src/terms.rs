//! EMD, PBG, payment and RA rules. Every limit is a dated row in `data/terms.json`;
//! this module knows only the kinds of rule, never the values.

use crate::precedence::{self, Adoption, Conflict, EntityType, Layer, Level, Precedence, Resolved, RuleSet};
use crate::contract::{self, ContractPoint, ContractTerm};
use crate::legal_place::{Location, place_error};
use crate::local::{self, Binds, LocalContent, SupplierClass};
use crate::{Data, Finding, Project, SourceStatus, Strength, strength};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Topic {
    Emd,
    Pbg,
    Payment,
    Ra,
    /// What the draft asks for.
    Atc,
    /// The choice of route itself.
    Route,
    /// Preference for some kinds of seller.
    Preference,
    /// What the contract says on a point.
    Contract,
    LocalContent,
    LandBorder,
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
    PushButton,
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
    /// Any other rate, or only a higher one, needs a recorded approval.
    UsualRate {
        pct: f64,
        #[serde(default)]
        only_above: bool,
    },
    Validity { days: Option<u32>, months: Option<u32>, beyond: Beyond },
    Note,
    PayWithin { days: u32 },
    AdvanceLimit { payee: Payee, max_pct: Option<f64>, max_months: Option<f64> },
    AdvanceGuarantee,
    RaRequiredAbove { above_cr: f64 },
    RaConditions { conditions: Vec<Condition> },
    /// Needs a recorded approval for its topic.
    ApprovalRequired,
    /// Something the draft must not ask for.
    Protected { item: String, label: String },
    RaSelect { rule: RaRule, all_up_to: u32, share: Option<f64>, drop_highest: Option<u32>, notes: Vec<String> },
    /// The values for which a purchase route is open.
    RouteLimit(RouteLimit),
    /// The cases in which a route may be used.
    RouteConditions { route: String, conditions: Vec<String> },
    /// A route on the portal for an item that is not listed there.
    CustomBid { route: String },
    /// A demand must not be split to reach a lower route.
    NoSplitting,
    /// What the terms already say on a contract point.
    ContractTerm(ContractTerm),
    /// Something to know. It raises no finding.
    Background,
    /// The least local content of a class of supplier.
    LocalClass { class: SupplierClass, min_pct: f64 },
    /// The classes that may bid. `notified`: for items on which a ministry has said so.
    WhoMayBid {
        classes: Vec<SupplierClass>,
        #[serde(default)]
        in_global_tender: Vec<SupplierClass>,
        #[serde(default)]
        notified: bool,
    },
    GlobalTenderApproval { below_cr: f64 },
    PreferenceMargin { pct: f64 },
    /// What the lowest bidder gets if the quantity is divided.
    LowestShare { lowest_share_pct: f64 },
    /// The policy on local content does not apply below this value, for every purchase or for one case.
    ExemptBelow { below_cr: f64, only_for: Option<String> },
    ExemptCase { case: String },
    /// What the bidder gives with the bid as proof of its local content.
    ProofWithBid,
    AccountantCertificate { above_cr: f64 },
    ClassFalls { max_pct: f64 },
    /// A State buyer may choose to follow the policy.
    FollowByChoice,
    /// The sectors in which a transfer of technology can need a registration.
    TechnologyTransfer { sectors: Vec<String> },
    /// The document must hold a declaration for the bidder on land borders.
    Undertaking,
}

/// Values in Rs. crore. `above_cr` is not included; `from_cr` and `up_to_cr` are.
#[derive(Debug, Clone, Deserialize)]
pub struct RouteLimit {
    pub route: String,
    pub above_cr: Option<f64>,
    pub from_cr: Option<f64>,
    pub up_to_cr: Option<f64>,
    /// Must be said where there is no `up_to_cr`, so that a forgotten limit is not read as none.
    #[serde(default)]
    pub no_upper_limit: bool,
    /// The only item class this row is for.
    pub only_for: Option<String>,
    /// How many different makes must be compared.
    pub min_makes: Option<u32>,
}

impl RouteLimit {
    pub(crate) fn lowest(&self) -> f64 {
        self.above_cr.or(self.from_cr).unwrap_or(0.0)
    }

    pub(crate) fn highest(&self) -> f64 {
        self.up_to_cr.unwrap_or(f64::MAX)
    }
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
    /// Its place in the order of precedence, from the levels in the table.
    pub level: u8,
    #[serde(default)]
    pub layer: Option<Layer>,
    #[serde(flatten)]
    pub check: Check,
    /// Empty: every buyer.
    #[serde(default)]
    pub rule_sets: Vec<String>,
    /// Only for buyers of this government.
    #[serde(default)]
    pub government: Option<precedence::Government>,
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
    /// A binding row decides. An advisory row only suggests.
    pub strength: Strength,
    pub source_status: SourceStatus,
    /// Whom it binds, where that does not follow from its level.
    #[serde(default)]
    pub binds: Option<Binds>,
    /// Set to true only by the owner.
    pub verified: bool,
    pub severity: String,
    pub message: String,
    /// What a note or a contract term is about, so that different points can stand side by side.
    #[serde(default)]
    pub point: Option<String>,
    /// Neutral wording for a buyer to whom this row is only guidance.
    #[serde(default)]
    pub guidance: Option<String>,
}

impl Row {
    /// Dates are YYYY-MM-DD, so they compare as text.
    pub fn in_force(&self, date: &str) -> bool {
        self.effective_from.as_str() <= date && self.effective_to.as_deref().is_none_or(|to| date <= to)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct TermTable {
    pub levels: Vec<Level>,
    pub precedence: Precedence,
    pub entity_types: Vec<EntityType>,
    pub rule_sets: Vec<RuleSet>,
    pub contract_points: Vec<ContractPoint>,
    pub rows: Vec<Row>,
}

impl TermTable {
    pub(crate) fn parse(text: &str) -> Result<TermTable, String> {
        let table: TermTable = serde_json::from_str(text).map_err(|e| format!("terms.json: {e}"))?;
        // A misspelt limit would otherwise be left out without a word.
        let raw: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("terms.json: {e}"))?;
        for r in raw["rows"].as_array().into_iter().flatten().filter(|r| r["kind"] == "route_limit") {
            let limits = r.as_object().into_iter().flat_map(|o| o.keys()).filter(|k| k.ends_with("_cr"));
            if let Some(k) = limits.into_iter().find(|k| !["above_cr", "from_cr", "up_to_cr"].contains(&k.as_str())) {
                return Err(format!("terms.json {}: unknown limit {k}", r["id"].as_str().unwrap_or("")));
            }
        }
        for r in raw["rows"].as_array().into_iter().flatten() {
            if let Some(k) = contract::unknown_field(r) {
                return Err(format!("terms.json {}: unknown field {k}", r["id"].as_str().unwrap_or("")));
            }
        }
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
            if let Err(e) = strength::allowed(r.strength, r.source_status) {
                return bad(&e);
            }
            match &r.check {
                Check::Range { min_pct, max_pct, .. } if min_pct.unwrap_or(0.0) > max_pct.unwrap_or(f64::MAX) => {
                    return bad("the range is upside down");
                }
                Check::RouteLimit(l) if l.up_to_cr.is_some() == l.no_upper_limit => return bad("a route needs up_to_cr or no_upper_limit"),
                Check::RouteLimit(l) if l.lowest() > l.highest() => return bad("the route limits are upside down"),
                Check::Validity { days: None, months: None, .. } => return bad("the validity needs days or months"),
                Check::AdvanceLimit { max_pct: None, max_months: None, .. } => return bad("the advance needs a limit"),
                Check::RaSelect { share: None, drop_highest: None, .. } => return bad("the RA rule needs a share or a number"),
                _ => {}
            }
        }
        precedence::check_table(&table)?;
        contract::check_table(&table)?;
        Ok(table)
    }

    pub fn level(&self, n: u8) -> Option<&Level> {
        self.levels.iter().find(|l| l.level == n)
    }

    pub fn rule_set(&self, id: &str) -> Option<&RuleSet> {
        self.rule_sets.iter().find(|s| s.id == id)
    }

    pub fn entity_type(&self, id: &str) -> Option<&EntityType> {
        self.entity_types.iter().find(|e| e.id == id)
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

// ---------- what the department chooses ----------

/// An id of a rule set, written in any letter case.
pub(crate) fn rule_set_id<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    String::deserialize(d).map(|s| s.trim().to_lowercase())
}

/// Choices for one RFP. Percentages as entered: 2 means 2%.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Choices {
    /// Whose rules apply, by id in `terms.json`.
    #[serde(deserialize_with = "rule_set_id")]
    pub rule_set: String,
    /// The kind of buyer, by id in `terms.json`. None: it follows its rule set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity_type: Option<String>,
    /// The order by which this body adopts the central rules, if it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gfr_adoption: Option<Adoption>,
    /// Whether this body is under a State department. It matters only where the data says so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub under_state_department: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_department: Option<String>,
    pub channel: Channel,
    pub method: Method,
    /// YYYY-MM-DD. Only rules in force on this date are used.
    pub bid_date: String,
    #[serde(default)]
    pub bid_validity_days: Option<u32>,
    #[serde(default)]
    pub supply: Option<Supply>,
    #[serde(default)]
    pub emd_pct: Option<f64>,
    #[serde(default)]
    pub pbg_pct: Option<f64>,
    /// Topics whose rate, or RA exemption, has a recorded approval.
    #[serde(default)]
    pub approvals: Vec<Topic>,
    #[serde(default)]
    pub payment_days: Option<u32>,
    /// Payment milestones in percent.
    #[serde(default)]
    pub milestones: Vec<f64>,
    #[serde(default)]
    pub advance: Option<Advance>,
    /// None: not decided yet.
    #[serde(default)]
    pub ra: Option<bool>,
    #[serde(default)]
    pub ra_rule: Option<RaRule>,
    /// Protected items the draft asks for, by item id. On GeM the draft is the ATC.
    #[serde(default)]
    pub atc_asks: Vec<String>,
    /// Answers to the RA conditions, by condition id.
    #[serde(default)]
    pub ra_conditions: std::collections::BTreeMap<String, bool>,
    /// The department's own contract figures, by figure id in `terms.json`.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub contract: std::collections::BTreeMap<String, f64>,
    /// The town of the buyer's main place of business, and of its registered address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub main_place: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registered_place: Option<String>,
    /// Where the office is that issues the bid.
    #[serde(default, skip_serializing_if = "Location::is_empty")]
    pub location: Location,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_content: Option<LocalContent>,
    /// Whether a bidder could depend on a transfer of technology that needs a registration. None: not decided yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub technology_transfer: Option<bool>,
}

/// What is wrong with the answer on the State department over a body.
pub(crate) fn state_department_error(under: Option<bool>, name: Option<&str>) -> Option<&'static str> {
    match (under, name.is_some_and(|n| !n.trim().is_empty())) {
        (Some(true), false) => Some("The State department over this body must be named"),
        (Some(false), true) => Some("A State department is named, but the body is said not to be under one"),
        _ => None,
    }
}

/// An advance, as a share of the contract value or as months of payment.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Advance {
    pub payee: Payee,
    #[serde(default)]
    pub pct: Option<f64>,
    #[serde(default)]
    pub months: Option<f64>,
    #[serde(default)]
    pub guarantee: bool,
}

impl Choices {
    pub fn new(rule_set: &str, channel: Channel, method: Method, bid_date: &str) -> Choices {
        Choices {
            rule_set: rule_set.into(),
            entity_type: None,
            gfr_adoption: None,
            under_state_department: None,
            state_department: None,
            channel,
            method,
            bid_date: bid_date.into(),
            bid_validity_days: None,
            supply: None,
            emd_pct: None,
            pbg_pct: None,
            approvals: Vec::new(),
            payment_days: None,
            milestones: Vec::new(),
            advance: None,
            ra: None,
            ra_rule: None,
            atc_asks: Vec::new(),
            ra_conditions: Default::default(),
            contract: Default::default(),
            main_place: None,
            registered_place: None,
            location: Location::default(),
            local_content: None,
            technology_transfer: None,
        }
    }

    pub(crate) fn pct(&self, topic: Topic) -> Option<f64> {
        match topic {
            Topic::Emd => self.emd_pct,
            Topic::Pbg => self.pbg_pct,
            _ => None,
        }
    }
}

/// The choices, once they make sense, with the rows that apply to them, sorted by precedence.
pub(crate) fn applicable<'a>(data: &'a Data, p: &'a Project) -> Result<Resolved<'a>, String> {
    let c = p.terms.as_ref().ok_or("The project has no 'terms' yet: rule set, channel, method and bid date.")?;
    let table = &data.terms;
    let Some(set) = table.rule_set(&c.rule_set) else {
        let known: Vec<&str> = table.rule_sets.iter().map(|s| s.id.as_str()).collect();
        return Err(format!("Unknown rule set '{}'. Known: {}", c.rule_set, known.join(", ")));
    };
    if !is_date(&c.bid_date) {
        return Err(format!("'{}' is not a date in the form YYYY-MM-DD", c.bid_date));
    }
    if c.entity_type.as_deref().is_some_and(|id| table.entity_type(id).is_none()) {
        let known: Vec<&str> = table.entity_types.iter().map(|e| e.id.as_str()).collect();
        return Err(format!("Unknown entity type. Known: {}", known.join(", ")));
    }
    if c.gfr_adoption.as_ref().is_some_and(|a| a.document.trim().is_empty() || !is_date(&a.date)) {
        return Err("The adopting order needs a document and a real date, as YYYY-MM-DD".into());
    }
    if let Some(e) = state_department_error(c.under_state_department, c.state_department.as_deref()) {
        return Err(e.into());
    }
    if let Some(e) = c.location.error(&data.legal_defaults).or_else(|| place_error(&c.main_place)) {
        return Err(e);
    }
    let advance = c.advance.iter().flat_map(|a| [a.pct, a.months]).flatten();
    let entered = [c.emd_pct, c.pbg_pct].into_iter().flatten().chain(c.milestones.iter().copied()).chain(advance);
    if let Some(x) = entered.chain([p.value_cr]).find(|x| !x.is_finite() || *x < 0.0) {
        return Err(format!("{x} is not a valid percentage or value"));
    }
    let rows: Vec<&Row> = table.rows.iter().filter(|r| {
        (r.rule_sets.is_empty() || r.rule_sets.contains(&c.rule_set))
            && r.government.is_none_or(|g| g == set.government)
            && r.channel.is_none_or(|x| x == c.channel)
            && (r.methods.is_empty() || r.methods.contains(&c.method))
            && (r.supply.is_none() || r.supply == c.supply)
            && r.in_force(&c.bid_date)
    })
    .collect();
    Ok(precedence::resolve(table, c, p.value_cr, &rows))
}

/// Rows left out because a higher one disagrees, and rows of one level that disagree.
pub fn conflicts(data: &Data, p: &Project) -> Result<Vec<Conflict>, String> {
    Ok(applicable(data, p)?.conflicts)
}

// ---------- EMD and PBG ----------

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Set,
    ToBeSet,
    /// The rules say none is taken for this purchase.
    NotDue,
    /// The table has no rule for this buyer, route and date.
    NoRule,
}

#[derive(Debug, Clone, Serialize)]
pub struct Security {
    pub topic: Topic,
    pub status: Status,
    pub pct: Option<f64>,
    /// Share of the estimated value. For PBG the final base is the contract value.
    pub amount_cr: Option<f64>,
    pub min_pct: Option<f64>,
    pub max_pct: Option<f64>,
    pub recommended_pct: Option<f64>,
    pub validity: Vec<String>,
    pub notes: Vec<String>,
    /// Rows used, so the owner can look them up.
    pub rows: Vec<String>,
    /// True only if the owner has verified every row used.
    pub verified: bool,
    /// Citations of verified rows only.
    pub references: Vec<String>,
}

impl Security {
    pub fn name(&self) -> &'static str {
        if self.topic == Topic::Emd { "EMD" } else { "PBG" }
    }

    /// The figure, or what is known of it, in words.
    pub fn words(&self) -> String {
        let range = format!("allowed {}", range_text(self.min_pct, self.max_pct));
        match (self.status, self.pct, self.amount_cr) {
            (Status::Set, Some(pct), Some(cr)) => format!("{} = {pct}% of the estimated value; {range}", crate::money(cr)),
            (Status::NotDue, ..) => "not due".into(),
            (Status::NoRule, ..) => "the rule table does not cover this buyer, route and date".into(),
            _ => {
                let advice = self.recommended_pct.map(|r| format!("; {r}% recommended")).unwrap_or_default();
                format!("to be set; {range}{advice}")
            }
        }
    }
}

pub(crate) const EPS: f64 = 1e-9;

pub(crate) fn citation(r: &Row) -> Option<String> {
    let s = &r.source;
    r.verified.then(|| format!("{} ({}), para {}, page {}", s.document, s.date, s.para, s.page))
}

pub(crate) fn not_due(r: &Row, value_cr: f64) -> bool {
    match r.check {
        Check::NotDue => true,
        Check::NoneBelow { below_cr } => value_cr < below_cr - EPS,
        Check::NoneUpTo { up_to_cr } => value_cr <= up_to_cr + EPS,
        _ => false,
    }
}

/// "45 days beyond the bid validity", with the total if the bid validity is known.
pub(crate) fn validity_text(days: Option<u32>, months: Option<u32>, beyond: Beyond, bid_validity: Option<u32>) -> String {
    let time = match (days, months) {
        (Some(d), _) => format!("{d} days"),
        (_, m) => format!("{} months", m.unwrap_or(0)),
    };
    match (beyond, days, bid_validity) {
        (Beyond::BidValidity, Some(d), Some(v)) => format!("{time} beyond the bid validity ({} days from the bid end date)", d + v),
        (Beyond::BidValidity, ..) => format!("{time} beyond the bid validity"),
        (Beyond::Obligations, ..) => format!("{time} beyond all obligations, including warranty"),
    }
}

/// How long the PBG must last beyond the obligations, from the row that applies to the buyer.
pub(crate) struct PbgValidity {
    pub id: String,
    pub days: f64,
    pub text: String,
    pub document: String,
    pub reference: Option<String>,
    pub verified: bool,
    pub level: u8,
}

impl PbgValidity {
    /// None: the row is about something else.
    pub(crate) fn of(r: &Row) -> Option<PbgValidity> {
        match r.check {
            Check::Validity { days, months, beyond: Beyond::Obligations } if r.topic == Topic::Pbg => Some(PbgValidity {
                id: r.id.clone(),
                days: days.map_or(f64::from(months.unwrap_or(0)) * 30.0, f64::from),
                text: validity_text(days, months, Beyond::Obligations, None),
                document: r.source.document.clone(),
                reference: citation(r),
                verified: r.verified,
                level: r.level,
            }),
            _ => None,
        }
    }
}

pub(crate) fn pbg_beyond_obligations(data: &Data, p: &Project) -> Result<Option<PbgValidity>, String> {
    let resolved = applicable(data, p)?;
    let pbg = || resolved.binding.iter().filter(|r| r.topic == Topic::Pbg);
    if pbg().any(|r| not_due(r, p.value_cr)) {
        return Ok(None);
    }
    let rows = pbg().filter_map(|r| PbgValidity::of(r));
    // Of two equal rows, the one of the higher level is named.
    Ok(rows.max_by(|a, b| a.days.total_cmp(&b.days).then(b.level.cmp(&a.level))))
}

/// The EMD and PBG for the project: amount, allowed range and validity.
pub fn securities(data: &Data, p: &Project) -> Result<Vec<Security>, String> {
    let resolved = applicable(data, p)?;
    let c = resolved.choices;
    let one = |topic: Topic| {
        let mut rows: Vec<&Row> = resolved.binding.iter().copied().filter(|r| r.topic == topic).collect();
        let pct = c.pct(topic);
        let none_due = rows.iter().any(|r| not_due(r, p.value_cr));
        if none_due {
            rows.retain(|r| not_due(r, p.value_cr));
        }
        let status = match pct {
            _ if none_due => Status::NotDue,
            // A note says nothing about the percentage.
            _ if rows.iter().all(|r| matches!(r.check, Check::Note)) => Status::NoRule,
            Some(_) => Status::Set,
            None => Status::ToBeSet,
        };
        let (mut min_pct, mut max_pct, mut recommended_pct) = (None::<f64>, None::<f64>, None);
        let mut validity = Vec::new();
        for r in &rows {
            match &r.check {
                Check::Range { min_pct: lo, max_pct: hi, recommended_pct: rec } if !resolved.undecided(r) => {
                    min_pct = min_pct.into_iter().chain(*lo).reduce(f64::max);
                    max_pct = max_pct.into_iter().chain(*hi).reduce(f64::min);
                    recommended_pct = recommended_pct.or(*rec);
                }
                Check::Validity { days, months, beyond } => validity.push(validity_text(*days, *months, *beyond, c.bid_validity_days)),
                _ => {}
            }
        }
        Security {
            topic,
            status,
            pct,
            amount_cr: pct.map(|x| p.value_cr * x / 100.0),
            min_pct,
            max_pct,
            recommended_pct,
            validity,
            notes: resolved.open_ranges(topic, p.value_cr).into_iter().chain(rows.iter().filter(|r| matches!(r.check, Check::Note)).map(|r| r.message.clone())).collect(),
            verified: !rows.is_empty() && rows.iter().all(|r| r.verified),
            references: rows.iter().filter_map(|r| citation(r)).collect(),
            rows: rows.iter().map(|r| r.id.clone()).collect(),
        }
    };
    Ok(vec![one(Topic::Emd), one(Topic::Pbg)])
}

// ---------- checks ----------

pub(crate) fn row_finding(r: &Row, severity: &str, message: &str, detail: String) -> Finding {
    Finding {
        rule: r.id.clone(),
        severity: severity.into(),
        message: message.into(),
        detail,
        reference: citation(r),
        blocks_publish: false,
        decision: false,
        verified: Some(r.verified),
        label: None,
        level: Some(r.level),
        level_label: None,
        source: Some(r.source.document.clone()),
        kind: crate::Kind::Rule,
        why: None,
        advice: None,
        row: None,
        at: None,
    }
}

/// A finding that rests on no row of the table, so it never has a citation.
pub(crate) fn plain_finding(rule: &str, severity: &str, message: &str, detail: String) -> Finding {
    Finding {
        rule: rule.into(),
        severity: severity.into(),
        message: message.into(),
        detail,
        reference: None,
        blocks_publish: false,
        decision: false,
        verified: None,
        label: None,
        level: None,
        level_label: None,
        source: None,
        kind: crate::Kind::Rule,
        why: None,
        advice: None,
        row: None,
        at: None,
    }
}

fn no_rule(what: &str) -> Finding {
    plain_finding("NO-RULE", "advisory", "Advisory \u{2013} no specific rule.", format!("The rule table does not cover {what} for this buyer, route and date."))
}

/// Milestones entered to two decimals, such as 33.33 three times, still count as 100%.
const MILESTONE_ROUNDING: f64 = 0.01;

/// "0.5% to 5%", for showing a range to the user.
pub fn range_text(min: Option<f64>, max: Option<f64>) -> String {
    match (min, max) {
        (Some(lo), Some(hi)) if lo == hi => format!("{lo}%"),
        (Some(lo), Some(hi)) => format!("{lo}% to {hi}%"),
        (None, Some(hi)) => format!("up to {hi}%"),
        (Some(lo), None) => format!("{lo}% or more"),
        (None, None) => "any".into(),
    }
}

/// Checks the EMD, PBG, payment and RA choices against the rows that apply.
pub fn check_terms(data: &Data, p: &Project) -> Result<Vec<Finding>, String> {
    let resolved = applicable(data, p)?;
    let (c, rows) = (resolved.choices, &resolved.binding);
    let known = |id: &String| {
        data.terms.rows.iter().any(|r| matches!(&r.check, Check::RaConditions { conditions } if conditions.iter().any(|k| k.id == *id)))
    };
    if let Some(id) = c.ra_conditions.keys().find(|id| !known(id)) {
        return Err(format!("Unknown RA condition '{id}'"));
    }
    let listed = |id: &String| data.terms.rows.iter().any(|r| matches!(&r.check, Check::Protected { item, .. } if item == id));
    if let Some(id) = c.atc_asks.iter().find(|id| !listed(id)) {
        return Err(format!("Unknown ATC item '{id}'"));
    }
    contract::refuse(data, p)?;
    let value = p.value_cr;
    let mut out = Vec::new();

    for (topic, name) in [(Topic::Emd, "EMD"), (Topic::Pbg, "PBG")] {
        let Some(pct) = c.pct(topic) else { continue };
        let mine: Vec<&&Row> = rows.iter().filter(|r| r.topic == topic).collect();
        if mine.iter().all(|r| matches!(r.check, Check::Note)) {
            out.push(no_rule(name));
            continue;
        }
        let none_due: Vec<&&&Row> = mine.iter().filter(|r| not_due(r, value)).collect();
        if !none_due.is_empty() {
            for r in none_due {
                out.push(row_finding(r, &r.severity, &r.message, format!("{name} of {pct}% is set for Rs. {value} Cr.")));
            }
            continue;
        }
        for r in mine {
            match &r.check {
                Check::NoneBelow { below_cr } if (value - below_cr).abs() <= EPS => out.push(row_finding(
                    r,
                    "advisory",
                    "The rule does not say what applies at exactly this value.",
                    format!("It covers values below and above Rs. {below_cr} Cr. Confirm whether {name} is taken."),
                )),
                Check::Range { min_pct, max_pct, .. } if min_pct.is_some_and(|lo| pct < lo - EPS) || max_pct.is_some_and(|hi| pct > hi + EPS) => {
                    out.push(row_finding(r, &r.severity, &r.message, format!("{name} is {pct}%. Allowed: {}.", range_text(*min_pct, *max_pct))));
                }
                Check::UsualRate { pct: usual, only_above }
                    if !c.approvals.contains(&topic) && (pct > usual + EPS || (!only_above && pct < usual - EPS)) =>
                {
                    out.push(row_finding(r, &r.severity, &r.message, format!("{name} is {pct}%. The usual rate is {usual}%.")));
                }
                _ => {}
            }
        }
    }

    if let Some(days) = c.payment_days {
        let mut covered = false;
        for r in rows {
            let Check::PayWithin { days: limit } = r.check else { continue };
            covered = true;
            if days > limit {
                out.push(row_finding(r, &r.severity, &r.message, format!("Payment is set at {days} days against {limit} days. State it in the ATC.")));
            }
        }
        if !covered {
            out.push(no_rule(if c.supply.is_none() { "payment time until goods or services is chosen" } else { "payment time" }));
        }
    }

    if let Some(a) = &c.advance {
        let mut covered = false;
        for r in rows {
            match &r.check {
                Check::AdvanceLimit { payee, max_pct, max_months } if *payee == a.payee => {
                    covered = true;
                    for (asked, limit, unit) in [(a.pct, max_pct, "%"), (a.months, max_months, " months' payment")] {
                        let Some(limit) = limit else { continue };
                        match asked {
                            Some(x) if x > limit + EPS => {
                                out.push(row_finding(r, &r.severity, &r.message, format!("Advance is {x}{unit}. Limit: {limit}{unit}.")));
                            }
                            Some(_) => {}
                            None => out.push(row_finding(
                                r,
                                "advisory",
                                "The advance cannot be checked as entered.",
                                format!("The limit is {limit}{unit}. Enter the advance in the same way."),
                            )),
                        }
                    }
                }
                Check::AdvanceGuarantee if !a.guarantee => {
                    out.push(row_finding(r, &r.severity, &r.message, "No guarantee is recorded for the advance.".into()));
                }
                _ => {}
            }
        }
        if !covered {
            out.push(no_rule("advance payment"));
        }
    }

    let total: f64 = c.milestones.iter().sum();
    if !c.milestones.is_empty() && (total - 100.0).abs() > MILESTONE_ROUNDING + EPS {
        out.push(plain_finding("PAY-SUM", "high", "Payment milestones do not add up to 100%.", format!("They add up to {}%.", (total * 100.0).round() / 100.0)));
    }

    for r in rows {
        match &r.check {
            Check::RaRequiredAbove { above_cr } if value > above_cr + EPS && c.ra != Some(true) && !c.approvals.contains(&Topic::Ra) => {
                let state = if c.ra.is_none() { "RA is not decided yet" } else { "RA is not chosen" };
                out.push(row_finding(r, &r.severity, &r.message, format!("{state}, and no approval is recorded. Limit: Rs. {above_cr} Cr.")));
            }
            Check::RaConditions { conditions } if c.ra == Some(true) => {
                let missing: Vec<&str> =
                    conditions.iter().filter(|k| c.ra_conditions.get(&k.id) == Some(&false)).map(|k| k.label.as_str()).collect();
                if !missing.is_empty() {
                    out.push(row_finding(r, &r.severity, &r.message, format!("RA needs {}.", missing.join("; "))));
                }
            }
            _ => {}
        }
    }
    if c.ra == Some(true) && !rows.iter().any(|r| r.topic == Topic::Ra) {
        out.push(no_rule("RA"));
    }
    let draft = if c.channel == Channel::Gem { "draft ATC" } else { "draft" };
    for r in rows {
        match &r.check {
            Check::Protected { item, label } if c.atc_asks.contains(item) => {
                out.push(row_finding(r, &r.severity, &r.message, format!("The {draft} asks for {label}.")));
            }
            Check::ApprovalRequired if !c.approvals.contains(&r.topic) => {
                out.push(row_finding(r, &r.severity, &r.message, "No approval is recorded.".into()));
            }
            Check::ContractTerm(term) => out.extend(contract::compare(r, term, p, rows)),
            Check::Note if r.topic == Topic::Preference => out.push(row_finding(r, "advisory", &r.message, String::new())),
            _ => {}
        }
    }
    out.extend(contract::uncovered(data, p, rows).into_iter().map(|label| no_rule(&format!("this figure ({label})"))));
    out.extend(local::check(data, p, &resolved)?);
    out.extend(strength::suggestions(&resolved, value));
    precedence::name_levels(&data.terms, &mut out);
    Ok(out)
}

// ---------- who goes to RA ----------

#[derive(Debug, Clone, Serialize)]
pub struct Shortlist {
    pub qualified: u32,
    /// How many go to RA before the exceptions in `notes`.
    pub bidders: u32,
    pub notes: Vec<String>,
    pub row: String,
    pub verified: bool,
    pub reference: Option<String>,
}

/// How many of the technically qualified bidders go to RA under the chosen rule.
/// None if the table has no such rule for this buyer, route and date.
pub fn ra_shortlist(data: &Data, p: &Project, qualified: u32) -> Result<Option<Shortlist>, String> {
    let resolved = applicable(data, p)?;
    let chosen = resolved.choices.ra_rule.ok_or("Choose the RA rule first: half or h1.")?;
    if resolved.binding.iter().any(|r| matches!(&r.check, Check::RaSelect { rule, .. } if *rule == chosen) && resolved.undecided(r)) {
        return Err("Two RA rules in force disagree. The engine does not choose.".into());
    }
    Ok(resolved.binding.iter().find_map(|r| match &r.check {
        Check::RaSelect { rule, all_up_to, share, drop_highest, notes } if *rule == chosen => {
            let bidders = if qualified <= *all_up_to {
                qualified
            } else {
                let kept = share.map_or(qualified, |s| (f64::from(qualified) * s - EPS).ceil() as u32);
                kept.saturating_sub(drop_highest.unwrap_or(0))
            };
            Some(Shortlist { qualified, bidders, notes: notes.clone(), row: r.id.clone(), verified: r.verified, reference: citation(r) })
        }
        _ => None,
    }))
}
