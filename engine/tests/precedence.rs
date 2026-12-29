//! Which rule decides: law, GeM terms, GFR and central orders, central manuals, state rules, advisory.
//! The order, the buyers and the documents are data in `data/terms.json`.

use nivid_engine::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const TODAY: &str = "2026-12-23";

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn load_with(name: &str, file: &str, edit: impl Fn(&mut Value)) -> Result<Data, String> {
    let dir = std::env::temp_dir().join(format!("nivid-order-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for f in std::fs::read_dir(data_dir()).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()) {
        std::fs::copy(&f, dir.join(f.file_name().unwrap())).unwrap();
    }
    // The legal rows name rows of the real table, which these tests replace.
    let legal = dir.join("legal_risks.json");
    let mut v: Value = serde_json::from_str(&std::fs::read_to_string(&legal).unwrap()).unwrap();
    v["rows"] = json!([]);
    std::fs::write(&legal, v.to_string()).unwrap();
    let path = dir.join(file);
    let mut v: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    edit(&mut v);
    std::fs::write(&path, v.to_string()).unwrap();
    let loaded = Data::load(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
    loaded
}

/// A PBG range at a level. States "alpha" (GFR not adopted) and "beta" (adopted) exist only here.
fn row(id: &str, level: u8, lo: f64, hi: f64) -> Value {
    let mut r = json!({
        "id": id, "topic": "pbg", "kind": "range", "min_pct": lo, "max_pct": hi, "level": level,
        "strength": if level == 5 { "advisory" } else { "binding" }, "source_status": "in_force",
        "effective_from": "2026-01-01", "effective_to": null,
        "source": {"document": format!("Document of {id}"), "date": "2026-01-01", "para": "1", "page": 7},
        "verified": false, "severity": "high", "message": format!("Message of {id}.")
    });
    if level == 1 {
        r["layer"] = json!("gtc");
    }
    if level == 4 {
        r["rule_sets"] = json!(["alpha"]);
    }
    r
}

fn with(mut r: Value, more: Value) -> Value {
    more.as_object().unwrap().iter().for_each(|(k, v)| r[k] = v.clone());
    r
}

fn table(name: &str, rows: &[Value]) -> Data {
    load_with(name, "terms.json", |t| {
        let source = json!({"document": "Order", "date": "2026-01-01", "para": "1", "page": 1});
        for (id, adopts) in [("alpha", false), ("beta", true)] {
            let set = json!({"id": id, "label": id, "government": "state", "adopts_gfr": adopts, "adopts_gfr_source": source});
            t["rule_sets"].as_array_mut().unwrap().push(set);
        }
        t["rows"] = json!(rows);
    })
    .unwrap()
}

fn project(set: &str, channel: Channel, pct: Option<f64>) -> Project {
    let c = Choices { pbg_pct: pct, supply: Some(Supply::Goods), ..Choices::new(set, channel, Method::Bid, TODAY) };
    Project { value_cr: 1.0, quantity: 10.0, terms: Some(c), ..Default::default() }
}

/// Rule and severity of each finding.
fn found(d: &Data, p: &Project) -> Vec<(String, String)> {
    check_terms(d, p).unwrap().into_iter().map(|f| (f.rule, f.severity)).collect()
}

fn pairs(v: &[(&str, &str)]) -> Vec<(String, String)> {
    v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
}

fn range(d: &Data, p: &Project) -> (Option<f64>, Option<f64>) {
    let s = &securities(d, p).unwrap()[1];
    (s.min_pct, s.max_pct)
}

fn not_applied(d: &Data, p: &Project) -> Vec<(String, String)> {
    conflicts(d, p).unwrap().into_iter().filter(|c| !c.undecided).map(|c| (c.row, c.against)).collect()
}

#[test]
fn a_row_without_a_level_is_refused() {
    for (file, list) in [("terms.json", "rows"), ("rules.json", "rules")] {
        let missing = load_with(&format!("none-{list}"), file, |t| drop(t[list][0].as_object_mut().unwrap().remove("level")));
        assert!(missing.unwrap_err().contains("level"), "{file}");
        assert!(load_with(&format!("unknown-{list}"), file, |t| t[list][0]["level"] = json!(9)).is_err(), "{file}");
    }
    let bad = |name: &str, r: Value| load_with(name, "terms.json", |t| t["rows"].as_array_mut().unwrap().push(r.clone())).is_err();
    assert!(!bad("fine", row("A", 2, 1.0, 2.0)));
    assert!(bad("gem-layer", with(row("A", 1, 1.0, 2.0), json!({"layer": null}))), "GeM terms need atc, stc or gtc");
    assert!(bad("state-name", with(row("A", 4, 1.0, 2.0), json!({"rule_sets": []}))), "a state row needs its state");
    assert!(bad("state-central", with(row("A", 4, 1.0, 2.0), json!({"rule_sets": ["central"]}))));
    assert!(bad("advisory-high", with(row("A", 2, 1.0, 2.0), json!({"strength": "advisory"}))));
    assert!(bad("binding-low", with(row("A", 5, 1.0, 2.0), json!({"strength": "binding"}))));
}

#[test]
fn a_state_must_say_whether_it_adopts_gfr_and_where() {
    for field in ["adopts_gfr", "adopts_gfr_source"] {
        let d = load_with(&format!("state-{field}"), "terms.json", |t| {
            let state = t["rule_sets"].as_array_mut().unwrap().iter_mut().find(|s| s["government"] == "state").unwrap();
            state.as_object_mut().unwrap().remove(field);
        });
        assert!(d.unwrap_err().contains("adopts_gfr"), "{field}");
    }
}

#[test]
fn on_gem_the_gem_terms_beat_a_conflicting_central_rule() {
    let d = table("gem-first", &[row("GFR", 2, 6.0, 8.0), row("GTC", 1, 0.0, 5.0)]);
    let on = |pct| project("central", Channel::Gem, Some(pct));
    assert_eq!(range(&d, &on(4.0)), (Some(0.0), Some(5.0)));
    assert!(found(&d, &on(4.0)).is_empty());
    assert_eq!(found(&d, &on(7.0)), pairs(&[("GTC", "high")]));
    assert_eq!(not_applied(&d, &on(4.0)), pairs(&[("GFR", "GTC")]));
}

#[test]
fn off_gem_the_central_rule_decides_and_gem_terms_are_ignored() {
    let d = table("off-gem", &[row("GTC", 1, 0.0, 5.0), row("GFR", 2, 6.0, 8.0), row("MANUAL", 3, 1.0, 2.0)]);
    let off = |pct| project("central", Channel::OutsideGem, Some(pct));
    assert!(found(&d, &off(7.0)).is_empty());
    assert_eq!(found(&d, &off(4.0)), pairs(&[("GFR", "high")]));
    assert_eq!(not_applied(&d, &off(7.0)), pairs(&[("MANUAL", "GFR")]));
}

#[test]
fn law_is_on_top_everywhere() {
    let d = table("law", &[row("GTC", 1, 4.0, 5.0), row("LAW", 0, 1.0, 3.0), row("GFR", 2, 4.0, 5.0), row("STATE", 4, 4.0, 5.0)]);
    for (set, channel) in [("central", Channel::Gem), ("central", Channel::OutsideGem), ("alpha", Channel::Gem), ("alpha", Channel::OutsideGem)] {
        assert_eq!(range(&d, &project(set, channel, None)), (Some(1.0), Some(3.0)), "{set} {channel:?}");
    }
}

#[test]
fn the_atc_beats_the_stc_and_the_stc_beats_the_gtc() {
    let gem = |id: &str, layer: &str, lo, hi| with(row(id, 1, lo, hi), json!({"layer": layer}));
    let (gtc, stc, atc) = (gem("GTC", "gtc", 0.0, 2.0), gem("STC", "stc", 2.5, 3.0), gem("ATC", "atc", 4.0, 5.0));
    let on = project("central", Channel::Gem, None);
    assert_eq!(range(&table("stc", &[gtc.clone(), stc.clone()]), &on), (Some(2.5), Some(3.0)));
    assert_eq!(range(&table("atc", &[gtc, stc, atc]), &on), (Some(4.0), Some(5.0)));
}

#[test]
fn an_atc_that_tightens_within_gem_limits_is_accepted() {
    let atc = with(row("ATC", 1, 3.0, 4.0), json!({"layer": "atc"}));
    let d = table("tighten", &[row("GTC", 1, 0.0, 5.0), atc]);
    let on = |pct| project("central", Channel::Gem, Some(pct));
    assert_eq!(range(&d, &on(3.5)), (Some(3.0), Some(4.0)));
    assert!(found(&d, &on(3.5)).is_empty() && conflicts(&d, &on(3.5)).unwrap().is_empty());
    // The same with the department's own choice against the real table.
    let real = Data::load(&data_dir()).unwrap();
    assert!(found(&real, &on(4.0)).iter().all(|(_, s)| s == "suggestion"));
}

#[test]
fn an_atc_that_breaks_a_protected_item_gets_a_warning() {
    let asks = |set: &str, channel, items: &[&str]| {
        let mut p = project(set, channel, None);
        p.terms.as_mut().unwrap().atc_asks = items.iter().map(|s| s.to_string()).collect();
        p
    };
    let checked = load_with("protected", "terms.json", |t| {
        t["rows"].as_array_mut().unwrap().iter_mut().for_each(|r| r["verified"] = json!(true));
    })
    .unwrap();
    let f = check_terms(&checked, &asks("central", Channel::Gem, &["emd_from_exempt_sellers"])).unwrap();
    let hit = f.iter().find(|x| x.rule == "ATC-01").expect("the protected item is flagged");
    assert_eq!((hit.severity.as_str(), hit.level), ("high", Some(1)));
    assert!(hit.reference.as_ref().unwrap().contains("4(xiii)(m)"), "{:?}", hit.reference);
    let real = Data::load(&data_dir()).unwrap();
    let count = |p: &Project| check_terms(&real, p).unwrap().iter().filter(|x| x.rule.starts_with("ATC-")).count();
    assert_eq!(count(&asks("central", Channel::Gem, &["tender_or_bid_fee"])), 1);
    assert_eq!(count(&asks("central", Channel::Gem, &[])), 0);
    // GeM lets State buyers ask small enterprises for EMD.
    assert_eq!(count(&asks("central", Channel::Gem, &["emd_from_small_enterprises"])), 1);
    assert_eq!(count(&asks("up", Channel::Gem, &["emd_from_small_enterprises"])), 0);
    assert_eq!(count(&asks("central", Channel::OutsideGem, &["tender_or_bid_fee"])), 0, "GeM terms are ignored off GeM");
    assert!(check_terms(&real, &asks("central", Channel::Gem, &["no_such_item"])).is_err());
}

#[test]
fn for_a_state_the_central_rule_is_guidance_unless_adopted() {
    let d = table("adopts", &[row("GFR", 2, 3.0, 5.0), row("MANUAL", 3, 3.0, 5.0)]);
    let off = |set| project(set, Channel::OutsideGem, Some(9.0));
    assert_eq!(found(&d, &off("alpha")), pairs(&[("NO-RULE", "advisory"), ("GFR", "suggestion"), ("MANUAL", "suggestion")]));
    assert_eq!(found(&d, &off("beta")), pairs(&[("GFR", "high"), ("MANUAL", "high")]));
    assert_eq!(found(&d, &off("central")), pairs(&[("GFR", "high"), ("MANUAL", "high")]));
}

/// UP follows GFR on GeM by its own order, which does not speak of other purchases.
#[test]
fn adoption_can_be_limited_to_one_route() {
    let d = Data::load(&data_dir()).unwrap();
    let severity = |channel| {
        let mut p = project("up", channel, None);
        p.terms.as_mut().unwrap().advance = Some(Advance { payee: Payee::Private, pct: Some(90.0), months: None, guarantee: true });
        check_terms(&d, &p).unwrap().into_iter().find(|f| f.rule == "PAY-03").unwrap().severity
    };
    assert_eq!(severity(Channel::Gem), "high");
    assert_eq!(severity(Channel::OutsideGem), "suggestion");
}

#[test]
fn a_state_order_may_tighten_for_that_state_only() {
    let d = table("state", &[row("GTC", 1, 0.0, 5.0), row("STATE", 4, 2.0, 3.0)]);
    let on = |set, pct| project(set, Channel::Gem, Some(pct));
    assert_eq!(range(&d, &on("alpha", 2.0)), (Some(2.0), Some(3.0)));
    assert_eq!(found(&d, &on("alpha", 4.0)), pairs(&[("STATE", "high")]));
    for other in ["beta", "central"] {
        assert_eq!(range(&d, &on(other, 4.0)), (Some(0.0), Some(5.0)));
        assert!(found(&d, &on(other, 4.0)).is_empty());
    }
}

#[test]
fn a_state_row_beyond_the_gem_range_is_not_applied_and_is_listed() {
    let d = table("beyond", &[row("GTC", 1, 0.0, 5.0), row("STATE", 4, 3.0, 10.0)]);
    let on = project("alpha", Channel::Gem, Some(2.0));
    assert!(found(&d, &on).is_empty());
    assert_eq!(range(&d, &on), (Some(0.0), Some(5.0)));
    assert_eq!(not_applied(&d, &on), pairs(&[("STATE", "GTC")]));
}

#[test]
fn a_state_rule_ranks_above_an_adopted_central_rule() {
    let state = with(row("STATE", 4, 6.0, 7.0), json!({"rule_sets": ["beta"]}));
    let d = table("state-gfr", &[row("GFR", 2, 3.0, 5.0), state]);
    let off = project("beta", Channel::OutsideGem, None);
    assert_eq!(range(&d, &off), (Some(6.0), Some(7.0)));
    assert_eq!(not_applied(&d, &off), pairs(&[("GFR", "STATE")]));
}

#[test]
fn an_advisory_row_never_overrides_a_level_above() {
    // Even over a level that is only guidance for this buyer.
    let d = table("advisory", &[row("GUIDE", 5, 6.0, 8.0), row("GFR", 2, 3.0, 5.0)]);
    assert_eq!(found(&d, &project("alpha", Channel::OutsideGem, None)), pairs(&[("GFR", "suggestion")]));
    for level in [0, 1, 2, 3, 4] {
        let d = table(&format!("advisory-{level}"), &[row("GUIDE", 5, 6.0, 8.0), row("TOP", level, 3.0, 5.0)]);
        let set = if level == 4 { "alpha" } else { "central" };
        let p = project(set, Channel::Gem, None);
        assert_eq!(range(&d, &p), (Some(3.0), Some(5.0)), "level {level}");
        assert!(found(&d, &p).is_empty(), "level {level}");
        assert!(conflicts(&d, &p).unwrap().is_empty(), "a hidden suggestion is not a conflict");
    }
}

#[test]
fn at_one_level_the_latest_row_wins() {
    let new = with(row("NEW", 2, 6.0, 8.0), json!({"effective_from": "2026-06-01"}));
    let d = table("latest", &[new, row("OLD", 2, 3.0, 5.0)]);
    let mut p = project("central", Channel::OutsideGem, None);
    assert_eq!(range(&d, &p), (Some(6.0), Some(8.0)));
    p.terms.as_mut().unwrap().bid_date = "2026-03-01".into();
    assert_eq!(range(&d, &p), (Some(3.0), Some(5.0)), "before the new row starts");
}

#[test]
fn two_conflicting_rows_of_one_date_are_both_shown() {
    let d = table("clash", &[row("ONE", 2, 1.0, 2.0), row("TWO", 2, 3.0, 5.0)]);
    let p = |pct| project("central", Channel::OutsideGem, pct);
    assert_eq!(range(&d, &p(None)), (None, None), "the engine does not choose");
    let c = conflicts(&d, &p(None)).unwrap();
    assert_eq!(c.len(), 1);
    assert!(c[0].undecided);
    let notes = securities(&d, &p(None)).unwrap()[1].notes.join(" ");
    assert!(notes.contains("1% to 2%") && notes.contains("3% to 5%"), "{notes}");
    assert_eq!(found(&d, &p(Some(1.5))), pairs(&[("TWO", "high")]));
    assert_eq!(found(&d, &p(Some(9.0))), pairs(&[("ONE", "high"), ("TWO", "high")]));
}

#[test]
fn every_warning_and_suggestion_shows_its_level_and_source() {
    let d = table("shown", &[row("GFR", 2, 3.0, 5.0)]);
    for set in ["central", "alpha"] {
        let f = check_terms(&d, &project(set, Channel::OutsideGem, Some(9.0))).unwrap();
        let x = f.iter().find(|x| x.rule == "GFR").unwrap();
        assert_eq!((x.level, x.source.as_deref()), (Some(2), Some("Document of GFR")));
        assert!(x.level_label.as_ref().is_some_and(|l| !l.is_empty()));
        assert!(x.reference.is_none(), "para and page wait for the owner's check");
    }
}

#[test]
fn a_shorter_validity_is_a_conflict_and_a_like_one_is_not() {
    let validity = |id: &str, level, key: &str, n: u32| {
        let mut r = with(row(id, level, 0.0, 0.0), json!({"kind": "validity", "beyond": "obligations", key: n}));
        ["min_pct", "max_pct"].iter().for_each(|k| drop(r.as_object_mut().unwrap().remove(*k)));
        r
    };
    let p = project("central", Channel::Gem, None);
    let lost = |name: &str, key: &str, n| {
        let d = table(name, &[validity("GTC", 1, "months", 2), validity("GFR", 2, key, n)]);
        not_applied(&d, &p)
    };
    assert!(lost("same", "days", 60).is_empty() && lost("longer", "days", 90).is_empty());
    assert_eq!(lost("shorter", "days", 30), pairs(&[("GFR", "GTC")]));
}

/// A central row that warns says "outside the range". As guidance it must not, when nothing is wrong.
#[test]
fn guidance_does_not_claim_a_fault() {
    let d = Data::load(&data_dir()).unwrap();
    for payee in [Payee::Private, Payee::Government, Payee::Maintenance] {
        let mut p = project("up", Channel::OutsideGem, None);
        p.terms.as_mut().unwrap().advance = Some(Advance { payee, pct: Some(10.0), months: Some(1.0), guarantee: true });
        let f = check_terms(&d, &p).unwrap();
        let shown: Vec<_> = f.iter().filter(|x| x.severity == "suggestion" && x.level == Some(2)).collect();
        assert!(shown.iter().any(|x| x.rule == "PBG-03"));
        for x in shown {
            let m = x.message.to_lowercase();
            assert!(!m.contains("outside the") && !m.contains("above the limit"), "{}: {}", x.rule, x.message);
        }
    }
}
