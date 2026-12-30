//! What the pages show of the open project.

use super::project::{Made, shown};
use super::{Desk, NO_PROJECT};
use crate::draft::{Slot, Takes, plain};
use crate::terms::citation;
use crate::{Draft, Intake, IntakeResult, Origin, Profile, Project, Unit, check_figures, check_terms, compute, figures_map, money, intake, securities, tier, undecided};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// Shown in place of a source that the owner has not checked yet.
pub(super) const NOT_VERIFIED: &str = "Not verified yet";

/// How a question of the intake is answered.
fn takes(id: &str, choices: bool) -> &'static str {
    match id {
        "parts" => "many",
        _ if choices => "choice",
        "quantity" | "value_cr" | "yearly_value_cr" => "number",
        "delivery_days" => "whole",
        "date" => "date",
        "om_after_warranty" | "sanctioned" | "ra" | "one_make" => "yes_no",
        _ => "text",
    }
}

impl Desk {
    /// Everything about the open project, for all of its pages.
    pub(super) fn view(&self) -> Result<Value, String> {
        let open = self.open.as_ref().ok_or(NO_PROJECT)?;
        let value = &open.value;
        let a = self.intake_of(value);
        let asked = self.asked(&a);
        // An answer from before can stop to fit, for example after a change of the department.
        // The pages then still open, and say why.
        let (made, problem) = match self.made(value) {
            Ok(m) => (m, asked.as_ref().err().cloned()),
            Err(e) => (Made { draft: None, notes: Vec::new() }, Some(e)),
        };
        // Without a route, the department plays no part. So the questions stay there to correct.
        let asked = asked.unwrap_or_else(|_| {
            let r = intake(&self.data, &Intake { on_gem: None, ..a.clone() }).unwrap_or_default();
            IntakeResult { missing: Vec::new(), ..r }
        });
        let draft = made.draft.as_ref();
        let profile = self.department()?.map(|d| d.profile);
        let on: BTreeSet<String> = serde_json::from_value(value["modules"].clone()).unwrap_or_default();
        Ok(json!({
            "id": open.id,
            "title": value["document"]["values"]["bid_title"],
            "department": profile.as_ref().map(|p| &p.name),
            "problem": problem,
            "can_draft": draft.is_some_and(|d| d.not_covered.is_none()),
            "not_covered": draft.and_then(|d| d.not_covered.as_ref()).or(asked.not_covered.as_ref()),
            "notes": made.notes,
            "questions": self.questions(value, &asked),
            "route": self.route(value, &asked, a.route.as_deref(), open.reset),
            "modules": self.data.modules.iter().map(|m| json!({"id": m.id, "label": m.label, "on": on.contains(&m.id)})).collect::<Vec<_>>(),
            "items": self.items(value),
            "blanks": self.blanks(value, draft, profile.as_ref()),
            "figures": match draft { Some(d) => self.figures(value, &self.as_drafted(d)?, profile.as_ref())?, None => Value::Null },
            "blocked": draft.map(|d| &d.blocked),
        }))
    }

    /// The questions that are still worth asking, and those that have an answer, in their order.
    fn questions(&self, value: &Value, r: &IntakeResult) -> Vec<Value> {
        let kept = json!(self.intake_of(value));
        let mine = r.answered.iter().filter(|q| !kept[&q.id].is_null());
        let all: Vec<_> = r.open.iter().chain(mine).collect();
        let order = self.data.intake.questions.iter().filter_map(|q| all.iter().find(|x| x.id == q.id));
        order.map(|q| {
            let how = takes(&q.id, !q.choices.is_empty());
            let value = match &kept[&q.id] {
                Value::Bool(b) => json!(if b == &true { "yes" } else { "no" }),
                Value::Number(n) => json!(plain(n.as_f64().unwrap_or(0.0), 6)),
                other => other.clone(),
            };
            json!({"id": q.id, "text": q.text, "help": q.help, "choices": q.choices.iter().map(|c| json!({"id": c.id, "label": c.label})).collect::<Vec<_>>(), "takes": how, "value": value, "needed": r.missing.contains(&q.id)})
        }).collect()
    }

    fn route(&self, value: &Value, r: &IntakeResult, chosen: Option<&str>, reset: bool) -> Value {
        let routes: Vec<Value> = r.routes.iter().map(|x| {
            let mut one = json!(x);
            one["rules"] = x.rules.iter().map(|f| self.finding(f)).collect();
            one
        }).collect();
        let tier = r.tier.as_ref().and_then(|id| self.data.tiers.iter().find(|t| t.id == *id));
        json!({
            "routes": routes,
            "suggested": r.suggested,
            "chosen": chosen.map(String::from).or(r.suggested.clone()),
            "reset": reset,
            "types": r.types,
            "type": value["document"]["type"],
            "documents": r.documents,
            "tier": tier.map(|t| &t.label),
            "findings": r.findings.iter().map(|f| self.finding(f)).collect::<Vec<_>>(),
            "conflicts": r.conflicts,
            "notes": r.notes,
        })
    }

    /// The documents behind the rows of a rule value: "ROW-01, ROW-02".
    fn sources(&self, rows: &str) -> Option<String> {
        let found: Vec<String> = rows.split(", ").filter_map(|id| self.data.terms.rows.iter().find(|r| r.id == id)).filter_map(citation).collect();
        Some(found.join("; ")).filter(|s| !s.is_empty())
    }

    /// One blank, with what a page needs to ask for it.
    fn field(&self, slot: &Slot, takes: Takes, value: Value, profile: Option<&Profile>) -> Value {
        json!({
            "slot": slot.id, "label": slot.label, "question": slot.question, "takes": takes, "unit": slot.unit,
            "choices": slot.choices.iter().map(|(id, label)| json!({"id": id, "label": label})).collect::<Vec<_>>(),
            "value": value, "usual": slot.usual && profile.is_some(),
            "remembered": profile.is_some_and(|p| p.usual_answers.contains_key(&slot.id)),
        })
    }

    fn blanks(&self, value: &Value, d: Option<&Draft>, profile: Option<&Profile>) -> Value {
        let t = &self.templates;
        let home = |slot: &Slot| t.home(slot, self.channel(value));
        let slot_of = |id: &str| t.slots.iter().find(|s| s.id == id);
        let mut seen = BTreeSet::new();
        let (mut open, mut elsewhere) = (Vec::new(), Vec::new());
        for m in d.iter().flat_map(|d| &d.missing) {
            let slot = slot_of(&m.slot).filter(|s| s.label == m.label);
            match slot.and_then(|s| Some((s, home(s)?))) {
                Some((s, (pointer, takes))) => {
                    seen.insert(pointer);
                    let mut f = self.field(s, takes, Value::Null, profile);
                    f["question"] = json!(m.question);
                    f["ask"] = json!(m.ask);
                    f["sections"] = json!(m.sections);
                    open.push(f);
                }
                None => elsewhere.push(json!({"slot": m.slot, "label": m.label, "question": m.question, "sections": m.sections, "page": t.entered_on(slot_of(&m.slot))})),
            }
        }
        let mut done = Vec::new();
        for s in &t.slots {
            let Some((pointer, takes)) = home(s) else { continue };
            let Some(kept) = value.pointer(&pointer).filter(|v| !v.is_null()) else { continue };
            // The percentage and the amount of the EMD are one answer, for example.
            if t.formula_of(s).is_none() && seen.insert(pointer) {
                done.push(self.field(s, takes, shown(s, takes, kept), profile));
            }
        }
        let mut filled = Vec::new();
        for x in d.iter().flat_map(|d| &d.filled).filter(|x| x.origin != Origin::Field) {
            let place = slot_of(&x.slot).and_then(|s| Some((s, home(s)?))).filter(|(s, (p, _))| t.formula_of(s).is_none() && !seen.contains(p));
            let mut f = match place {
                Some((s, (pointer, takes))) => {
                    seen.insert(pointer);
                    self.field(s, takes, Value::Null, profile)
                }
                None => json!({"slot": x.slot, "takes": null}),
            };
            f["label"] = json!(x.label);
            f["shown"] = json!(x.value);
            f["origin"] = json!(x.origin);
            f["verified"] = json!(x.verified);
            f["source"] = match x.origin {
                _ if !x.verified => json!(NOT_VERIFIED),
                Origin::Rule => json!(self.sources(x.detail.as_deref().unwrap_or_default())),
                // The name of a formula says nothing to an officer.
                Origin::Formula => Value::Null,
                _ => json!(x.detail),
            };
            filled.push(f);
        }
        let mut optional = Vec::new();
        for s in d.iter().flat_map(|d| t.optional_in(d)) {
            if let Some((pointer, takes)) = home(s)
                && t.formula_of(s).is_none()
                && seen.insert(pointer)
            {
                optional.push(self.field(s, takes, Value::Null, profile));
            }
        }
        json!({"open": open, "done": done, "filled": filled, "optional": optional, "elsewhere": elsewhere})
    }

    fn figures(&self, value: &Value, p: &Project, profile: Option<&Profile>) -> Result<Value, String> {
        let t = tier(&self.data, p);
        let all = compute(&self.data, p);
        // A ratio counts as this bid's own if it stands in the project, not only in the profile.
        let own = |id: &str| value["ratio_overrides"].get(id).is_some_and(|v| !v.is_null());
        let numbers: Vec<Value> = all.iter().map(|f| {
            let from = if own(&f.id) { "project" } else if profile.is_some_and(|p| p.ratios.contains_key(&f.id)) { "department" } else { "table" };
            json!({
                "id": f.id, "item": f.item, "label": f.label, "ratio": plain(f.ratio, 4), "from": from,
                "value": match f.unit { Unit::Crore => money(f.value), Unit::Units => plain(f.value, 4) },
                "unit": f.unit, "own": own(&f.id),
            })
        }).collect();
        let to_set: Vec<Value> = undecided(&self.data, p).iter().map(|f| json!({"id": f.id, "label": f.label, "allowed": f.allowed_ratios})).collect();
        let secured: Vec<Value> = securities(&self.data, p)?.iter().map(|s| {
            let source = if s.rows.is_empty() { None } else if s.verified { Some(s.references.join("; ")) } else { Some(NOT_VERIFIED.to_string()) };
            json!({"name": s.name(), "words": s.words(), "verified": s.verified, "source": source, "validity": s.validity, "notes": s.notes})
        }).collect();
        let mut found = check_figures(&self.data, p, &figures_map(&all));
        found.extend(check_terms(&self.data, p)?);
        Ok(json!({
            "tier": {"id": t.id, "label": t.label, "output": t.output, "pages": t.pages},
            "numbers": numbers, "to_set": to_set, "securities": secured, "round_down": p.round_down,
            "findings": found.iter().map(|f| self.finding(f)).collect::<Vec<_>>(),
        }))
    }
}
