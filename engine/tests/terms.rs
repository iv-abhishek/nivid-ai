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
    Choices::new(rule_set, channel, Method::Bid, TODAY)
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
    assert!(emd.references.iter().any(|r| r.contains("para 4(xiii)(m), page 18") && r.contains("2025-11-06")), "{:?}", emd.references);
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
