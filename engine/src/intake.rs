//! From a few plain answers: the procurement type, the purchase routes and the documents needed.
//! It advises and never decides. Questions, type rules, routes and document lists are data in
//! `intake.json`; the limits are rows in `terms.json`. No limit, route or buyer is named here.

use crate::profile::choice_notes;
use crate::precedence::{Adoption, Conflict, Resolved, name_levels};
use crate::terms::{Channel, Check, Choices, EPS, Method, RouteLimit, Row, Supply, TermTable, Topic, applicable, check_terms, is_date, row_finding};
use crate::{Data, Finding, Project, TypeEntry, finding, is_foreign, strength, terms, tier};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OnGem {
    Yes,
    No,
    NotChecked,
}

fn some_rule_set<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Ok(Option::<String>::deserialize(d)?.map(|s| s.trim().to_lowercase()))
}

/// The answers so far. None: not answered yet.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Intake {
    pub what: Option<String>,
    pub kind: Option<String>,
    #[serde(deserialize_with = "some_rule_set")]
    pub rule_set: Option<String>,
    pub entity_type: Option<String>,
    pub gfr_adoption: Option<Adoption>,
    pub under_state_department: Option<bool>,
    pub state_department: Option<String>,
    /// YYYY-MM-DD. Only rules in force on this date are used.
    pub date: Option<String>,
    pub quantity: Option<f64>,
    /// Estimated value in Rs. crore, with taxes.
    pub value_cr: Option<f64>,
    pub on_gem: Option<OnGem>,
    pub item_class: Option<String>,
    pub frequency: Option<String>,
    /// What else is needed. An empty list means nothing else.
    pub parts: Option<Vec<String>>,
    /// From the award to the end of delivery and installation.
    pub delivery_days: Option<u32>,
    /// True: upkeep starts when the warranty ends. False: both run at the same time.
    pub om_after_warranty: Option<bool>,
    pub sanctioned: Option<bool>,
    pub ra: Option<bool>,
    pub one_make: Option<bool>,
    /// Total demand of the year in Rs. crore.
    pub yearly_value_cr: Option<f64>,
    /// The route the user chose. None: the suggested one is used.
    pub route: Option<String>,
    /// Topics with a recorded approval.
    pub approvals: Vec<Topic>,
}

impl Intake {
    /// Whether a question is answered. None: there is no such question.
    fn answered(&self, id: &str) -> Option<bool> {
        Some(match id {
            "what" => self.what.as_ref().is_some_and(|w| !w.trim().is_empty()),
            "kind" => self.kind.is_some(),
            "rule_set" => self.rule_set.is_some(),
            "entity_type" => self.entity_type.is_some(),
            "date" => self.date.is_some(),
            "quantity" => self.quantity.is_some(),
            "value_cr" => self.value_cr.is_some(),
            "on_gem" => self.on_gem.is_some(),
            "item_class" => self.item_class.is_some(),
            "frequency" => self.frequency.is_some(),
            "parts" => self.parts.is_some(),
            "delivery_days" => self.delivery_days.is_some(),
            "om_after_warranty" => self.om_after_warranty.is_some(),
            "sanctioned" => self.sanctioned.is_some(),
            "ra" => self.ra.is_some(),
            "one_make" => self.one_make.is_some(),
            "yearly_value_cr" => self.yearly_value_cr.is_some(),
            _ => return None,
        })
    }

    /// Adds what the answers say about the buyer.
    pub(crate) fn buyer(&self, c: Choices) -> Choices {
        Choices {
            entity_type: self.entity_type.clone(),
            gfr_adoption: self.gfr_adoption.clone(),
            under_state_department: self.under_state_department,
            state_department: self.state_department.clone(),
            ..c
        }
    }
}

// ---------- data ----------

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Choice {
    pub id: String,
    pub label: String,
    /// For something that is needed too: the module that brings its clauses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub module: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub help: Option<String>,
    #[serde(default)]
    pub choices: Vec<Choice>,
    /// Without this answer no route is shown.
    #[serde(default)]
    pub for_route: bool,
    /// Asked only for these kinds of need. Empty: for all.
    #[serde(default)]
    pub kinds: Vec<String>,
    /// Asked only when the purchase takes one of these routes. Empty: always.
    #[serde(default)]
    pub routes: Vec<String>,
    /// Asked only if one of these is needed too. Empty: always.
    #[serde(default)]
    pub parts: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Kind {
    id: String,
    label: String,
    supply: Option<Supply>,
    /// What to say if the tool does not cover this kind.
    not_covered: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct TypeRule {
    #[serde(rename = "type")]
    kind_of_type: String,
    kinds: Vec<String>,
    /// Any one of these is enough. Empty: no condition.
    #[serde(default)]
    parts: Vec<String>,
    frequency: Option<String>,
    reason: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct DocumentEntry {
    id: String,
    label: String,
    #[serde(default)]
    if_not_sanctioned: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RouteEntry {
    id: String,
    label: String,
    /// None: on the portal or outside it.
    channel: Option<Channel>,
    method: Method,
    /// It may be suggested. The first one allowed is.
    #[serde(default)]
    suggest: bool,
    /// Its documents are those of the route-based tier.
    #[serde(default)]
    small: bool,
    /// Shown only if the user says that one make will do.
    #[serde(default)]
    one_make: bool,
    /// Why it is worth choosing where a simpler route is suggested.
    competitive: Option<String>,
    documents: Vec<DocumentEntry>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct IntakeTable {
    pub(crate) questions: Vec<Question>,
    kinds: Vec<Kind>,
    type_rules: Vec<TypeRule>,
    routes: Vec<RouteEntry>,
}

impl IntakeTable {
    pub(crate) fn parse(text: &str, types: &[TypeEntry], terms: &TermTable) -> Result<IntakeTable, String> {
        let mut t: IntakeTable = serde_json::from_str(text).map_err(|e| format!("intake.json: {e}"))?;
        // Where the choices are kept in another table, they are filled in from there.
        let kinds = t.kinds.iter().map(|k| Choice { id: k.id.clone(), label: k.label.clone(), module: None }).collect::<Vec<_>>();
        let sets = terms.rule_sets.iter().map(|s| Choice { id: s.id.clone(), label: s.label.clone(), module: None }).collect::<Vec<_>>();
        for q in &mut t.questions {
            match q.id.as_str() {
                "kind" => q.choices = kinds.clone(),
                "rule_set" => q.choices = sets.clone(),
                "entity_type" => q.choices = terms.entity_types.iter().map(|e| Choice { id: e.id.clone(), label: e.label.clone(), module: None }).collect(),
                _ => {}
            }
        }
        t.check(types, terms).map_err(|e| format!("intake.json: {e}"))?;
        Ok(t)
    }

    fn check(&self, types: &[TypeEntry], terms: &TermTable) -> Result<(), String> {
        let unique = |ids: Vec<&String>, what: &str| {
            let distinct: BTreeSet<_> = ids.iter().collect();
            if distinct.len() == ids.len() { Ok(()) } else { Err(format!("a {what} id is used twice")) }
        };
        unique(self.questions.iter().map(|q| &q.id).collect(), "question")?;
        unique(self.kinds.iter().map(|k| &k.id).collect(), "kind")?;
        unique(self.routes.iter().map(|r| &r.id).collect(), "route")?;
        let known = |given: &[String], what: &str, has: &dyn Fn(&String) -> bool| match given.iter().find(|x| !has(x)) {
            Some(x) => Err(format!("unknown {what} {x}")),
            None => Ok(()),
        };
        let kind = |id: &String| self.kinds.iter().any(|k| k.id == *id);
        let route = |id: &String| self.route(id).is_some();
        for q in &self.questions {
            if Intake::default().answered(&q.id).is_none() {
                return Err(format!("unknown question {}", q.id));
            }
            known(&q.kinds, "kind", &kind)?;
            known(&q.routes, "route", &route)?;
            known(&q.parts, "part", &|p| self.choice("parts", p))?;
        }
        for r in &self.type_rules {
            if types.iter().all(|t| t.id != r.kind_of_type) {
                return Err(format!("unknown type {}", r.kind_of_type));
            }
            known(&r.kinds, "kind", &kind)?;
            known(&r.parts, "part", &|p| self.choice("parts", p))?;
            known(r.frequency.as_slice(), "frequency", &|f| self.choice("frequency", f))?;
        }
        for row in &terms.rows {
            let (named, class) = match &row.check {
                Check::RouteLimit(l) => (&l.route, l.only_for.as_slice()),
                Check::RouteConditions { route, .. } | Check::CustomBid { route } => (route, [].as_slice()),
                _ => continue,
            };
            if !route(named) {
                return Err(format!("no route {named}, which {} in terms.json names", row.id));
            }
            known(class, "item class", &|c| self.choice("item_class", c))?;
        }
        Ok(())
    }

    fn route(&self, id: &str) -> Option<&RouteEntry> {
        self.routes.iter().find(|r| r.id == id)
    }

    fn choice(&self, question: &str, id: &str) -> bool {
        self.questions.iter().any(|q| q.id == question && q.choices.iter().any(|c| c.id == id))
    }

    /// Refuses answers that are not among the choices, and numbers that cannot be right.
    fn refuse(&self, a: &Intake) -> Result<(), String> {
        let single = [("kind", &a.kind), ("rule_set", &a.rule_set), ("entity_type", &a.entity_type), ("item_class", &a.item_class), ("frequency", &a.frequency)];
        let parts = a.parts.iter().flatten().map(|p| ("parts", p));
        let mut given = single.into_iter().filter_map(|(q, x)| Some((q, x.as_ref()?))).chain(parts);
        if let Some((q, x)) = given.find(|(q, x)| !self.choice(q, x)) {
            return Err(format!("'{x}' is not a choice for {q}"));
        }
        if let Some(d) = a.date.as_ref().filter(|d| !is_date(d)) {
            return Err(format!("'{d}' is not a date in the form YYYY-MM-DD"));
        }
        for (name, x) in [("quantity", a.quantity), ("value", a.value_cr), ("yearly demand", a.yearly_value_cr)] {
            if x.is_some_and(|x| !x.is_finite() || x <= 0.0) {
                return Err(format!("The {name} must be a number above zero"));
            }
        }
        if a.delivery_days == Some(0) {
            return Err("The delivery period must be more than zero days".into());
        }
        if let (Some(year), Some(value)) = (a.yearly_value_cr, a.value_cr)
            && year < value - EPS
        {
            return Err("The yearly demand is less than the value of this purchase".into());
        }
        Ok(())
    }
}

// ---------- result ----------

#[derive(Debug, Clone, Serialize)]
pub struct TypeOption {
    pub id: String,
    pub label: String,
    pub method: String,
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RouteStatus {
    Allowed,
    /// Only in one of the cases listed in `conditions`.
    Conditional,
    NotAllowed,
    /// Guidance speaks against it. No binding rule does.
    AgainstGuidance,
    /// The rule table does not cover it for this buyer and date.
    NoRule,
}

#[derive(Debug, Clone, Serialize)]
pub struct RouteOption {
    pub id: String,
    pub label: String,
    pub channel: Option<Channel>,
    pub status: RouteStatus,
    /// Why it is not allowed, or why no rule was found.
    pub reasons: Vec<String>,
    pub conditions: Vec<String>,
    /// Why it is worth choosing instead of the suggested route.
    pub more_competitive: Option<String>,
    /// Only guidance covers this route for this buyer, no binding rule.
    pub guidance_only: bool,
    /// Outside the portal, for a buyer that must use the portal.
    pub exception: bool,
    pub rules: Vec<Finding>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Document {
    pub id: String,
    pub label: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct IntakeResult {
    /// What to say if this kind of need is not covered. Then nothing else is given.
    pub not_covered: Option<String>,
    pub next: Option<Question>,
    /// Every question still worth asking, in order.
    pub open: Vec<Question>,
    /// The questions that have an answer and still belong to this purchase.
    #[serde(skip)]
    pub answered: Vec<Question>,
    /// The open questions without which no route is shown.
    pub missing: Vec<String>,
    pub types: Vec<TypeOption>,
    pub routes: Vec<RouteOption>,
    pub suggested: Option<String>,
    pub documents: Vec<Document>,
    pub tier: Option<String>,
    pub findings: Vec<Finding>,
    pub conflicts: Vec<Conflict>,
    pub notes: Vec<String>,
    /// The project to carry on with, once there is a route.
    pub project: Option<Project>,
}

// ---------- routes ----------

/// A value in crore as rupees, grouped in lakh and crore: 0.1 is "Rs. 10,00,000".
fn rupees(cr: f64) -> String {
    let paise = (cr * 1e9).round();
    let digits = format!("{:.0}", (paise / 100.0).floor());
    let (head, tail) = digits.split_at(digits.len().saturating_sub(3));
    let mut groups: Vec<&str> = Vec::new();
    let mut rest = head;
    while !rest.is_empty() {
        let (more, last) = rest.split_at(rest.len().saturating_sub(2));
        groups.insert(0, last);
        rest = more;
    }
    groups.push(tail);
    let part = paise % 100.0;
    let end = if part > 0.0 { format!(".{part:02.0}") } else { String::new() };
    format!("Rs. {}{end}", groups.join(","))
}

/// Why a limit does not open its route for this purchase. None: it does.
fn against(l: &RouteLimit, a: &Intake, value: f64) -> Option<String> {
    let value_text = rupees(value);
    if let Some(class) = l.only_for.as_ref().filter(|c| a.item_class.as_ref() != Some(c)) {
        return Some(format!("This rule is only for: {class}."));
    }
    if l.up_to_cr.is_some_and(|x| value > x + EPS) {
        return Some(format!("{value_text} is above the limit of {}.", rupees(l.highest())));
    }
    if l.above_cr.is_some_and(|x| value <= x + EPS) {
        return Some(format!("The rule applies above {}.", rupees(l.lowest())));
    }
    if l.from_cr.is_some_and(|x| value < x - EPS) {
        return Some(format!("The rule applies from {}.", rupees(l.lowest())));
    }
    l.min_makes.filter(|_| a.one_make == Some(true)).map(|n| format!("It compares at least {n} makes, but only one will do."))
}

/// The routes for one value, and the place of the suggested one.
struct Plan {
    routes: Vec<RouteOption>,
    conflicts: Vec<Conflict>,
    suggested: Option<usize>,
}

/// One buyer and need, on or outside the portal.
struct Purchase<'a> {
    data: &'a Data,
    answers: &'a Intake,
    supply: Option<Supply>,
    /// The item is not listed on the portal.
    unlisted: bool,
    /// The buyer must use the portal.
    mandatory: bool,
}

impl Question {
    /// Whether a part that the question is about is needed.
    fn asks_about(&self, a: &Intake) -> bool {
        self.parts.is_empty() || a.parts.iter().flatten().any(|p| self.parts.contains(p))
    }
}

impl Purchase<'_> {
    fn project(&self, channel: Channel, method: Method, value: f64) -> Project {
        let a = self.answers;
        // The answer stays when the user takes the part away that it was about.
        let asked = |id: &str| self.data.intake.questions.iter().filter(|q| q.id == id).all(|q| q.asks_about(a));
        let c = Choices::new(a.rule_set.as_deref().unwrap_or(""), channel, method, a.date.as_deref().unwrap_or(""));
        let choices = Choices { supply: self.supply, approvals: a.approvals.clone(), ra: a.ra, ..a.buyer(c) };
        Project { value_cr: value, quantity: a.quantity.unwrap_or(0.0), terms: Some(choices), delivery_days: a.delivery_days, om_after_warranty: a.om_after_warranty.filter(|_| asked("om_after_warranty")), ..Project::default() }
    }

    /// Every route on this side, with what the rules say about it.
    fn routes(&self, channel: Channel, value: f64) -> Result<(Vec<RouteOption>, Vec<Conflict>), String> {
        let mut out = Vec::new();
        let mut conflicts: Vec<Conflict> = Vec::new();
        for entry in &self.data.intake.routes {
            if entry.channel.is_some_and(|c| c != channel) || (entry.one_make && self.answers.one_make != Some(true)) {
                continue;
            }
            let p = self.project(channel, entry.method, value);
            let r = applicable(self.data, &p)?;
            let of_routes = r.conflicts.iter().filter(|c| self.data.terms.rows.iter().any(|x| x.id == c.row && x.topic == Topic::Route));
            for c in of_routes {
                if !conflicts.contains(c) {
                    conflicts.push(c.clone());
                }
            }
            if self.unlisted && channel == Channel::Gem {
                let custom = |x: &&Row| matches!(&x.check, Check::CustomBid { route } if *route == entry.id);
                if !r.binding.iter().chain(&r.guidance).any(custom) {
                    continue;
                }
            }
            out.push(self.option(entry, channel, &r, value));
        }
        Ok((out, conflicts))
    }

    fn option(&self, entry: &RouteEntry, channel: Channel, r: &Resolved, value: f64) -> RouteOption {
        let about = |x: &&&Row| match &x.check {
            Check::RouteLimit(l) => l.route == entry.id,
            Check::RouteConditions { route, .. } => *route == entry.id,
            Check::CustomBid { route } => self.unlisted && *route == entry.id,
            _ => false,
        };
        let binding: Vec<&Row> = r.binding.iter().filter(about).copied().collect();
        let guidance: Vec<&Row> = r.guidance.iter().filter(about).copied().collect();
        let guidance_only = binding.is_empty() && !guidance.is_empty();
        let deciding = if binding.is_empty() { &guidance } else { &binding };

        // A rule for one item class gives a reason only for that class, unless there is no other rule.
        let any_general = deciding.iter().any(|x| matches!(&x.check, Check::RouteLimit(l) if l.only_for.is_none()));
        // Rows of one level and layer are alternatives. Every level must open the route.
        let mut reasons: Vec<String> = Vec::new();
        for group in deciding.chunk_by(|a, b| (a.level, a.layer) == (b.level, b.layer)) {
            let limits: Vec<&RouteLimit> = group.iter().filter_map(|x| if let Check::RouteLimit(l) = &x.check { Some(l) } else { None }).collect();
            let why: Vec<Option<String>> = limits.iter().map(|l| against(l, self.answers, value)).collect();
            if !limits.is_empty() && why.iter().all(Option::is_some) {
                let general = limits.iter().zip(why).filter(|(l, _)| !any_general || l.only_for.is_none() || l.only_for == self.answers.item_class);
                reasons.extend(general.filter_map(|(_, w)| w));
            }
        }
        let mut seen = BTreeSet::new();
        reasons.retain(|x| seen.insert(x.clone()));
        let conditions: Vec<String> = deciding.iter().filter_map(|x| if let Check::RouteConditions { conditions, .. } = &x.check { Some(conditions.clone()) } else { None }).flatten().collect();
        let status = match (deciding.is_empty(), reasons.is_empty(), conditions.is_empty()) {
            (true, ..) => RouteStatus::NoRule,
            (_, false, _) if guidance_only => RouteStatus::AgainstGuidance,
            (_, false, _) => RouteStatus::NotAllowed,
            (_, _, false) => RouteStatus::Conditional,
            _ => RouteStatus::Allowed,
        };
        if status == RouteStatus::NoRule {
            reasons.push("The rule table does not cover this route for this buyer, date and need.".into());
        }
        let exception = self.mandatory && channel == Channel::OutsideGem;
        let mut rules: Vec<Finding> = binding.iter().map(|x| row_finding(x, &x.severity, &x.message, String::new())).collect();
        rules.extend(guidance.iter().map(|x| suggestion(x)));
        if exception {
            let approval = r.binding.iter().filter(|x| matches!(x.check, Check::ApprovalRequired) && x.topic == Topic::Route);
            rules.extend(approval.filter(|x| !self.answers.approvals.contains(&x.topic)).map(|x| row_finding(x, &x.severity, &x.message, "No approval is recorded.".into())));
        }
        name_levels(&self.data.terms, &mut rules);
        RouteOption { id: entry.id.clone(), label: entry.label.clone(), channel: Some(channel), status, reasons, conditions, more_competitive: None, guidance_only, exception, rules }
    }

    /// The routes for a value, in the order they are suggested.
    fn plan(&self, sides: &[Channel], value: f64) -> Result<Plan, String> {
        let (mut routes, mut conflicts) = (Vec::new(), Vec::new());
        for side in sides {
            let (r, c) = self.routes(*side, value)?;
            routes.extend(r);
            conflicts.extend(c);
        }
        let may = |o: &RouteOption| o.status == RouteStatus::Allowed && self.data.intake.route(&o.id).is_some_and(|e| e.suggest);
        let suggested = routes.iter().position(|o| may(o) && !o.guidance_only).or_else(|| routes.iter().position(may));
        Ok(Plan { routes, conflicts, suggested })
    }
}

fn suggestion(r: &Row) -> Finding {
    row_finding(r, strength::SUGGESTION, r.guidance.as_ref().unwrap_or(&r.message), String::new()).into_suggestion(&r.source.document, r.source_status)
}

// ---------- the intake ----------

fn types(data: &Data, a: &Intake, kind: &Kind) -> Vec<TypeOption> {
    let has = |parts: &[String]| parts.is_empty() || a.parts.iter().flatten().any(|p| parts.contains(p));
    let mut out: Vec<TypeOption> = Vec::new();
    for r in &data.intake.type_rules {
        let fits = r.kinds.contains(&kind.id) && has(&r.parts) && (r.frequency.is_none() || r.frequency == a.frequency);
        if let Some(t) = data.types.iter().find(|t| fits && t.id == r.kind_of_type)
            && out.iter().all(|o| o.id != t.id)
        {
            out.push(TypeOption { id: t.id.clone(), label: t.label.clone(), method: t.method.clone(), reason: r.reason.clone() });
        }
    }
    out
}

fn documents(entry: &RouteEntry, sanctioned: Option<bool>) -> Vec<Document> {
    let needed = entry.documents.iter().filter(|d| !d.if_not_sanctioned || sanctioned != Some(true));
    needed
        .map(|d| {
            let note = (d.if_not_sanctioned && sanctioned.is_none()).then(|| "Only if the purchase is not sanctioned yet.".to_string());
            Document { id: d.id.clone(), label: d.label.clone(), note }
        })
        .collect()
}

/// What the answers so far lead to. Nothing is guessed: a missing answer is named.
pub fn intake(data: &Data, a: &Intake) -> Result<IntakeResult, String> {
    let table = &data.intake;
    table.refuse(a)?;
    let kind = a.kind.as_ref().and_then(|id| table.kinds.iter().find(|k| k.id == *id));
    if let Some(text) = kind.and_then(|k| k.not_covered.clone()) {
        return Ok(IntakeResult { not_covered: Some(text), ..IntakeResult::default() });
    }
    let mut out = IntakeResult { types: kind.map(|k| types(data, a, k)).unwrap_or_default(), ..IntakeResult::default() };
    if a.what.as_deref().is_some_and(|w| w.chars().any(is_foreign)) {
        let asked = table.questions.iter().find(|q| q.id == "what").map_or("", |q| q.text.as_str());
        let detail = format!("Answer to: {asked} It is accepted here, but a bid document needs it in English.");
        out.findings.extend(data.rules.iter().filter(|r| r.check == "non_english").map(|r| finding(r, detail.clone())));
    }

    let waiting = |q: &&Question| a.answered(&q.id) == Some(false);
    out.missing = table.questions.iter().filter(|q| q.for_route).filter(waiting).map(|q| q.text.clone()).collect();
    let mut taken = None;
    if let (true, Some(kind), Some(value), Some(on_gem)) = (out.missing.is_empty(), kind, a.value_cr, a.on_gem) {
        taken = find_route(data, a, kind, value, on_gem, &mut out)?;
    }

    let fits = |q: &&Question| {
        (q.kinds.is_empty() || a.kind.as_ref().is_some_and(|k| q.kinds.contains(k))) && (q.routes.is_empty() || taken.as_ref().is_some_and(|t| q.routes.contains(t)))
            && q.asks_about(a)
    };
    out.open = table.questions.iter().filter(waiting).filter(fits).cloned().collect();
    out.next = out.open.first().cloned();
    out.answered = table.questions.iter().filter(|q| a.answered(&q.id) == Some(true)).filter(fits).cloned().collect();
    Ok(out)
}

/// Fills in the routes and what follows from them. Gives the route the purchase takes.
fn find_route(data: &Data, a: &Intake, kind: &Kind, value: f64, on_gem: OnGem, out: &mut IntakeResult) -> Result<Option<String>, String> {
    let mut buy = Purchase { data, answers: a, supply: kind.supply, unlisted: on_gem == OnGem::No, mandatory: false };
    let probe = buy.project(Channel::Gem, Method::Bid, value);
    // Checks the buyer and date before anything is read from them.
    applicable(data, &probe)?;
    let choices = probe.terms.as_ref().ok_or("No buyer")?;
    let must = data.terms.rule_set(&choices.rule_set).and_then(|s| s.must_use_gem(&data.terms, choices));
    buy.mandatory = must.is_some_and(|g| g.value && !(g.if_available && buy.unlisted));
    out.notes.extend(choice_notes(data, choices));
    out.notes.push(match must {
        Some(g) if g.value && g.if_available => "This buyer must buy through GeM what is available there.".into(),
        Some(g) if g.value => "This buyer must buy through GeM. Buying outside it is an exception.".into(),
        Some(_) => "This buyer does not have to use GeM.".into(),
        None => "It is not known whether this buyer must use GeM. Check your own orders.".into(),
    });
    if on_gem == OnGem::NotChecked {
        out.notes.push("Check GeM first. Routes outside GeM are shown only if the item is not there.".into());
    }

    if on_gem == OnGem::Yes {
        out.notes.push("Routes outside GeM are not shown, because the item is on GeM.".into());
    }

    // For an unlisted item, the portal comes first where a rule offers a bid there.
    let sides: &[Channel] = if on_gem == OnGem::No { &[Channel::Gem, Channel::OutsideGem] } else { &[Channel::Gem] };
    let Plan { mut routes, conflicts, suggested } = buy.plan(sides, value)?;
    if buy.unlisted {
        out.notes.push("The other routes on GeM need an item that is listed there.".into());
    }
    let main = |o: &&RouteOption| data.intake.route(&o.id).is_some_and(|e| e.suggest);
    if routes.iter().filter(main).all(|o| o.guidance_only || o.status == RouteStatus::NoRule) {
        out.notes.push("Advisory \u{2013} no specific rule. No binding rule on the purchase route covers this buyer, date and need.".into());
    }
    if let Some(n) = suggested {
        for o in routes.iter_mut().skip(n + 1).filter(|o| o.status == RouteStatus::Allowed && !o.exception) {
            o.more_competitive = data.intake.route(&o.id).and_then(|e| e.competitive.clone());
        }
    }
    let taken = match &a.route {
        Some(id) => Some(routes.iter().position(|o| o.id == *id).ok_or_else(|| format!("'{id}' is not a route for these answers"))?),
        None => suggested,
    };
    out.suggested = suggested.map(|n| routes[n].id.clone());
    out.conflicts = conflicts;

    if let Some((option, entry)) = taken.and_then(|n| Some((&routes[n], data.intake.route(&routes[n].id)?))) {
        let choice = |severity: &str, message: &str| terms::plain_finding("ROUTE-CHOICE", severity, message, option.reasons.join(" "));
        match (option.status, option.rules.iter().find(|f| f.label.is_some())) {
            (RouteStatus::NotAllowed, _) => out.findings.push(choice("high", "The rules do not allow the chosen route.")),
            (RouteStatus::AgainstGuidance, Some(f)) => {
                let base = choice(strength::SUGGESTION, "Guidance suggests another route.");
                out.findings.push(Finding { kind: f.kind, label: f.label.clone(), level: f.level, level_label: f.level_label.clone(), source: f.source.clone(), ..base });
            }
            _ => {}
        }
        let channel = option.channel.unwrap_or(Channel::Gem);
        let mut p = buy.project(channel, entry.method, value);
        p.small_purchase = entry.small;
        let of_routes = |f: &Finding| data.terms.rows.iter().any(|r| r.id == f.rule && matches!(r.topic, Topic::Route | Topic::Ra));
        out.findings.extend(check_terms(data, &p)?.into_iter().filter(of_routes));
        if let Some(year) = a.yearly_value_cr {
            out.findings.extend(splitting(&buy, option, year, &p)?);
        }
        out.documents = documents(entry, a.sanctioned);
        out.tier = Some(tier(data, &p).id.clone());
        out.project = Some(p);
    }
    let id = taken.map(|n| routes[n].id.clone());
    out.routes = routes;
    Ok(id)
}

/// A warning if the route is open for this purchase, but not for the demand of the whole year.
fn splitting(buy: &Purchase, taken: &RouteOption, year: f64, p: &Project) -> Result<Vec<Finding>, String> {
    let side = taken.channel.unwrap_or(Channel::Gem);
    let Plan { routes, suggested, .. } = buy.plan(&[side], year)?;
    let closed = routes.iter().any(|o| o.id == taken.id && matches!(o.status, RouteStatus::NotAllowed | RouteStatus::AgainstGuidance));
    if taken.status != RouteStatus::Allowed || !closed {
        return Ok(Vec::new());
    }
    let route = suggested.map(|n| format!(" Its route would be: {}.", routes[n].label)).unwrap_or_default();
    let detail = format!("The demand of the year is {}, which is above the limit of this route.{route}", rupees(year));
    let r = applicable(buy.data, p)?;
    let about = |x: &&&Row| matches!(x.check, Check::NoSplitting);
    let mut out: Vec<Finding> = r.binding.iter().filter(about).map(|x| row_finding(x, &x.severity, &x.message, detail.clone())).collect();
    out.extend(r.guidance.iter().filter(about).map(|x| Finding { detail: detail.clone(), ..suggestion(x) }));
    if out.is_empty() {
        out.push(terms::plain_finding("NO-RULE", "advisory", "Advisory \u{2013} no specific rule.", detail));
    }
    name_levels(&buy.data.terms, &mut out);
    Ok(out)
}
