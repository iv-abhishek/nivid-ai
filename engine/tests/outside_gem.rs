//! UP purchases outside GeM (TASK-004): the state's own binding rules. Numbers follow the task's test table.

use nivid_engine::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const FEE: &str = "tender_fee_from_small_enterprises";
const EMD: &str = "emd_from_small_enterprises";

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn data() -> Data {
    Data::load(&data_dir()).unwrap()
}

fn load_with(name: &str, edit: impl Fn(&mut Value)) -> Data {
    let dir = std::env::temp_dir().join(format!("nivid-outside-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for f in std::fs::read_dir(data_dir()).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()) {
        std::fs::copy(&f, dir.join(f.file_name().unwrap())).unwrap();
    }
    let path = dir.join("terms.json");
    let mut v: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    edit(&mut v);
    std::fs::write(&path, v.to_string()).unwrap();
    let loaded = Data::load(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
    loaded.unwrap()
}

/// UP, outside GeM, goods, with the approval recorded, so that only what a test changes shows up.
fn choices() -> Choices {
    Choices { supply: Some(Supply::Goods), approvals: vec![Topic::Route], ..Choices::new("up", Channel::OutsideGem, Method::Bid, "2026-12-23") }
}

fn project(c: Choices) -> Project {
    Project { value_cr: 1.0, quantity: 10.0, terms: Some(c), ..Default::default() }
}

fn check(d: &Data, c: Choices) -> Vec<Finding> {
    check_terms(d, &project(c)).unwrap()
}

fn asks(items: &[&str]) -> Choices {
    Choices { atc_asks: items.iter().map(|s| s.to_string()).collect(), ..choices() }
}

fn warnings(f: &[Finding]) -> Vec<&Finding> {
    f.iter().filter(|x| x.severity == "high" || x.severity == "medium").collect()
}

/// The new rows: a state's binding rows for this route.
fn new_rows(d: &Data) -> Vec<&Row> {
    d.terms.rows.iter().filter(|r| r.level == 4 && r.channel == Some(Channel::OutsideGem)).collect()
}

#[test]
fn t01_t02_asking_small_enterprises_for_emd_or_a_tender_fee_warns() {
    let d = data();
    for item in [EMD, FEE] {
        let f = check(&d, asks(&[item]));
        let w = warnings(&f);
        assert_eq!(w.len(), 1, "{item}");
        let services = check(&d, Choices { supply: Some(Supply::Services), ..asks(&[item]) });
        assert_eq!(warnings(&services).len(), 1, "{item} for services");
        assert_eq!(w[0].level, Some(4));
        assert!(w[0].source.as_ref().unwrap().contains("2020"), "{:?}", w[0].source);
        assert!(!w[0].detail.contains("ATC") && !w[0].message.contains("ATC"), "outside GeM there is no ATC: {}", w[0].detail);
    }
    assert_eq!(warnings(&check(&d, asks(&[EMD, FEE]))).len(), 2);
}

#[test]
fn t03_asking_for_neither_gives_no_warning() {
    assert!(warnings(&check(&data(), asks(&[]))).is_empty());
}

#[test]
fn t04_t05_buying_outside_gem_needs_a_recorded_approval() {
    let d = data();
    for supply in [Supply::Goods, Supply::Services] {
        let f = check(&d, Choices { approvals: vec![], supply: Some(supply), ..choices() });
        let w = warnings(&f);
        assert_eq!(w.len(), 1);
        assert_eq!((w[0].severity.as_str(), w[0].level), ("high", Some(4)));
        assert!(w[0].source.as_ref().unwrap().contains("GeM order"));
        // Another approval does not count.
        assert_eq!(warnings(&check(&d, Choices { approvals: vec![Topic::Emd, Topic::Ra], ..choices() })).len(), 1);
        assert!(warnings(&check(&d, Choices { supply: Some(supply), ..choices() })).is_empty());
    }
}

#[test]
fn t06_other_buyers_and_the_gem_route_do_not_see_these_rows() {
    let d = data();
    let ids: Vec<&str> = new_rows(&d).iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids.len(), 6);
    for (set, channel) in [("central", Channel::OutsideGem), ("central", Channel::Gem), ("up", Channel::Gem)] {
        let c = Choices { atc_asks: vec![EMD.into(), FEE.into()], ..Choices::new(set, channel, Method::Bid, "2026-12-23") };
        assert!(check(&d, c.clone()).iter().all(|x| !ids.contains(&x.rule.as_str())), "{set} {channel:?}");
        let s = securities(&d, &project(c)).unwrap();
        assert!(s.iter().flat_map(|s| &s.rows).all(|r| !ids.contains(&r.as_str())), "{set} {channel:?}");
    }
}

#[test]
fn t07_the_emd_exemption_is_shown_once() {
    let d = data();
    let exempt = |s: &str| s.to_lowercase().contains("small enterprises") && s.contains("EMD");
    for supply in [Supply::Goods, Supply::Services] {
        let c = Choices { supply: Some(supply), ..choices() };
        let notes = securities(&d, &project(c.clone())).unwrap().remove(0).notes;
        let in_notes = notes.iter().filter(|n| exempt(n)).count();
        let in_findings = check(&d, c).iter().filter(|x| exempt(&x.message)).count();
        assert_eq!((in_notes, in_findings), (1, 0), "{supply:?}");
    }
}

/// A binding note hides older advice on its own point only.
#[test]
fn advice_on_other_points_is_still_shown() {
    let f = check(&data(), choices());
    let advice: Vec<&str> = f.iter().filter(|x| x.level == Some(5) && x.rule.starts_with("EMD")).map(|x| x.message.as_str()).collect();
    assert!(advice.iter().any(|m| m.contains("fixed amount")), "{advice:?}");
    assert!(advice.iter().any(|m| m.contains("co-operatives")), "{advice:?}");
}

#[test]
fn on_gem_the_draft_is_called_the_atc() {
    let c = Choices { atc_asks: vec![EMD.into()], ..Choices::new("central", Channel::Gem, Method::Bid, "2026-12-23") };
    assert!(check(&data(), c).iter().any(|x| x.detail.contains("draft ATC")));
}

#[test]
fn t08_price_matching_and_the_yearly_target_are_advisories() {
    let d = data();
    for supply in [Supply::Goods, Supply::Services] {
        let f = check(&d, Choices { supply: Some(supply), ..choices() });
        let shown: Vec<_> = f.iter().filter(|x| x.level == Some(4)).collect();
        assert_eq!(shown.len(), 2);
        assert!(shown.iter().all(|x| x.severity == "advisory" && !x.blocks_publish && x.label.is_none()));
        assert!(shown.iter().any(|x| x.message.contains("match L1")) && shown.iter().any(|x| x.message.contains("yearly")));
    }
}

#[test]
fn t09_a_note_is_not_a_rule_on_the_percentage() {
    let d = data();
    for pct in [None, Some(2.0), Some(9.0)] {
        let c = Choices { emd_pct: pct, ..choices() };
        let s = securities(&d, &project(c.clone())).unwrap().remove(0);
        assert_eq!((s.status, s.min_pct, s.max_pct), (Status::NoRule, None, None));
        let said = check(&d, c).iter().any(|x| x.rule == "NO-RULE" && x.detail.contains("EMD"));
        assert_eq!(said, pct.is_some());
    }
}

#[test]
fn t10_central_rules_still_only_suggest() {
    let f = check(&data(), Choices { emd_pct: Some(9.0), pbg_pct: Some(9.0), ..choices() });
    let central: Vec<_> = f.iter().filter(|x| x.level == Some(2)).collect();
    assert!(!central.is_empty() && central.iter().all(|x| x.severity == "suggestion"));
}

#[test]
fn t11_another_state_needs_only_data() {
    let d = load_with("state", |t| {
        let source = json!({"document": "Test order", "date": "2026-01-01", "para": "1", "page": 1});
        t["rule_sets"].as_array_mut().unwrap().push(json!({
            "id": "test-state", "label": "Test State", "government": "state", "adopts_gfr": false, "adopts_gfr_source": source
        }));
        let row = |id: &str, topic: &str, kind: &str, message: &str| {
            json!({"id": id, "topic": topic, "kind": kind, "level": 4, "rule_sets": ["test-state"], "channel": "outside_gem",
                "effective_from": "2026-01-01", "effective_to": null, "source": source, "verified": false,
                "strength": "binding", "source_status": "in_force", "severity": "medium", "message": message})
        };
        let rows = t["rows"].as_array_mut().unwrap();
        rows.push(row("T-ROUTE", "route", "approval_required", "Needs approval."));
        rows.push(row("T-NOTE", "preference", "note", "Prefer local makers."));
    });
    let ask = |approvals| {
        let c = Choices { approvals, ..Choices::new("test-state", Channel::OutsideGem, Method::Bid, "2026-12-23") };
        check(&d, c).into_iter().filter(|x| x.level == Some(4)).map(|x| (x.rule, x.severity)).collect::<Vec<_>>()
    };
    let own = |id: &str, s: &str| (id.to_string(), s.to_string());
    assert_eq!(ask(vec![]), [own("T-ROUTE", "medium"), own("T-NOTE", "advisory")]);
    assert_eq!(ask(vec![Topic::Route]), [own("T-NOTE", "advisory")]);
}

#[test]
fn t12_no_new_row_is_verified_or_cited() {
    let d = data();
    assert!(new_rows(&d).iter().all(|r| !r.verified && r.strength == Strength::Binding && r.source_status == SourceStatus::InForce));
    let c = Choices { approvals: vec![], ..asks(&[EMD, FEE]) };
    let f = check(&d, c.clone());
    let own: Vec<_> = f.iter().filter(|x| x.level == Some(4)).collect();
    assert_eq!(own.len(), 5);
    assert!(own.iter().all(|x| x.reference.is_none() && x.verified == Some(false)));
    assert!(securities(&d, &project(c)).unwrap()[0].references.is_empty());
}

#[test]
fn t13_a_row_is_not_used_before_it_starts() {
    let d = data();
    let on = |date: &str| {
        let c = Choices { bid_date: date.into(), approvals: vec![], ..asks(&[EMD, FEE]) };
        let notes = securities(&d, &project(c.clone())).unwrap().remove(0).notes.len();
        notes + check(&d, c).iter().filter(|x| x.level == Some(4)).count()
    };
    assert_eq!(on("2020-03-18"), 0);
    assert_eq!(on("2020-03-19"), 5, "the 2020 policy, not yet the 2024 order");
    assert_eq!(on("2024-11-26"), 6);
}
