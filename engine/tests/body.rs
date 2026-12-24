//! TASK-011: the body sections of T1 and T2, and the page limit without the forms.

use nivid_engine::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const TYPES: [&str; 2] = ["goods", "turnkey"];
const CHANNELS: [&str; 2] = ["gem", "outside_gem"];
/// Value in crore of a T1 and a T2 bid.
const VALUES: [f64; 2] = [0.7, 2.0];

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn data() -> Data {
    Data::load(&dir()).unwrap()
}

fn all_modules() -> Vec<String> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(dir().join("modules.json")).unwrap()).unwrap();
    v["modules"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_string()).collect()
}

fn project(kind: &str, channel: &str, value: f64) -> Value {
    json!({"value_cr": value, "quantity": 120, "items": {"Item A": 120}, "warranty_months": 24, "delivery_days": 45, "modules": [],
        "terms": {"rule_set": "central", "channel": channel, "method": "bid", "bid_date": "2026-12-24", "bid_validity_days": 60,
            "emd_pct": 2, "pbg_pct": 4, "payment_days": 9, "ra": false, "main_place": "Town A"},
        "document": {"type": kind, "values": {"bid_title": "Supply of Item A"}}})
}

fn make(p: Value) -> Draft {
    let d = data();
    let t = Templates::load(&d, &dir()).unwrap();
    draft(&d, &t, &serde_json::from_value(p).unwrap(), None).unwrap()
}

fn with(mut p: Value, values: &[(&str, Value)]) -> Value {
    for (k, v) in values {
        p["document"]["values"][*k] = v.clone();
    }
    p
}

fn body(x: &Draft, id: &str) -> String {
    x.sections().find(|s| s.id == id).unwrap_or_else(|| panic!("no section {id}")).body.join("\n")
}

fn asked(x: &Draft, slot: &str) -> bool {
    x.missing.iter().any(|m| m.slot == slot)
}

fn words(text: &str) -> usize {
    text.split_whitespace().filter(|w| w.chars().any(char::is_alphanumeric)).count()
}

fn all() -> Vec<(String, Draft)> {
    let mut out = Vec::new();
    for k in TYPES {
        for c in CHANNELS {
            for v in VALUES {
                for modules in [Vec::new(), all_modules()] {
                    let mut p = project(k, c, v);
                    let name = format!("{k} {c} {v} {} modules", modules.len());
                    p["modules"] = json!(modules);
                    out.push((name, make(p)));
                }
            }
        }
    }
    out
}

// 1 and 3
#[test]
fn no_section_of_a_small_bid_is_a_heading_only() {
    for (name, x) in all() {
        assert!(x.not_written.is_empty(), "{name}: {:?}", x.not_written);
        let bad: Vec<_> = x.findings.iter().filter(|f| ["R009", "R013", "R014", "R015", "R016", "R017", "R018", "R019", "R020", "R021"].contains(&f.rule.as_str())).collect();
        assert!(bad.is_empty(), "{name}: {bad:#?}");
    }
}

// 2
#[test]
fn the_page_limit_is_for_the_body_and_not_for_the_forms() {
    for (name, x) in all() {
        assert_eq!(x.words + x.form_words, words(&x.text()), "{name}");
        // Headings of the annexures belong to the forms as well.
        let forms: usize = x.sections().filter(|s| s.number.starts_with("Annexure")).map(|s| words(&s.body.join("\n"))).sum();
        assert!(forms > 0 && x.form_words >= forms, "{name}: {} and {forms}", x.form_words);
        let schedules: usize = x.sections().filter(|s| s.number.starts_with("Schedule")).map(|s| words(&s.body.join("\n"))).sum();
        let rest: usize = x.sections().filter(|s| !s.number.starts_with("Annexure") && !s.number.starts_with("Schedule")).map(|s| words(&s.body.join("\n"))).sum();
        assert!(schedules > 0 && x.words >= rest + schedules, "{name}: schedules count");
    }
}

#[test]
fn a_small_bid_without_modules_fits_its_pages() {
    for (name, x) in all().into_iter().filter(|(n, _)| n.ends_with(" 0 modules")) {
        assert!(x.words <= x.page_words, "{name}: {} words, {} fit", x.words, x.page_words);
    }
}

// 4 and 5
#[test]
fn what_gem_settles_is_asked_only_outside_gem() {
    let answers = [("submission_mode", json!("Way X")), ("bid_type", json!("Type X")), ("packet_count", json!(2)), ("bid_end_date", json!("Date X")), ("evaluation_method", json!("Method X")), ("price_basis", json!("Basis X")), ("l1_basis", json!("Lowest X")), ("agreement_days", json!(17)), ("stamp_paper_value", json!("Paper X"))];
    for kind in TYPES {
        let gem = make(project(kind, "gem", 2.0));
        let outside = make(project(kind, "outside_gem", 2.0));
        for (slot, _) in &answers {
            assert!(!asked(&gem, slot) && asked(&outside, slot), "{kind} {slot}");
        }
        assert!(body(&gem, "submission").contains("not sent on paper"));
        for id in ["bidding_process", "submission", "evaluation_process"] {
            assert!(body(&gem, id).contains("shown in the bid on GeM"), "{id}");
        }
        assert!(body(&gem, "itb_general").contains("also includes the bid details and the terms of GeM"));
        let filled = make(with(project(kind, "outside_gem", 2.0), &answers));
        assert!(body(&filled, "submission").contains("Way X") && !body(&filled, "submission").contains("GeM"));
        let price = body(&filled, "financial_evaluation");
        assert!(price.contains("Basis X") && price.contains("Lowest X"), "{price}");
        let signing = body(&filled, "signing");
        assert!(signing.contains("17 days") && signing.contains("Paper X"), "{signing}");
    }
}

// 6
#[test]
fn the_blacklisting_clause_covers_the_present_on_gem() {
    let gem = body(&make(project("goods", "gem", 0.7)), "pq_blacklisting");
    assert!(gem.contains("On the last date for bids") && gem.contains("that has ended is not counted"), "{gem}");
    let outside = body(&make(project("goods", "outside_gem", 0.7)), "pq_blacklisting");
    assert!(!outside.contains("that has ended is not counted"), "{outside}");
}

// 7
#[test]
fn a_bid_is_cancelled_or_rejected_only_with_reasons() {
    for (name, x) in all() {
        for s in x.sections().filter(|s| !s.number.starts_with("Annexure")) {
            let text = s.body.join("\n");
            if ["is rejected", "rejects a bid", "reject all", "cancel the bid"].iter().any(|w| text.contains(w)) {
                assert!(text.contains("reasons in writing"), "{name} {}: {text}", s.id);
            }
        }
        assert!(body(&x, "financial_evaluation").contains("reasons in writing"), "{name}");
        if x.tier == "T2" {
            assert!(body(&x, "evaluation_process").contains("gives that bidder the reasons in writing"), "{name}");
        }
    }
}

// 8
#[test]
fn the_amount_held_back_is_left_out_if_there_is_none() {
    for none in [make(project("goods", "gem", 0.7)), make(with(project("goods", "gem", 0.7), &[("retention_percent", json!(0))]))] {
        assert!(!body(&none, "payment_milestones").contains("holds back"));
        assert!(!asked(&none, "retention_percent") && !asked(&none, "retention_release"));
        assert!(!none.notes.iter().any(|n| n.contains("held back")), "{:?}", none.notes);
    }
    let x = make(with(project("goods", "gem", 0.7), &[("retention_percent", json!(6))]));
    assert!(body(&x, "payment_milestones").contains("holds back 6%") && asked(&x, "retention_release"));
}

/// Acceptance comes before every payment, except an advance.
#[test]
fn an_advance_is_an_exception_and_needs_a_guarantee() {
    let text = body(&make(project("goods", "gem", 0.7)), "payment_milestones");
    assert!(text.contains("only exception") && text.contains("bank guarantee"), "{text}");
}

#[test]
fn the_bidding_process_names_the_reverse_auction_only_if_there_is_one() {
    for ra in [true, false] {
        let mut p = project("goods", "gem", 2.0);
        p["terms"]["ra"] = json!(ra);
        assert_eq!(body(&make(p), "bidding_process").contains("reverse auction"), ra);
    }
}

/// A clause linked to the wrong section would be printed twice.
#[test]
fn no_clause_is_used_in_two_sections() {
    for (name, x) in all() {
        let mut seen = std::collections::BTreeSet::new();
        for c in x.sections().flat_map(|s| &s.clauses) {
            assert!(seen.insert(c.id.clone()), "{name}: {} twice", c.id);
        }
    }
}

// 9
#[test]
fn the_number_of_bidders_per_oem_is_the_same_everywhere() {
    let x = make(with(project("goods", "gem", 2.0), &[("bidders_per_oem", json!("N-bidders"))]));
    for id in ["pq_maf", "fraud_conflict"] {
        assert!(body(&x, id).contains("N-bidders"), "{id}");
    }
}

// 10
#[test]
fn the_clause_on_small_enterprises_follows_the_emd() {
    let x = make(project("goods", "gem", 0.7));
    let emd = x.sections().find(|s| s.id == "emd").unwrap().number.clone();
    assert!(body(&x, "mse_startup").contains(&emd), "it names the EMD section");
    let mut p = project("goods", "gem", 0.7);
    p["terms"]["emd_pct"] = json!(0);
    let text = body(&make(p), "mse_startup");
    assert!(!text.contains("EMD") && !text.contains("earnest"), "{text}");
}
