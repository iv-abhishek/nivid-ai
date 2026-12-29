//! Which rule decides when several cover one point. The levels, their order for each kind of
//! buyer, and what each buyer has adopted are data in `terms.json`; no document, state or buyer
//! is named here. A lower level may tighten a higher one, never loosen or contradict it.

use crate::{Finding, contract};
use crate::strength::Strength;
use crate::terms::{Channel, Check, Choices, EPS, Row, Source, TermTable, Topic, is_date, not_due, range_text};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Government {
    Central,
    State,
}

/// The parts of the portal's contract terms, highest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Layer {
    Atc,
    Stc,
    Gtc,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Level {
    pub level: u8,
    pub label: String,
    /// The only route this level applies to, if there is one.
    #[serde(default)]
    pub channel: Option<Channel>,
    /// Whether its rows must name the state they belong to.
    #[serde(default)]
    pub state_rows: bool,
    /// Whether its rows must say which layer they come from.
    #[serde(default)]
    pub layered: bool,
    /// Its rows only suggest, for every buyer.
    #[serde(default)]
    pub advisory: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Force {
    Binding,
    /// Binding if the buyer's government has adopted it, otherwise a suggestion.
    IfAdopted,
    Suggestion,
}

/// One step in the order for a kind of buyer. A level that is not listed is ignored.
#[derive(Debug, Clone, Deserialize)]
pub struct Step {
    pub level: u8,
    pub force: Force,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Precedence {
    pub central: Vec<Step>,
    pub state: Vec<Step>,
}

/// A kind of buyer. The one that follows its rule set is bound as its government is.
#[derive(Debug, Clone, Deserialize)]
pub struct EntityType {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub follows_rule_set: bool,
}

/// Where the data says whether a kind of buyer has adopted the central rules.
#[derive(Debug, Clone, Deserialize)]
pub struct EntitySource {
    pub document: String,
    pub date: String,
    #[serde(default)]
    pub para: Option<String>,
    #[serde(default)]
    pub page: Option<u32>,
}

/// Whether a kind of buyer under one rule set has adopted the central rules.
#[derive(Debug, Clone, Deserialize)]
pub struct EntitySetting {
    pub adopts_gfr: bool,
    #[serde(default)]
    pub adopts_gfr_channel: Option<Channel>,
    pub source: EntitySource,
    /// The State order that covers such a body when it is under a State department.
    /// It then follows what the State has adopted, for bids from the date of the order.
    #[serde(default)]
    pub under_department: Option<EntitySource>,
}

/// An order by which one body adopts the central rules, as the body records it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Adoption {
    pub document: String,
    /// YYYY-MM-DD. The order counts for bids from this date.
    pub date: String,
    #[serde(default)]
    pub para: Option<String>,
    #[serde(default)]
    pub page: Option<u32>,
    /// The only route the order covers. None: both.
    #[serde(default)]
    pub channel: Option<Channel>,
}

/// Whether buyers must use the portal, and where it says so.
#[derive(Debug, Clone, Deserialize)]
pub struct GemMandatory {
    pub value: bool,
    /// Only for a buyer bound by the central rules.
    #[serde(default)]
    pub if_adopted: bool,
    /// Only for what is available on the portal.
    #[serde(default)]
    pub if_available: bool,
    /// The first date it counts. None: no date is given.
    #[serde(default)]
    pub effective_from: Option<String>,
    pub source: Source,
}

/// Whose rules apply.
#[derive(Debug, Clone, Deserialize)]
pub struct RuleSet {
    pub id: String,
    pub label: String,
    pub government: Government,
    /// For a state: whether it has adopted the central rules, for which route, and where it says so.
    #[serde(default)]
    pub adopts_gfr: Option<bool>,
    #[serde(default)]
    pub adopts_gfr_channel: Option<Channel>,
    #[serde(default)]
    pub adopts_gfr_source: Option<Source>,
    /// Whether its buyers must use the portal. None: not known.
    #[serde(default)]
    pub gem_mandatory: Option<GemMandatory>,
    /// By entity type id, for the types that do not follow the rule set.
    #[serde(default)]
    pub entities: BTreeMap<String, EntitySetting>,
}

impl RuleSet {
    /// Whether the central rules bind this buyer, on this route and date.
    /// A type that is not in the data means a buyer that follows its rule set.
    fn has_adopted(&self, t: &TermTable, c: &Choices) -> bool {
        let covers = |route: Option<Channel>| route.is_none_or(|r| r == c.channel);
        let state_has = self.adopts_gfr == Some(true) && covers(self.adopts_gfr_channel);
        match c.entity_type.as_deref().and_then(|id| t.entity_type(id)).filter(|e| !e.follows_rule_set) {
            None => self.government == Government::Central || state_has,
            Some(kind) => {
                let recorded = c.gfr_adoption.as_ref().is_some_and(|a| covers(a.channel) && c.bid_date >= a.date);
                let ticked = c.under_state_department == Some(true);
                let under = ticked && self.under_department(&kind.id).is_some_and(|order| c.bid_date >= order.date);
                recorded || (under && state_has) || self.entities.get(&kind.id).is_some_and(|e| e.adopts_gfr && covers(e.adopts_gfr_channel))
            }
        }
    }

    /// Whether the rows of a level bind this buyer. None: the level has nothing to say on this route.
    pub(crate) fn level_binds(&self, t: &TermTable, c: &Choices, level: u8) -> Option<bool> {
        let order = match self.government {
            Government::Central => &t.precedence.central,
            Government::State => &t.precedence.state,
        };
        let step = order.iter().find(|s| s.level == level)?;
        t.level(level).filter(|l| l.channel.is_none_or(|x| x == c.channel))?;
        Some(step.force == Force::Binding || (step.force == Force::IfAdopted && self.has_adopted(t, c)))
    }

    /// Whether this buyer must use the portal. None: not known.
    pub(crate) fn must_use_gem(&self, t: &TermTable, c: &Choices) -> Option<&GemMandatory> {
        let g = self.gem_mandatory.as_ref()?;
        let applies = g.effective_from.as_ref().is_none_or(|from| c.bid_date >= *from) && (!g.if_adopted || self.has_adopted(t, c));
        applies.then_some(g)
    }

    /// The State order that covers this kind of body when it is under a State department.
    pub fn under_department(&self, entity: &str) -> Option<&EntitySource> {
        self.entities.get(entity)?.under_department.as_ref()
    }
}

/// A row that gives way to a higher one, or two of one level that disagree.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Conflict {
    pub row: String,
    pub level: u8,
    pub against: String,
    pub against_level: u8,
    /// True if both are of one level and date, so the engine shows both and does not choose.
    pub undecided: bool,
}

/// Checks that belong to the levels, when the table is loaded.
pub(crate) fn check_table(t: &TermTable) -> Result<(), String> {
    let mut ids = BTreeSet::new();
    if !t.entity_types.iter().all(|e| ids.insert(&e.id)) {
        return Err("terms.json: an entity type id is used twice".into());
    }
    if t.entity_types.iter().filter(|e| e.follows_rule_set).count() != 1 {
        return Err("terms.json: exactly one entity type must follow its rule set".into());
    }
    for s in &t.rule_sets {
        // An id is read in any letter case, so it is kept in small letters.
        if s.id != s.id.trim().to_lowercase() {
            return Err(format!("terms.json {}: the id of a rule set is written in small letters", s.id));
        }
        if let Some(id) = s.entities.keys().find(|id| t.entity_type(id).is_none_or(|e| e.follows_rule_set)) {
            return Err(format!("terms.json {}: entities cannot name {id}", s.id));
        }
        for order in s.entities.values().filter_map(|e| e.under_department.as_ref()) {
            if s.government != Government::State || !is_date(&order.date) {
                return Err(format!("terms.json {}: under_department needs a State and a real date", s.id));
            }
        }
    }
    if let Some(s) = t.rule_sets.iter().find(|s| s.gem_mandatory.as_ref().and_then(|g| g.effective_from.as_ref()).is_some_and(|d| !is_date(d))) {
        return Err(format!("terms.json {}: gem_mandatory needs a real date", s.id));
    }
    for s in t.rule_sets.iter().filter(|s| s.government == Government::State) {
        if s.adopts_gfr.is_none() || s.adopts_gfr_source.is_none() {
            return Err(format!("terms.json {}: a state needs adopts_gfr and adopts_gfr_source", s.id));
        }
    }
    let steps = t.precedence.central.iter().chain(&t.precedence.state);
    if let Some(s) = steps.into_iter().find(|s| t.level(s.level).is_none()) {
        return Err(format!("terms.json: the order names an unknown level {}", s.level));
    }
    for r in &t.rows {
        let bad = |what: &str| Err(format!("terms.json {}: {what}", r.id));
        let Some(l) = t.level(r.level) else { return bad("unknown level") };
        if l.advisory != (r.strength == Strength::Advisory) {
            return bad("the strength does not fit the level");
        }
        if l.layered != r.layer.is_some() {
            return bad("the layer does not fit the level");
        }
        let of_a_state = |id: &String| t.rule_set(id).is_some_and(|s| s.government == Government::State);
        if l.state_rows && (r.rule_sets.is_empty() || !r.rule_sets.iter().all(of_a_state)) {
            return bad("a row of this level must name its state");
        }
    }
    Ok(())
}

/// The percentages a row accepts at this value, lowest and highest.
pub(crate) fn rates(r: &Row, value_cr: f64) -> Option<(f64, f64)> {
    match r.check {
        Check::Range { min_pct, max_pct, .. } => Some((min_pct.unwrap_or(0.0), max_pct.unwrap_or(f64::MAX))),
        Check::UsualRate { pct, only_above } => Some((if only_above { 0.0 } else { pct }, pct)),
        _ if not_due(r, value_cr) => Some((0.0, 0.0)),
        _ => None,
    }
}

/// The shortest and longest number of days a period can mean. A month has 28 to 31 days.
fn span(days: Option<u32>, months: Option<u32>) -> (u32, u32) {
    let (d, m) = (days.unwrap_or(0), months.unwrap_or(0));
    (d + 28 * m, d + 31 * m)
}

/// Whether following row `a` could break row `b`, on a point both cover.
fn breaks(a: &Row, b: &Row, value_cr: f64) -> bool {
    if a.topic != b.topic {
        return false;
    }
    if let (Some((lo, hi)), Some((min, max))) = (rates(a, value_cr), rates(b, value_cr)) {
        // Where nothing is due, a rate for larger purchases has nothing to say.
        return !not_due(b, value_cr) && (lo < min - EPS || hi > max + EPS);
    }
    match (&a.check, &b.check) {
        // A longer validity is tighter; only a clearly shorter one breaks the other.
        (Check::Validity { days, months, beyond }, Check::Validity { days: d, months: m, beyond: y }) => {
            beyond == y && span(*days, *months).1 < span(*d, *m).0
        }
        (Check::PayWithin { days }, Check::PayWithin { days: limit }) => days > limit,
        (Check::AdvanceLimit { payee, max_pct, max_months }, Check::AdvanceLimit { payee: to, max_pct: pct, max_months: months }) => {
            let over = |mine: &Option<f64>, limit: &Option<f64>| match (mine, limit) {
                (Some(x), Some(l)) => *x > l + EPS,
                (None, None) => false,
                _ => true,
            };
            payee == to && (over(max_pct, pct) || over(max_months, months))
        }
        (Check::RaRequiredAbove { above_cr }, Check::RaRequiredAbove { above_cr: limit }) => *above_cr > limit + EPS,
        // A route limit may only narrow the values for which a higher rule opens the route.
        (Check::RouteLimit(x), Check::RouteLimit(y)) => {
            x.route == y.route && x.only_for == y.only_for && (x.lowest() < y.lowest() - EPS || x.highest() > y.highest() + EPS)
        }
        (
            Check::RaSelect { rule, all_up_to, share, drop_highest, .. },
            Check::RaSelect { rule: r, all_up_to: n, share: s, drop_highest: d, .. },
        ) => rule == r && (all_up_to, share, drop_highest) != (n, s, d),
        (Check::ContractTerm(_), Check::ContractTerm(_)) => contract::breaks(a, b),
        _ => false,
    }
}

/// Whether a suggestion must stay hidden because of row `b`. Stricter than `breaks`:
/// a suggestion also gives way where the two cannot be compared.
fn gives_way(a: &Row, b: &Row, value_cr: f64) -> bool {
    if a.topic != b.topic {
        return false;
    }
    let security = matches!(a.topic, Topic::Emd | Topic::Pbg) && !matches!(b.check, Check::Note);
    match (&a.check, &b.check) {
        (Check::Validity { days, months, beyond }, Check::Validity { days: d, months: m, beyond: y }) => beyond == y && (days, months) != (d, m),
        // Two notes that name different points do not touch each other.
        (Check::Note, Check::Note) if a.point.is_some() && b.point.is_some() => a.point == b.point,
        // Other free text cannot be compared.
        (Check::Note, _) => true,
        _ if security && not_due(a, value_cr) != not_due(b, value_cr) => true,
        (Check::RaConditions { conditions }, Check::RaConditions { conditions: known }) => conditions.iter().any(|c| known.iter().all(|k| k.id != c.id)),
        // Where RA is required, nothing may suggest that it does not suit.
        (Check::RaConditions { .. }, Check::RaRequiredAbove { above_cr }) => value_cr > above_cr + EPS,
        _ => breaks(a, b, value_cr),
    }
}

/// The rows that apply to one purchase, sorted out.
pub(crate) struct Resolved<'a> {
    pub choices: &'a Choices,
    /// Rows that decide.
    pub binding: Vec<&'a Row>,
    /// Rows that may be shown as suggestions.
    pub guidance: Vec<&'a Row>,
    pub conflicts: Vec<Conflict>,
}

impl Resolved<'_> {
    /// Whether the engine has to leave this row and another one open.
    pub(crate) fn undecided(&self, r: &Row) -> bool {
        self.conflicts.iter().any(|c| c.undecided && (c.row == r.id || c.against == r.id))
    }

    /// What two open rows say, for the user to decide.
    pub(crate) fn open_ranges(&self, topic: Topic, value_cr: f64) -> Option<String> {
        let open: Vec<String> = self
            .binding
            .iter()
            .filter(|r| r.topic == topic && self.undecided(r))
            .filter_map(|r| rates(r, value_cr).map(|(lo, hi)| format!("{} ({})", range_text(Some(lo), Some(hi)), r.id)))
            .collect();
        (!open.is_empty()).then(|| format!("Two rules in force disagree: {}. The engine does not choose.", open.join("; ")))
    }
}

/// Sorts the rows that apply into deciding rows and suggestions. `rows` already fit the buyer, route and date.
pub(crate) fn resolve<'a>(t: &TermTable, c: &'a Choices, value_cr: f64, rows: &[&'a Row]) -> Resolved<'a> {
    let mut out = Resolved { choices: c, binding: Vec::new(), guidance: Vec::new(), conflicts: Vec::new() };
    let Some(set) = t.rule_set(&c.rule_set) else { return out };
    let order = match set.government {
        Government::Central => &t.precedence.central,
        Government::State => &t.precedence.state,
    };
    // Highest first: the binding levels, then the suggestions.
    let mut groups: Vec<(bool, &Level, Vec<&'a Row>)> = Vec::new();
    for step in order {
        let Some(level) = t.level(step.level).filter(|l| l.channel.is_none_or(|x| x == c.channel)) else { continue };
        let decides = step.force == Force::Binding || (step.force == Force::IfAdopted && set.has_adopted(t, c));
        let mut mine: Vec<&Row> = rows.iter().copied().filter(|r| r.level == step.level).collect();
        mine.sort_by_key(|r| r.layer);
        for part in mine.chunk_by(|a, b| a.layer == b.layer) {
            // A row can say itself whom it binds.
            let (binding, other): (Vec<&Row>, Vec<&Row>) = part.iter().copied().partition(|r| r.binds.map_or(decides, |b| b.holds(set.government, c)));
            groups.extend([(true, level, binding), (false, level, other)].into_iter().filter(|(.., rows)| !rows.is_empty()));
        }
    }
    groups.sort_by_key(|(decides, ..)| !decides);

    for (decides, _, group) in groups {
        let differ = |a: &Row, b: &Row| breaks(a, b, value_cr) || breaks(b, a, value_cr);
        // A contract term keeps the figures that the row above it does not give.
        let replaced = |a: &Row, b: &Row| if contract::same_point(a, b) { contract::replaces(b, a) } else { differ(a, b) };
        // At one level the latest row wins.
        let latest: Vec<&Row> = group.iter().copied().filter(|a| !group.iter().any(|b| b.effective_from > a.effective_from && replaced(a, b))).collect();
        if !decides {
            // Higher guidance hides only what contradicts it; it is not a rule that covers the point.
            let hidden = |a: &Row| out.binding.iter().any(|b| gives_way(a, b, value_cr)) || out.guidance.iter().any(|b| breaks(a, b, value_cr));
            let shown: Vec<&Row> = latest.into_iter().filter(|a| !hidden(a)).collect();
            out.guidance.extend(shown);
            continue;
        }
        let in_force: Vec<&Row> = out.binding.iter().chain(&latest).copied().collect();
        let stands_against = |a: &Row, b: &Row| {
            if contract::same_point(a, b) { b.level != a.level && contract::loosens(a, b, &in_force) } else { breaks(a, b, value_cr) }
        };
        let clash = |a: &Row, b: &Row| {
            if contract::same_point(a, b) { contract::disagree(a, b) } else { breaks(a, b, value_cr) && breaks(b, a, value_cr) }
        };
        let mut kept: Vec<&Row> = Vec::new();
        for a in latest {
            // Inside one level, a higher layer simply replaces a lower one.
            if out.binding.iter().any(|b| b.level == a.level && replaced(a, b)) {
                continue;
            }
            let conflict = |b: &Row, undecided| Conflict { row: a.id.clone(), level: a.level, against: b.id.clone(), against_level: b.level, undecided };
            if let Some(b) = out.binding.iter().find(|b| stands_against(a, b)) {
                out.conflicts.push(conflict(b, false));
                continue;
            }
            for b in kept.iter().filter(|b| clash(a, b)) {
                out.conflicts.push(conflict(b, true));
            }
            kept.push(a);
        }
        out.binding.extend(kept);
    }
    out
}

/// Fills in the name of each finding's level.
pub(crate) fn name_levels(t: &TermTable, findings: &mut [Finding]) {
    for f in findings {
        f.level_label = f.level.and_then(|n| t.level(n)).map(|l| l.label.clone());
    }
}
