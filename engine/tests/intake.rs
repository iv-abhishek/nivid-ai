//! Intake, procurement type and route (TASK-006). Each test names its case in the task file.
//! Limits are read from the data, so a changed limit does not break a test.

use nivid_engine::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;

const TODAY: &str = "2026-12-23";
/// Less than any limit is stated in: one rupee, in crore.
const RUPEE: f64 = 1e-7;

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn data() -> Data {
    Data::load(&data_dir()).expect("seed data loads")
}

/// The seed data with one file changed by `edit`.
fn load_with(name: &str, file: &str, edit: impl Fn(&mut Value)) -> Result<Data, String> {
    let dir = std::env::temp_dir().join(format!("nivid-intake-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for f in std::fs::read_dir(data_dir()).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()) {
        std::fs::copy(&f, dir.join(f.file_name().unwrap())).unwrap();
    }
    let mut v: Value = serde_json::from_str(&std::fs::read_to_string(dir.join(file)).unwrap()).unwrap();
    edit(&mut v);
    std::fs::write(dir.join(file), v.to_string()).unwrap();
    let loaded = Data::load(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
    loaded
}

fn row<'a>(t: &'a mut Value, id: &str) -> &'a mut Value {
    t["rows"].as_array_mut().unwrap().iter_mut().find(|r| r["id"] == id).unwrap()
}

/// A number of a rule row.
fn limit(id: &str, field: &str) -> f64 {
    let mut t: Value = serde_json::from_str(&std::fs::read_to_string(data_dir().join("terms.json")).unwrap()).unwrap();
    row(&mut t, id)[field].as_f64().unwrap()
}

fn need(rule_set: &str, on_gem: OnGem, value_cr: f64) -> Intake {
    Intake {
        what: Some("Reading desks".into()),
        kind: Some("goods".into()),
        rule_set: Some(rule_set.into()),
        entity_type: Some("department".into()),
        date: Some(TODAY.into()),
        quantity: Some(40.0),
        value_cr: Some(value_cr),
        on_gem: Some(on_gem),
        ..Intake::default()
    }
}

fn run(i: &Intake) -> IntakeResult {
    intake(&data(), i).unwrap()
}

fn route<'a>(r: &'a IntakeResult, id: &str) -> &'a RouteOption {
    r.routes.iter().find(|o| o.id == id).unwrap_or_else(|| panic!("{id} is not listed"))
}

fn allowed(r: &IntakeResult) -> Vec<&str> {
    r.routes.iter().filter(|o| o.status == RouteStatus::Allowed).map(|o| o.id.as_str()).collect()
}

fn rules(r: &IntakeResult) -> Vec<&str> {
    r.findings.iter().map(|f| f.rule.as_str()).collect()
}

fn open(r: &IntakeResult) -> Vec<&str> {
    r.open.iter().map(|q| q.id.as_str()).collect()
}

#[test]
fn c01_without_a_value_there_is_no_route_and_the_value_is_named() {
    let r = run(&Intake { value_cr: None, ..need("central", OnGem::Yes, 0.0) });
    assert!(r.routes.is_empty() && r.suggested.is_none() && r.tier.is_none() && r.project.is_none());
    assert_eq!(r.missing.len(), 1);
    assert_eq!(r.next.unwrap().id, "value_cr");
    assert_eq!(run(&Intake::default()).next.unwrap().id, "what", "the first question comes first");
}

#[test]
fn c02_c03_c04_each_limit_on_gem_and_just_above_it() {
    let (direct, l1) = (limit("ROUTE-02", "up_to_cr"), limit("ROUTE-04", "up_to_cr"));
    for set in ["central", "up"] {
        for (value, suggested, open) in [
            (direct, "direct", vec!["direct", "push_button", "bid"]),
            (direct + RUPEE, "l1", vec!["l1", "push_button", "bid"]),
            (l1, "l1", vec!["l1", "bid"]),
            (l1 + RUPEE, "bid", vec!["bid"]),
        ] {
            let r = run(&need(set, OnGem::Yes, value));
            assert_eq!(r.suggested.as_deref(), Some(suggested), "{set} {value}");
            assert_eq!(allowed(&r), open, "{set} {value}");
        }
    }
    let r = run(&need("central", OnGem::Yes, direct + RUPEE));
    assert!(route(&r, "direct").reasons[0].contains("Rs. 50,001 is above the limit of Rs. 50,000"), "{:?}", route(&r, "direct").reasons);
}

#[test]
fn c05_an_automobile_has_no_direct_purchase_limit() {
    for set in ["central", "up"] {
        for (class, expected) in [(Some("automobile"), true), (Some("other"), false), (None, false)] {
            let r = run(&Intake { item_class: class.map(Into::into), ..need(set, OnGem::Yes, 0.3) });
            assert_eq!(allowed(&r).contains(&"direct"), expected, "{set} {class:?}");
        }
    }
}

#[test]
fn c06_up_above_the_l1_limit_warns_if_ra_is_left_out() {
    let above = limit("ROUTE-08", "up_to_cr") + RUPEE;
    for (ra, warns) in [(Some(false), true), (None, true), (Some(true), false)] {
        let r = run(&Intake { ra, ..need("up", OnGem::Yes, above) });
        assert_eq!(r.suggested.as_deref(), Some("bid"));
        assert_eq!(r.findings.iter().any(|f| f.rule == "RA-02" && f.severity == "high"), warns, "{ra:?}");
    }
    assert!(!rules(&run(&need("up", OnGem::Yes, above - RUPEE))).contains(&"RA-02"));
    // Before the order was revised, its first version applied.
    let old = run(&Intake { date: Some("2025-03-10".into()), ..need("up", OnGem::Yes, above) });
    assert!(rules(&old).contains(&"RA-06") && !rules(&old).contains(&"RA-02"));
}

#[test]
fn c07_push_button_up_to_its_limit_and_never_suggested() {
    let up_to = limit("ROUTE-10", "up_to_cr");
    for (value, expected) in [(up_to, RouteStatus::Allowed), (up_to + RUPEE, RouteStatus::NotAllowed)] {
        let r = run(&need("central", OnGem::Yes, value));
        assert_eq!(route(&r, "push_button").status, expected);
        assert_ne!(r.suggested.as_deref(), Some("push_button"));
    }
}

#[test]
fn c08_not_checked_asks_for_a_check_and_shows_nothing_outside_gem() {
    let r = run(&need("central", OnGem::NotChecked, 0.02));
    assert!(r.notes.iter().any(|n| n.contains("Check GeM")), "{:?}", r.notes);
    assert!(r.routes.iter().all(|o| o.channel != Some(Channel::OutsideGem)));
}

#[test]
fn c09_central_goods_outside_gem_at_each_limit() {
    let none = limit("ROUTE-14", "up_to_cr");
    let committee = limit("ROUTE-15", "up_to_cr");
    let limited = limit("ROUTE-16", "up_to_cr");
    assert_eq!(limited, limit("ROUTE-17", "from_cr"), "at this value both rules apply");
    for (value, suggested, open) in [
        (none, "no_quotation", vec!["no_quotation", "limited_tender"]),
        (none + RUPEE, "purchase_committee", vec!["purchase_committee", "limited_tender"]),
        (committee, "purchase_committee", vec!["purchase_committee", "limited_tender"]),
        (committee + RUPEE, "limited_tender", vec!["limited_tender"]),
        (limited, "limited_tender", vec!["limited_tender", "advertised_tender"]),
        (limited + RUPEE, "advertised_tender", vec!["advertised_tender"]),
    ] {
        let r = run(&need("central", OnGem::No, value));
        assert_eq!(r.suggested.as_deref(), Some(suggested), "{value}");
        assert_eq!(allowed(&r), open, "{value}");
        assert!(r.routes.iter().all(|o| !o.guidance_only && !o.exception));
    }
}

#[test]
fn c10_c25_up_puts_gem_first_and_outside_gem_is_an_exception() {
    for entity in ["department", "society", "local_body"] {
        let i = Intake { entity_type: Some(entity.into()), ..need("up", OnGem::No, 0.02) };
        let r = run(&i);
        assert_eq!(r.suggested.as_deref(), Some("bid"), "{entity}");
        assert_eq!(route(&r, "bid").channel, Some(Channel::Gem));
        assert!(route(&r, "bid").rules.iter().any(|f| f.rule == "ROUTE-19"));
        assert!(!rules(&r).contains(&"ROUTE-01"), "the suggested route is on GeM");
        let committee = route(&r, "purchase_committee");
        assert!(committee.exception && committee.guidance_only, "{entity}");
        assert!(committee.rules.iter().any(|f| f.severity == "suggestion" && f.rule == "ROUTE-15"));
        assert!(committee.rules.iter().any(|f| f.rule == "ROUTE-01" && f.severity == "high"), "{entity}: the exception shows its approval rule");

        let chosen = Intake { route: Some("purchase_committee".into()), ..i.clone() };
        assert!(run(&chosen).findings.iter().any(|f| f.rule == "ROUTE-01" && f.severity == "high"));
        let approved = Intake { approvals: vec![Topic::Route], ..chosen };
        assert!(!rules(&run(&approved)).contains(&"ROUTE-01"));
    }
}

#[test]
fn c11_a_society_without_an_adopting_order_gets_suggestions() {
    let i = Intake { entity_type: Some("society".into()), ..need("central", OnGem::No, 0.02) };
    let r = run(&i);
    assert_eq!(r.suggested.as_deref(), Some("purchase_committee"));
    assert!(route(&r, "purchase_committee").guidance_only);
    assert!(r.notes.iter().any(|n| n.starts_with("Advisory \u{2013} no specific rule")), "{:?}", r.notes);
    assert!(r.notes.iter().any(|n| n.contains("not known whether")), "GFR makes GeM mandatory only for a buyer it binds");
    let order = Adoption { document: "Rules of the society".into(), date: "2025-01-01".into(), para: None, page: None, channel: None };
    let r = run(&Intake { gfr_adoption: Some(order), ..i });
    assert!(!route(&r, "purchase_committee").guidance_only);
}

#[test]
fn c12_yearly_demand_of_a_higher_route_warns_about_splitting() {
    let split = |set: &str, gem, value, yearly| {
        let r = run(&Intake { yearly_value_cr: yearly, ..need(set, gem, value) });
        r.findings.iter().filter(|f| ["ROUTE-11", "ROUTE-12", "ROUTE-13"].contains(&f.rule.as_str())).map(|f| f.severity.clone()).collect::<Vec<_>>()
    };
    assert_eq!(split("central", OnGem::Yes, 0.02, Some(0.3)), ["high", "high"]);
    assert_eq!(split("central", OnGem::No, 0.02, Some(0.3)), ["high"]);
    assert!(split("central", OnGem::Yes, 0.02, Some(0.05)).is_empty(), "the same route");
    assert!(split("central", OnGem::Yes, 0.02, None).is_empty());
    let less = Intake { yearly_value_cr: Some(0.01), ..need("central", OnGem::Yes, 0.02) };
    assert!(intake(&data(), &less).unwrap_err().contains("yearly"));
}

#[test]
fn c13_one_make_shows_the_conditions_and_is_never_suggested() {
    for gem in [OnGem::Yes, OnGem::No] {
        let r = run(&Intake { one_make: Some(true), ..need("central", gem, 0.02) });
        let single = route(&r, "single_source");
        assert_eq!(single.status, RouteStatus::Conditional);
        assert_eq!(single.conditions.len(), 3);
        assert_ne!(r.suggested.as_deref(), Some("single_source"));
        for asked in [None, Some(false)] {
            let r = run(&Intake { one_make: asked, ..need("central", gem, 0.02) });
            assert!(r.routes.iter().all(|o| o.id != "single_source"));
        }
    }
    // L1 compares several makes, so it does not fit.
    let r = run(&Intake { one_make: Some(true), ..need("central", OnGem::Yes, 0.02) });
    assert_eq!(route(&r, "l1").status, RouteStatus::NotAllowed);
    assert!(route(&r, "l1").reasons[0].contains("at least 3"));
    assert_eq!(r.suggested.as_deref(), Some("bid"));
}

#[test]
fn c14_a_changed_limit_changes_the_route() {
    let d = load_with("limit", "terms.json", |t| {
        for id in ["ROUTE-02", "ROUTE-20"] {
            row(t, id)["up_to_cr"] = json!(0.03);
        }
        for id in ["ROUTE-04", "ROUTE-22"] {
            row(t, id)["above_cr"] = json!(0.03);
        }
    })
    .unwrap();
    assert_eq!(intake(&d, &need("central", OnGem::Yes, 0.02)).unwrap().suggested.as_deref(), Some("direct"));
}

/// The terms of the portal stand above the central rules, so a looser central limit opens nothing.
#[test]
fn a_looser_central_limit_does_not_open_a_route_on_gem() {
    let d = load_with("central-loose", "terms.json", |t| row(t, "ROUTE-02")["up_to_cr"] = json!(0.03)).unwrap();
    let r = intake(&d, &need("central", OnGem::Yes, 0.02)).unwrap();
    assert_eq!(route(&r, "direct").status, RouteStatus::NotAllowed);
    assert_eq!(r.suggested.as_deref(), Some("l1"));
    // Below the higher limit nothing changes, and the rule for automobiles is not read as the general one.
    for value in [0.002, limit("ROUTE-20", "up_to_cr")] {
        let small = intake(&d, &need("central", OnGem::Yes, value)).unwrap();
        assert_eq!(small.suggested.as_deref(), Some("direct"), "{value}: {:?}", route(&small, "direct").reasons);
    }
    assert!(r.conflicts.iter().any(|c| c.row == "ROUTE-02" && c.against == "ROUTE-20" && !c.undecided), "{:?}", r.conflicts);
}

#[test]
fn a_later_central_limit_replaces_the_earlier_central_one() {
    let d = load_with("later-central", "terms.json", |t| {
        let mut r = row(t, "ROUTE-02").clone();
        r["id"] = json!("ROUTE-92");
        r["up_to_cr"] = json!(0.003);
        r["effective_from"] = json!("2026-06-01");
        t["rows"].as_array_mut().unwrap().push(r);
    })
    .unwrap();
    for (date, open) in [("2026-05-31", true), ("2026-06-01", false)] {
        let r = intake(&d, &Intake { date: Some(date.into()), ..need("central", OnGem::Yes, 0.004) }).unwrap();
        assert_eq!(allowed(&r).contains(&"direct"), open, "{date}");
    }
}

/// The terms of the portal compare different makes, so L1 does not fit a need for one make.
#[test]
fn one_make_closes_l1_on_gem_for_a_state_buyer_too() {
    let r = run(&Intake { one_make: Some(true), ..need("up", OnGem::Yes, 0.02) });
    assert_eq!(route(&r, "l1").status, RouteStatus::NotAllowed);
}

#[test]
fn c15_a_limit_counts_from_its_date() {
    let on = |date: &str| run(&Intake { date: Some(date.into()), ..need("central", OnGem::Yes, 0.02) });
    assert_eq!(on("2024-07-10").suggested.as_deref(), Some("l1"));
    let before = on("2024-07-09");
    assert_eq!(before.suggested, None);
    assert_eq!(route(&before, "l1").status, RouteStatus::NoRule);
}

#[test]
fn c16_c17_types_come_with_reasons() {
    let types = |i: &Intake| run(i).types.iter().map(|t| t.id.clone()).collect::<Vec<_>>();
    let goods = need("central", OnGem::Yes, 1.0);
    assert_eq!(types(&goods), ["goods"]);
    let both = Intake { parts: Some(vec!["installation".into(), "upkeep".into()]), ..goods.clone() };
    assert_eq!(types(&both), ["goods", "turnkey"]);
    assert!(run(&both).types.iter().all(|t| !t.reason.is_empty() && !t.method.is_empty()));
    assert_eq!(types(&Intake { frequency: Some("repeated".into()), ..goods.clone() }), ["goods", "rate_contract"]);
    let advice = Intake { kind: Some("consultancy".into()), ..goods };
    assert_eq!(types(&advice), ["consultancy"]);
    assert!(run(&advice).types[0].method.contains("QCBS"));
}

#[test]
fn c18_works_are_not_covered() {
    let r = run(&Intake { kind: Some("works".into()), ..need("central", OnGem::Yes, 1.0) });
    assert!(r.not_covered.unwrap().contains("Works contracts are not covered"));
    assert!(r.routes.is_empty() && r.types.is_empty() && r.next.is_none());
}

#[test]
fn c19_documents_start_with_the_sanction() {
    let docs = |s| run(&Intake { sanctioned: s, ..need("central", OnGem::Yes, 1.0) }).documents;
    let ids = |s| docs(s).iter().map(|d| d.id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(Some(false)), ["concept_note", "proposal", "boq", "specification", "bid_document"]);
    assert_eq!(ids(Some(true)), ["boq", "specification", "bid_document"]);
    assert_eq!(ids(None).len(), 5);
    assert!(docs(None)[0].note.as_ref().unwrap().contains("not sanctioned"));
}

#[test]
fn c20_a_small_purchase_has_fewer_questions_and_tier_t0() {
    let small = run(&need("central", OnGem::Yes, 0.004));
    let large = run(&need("central", OnGem::Yes, 20.0));
    assert!(open(&small).len() < open(&large).len(), "{:?} {:?}", open(&small), open(&large));
    assert_eq!(small.tier.as_deref(), Some("T0"));
    assert_eq!(large.tier.as_deref(), Some("T5"));
    assert!(small.project.unwrap().small_purchase);
    // The tier follows the route the user takes.
    let r = run(&Intake { route: Some("bid".into()), ..need("central", OnGem::Yes, 0.004) });
    assert_eq!(r.tier.as_deref(), Some("T1"));
}

#[test]
fn c21_hindi_is_accepted_and_flagged() {
    let r = run(&Intake { what: Some("विद्यालय के लिए मेज".into()), ..need("central", OnGem::Yes, 0.02) });
    assert_eq!(r.suggested.as_deref(), Some("l1"));
    assert!(r.findings.iter().any(|f| f.detail.contains("What do you need?")));
}

#[test]
fn c22_old_project_files_still_work() {
    let p: Project = serde_json::from_str(r#"{"value_cr": 0.02, "quantity": 5}"#).unwrap();
    assert_eq!(tier(&data(), &p).id, "T1");
    let p: Project = serde_json::from_str(r#"{"value_cr": 0.02, "quantity": 5, "small_purchase": true}"#).unwrap();
    assert_eq!(tier(&data(), &p).id, "T0");
}

#[test]
fn c23_a_bid_is_the_more_competitive_option_in_the_l1_band() {
    let r = run(&Intake { quantity: Some(5000.0), ..need("central", OnGem::Yes, 0.09) });
    assert_eq!(r.suggested.as_deref(), Some("l1"));
    assert!(route(&r, "bid").more_competitive.as_ref().unwrap().contains("More sellers"));
    assert!(route(&r, "l1").more_competitive.is_none());
    assert!(route(&run(&need("central", OnGem::Yes, 1.0)), "bid").more_competitive.is_none(), "it is the only route");
}

#[test]
fn c24_services_outside_gem_have_no_rule_yet() {
    for kind in ["service", "consultancy", "software", "mix"] {
        let r = run(&Intake { kind: Some(kind.into()), ..need("central", OnGem::No, 0.02) });
        assert!(r.suggested.is_none(), "{kind}");
        assert!(r.routes.iter().all(|o| o.status == RouteStatus::NoRule), "{kind}");
        assert!(r.notes.iter().any(|n| n.starts_with("Advisory \u{2013} no specific rule")), "{kind}");
    }
}

#[test]
fn c26_gem_mandatory_is_never_assumed() {
    let set = |t: &mut Value| t["rule_sets"].as_array_mut().unwrap().iter_mut().find(|s| s["id"] == "up").unwrap().as_object_mut().unwrap().remove("gem_mandatory");
    let d = load_with("mandatory", "terms.json", |t| {
        set(t);
    })
    .unwrap();
    let r = intake(&d, &need("up", OnGem::No, 0.02)).unwrap();
    assert!(r.notes.iter().any(|n| n.contains("not known whether")), "{:?}", r.notes);
    assert!(r.routes.iter().all(|o| !o.exception));
    let known = run(&need("up", OnGem::No, 0.02));
    assert!(!known.notes.iter().any(|n| n.contains("not known whether")));
    assert!(known.notes.iter().any(|n| n.contains("must buy through GeM")));
}

// ---------- local bodies (owner's decision, 23.12.2026) ----------

#[test]
fn l1_a_up_local_body_on_gem_follows_the_up_order() {
    let plain = Intake { entity_type: Some("local_body".into()), ..need("up", OnGem::Yes, 0.02) };
    let covered = Intake { under_state_department: Some(true), state_department: Some("Department of Lanterns".into()), ..plain.clone() };
    for i in [&plain, &covered] {
        let r = run(i);
        assert_eq!(r.suggested.as_deref(), Some("l1"));
        assert!(route(&r, "l1").rules.iter().any(|f| f.rule == "ROUTE-08" && f.level == Some(4) && f.label.is_none()));
    }
    // Under a State department it also follows what the order adopts.
    let gfr = |i: &Intake| route(&run(i), "l1").rules.iter().find(|f| f.rule == "ROUTE-04").unwrap().severity.clone();
    assert_eq!(gfr(&plain), "suggestion");
    assert_ne!(gfr(&covered), "suggestion");
    let d = data();
    let source = d.terms.rule_set("up").unwrap().under_department("local_body").unwrap();
    assert!(source.document.starts_with("Owner's decision, 23.12.2026"));
}

#[test]
fn l2_a_up_local_body_outside_gem_gets_the_approval_warning() {
    let i = Intake { entity_type: Some("local_body".into()), route: Some("purchase_committee".into()), ..need("up", OnGem::No, 0.02) };
    assert!(run(&i).findings.iter().any(|f| f.rule == "ROUTE-01" && f.severity == "high"));
}

// ---------- beyond the task's table ----------

#[test]
fn a_chosen_route_the_rules_do_not_allow_is_flagged_not_refused() {
    let r = run(&Intake { route: Some("direct".into()), ..need("central", OnGem::Yes, 0.02) });
    assert!(r.findings.iter().any(|f| f.rule == "ROUTE-CHOICE" && f.severity == "high"));
    let r = run(&Intake { route: Some("limited_tender".into()), entity_type: Some("society".into()), ..need("central", OnGem::No, 1.0) });
    assert!(r.findings.iter().any(|f| f.rule == "ROUTE-CHOICE" && f.severity == "suggestion"), "only guidance is against it");
    for bad in ["teleport", "purchase_committee"] {
        assert!(intake(&data(), &Intake { route: Some(bad.into()), ..need("central", OnGem::Yes, 0.02) }).is_err(), "{bad}");
    }
}

#[test]
fn a_lower_level_may_tighten_a_limit_and_never_loosen_it() {
    for (cr, value, status, clash) in [(0.05, 0.08, RouteStatus::NotAllowed, 0), (0.2, 0.15, RouteStatus::NotAllowed, 1)] {
        // The central L1 limit is tightened or loosened by a lower level.
        let d = load_with(&format!("lower-{cr}"), "terms.json", |t| {
            let mut r = row(t, "ROUTE-04").clone();
            r["id"] = json!("ROUTE-90");
            r["level"] = json!(3);
            r["up_to_cr"] = json!(cr);
            t["rows"].as_array_mut().unwrap().push(r);
        })
        .unwrap();
        let r = intake(&d, &need("central", OnGem::Yes, value)).unwrap();
        assert_eq!(route(&r, "l1").status, status, "{cr}");
        assert_eq!(r.conflicts.len(), clash, "{cr}");
    }
}

#[test]
fn a_later_limit_of_the_same_level_replaces_the_earlier_one() {
    let d = load_with("later", "terms.json", |t| {
        let mut r = row(t, "ROUTE-20").clone();
        r["id"] = json!("ROUTE-91");
        r["up_to_cr"] = json!(0.03);
        r["effective_from"] = json!("2026-06-01");
        t["rows"].as_array_mut().unwrap().push(r);
        // The central limit may be wider only if the higher one is.
        row(t, "ROUTE-02")["up_to_cr"] = json!(0.03);
    })
    .unwrap();
    for (date, expected) in [("2026-05-31", false), ("2026-06-01", true)] {
        let r = intake(&d, &Intake { date: Some(date.into()), ..need("central", OnGem::Yes, 0.02) }).unwrap();
        assert_eq!(allowed(&r).contains(&"direct"), expected, "{date}");
    }
}

#[test]
fn wrong_answers_are_refused() {
    let base = need("central", OnGem::Yes, 0.02);
    for bad in [
        Intake { kind: Some("magic".into()), ..base.clone() },
        Intake { frequency: Some("magic".into()), ..base.clone() },
        Intake { item_class: Some("magic".into()), ..base.clone() },
        Intake { parts: Some(vec!["magic".into()]), ..base.clone() },
        Intake { rule_set: Some("magic".into()), ..base.clone() },
        Intake { date: Some("23.12.2026".into()), ..base.clone() },
        Intake { value_cr: Some(-1.0), ..base.clone() },
        Intake { value_cr: Some(0.0), ..base.clone() },
        Intake { quantity: Some(f64::NAN), ..base.clone() },
    ] {
        assert!(intake(&data(), &bad).is_err(), "{bad:?}");
    }
}

#[test]
fn bad_intake_data_is_refused() {
    type Edit = fn(&mut Value);
    let intake_edits: [(&str, Edit); 4] = [
        ("question", |v| v["questions"][0]["id"] = json!("shoe_size")),
        ("type", |v| v["type_rules"][0]["type"] = json!("magic")),
        ("kind", |v| v["type_rules"][0]["kinds"] = json!(["magic"])),
        ("route", |v| v["routes"][0]["id"] = json!("magic")),
    ];
    for (name, edit) in intake_edits {
        assert!(load_with(&format!("bad-{name}"), "intake.json", edit).unwrap_err().contains("intake.json"), "{name}");
    }
    let flipped = load_with("flipped", "terms.json", |t| row(t, "ROUTE-04")["above_cr"] = json!(9.0));
    assert!(flipped.unwrap_err().contains("ROUTE-04"));
}

#[test]
fn rows_are_not_cited_until_verified() {
    let r = run(&need("up", OnGem::Yes, 0.02));
    for f in r.routes.iter().flat_map(|o| &o.rules).chain(&r.findings) {
        assert!(f.reference.is_none(), "{}", f.rule);
    }
}

#[test]
fn the_command_shows_routes_and_takes_a_profile() {
    let dir = std::env::temp_dir().join(format!("nivid-intake-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (file, profile) = (dir.join("need.json"), dir.join("profile.json"));
    std::fs::write(&file, format!(r#"{{"kind": "goods", "date": "{TODAY}", "quantity": 4, "value_cr": 0.02, "on_gem": "yes"}}"#)).unwrap();
    std::fs::write(&profile, r#"{"name": "Office of Wombats", "rule_set": "up", "entity_type": "department"}"#).unwrap();
    let call = |more: &[&std::ffi::OsStr]| {
        let out = Command::new(env!("CARGO_BIN_EXE_nivid-engine")).arg("--data").arg(data_dir()).arg("intake").arg(&file).args(more).output().unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap())
    };
    let (ok, text) = call(&[]);
    assert!(ok && text.contains("[missing]") && text.contains("Whose purchase rules apply?"), "{text}");
    let (ok, text) = call(&["--profile".as_ref(), profile.as_ref()]);
    for want in ["L1 purchase on GeM", "suggested", "ROUTE-08", "not verified", "T0", "Specification"] {
        assert!(ok && text.contains(want), "'{want}' is missing from:\n{text}");
    }
    let (ok, text) = call(&["--json".as_ref(), "--profile".as_ref(), profile.as_ref()]);
    let v: Value = serde_json::from_str(&text).unwrap();
    assert!(ok && v["suggested"] == "l1");
    std::fs::remove_dir_all(&dir).unwrap();
}

// ---------- found by the independent review ----------

fn splitting(i: &Intake) -> Vec<String> {
    let r = run(i);
    r.findings.iter().filter(|f| ["ROUTE-11", "ROUTE-12", "ROUTE-13", "NO-RULE"].contains(&f.rule.as_str())).map(|f| f.rule.clone()).collect()
}

#[test]
fn no_splitting_warning_when_the_year_changes_nothing() {
    let base = need("central", OnGem::Yes, 0.02);
    for (chosen, year) in [("direct", 0.02), ("direct", 0.03), ("l1", 0.02), ("bid", 5.0)] {
        let i = Intake { route: Some(chosen.into()), yearly_value_cr: Some(year), ..base.clone() };
        assert!(splitting(&i).is_empty(), "{chosen} {year}");
    }
    let one = Intake { route: Some("l1".into()), one_make: Some(true), yearly_value_cr: Some(0.02), ..base };
    assert!(splitting(&one).is_empty());
}

#[test]
fn push_button_for_part_of_a_larger_demand_warns() {
    let i = |year| Intake { route: Some("push_button".into()), yearly_value_cr: Some(year), ..need("central", OnGem::Yes, 0.04) };
    assert_eq!(splitting(&i(0.09)), ["ROUTE-12", "ROUTE-11"]);
    assert!(splitting(&i(0.05)).is_empty());
    let asked = run(&Intake { yearly_value_cr: None, ..i(0.09) });
    assert!(open(&asked).contains(&"yearly_value_cr"));
}

#[test]
fn splitting_looks_only_at_the_side_the_purchase_is_on() {
    // On GeM a bid takes any value, so only the chosen route outside GeM is compared.
    let i = Intake { route: Some("purchase_committee".into()), yearly_value_cr: Some(0.3), ..need("up", OnGem::No, 0.02) };
    let f = run(&i).findings.into_iter().find(|f| f.rule == "ROUTE-13").unwrap();
    assert!(f.severity == "suggestion" && f.detail.contains("Limited tender"), "{}", f.detail);
}

#[test]
fn guidance_against_a_route_is_not_worded_as_a_ban() {
    let i = Intake { route: Some("limited_tender".into()), entity_type: Some("society".into()), ..need("central", OnGem::No, 0.8) };
    let r = run(&i);
    assert_eq!(route(&r, "limited_tender").status, RouteStatus::AgainstGuidance);
    let f = r.findings.iter().find(|f| f.rule == "ROUTE-CHOICE").unwrap();
    assert!(!f.message.contains("not allow"), "{}", f.message);
    assert!(f.label.as_ref().unwrap().contains("Not a binding rule") && f.source.is_some());
}

#[test]
fn an_unknown_kind_of_buyer_is_asked_for_and_never_assumed_silently() {
    let r = run(&Intake { entity_type: None, ..need("central", OnGem::Yes, 0.02) });
    assert!(open(&r).contains(&"entity_type"));
    assert!(r.notes.iter().any(|n| n.starts_with("No entity type is given")), "{:?}", r.notes);
    let q = r.open.iter().find(|q| q.id == "entity_type").unwrap();
    assert_eq!(q.choices.len(), data().terms.entity_types.len());
    assert!(!run(&need("central", OnGem::Yes, 0.02)).notes.iter().any(|n| n.starts_with("No entity type")));
}

#[test]
fn a_misspelt_or_forgotten_limit_is_refused() {
    type Edit = fn(&mut Value);
    let edits: [(&str, Edit); 3] = [
        ("upper", |r| r["upto_cr"] = r.as_object_mut().unwrap().remove("up_to_cr").unwrap()),
        ("lower", |r| r["abov_cr"] = r.as_object_mut().unwrap().remove("above_cr").unwrap()),
        ("gone", |r| drop(r.as_object_mut().unwrap().remove("up_to_cr"))),
    ];
    for (name, edit) in edits {
        assert!(load_with(&format!("misspelt-{name}"), "terms.json", |t| edit(row(t, "ROUTE-04"))).unwrap_err().contains("ROUTE-04"), "{name}");
    }
}

#[test]
fn values_a_little_over_a_limit_are_shown_in_full() {
    let r = run(&need("central", OnGem::Yes, 0.00500002));
    assert!(route(&r, "direct").reasons[0].contains("Rs. 50,000.20 is above"), "{:?}", route(&r, "direct").reasons);
}

#[test]
fn routes_left_out_are_explained() {
    assert!(run(&need("central", OnGem::Yes, 0.02)).notes.iter().any(|n| n.contains("Routes outside GeM are not shown")));
    assert!(run(&need("up", OnGem::No, 0.02)).notes.iter().any(|n| n.contains("need an item that is listed")));
}

#[test]
fn the_sanction_is_asked_for_wherever_the_documents_depend_on_it() {
    let r = run(&Intake { one_make: Some(true), route: Some("single_source".into()), ..need("central", OnGem::No, 0.02) });
    assert!(open(&r).contains(&"sanctioned"));
}

#[test]
fn a_recorded_approval_clears_the_route_and_an_exception_is_never_praised() {
    let i = need("up", OnGem::No, 0.02);
    let has = |r: &IntakeResult| r.routes.iter().any(|o| o.rules.iter().any(|f| f.rule == "ROUTE-01"));
    assert!(has(&run(&i)));
    assert!(!has(&run(&Intake { approvals: vec![Topic::Route], ..i.clone() })));
    assert!(run(&i).routes.iter().filter(|o| o.exception).all(|o| o.more_competitive.is_none()));
}

#[test]
fn small_routes_give_tier_t0_when_suggested_or_chosen() {
    for (gem, value, id) in [(OnGem::No, 0.004, "no_quotation"), (OnGem::No, 0.02, "purchase_committee"), (OnGem::Yes, 0.02, "l1")] {
        let i = need("central", gem, value);
        for chosen in [None, Some(id.to_string())] {
            let r = run(&Intake { route: chosen, ..i.clone() });
            assert_eq!(r.tier.as_deref(), Some("T0"), "{id}");
            assert!(r.project.unwrap().small_purchase);
        }
    }
}

#[test]
fn gem_is_mandatory_for_up_from_the_date_of_its_order() {
    let note = |date: &str| run(&Intake { date: Some(date.into()), ..need("up", OnGem::Yes, 0.02) }).notes.join(" ");
    assert!(note("2024-11-25").contains("not known whether"));
    assert!(note("2024-11-26").contains("must buy through GeM"));
}

#[test]
fn the_profile_fills_in_the_buyer() {
    let order = Adoption { document: "Rules of the society".into(), date: "2025-01-01".into(), para: None, page: None, channel: None };
    let p = Profile {
        name: "Society of Wombats".into(),
        rule_set: "up".into(),
        entity_type: Some("society".into()),
        gfr_adoption: Some(order.clone()),
        under_state_department: Some(true),
        state_department: Some("Department of Lanterns".into()),
        ..Profile::default()
    };
    let blank = Intake { rule_set: None, entity_type: None, ..need("up", OnGem::Yes, 0.02) };
    let i = p.apply_to_intake(&data(), &blank).unwrap();
    assert_eq!((i.rule_set.as_deref(), i.entity_type.as_deref()), (Some("up"), Some("society")));
    assert_eq!((i.gfr_adoption.as_ref(), i.under_state_department), (Some(&order), Some(true)));
    assert_eq!(i.state_department.as_deref(), Some("Department of Lanterns"));
    let other = Intake { rule_set: Some("central".into()), ..blank };
    assert!(p.apply_to_intake(&data(), &other).unwrap_err().contains("different rule set"));
}

#[test]
fn a_limit_for_one_item_class_counts_when_the_general_one_is_not_applied() {
    let d = load_with("class-cap", "terms.json", |t| {
        row(t, "ROUTE-02")["up_to_cr"] = json!(0.03);
        let r = row(t, "ROUTE-03").as_object_mut().unwrap();
        r.remove("no_upper_limit");
        r.insert("up_to_cr".into(), json!(0.1));
    })
    .unwrap();
    let of = |class: &str, value| {
        let r = intake(&d, &Intake { item_class: Some(class.into()), ..need("central", OnGem::Yes, value) }).unwrap();
        route(&r, "direct").clone()
    };
    assert_eq!(of("automobile", 0.1).status, RouteStatus::Allowed);
    let above = of("automobile", 1.0);
    assert_eq!(above.status, RouteStatus::NotAllowed);
    assert!(above.reasons.iter().any(|x| x.contains("Rs. 10,00,000")), "{:?}", above.reasons);
    assert_eq!(of("other", 0.002).status, RouteStatus::Allowed);
}

#[test]
fn the_intake_asks_for_what_the_pbg_period_needs() {
    let large = need("central", OnGem::Yes, 5.0);
    let ids = |a: &Intake| open(&run(a)).iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let has = |a: &Intake, id: &str| ids(a).iter().any(|x| x == id);
    assert!(has(&large, "delivery_days") && !has(&large, "om_after_warranty"));
    let upkeep = Intake { parts: Some(vec!["upkeep".into()]), ..large.clone() };
    assert!(has(&upkeep, "om_after_warranty"));
    assert!(!has(&Intake { parts: Some(vec!["training".into()]), ..large.clone() }, "om_after_warranty"));
    assert!(!has(&need("central", OnGem::Yes, 0.02), "delivery_days"), "a small purchase has no PBG question");
    let done = Intake { delivery_days: Some(183), om_after_warranty: Some(true), ..upkeep };
    assert!(!has(&done, "delivery_days") && !has(&done, "om_after_warranty"));
    let p = run(&done).project.unwrap();
    assert_eq!((p.delivery_days, p.om_after_warranty), (Some(183), Some(true)));
    // The user takes upkeep away again. Its old answer no longer counts.
    let less = Intake { parts: Some(Vec::new()), ..done };
    assert_eq!(run(&less).project.unwrap().om_after_warranty, None);
    assert!(intake(&data(), &Intake { delivery_days: Some(0), ..large }).is_err());
}
