//! EMD, PBG, payment and RA rules (TASK-003). The rules are dated rows in `data/terms.json`.

use nivid_engine::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn data() -> Data {
    Data::load(&data_dir()).expect("seed data loads")
}

/// The seed data with `terms.json` changed by `edit`.
fn load_with(name: &str, edit: impl Fn(&mut Value)) -> Result<Data, String> {
    let dir = std::env::temp_dir().join(format!("nivid-terms-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for file in std::fs::read_dir(data_dir()).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()) {
        std::fs::copy(&file, dir.join(file.file_name().unwrap())).unwrap();
    }
    let path = dir.join("terms.json");
    let mut terms: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    edit(&mut terms);
    std::fs::write(&path, terms.to_string()).unwrap();
    let loaded = Data::load(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
    loaded
}

// ---------- the rule table ----------

#[test]
fn every_row_has_a_source_and_waits_for_the_owner() {
    let d = data();
    assert!(d.terms.rows.len() > 15);
    for r in &d.terms.rows {
        assert!(!r.source.document.is_empty() && !r.source.para.is_empty() && r.source.page > 0, "{}", r.id);
        assert!(!r.verified, "{}: only the owner marks a row verified", r.id);
    }
}

#[test]
fn a_row_without_a_date_source_or_page_is_refused() {
    for (name, edit) in [
        ("no-date", (|r: &mut Value| drop(r.as_object_mut().unwrap().remove("effective_from"))) as fn(&mut Value)),
        ("bad-date", |r| r["effective_from"] = json!("2026-02-30")),
        ("wrong-order", |r| r["effective_to"] = json!("2001-01-01")),
        ("no-source", |r| drop(r.as_object_mut().unwrap().remove("source"))),
        ("no-para", |r| r["source"]["para"] = json!("")),
        ("no-page", |r| r["source"]["page"] = json!(0)),
        ("bad-kind", |r| r["kind"] = json!("no_such_kind")),
        ("bad-rule-set", |r| r["rule_sets"] = json!(["nowhere"])),
    ] {
        assert!(load_with(name, |t| edit(&mut t["rows"][0])).is_err(), "{name} was accepted");
    }
    let twice = load_with("twice", |t| {
        let copy = t["rows"][0].clone();
        t["rows"].as_array_mut().unwrap().push(copy);
    });
    assert!(twice.is_err(), "the same id twice was accepted");
    let range = load_with("range", |t| {
        let rows = t["rows"].as_array_mut().unwrap();
        let row = rows.iter_mut().find(|r| r["kind"] == "range" && r["min_pct"].is_number()).unwrap();
        row["min_pct"] = json!(50);
    });
    assert!(range.is_err(), "a range from 50% down was accepted");
}

/// GTC rows must all come from one version, so an update cannot be half done.
#[test]
fn gtc_rows_use_one_version() {
    let d = data();
    let versions: std::collections::BTreeSet<_> =
        d.terms.rows.iter().filter(|r| r.source.document.contains("GTC")).map(|r| (&r.source.document, &r.source.date)).collect();
    assert_eq!(versions.len(), 1, "{versions:?}");
    // A clause that names the order behind it counts from that order. Every other one counts from the version.
    for r in d.terms.rows.iter().filter(|r| r.source.document.contains("GTC") && r.effective_from != r.source.date) {
        assert_eq!((r.id.as_str(), r.effective_from.as_str()), ("ROUTE-10", "2022-09-06"));
    }
}

#[test]
fn a_row_counts_only_within_its_dates() {
    let d = data();
    let row = d.terms.rows.iter().find(|r| r.effective_to.is_some()).expect("an expired order is in the table");
    let (from, to) = (row.effective_from.as_str(), row.effective_to.as_deref().unwrap());
    assert!(row.in_force(from) && row.in_force(to));
    assert!(!row.in_force("2001-01-01") && !row.in_force("2026-12-23"));
}

// ---------- EMD and PBG figures ----------

const TODAY: &str = "2026-12-23";

fn choices(rule_set: &str, channel: Channel) -> Choices {
    // A State buyer on GeM is asked about the policy on local content; these tests are about other rules.
    let follows = (rule_set != "central").then_some(false);
    Choices { local_content: Some(LocalContent { follows, ..Default::default() }), ..Choices::new(rule_set, channel, Method::Bid, TODAY) }
}

fn project(value_cr: f64, c: Choices) -> Project {
    Project { value_cr, quantity: 10.0, terms: Some(c), ..Default::default() }
}

fn security(d: &Data, p: &Project, topic: Topic) -> Security {
    securities(d, p).unwrap().into_iter().find(|s| s.topic == topic).unwrap()
}

#[test]
fn emd_and_pbg_are_the_chosen_share_of_the_value() {
    let d = data();
    let p = project(32.0, Choices { emd_pct: Some(2.0), pbg_pct: Some(3.0), ..choices("central", Channel::Gem) });
    let emd = security(&d, &p, Topic::Emd);
    assert!((emd.amount_cr.unwrap() - 0.64).abs() < 1e-9, "Rs. 64 lakh");
    assert!((security(&d, &p, Topic::Pbg).amount_cr.unwrap() - 0.96).abs() < 1e-9);
}

#[test]
fn there_is_no_default_percentage() {
    let d = data();
    let p = project(1.0, choices("central", Channel::Gem));
    for topic in [Topic::Emd, Topic::Pbg] {
        let s = security(&d, &p, topic);
        assert_eq!((s.pct, s.amount_cr, s.status), (None, None, Status::ToBeSet));
    }
}

#[test]
fn the_range_shown_fits_the_route_and_the_buyer() {
    let d = data();
    let range = |set: &str, ch, topic| {
        let s = security(&d, &project(1.0, choices(set, ch)), topic);
        (s.min_pct, s.max_pct, s.recommended_pct)
    };
    assert_eq!(range("central", Channel::Gem, Topic::Emd), (Some(0.5), Some(5.0), Some(1.0)));
    assert_eq!(range("central", Channel::OutsideGem, Topic::Emd), (Some(2.0), Some(5.0), None));
    // The stricter of the rows that apply.
    assert_eq!(range("central", Channel::Gem, Topic::Pbg), (Some(3.0), Some(5.0), None));
    assert_eq!(range("up", Channel::Gem, Topic::Pbg), (Some(3.0), Some(5.0), None));
}

#[test]
fn small_purchases_have_no_emd_or_pbg() {
    let d = data();
    let status = |value, c: Choices, topic| security(&d, &project(value, c), topic).status;
    assert_eq!(status(0.04, choices("central", Channel::Gem), Topic::Emd), Status::NotDue);
    assert_eq!(status(0.06, choices("central", Channel::Gem), Topic::Emd), Status::ToBeSet);
    // In UP, PBG applies only above the value; EMD applies from it.
    assert_eq!(status(0.05, choices("up", Channel::Gem), Topic::Pbg), Status::NotDue);
    let l1 = Choices { method: Method::L1, ..choices("central", Channel::Gem) };
    assert_eq!(status(0.08, l1, Topic::Pbg), Status::NotDue);
    // Added in GTC 1.29.
    let push_button = Choices { method: Method::PushButton, ..choices("central", Channel::Gem) };
    assert_eq!(status(0.08, push_button, Topic::Pbg), Status::NotDue);
}

#[test]
fn where_the_table_has_no_rule_the_engine_says_so() {
    let d = data();
    let s = security(&d, &project(1.0, choices("up", Channel::OutsideGem)), Topic::Emd);
    assert_eq!((s.status, s.min_pct, s.max_pct), (Status::NoRule, None, None));
    // A date before any row starts.
    let old = Choices { bid_date: "2010-01-01".into(), ..choices("central", Channel::Gem) };
    assert_eq!(security(&d, &project(1.0, old), Topic::Pbg).status, Status::NoRule);
}

#[test]
fn validity_adds_to_the_bid_validity() {
    let d = data();
    let p = project(1.0, Choices { bid_validity_days: Some(90), ..choices("central", Channel::Gem) });
    assert_eq!(security(&d, &p, Topic::Emd).validity, ["45 days beyond the bid validity (135 days from the bid end date)"]);
    let pbg = security(&d, &p, Topic::Pbg).validity;
    assert_eq!(pbg, ["2 months beyond all obligations, including warranty", "60 days beyond all obligations, including warranty"]);
}

#[test]
fn notes_in_the_table_reach_the_user() {
    let d = data();
    let p = project(1.0, choices("up", Channel::Gem));
    assert!(security(&d, &p, Topic::Emd).notes.iter().any(|n| n.contains("exempt sellers")));
    assert!(security(&d, &p, Topic::Pbg).notes.iter().any(|n| n.contains("15 days of award")));
}

#[test]
fn unverified_rows_are_marked_and_give_no_citation() {
    let p = project(1.0, choices("central", Channel::Gem));
    let emd = security(&data(), &p, Topic::Emd);
    assert!(!emd.verified && emd.references.is_empty());
    let owner_checked = load_with("verified", |t| {
        for r in t["rows"].as_array_mut().unwrap() {
            r["verified"] = json!(true);
        }
    })
    .unwrap();
    let emd = security(&owner_checked, &p, Topic::Emd);
    assert!(emd.verified);
    assert!(emd.references.iter().any(|r| r.contains("version 1.29") && r.contains("para 4(xiii)(m), page 20") && r.contains("2026-03-25")), "{:?}", emd.references);
}

#[test]
fn unknown_buyers_and_dates_are_refused() {
    let d = data();
    let unknown = securities(&d, &project(1.0, choices("atlantis", Channel::Gem))).unwrap_err();
    assert!(unknown.contains("atlantis") && unknown.contains("central"), "{unknown}");
    let bad = Choices { bid_date: "23-12-2026".into(), ..choices("central", Channel::Gem) };
    assert!(securities(&d, &project(1.0, bad)).is_err());
    let negative = Choices { emd_pct: Some(-1.0), ..choices("central", Channel::Gem) };
    assert!(securities(&d, &project(1.0, negative)).is_err());
    assert!(serde_json::from_value::<Choices>(json!({"rule_set": "up", "channel": "gem", "method": "bid", "bid_date": TODAY, "emd_pc": 2})).is_err());
}

// ---------- checks ----------

fn found(d: &Data, value_cr: f64, c: Choices) -> Vec<String> {
    check_terms(d, &project(value_cr, c)).unwrap().into_iter().map(|f| f.rule).collect()
}

fn emd(set: &str, ch: Channel, pct: f64) -> Choices {
    Choices { emd_pct: Some(pct), ..choices(set, ch) }
}

fn pbg(set: &str, pct: f64) -> Choices {
    Choices { pbg_pct: Some(pct), ..choices(set, Channel::Gem) }
}

#[test]
fn emd_outside_the_range_is_flagged() {
    let d = data();
    for pct in [0.5, 1.0, 5.0] {
        assert!(found(&d, 1.0, emd("central", Channel::Gem, pct)).is_empty(), "{pct}% on GeM");
    }
    for pct in [0.49, 5.01, 6.0] {
        assert_eq!(found(&d, 1.0, emd("central", Channel::Gem, pct)), ["EMD-02"], "{pct}% on GeM");
    }
    assert_eq!(found(&d, 1.0, emd("central", Channel::OutsideGem, 1.0)), ["EMD-03"]);
    assert!(found(&d, 1.0, emd("central", Channel::OutsideGem, 2.0)).is_empty());
}

#[test]
fn emd_or_pbg_where_none_is_due_is_flagged() {
    let d = data();
    assert_eq!(found(&d, 0.04, emd("central", Channel::Gem, 2.0)), ["EMD-01"]);
    assert_eq!(found(&d, 0.04, pbg("up", 3.0)), ["PBG-04"]);
    let direct = Choices { method: Method::Direct, ..pbg("central", 3.0) };
    assert_eq!(found(&d, 0.003, direct), ["PBG-01"]);
    // Nothing chosen, nothing to flag.
    assert!(found(&d, 0.04, choices("central", Channel::Gem)).is_empty());
}

#[test]
fn a_value_exactly_on_the_line_gets_an_advisory() {
    let d = data();
    let f = check_terms(&d, &project(0.05, emd("central", Channel::Gem, 1.0))).unwrap();
    assert_eq!(f.len(), 1);
    assert_eq!((f[0].rule.as_str(), f[0].severity.as_str()), ("EMD-01", "advisory"));
}

#[test]
fn an_unusual_rate_needs_a_recorded_approval() {
    let d = data();
    assert!(found(&d, 0.08, emd("up", Channel::Gem, 1.0)).is_empty());
    assert_eq!(found(&d, 0.08, emd("up", Channel::Gem, 2.0)), ["EMD-04"]);
    let approved = Choices { approvals: vec![Topic::Emd], ..emd("up", Channel::Gem, 2.0) };
    assert!(found(&d, 0.08, approved).is_empty());
    // Approval does not lift the outer range.
    let too_high = Choices { approvals: vec![Topic::Emd], ..emd("up", Channel::Gem, 6.0) };
    assert_eq!(found(&d, 0.08, too_high), ["EMD-02"]);
}

#[test]
fn pbg_outside_the_range_is_flagged() {
    let d = data();
    for pct in [3.0, 5.0] {
        assert!(found(&d, 1.0, pbg("central", pct)).is_empty(), "{pct}%");
    }
    assert_eq!(found(&d, 1.0, pbg("central", 10.0)), ["PBG-02", "PBG-03"]);
    assert_eq!(found(&d, 1.0, pbg("central", 2.0)), ["PBG-03"]);
    // On GeM, UP follows its own order and, through it, the central rule.
    assert_eq!(found(&d, 0.08, pbg("up", 10.0)), ["PBG-02", "PBG-05", "PBG-03"]);
}

#[test]
fn an_expired_order_is_not_used() {
    let d = data();
    let on = |date: &str, pct| found(&d, 1.0, Choices { bid_date: date.into(), ..pbg("central", pct) });
    assert_eq!(on("2022-06-01", 5.0), ["PBG-10"]);
    assert!(on("2022-06-01", 3.0).is_empty());
    assert!(on(TODAY, 5.0).is_empty(), "the 3% order has ended");
}

#[test]
fn advances_follow_the_payee() {
    let d = data();
    let ask = |payee, pct, months, guarantee| {
        let advance = Some(Advance { payee, pct, months, guarantee });
        found(&d, 1.0, Choices { advance, ..choices("central", Channel::Gem) })
    };
    assert_eq!(ask(Payee::Private, Some(35.0), None, true), ["PAY-03"]);
    assert!(ask(Payee::Private, Some(30.0), None, true).is_empty());
    assert!(ask(Payee::Government, Some(35.0), None, true).is_empty());
    assert_eq!(ask(Payee::Government, Some(41.0), None, true), ["PAY-04"]);
    assert!(ask(Payee::Maintenance, None, Some(6.0), true).is_empty());
    assert_eq!(ask(Payee::Maintenance, None, Some(7.0), true), ["PAY-05"]);
    // A limit in months cannot be checked from a percentage.
    assert_eq!(ask(Payee::Maintenance, Some(10.0), None, true), ["PAY-05"]);
    assert_eq!(ask(Payee::Private, Some(10.0), None, false), ["PAY-06"]);
}

#[test]
fn milestones_must_add_up() {
    let d = data();
    let ask = |m: &[f64]| check_terms(&d, &project(1.0, Choices { milestones: m.to_vec(), ..choices("central", Channel::Gem) })).unwrap();
    let f = ask(&[40.0, 40.0, 10.0]);
    assert_eq!(f.len(), 1);
    assert!(f[0].detail.contains("90%") && f[0].reference.is_none(), "{:?}", f[0]);
    assert_eq!(ask(&[60.0, 60.0]).len(), 1);
    assert!(ask(&[40.0, 40.0, 20.0]).is_empty());
    assert!(ask(&[33.33, 33.33, 33.33]).is_empty(), "thirds are fine");
    assert!(ask(&[]).is_empty());
}

#[test]
fn a_longer_payment_time_gets_an_advisory() {
    let d = data();
    let ask = |supply, days| found(&d, 1.0, Choices { supply, payment_days: Some(days), ..choices("central", Channel::Gem) });
    assert!(ask(Some(Supply::Goods), 10).is_empty());
    assert_eq!(ask(Some(Supply::Goods), 30), ["PAY-01"]);
    assert_eq!(ask(Some(Supply::Services), 30), ["PAY-02"]);
    assert_eq!(ask(None, 30), ["NO-RULE"], "goods or services is not known");
}

#[test]
fn ra_is_required_above_the_value_unless_exempted() {
    let d = data();
    let ask = |value, ra, approvals: &[Topic]| found(&d, value, Choices { ra, approvals: approvals.to_vec(), ..choices("up", Channel::Gem) });
    assert_eq!(ask(0.12, Some(false), &[]), ["RA-02"]);
    assert_eq!(ask(0.12, None, &[]), ["RA-02"], "still to be decided");
    assert!(ask(0.12, Some(true), &[]).is_empty());
    assert!(ask(0.12, Some(false), &[Topic::Ra]).is_empty());
    assert!(ask(0.10, Some(false), &[]).is_empty(), "only above the value");
    assert!(found(&d, 0.12, Choices { ra: Some(false), ..choices("central", Channel::Gem) }).is_empty());
}

#[test]
fn ra_that_does_not_suit_is_flagged() {
    let d = data();
    let ask = |ra, suits| {
        let ra_conditions = [("money_criteria".to_string(), suits)].into();
        check_terms(&d, &project(1.0, Choices { ra: Some(ra), ra_conditions, ..choices("central", Channel::Gem) }))
    };
    let f = ask(true, false).unwrap();
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].rule, "RA-01");
    assert!(f[0].detail.contains("measured in money"), "{}", f[0].detail);
    assert!(ask(true, true).unwrap().is_empty() && ask(false, false).unwrap().is_empty());
    let unknown = Choices { ra_conditions: [("typo".to_string(), false)].into(), ..choices("central", Channel::Gem) };
    assert!(check_terms(&d, &project(1.0, unknown)).is_err());
}

#[test]
fn a_choice_no_rule_covers_gets_the_standard_advisory() {
    let d = data();
    let f = check_terms(&d, &project(1.0, emd("up", Channel::OutsideGem, 2.0))).unwrap();
    // Guidance on EMD may follow, but only as suggestions.
    assert!(f[1..].iter().filter(|x| x.rule.starts_with("EMD")).all(|x| x.severity == "suggestion"));
    assert_eq!((f[0].rule.as_str(), f[0].severity.as_str()), ("NO-RULE", "advisory"));
    assert!(f[0].message.starts_with("Advisory \u{2013} no specific rule"));
}

#[test]
fn findings_say_when_the_rule_is_not_verified() {
    let p = project(1.0, emd("central", Channel::Gem, 6.0));
    let f = check_terms(&data(), &p).unwrap();
    assert_eq!((f[0].verified, &f[0].reference), (Some(false), &None));
    let checked = load_with("verified-finding", |t| t["rows"].as_array_mut().unwrap().iter_mut().for_each(|r| r["verified"] = json!(true))).unwrap();
    let f = check_terms(&checked, &p).unwrap();
    assert_eq!(f[0].verified, Some(true));
    assert!(f[0].reference.as_ref().unwrap().contains("page 21"));
}

#[test]
fn the_stricter_of_two_ranges_wins() {
    let d = load_with("two-ranges", |t| {
        let rows = t["rows"].as_array_mut().unwrap();
        let mut second = rows.iter().find(|r| r["id"] == "EMD-02").unwrap().clone();
        second["id"] = json!("SECOND");
        second["min_pct"] = json!(2);
        second["max_pct"] = json!(4);
        rows.push(second);
    })
    .unwrap();
    let s = security(&d, &project(1.0, choices("central", Channel::Gem)), Topic::Emd);
    assert_eq!((s.min_pct, s.max_pct), (Some(2.0), Some(4.0)));
    assert_eq!(found(&d, 1.0, emd("central", Channel::Gem, 1.0)), ["SECOND"]);
}

/// A new state is only data.
#[test]
fn another_state_needs_no_code() {
    let d = load_with("state", |t| {
        t["rule_sets"].as_array_mut().unwrap().push(json!({
            "id": "test-state", "label": "Test State", "government": "state", "adopts_gfr": false,
            "adopts_gfr_source": {"document": "Test order", "date": "2026-01-01", "para": "1", "page": 1}
        }));
        t["rows"].as_array_mut().unwrap().push(json!({
            "id": "TEST-EMD", "topic": "emd", "kind": "range", "rule_sets": ["test-state"], "channel": "outside_gem",
            "min_pct": 1, "max_pct": 2, "effective_from": "2026-01-01", "effective_to": null,
            "source": {"document": "Test order", "date": "2026-01-01", "para": "1", "page": 1},
            "verified": false, "level": 4, "strength": "binding", "source_status": "in_force",
            "severity": "high", "message": "Outside the test range."
        }));
    })
    .unwrap();
    // Central rules this state has not adopted may still be suggested.
    let warned = |channel, pct| {
        let f = check_terms(&d, &project(1.0, emd("test-state", channel, pct))).unwrap();
        f.into_iter().filter(|x| x.severity != "suggestion").map(|x| x.rule).collect::<Vec<_>>()
    };
    assert!(warned(Channel::OutsideGem, 2.0).is_empty());
    assert_eq!(warned(Channel::OutsideGem, 3.0), ["TEST-EMD"]);
    // The GeM rows apply to every buyer on GeM.
    assert_eq!(warned(Channel::Gem, 6.0), ["EMD-02"]);
}

// ---------- who goes to RA ----------

#[test]
fn ra_shortlist_follows_the_chosen_rule() {
    let d = data();
    let count = |rule, qualified| {
        let c = Choices { ra: Some(true), ra_rule: Some(rule), ..choices("central", Channel::Gem) };
        ra_shortlist(&d, &project(1.0, c), qualified).unwrap().unwrap().bidders
    };
    for (qualified, half, h1) in [(0, 0, 0), (1, 1, 1), (2, 2, 2), (3, 3, 3), (4, 2, 3), (5, 3, 4), (7, 4, 6), (10, 5, 9)] {
        assert_eq!((count(RaRule::Half, qualified), count(RaRule::H1, qualified)), (half, h1), "{qualified} qualified");
    }
}

#[test]
fn ra_shortlist_lists_exceptions_and_needs_a_rule() {
    let d = data();
    let c = Choices { ra_rule: Some(RaRule::Half), ..choices("central", Channel::Gem) };
    let s = ra_shortlist(&d, &project(1.0, c), 7).unwrap().unwrap();
    assert!(!s.verified && s.reference.is_none());
    assert!(s.notes.iter().any(|n| n.contains("MSE")) && s.notes.iter().any(|n| n.contains("OEM")));
    assert!(ra_shortlist(&d, &project(1.0, choices("central", Channel::Gem)), 7).is_err(), "no RA rule chosen");
    let outside = Choices { ra_rule: Some(RaRule::H1), ..choices("central", Channel::OutsideGem) };
    assert!(ra_shortlist(&d, &project(1.0, outside), 7).unwrap().is_none(), "the table has no rule outside GeM");
}
