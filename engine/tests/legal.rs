//! Legal risk comments (TASK-L1, part 1). All rows, sources and texts in the tests are made up,
//! except where a test reads the rows of `data/legal_risks.json`.

use nivid_engine::*;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

/// The real data with other legal rows.
fn load(name: &str, rows: Value) -> Result<Data, String> {
    let to = std::env::temp_dir().join(format!("nivid-legal-{}-{name}", std::process::id()));
    fs::create_dir_all(&to).unwrap();
    for f in fs::read_dir(dir()).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()) {
        fs::copy(&f, to.join(f.file_name().unwrap())).unwrap();
    }
    let mut file: Value = serde_json::from_str(&fs::read_to_string(dir().join("legal_risks.json")).unwrap()).unwrap();
    file["rows"] = rows;
    fs::write(to.join("legal_risks.json"), file.to_string()).unwrap();
    Data::load(&to)
}

fn row(edit: Value) -> Value {
    let mut r = json!({
        "id": "LEG-90", "clause_type": "disputes", "point": "sample",
        "triggers": [{"kind": "text", "pattern": "(?i)\\bred clause\\b", "except": "(?i)\\bwith notice\\b"}],
        "category": "challenge", "severity": "high",
        "message": "A red clause.", "risk": "A court can strike it down.", "safer_wording": "Use a green clause.",
        "source": {"document": "Act X", "date": "2001-02-03", "para": "s. 7", "page": 4},
        "level": 0, "strength": "binding", "source_status": "in_force",
        "effective_from": "2020-01-01", "effective_to": null, "verified": false, "checked_by_lawyer": false
    });
    for (k, v) in edit.as_object().unwrap() {
        r[k] = v.clone();
    }
    r
}

fn project(rule_set: &str, channel: &str, edit: Value) -> Project {
    let mut p = json!({
        "value_cr": 5.0, "quantity": 10, "modules": [],
        "terms": {"rule_set": rule_set, "channel": channel, "method": "bid", "bid_date": "2026-12-23"}
    });
    for (k, v) in edit.as_object().unwrap() {
        p[k] = v.clone();
    }
    serde_json::from_value(p).unwrap()
}

fn run(d: &Data, p: Option<&Project>, text: &str) -> Vec<Finding> {
    check_legal(d, text, &LegalContext { project: p, kind: None, whole: true, findings: &[] }).unwrap()
}

// 1 and 2: every row of the data has a text that brings it up, and one that does not.
#[test]
fn each_row_fires_once_on_risky_words_and_never_on_safe_ones() {
    let d = Data::load(&dir()).unwrap();
    let cases: Value = serde_json::from_str(include_str!("legal_cases.json")).unwrap();
    let cases = cases.as_object().unwrap();
    let ids: Vec<&str> = d.legal.rows.iter().map(|r| r.id.as_str()).collect();
    let mut wrong = Vec::new();
    assert!(!ids.is_empty() && cases.keys().all(|k| ids.contains(&k.as_str())), "{ids:?}");
    for id in ids {
        let c = cases.get(id).unwrap_or_else(|| panic!("no case for {id}"));
        let p: Project = serde_json::from_value(c["project"].clone()).unwrap();
        let hits = |text: &Value, p: &Project, rules: &Value| {
            let text = text.as_str().unwrap();
            let mut found = check_text(&d, text);
            found.extend(check_figures(&d, p, &serde_json::from_value(rules.clone()).unwrap_or_default()));
            let context = LegalContext { project: Some(p), kind: c["type"].as_str(), whole: true, findings: &found };
            check_legal(&d, text, &context).unwrap().into_iter().filter(|f| f.rule == id).collect::<Vec<_>>()
        };
        for t in c["risky"].as_array().unwrap() {
            let f = hits(t, &p, &c["figures"]);
            if f.len() != 1 {
                wrong.push(format!("{id} is silent on: {t}"));
            }
            assert!(f.iter().all(|f| f.kind == Kind::Legal && !f.blocks_publish));
        }
        let safe: Project = serde_json::from_value(c.get("safe_project").unwrap_or(&c["project"]).clone()).unwrap();
        for t in c["safe"].as_array().unwrap() {
            if !hits(t, &safe, &Value::Null).is_empty() {
                wrong.push(format!("{id} fires on: {t}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_row_is_shown_once_and_says_how_often() {
    let d = load("once", json!([row(json!({}))])).unwrap();
    let f = run(&d, None, "A red clause here.\nOther text.\nAnother red clause.");
    assert_eq!(f.len(), 1);
    assert!(f[0].detail.contains("2 times"), "{}", f[0].detail);
    assert_eq!(f[0].at, Some(2..12));
    assert!(run(&d, None, "A red clause,\nbut with notice.").is_empty(), "the exception can stand in the next line");
}

// 4
#[test]
fn a_finding_of_a_rule_brings_its_legal_comment() {
    let d = load("finding", json!([row(json!({"triggers": [{"kind": "finding", "rules": ["R002"]}]}))])).unwrap();
    let p = project("central", "gem", json!({}));
    let figures = [("oem_turnover".to_string(), 1000.0)].into();
    let found = check_figures(&d, &p, &figures);
    assert!(found.iter().any(|f| f.rule == "R002"));
    let with = |findings: &[Finding]| check_legal(&d, "", &LegalContext { project: Some(&p), kind: None, whole: true, findings }).unwrap();
    assert_eq!(with(&found).len(), 1);
    assert!(with(&[]).is_empty());
}

// 5
#[test]
fn a_row_that_is_not_complete_stops_the_loading() {
    for field in ["source", "category", "severity", "level", "risk", "safer_wording", "triggers"] {
        let mut r = row(json!({}));
        r.as_object_mut().unwrap().remove(field);
        assert!(load(&format!("no-{field}"), json!([r])).is_err(), "{field}");
    }
    let bad = [
        json!({"category": "other"}), json!({"severity": "extreme"}), json!({"level": 9}), json!({"triggers": []}),
        json!({"source": {"document": "Act X", "date": "2001-02-30", "para": "s. 7", "page": 4}}),
        json!({"source": {"document": " ", "date": "2001-02-03", "para": "s. 7", "page": 4}}),
        json!({"effective_from": "soon"}), json!({"effective_to": "2019-01-01"}), json!({"surprise": 1}),
        json!({"triggers": [{"kind": "finding", "rules": ["R999"]}]}),
        json!({"triggers": [{"kind": "text", "pattern": "("}]}),
        json!({"applies_to": {"modules": ["no_such_module"]}}), json!({"applies_to": {"types": ["no_such_type"]}}),
        json!({"level": 4}), json!({"level": 5}), json!({"strength": "binding", "source_status": "obsolete"}),
        json!({"id": "R001"}),
    ];
    for (n, b) in bad.into_iter().enumerate() {
        assert!(load(&format!("bad-{n}"), json!([row(b.clone())])).is_err(), "{b}");
    }
    assert!(load("twice", json!([row(json!({})), row(json!({}))])).is_err());
}

// 6
#[test]
fn a_row_counts_only_while_it_is_in_force() {
    let p = project("central", "gem", json!({}));
    let hits = |name: &str, e: Value| run(&load(name, json!([row(e)])).unwrap(), Some(&p), "A red clause.").len();
    assert_eq!(hits("now", json!({})), 1);
    assert_eq!(hits("later", json!({"effective_from": "2027-05-01"})), 0);
    assert_eq!(hits("ended", json!({"effective_to": "2026-12-22"})), 0);
    assert_eq!(hits("last-day", json!({"effective_to": "2026-12-23"})), 1);
    // Without a project there is no bid date. A row of the future is not used.
    let d = load("future", json!([row(json!({"effective_from": "2099-01-01"}))])).unwrap();
    assert!(run(&d, None, "A red clause.").is_empty());
}

// 7
#[test]
fn the_source_of_an_unverified_row_is_not_shown() {
    let p = project("central", "gem", json!({}));
    let of = |name: &str, e: Value| run(&load(name, json!([row(e)])).unwrap(), Some(&p), "A red clause.").remove(0);
    let open = serde_json::to_string(&of("open", json!({}))).unwrap();
    assert!(!open.contains("Act X") && !open.contains("s. 7") && !open.contains("2001"), "{open}");
    assert!(of("open-level", json!({"level": 3})).level_label.is_none(), "the name of the level names documents");
    let seen = of("seen", json!({"verified": true}));
    assert_eq!(seen.reference.as_deref(), Some("Act X (2001-02-03), s. 7, page 4"));
    // A suggestion does not name it either.
    let state = project("up", "outside_gem", json!({}));
    let d = load("open-state", json!([row(json!({"level": 3}))])).unwrap();
    let f = serde_json::to_string(&run(&d, Some(&state), "A red clause.")).unwrap();
    assert!(!f.contains("Act X"), "{f}");
}

// 8 and 25
#[test]
fn a_central_order_only_suggests_to_a_state_that_has_not_adopted_it() {
    let d = load("force", json!([row(json!({"level": 3}))])).unwrap();
    let one = |p: Option<&Project>| run(&d, p, "A red clause.").remove(0);
    let central = one(Some(&project("central", "outside_gem", json!({}))));
    assert!(central.severity == "high" && central.label.is_none());
    let state = one(Some(&project("up", "outside_gem", json!({}))));
    assert!(state.severity == "suggestion" && state.label.is_some() && state.kind == Kind::Legal);
    let open = one(None);
    assert_eq!(open.severity, "suggestion");
    assert!(open.label.as_ref().is_some_and(|l| l.contains("does not know the buyer")) && state.label != open.label, "{:?}", open.label);
    // The law and the terms of GeM bind every buyer.
    let d = load("force-law", json!([row(json!({}))])).unwrap();
    assert_eq!(run(&d, Some(&project("up", "outside_gem", json!({}))), "A red clause.")[0].severity, "high");
    let d = load("force-gem", json!([row(json!({"level": 1}))])).unwrap();
    assert_eq!(run(&d, Some(&project("up", "gem", json!({}))), "A red clause.")[0].severity, "high");
    assert!(run(&d, Some(&project("up", "outside_gem", json!({}))), "A red clause.").is_empty(), "GeM's terms say nothing elsewhere");
}

// 9
#[test]
fn guidance_gives_way_to_a_binding_row_on_the_same_point() {
    let old = json!({"id": "LEG-91", "level": 5, "strength": "advisory", "severity": "advisory", "triggers": [{"kind": "text", "pattern": "clause"}]});
    let p = project("central", "gem", json!({}));
    let ids = |name: &str, rows: Value, text: &str| run(&load(name, rows).unwrap(), Some(&p), text).into_iter().map(|f| f.rule).collect::<Vec<_>>();
    assert_eq!(ids("same", json!([row(json!({})), row(old.clone())]), "A red clause."), ["LEG-90"]);
    assert!(ids("silent", json!([row(json!({})), row(old.clone())]), "A blue clause.").is_empty(), "the binding row covers the point");
    let mut other = old;
    other["point"] = json!("other");
    assert_eq!(ids("other", json!([row(json!({})), row(other)]), "A red clause."), ["LEG-90", "LEG-91"]);
}

// 10
#[test]
fn text_without_a_risk_has_no_legal_comment() {
    let d = Data::load(&dir()).unwrap();
    assert!(run(&d, None, "The bidder supplies ten chairs.").is_empty());
}

// 11 and 12
#[test]
fn a_missing_clause_is_told_only_for_a_whole_document_that_needs_it() {
    let needs = json!({"triggers": [{"kind": "missing", "about": "(?i)labour law"}], "applies_to": {"types": ["facility"], "modules": ["manpower"]}});
    let d = load("missing", json!([row(needs)])).unwrap();
    let staff = project("central", "gem", json!({"modules": ["manpower"]}));
    let goods = project("central", "gem", json!({}));
    let hits = |p: &Project, kind: Option<&str>, whole: bool, text: &str| check_legal(&d, text, &LegalContext { project: Some(p), kind, whole, findings: &[] }).unwrap().len();
    assert_eq!(hits(&staff, None, true, "Staff are supplied."), 1);
    assert_eq!(hits(&staff, None, false, "Staff are supplied."), 0);
    assert_eq!(hits(&staff, None, true, "The contractor follows labour law."), 0);
    assert_eq!(hits(&goods, Some("goods"), true, "Chairs."), 0);
    assert_eq!(hits(&goods, Some("facility"), true, "Cleaning."), 1);
    let mut support = goods.clone();
    support.warranty_support = Some(true);
    assert_eq!(hits(&support, Some("goods"), true, "Chairs."), 1, "staff during the warranty count");
    assert!(run(&d, None, "Anything.").is_empty(), "nothing is known about the bid");
    // A line of the table of contents is not a clause.
    assert_eq!(hits(&staff, None, true, "CONTENTS\n1. Labour law ........ 4\n2. Scope ........ 5\n\n2. Scope\nStaff are supplied."), 1);
}

#[test]
fn a_figure_of_the_project_is_compared_with_the_row() {
    let d = load("figure", json!([row(json!({"triggers": [{"kind": "figure", "figure": "payment_days", "above": 45}]}))])).unwrap();
    let hits = |days: Value| {
        let mut p = json!({"value_cr": 5.0, "quantity": 1, "terms": {"rule_set": "central", "channel": "gem", "method": "bid", "bid_date": "2026-12-23"}});
        p["terms"]["payment_days"] = days;
        run(&d, Some(&serde_json::from_value(p).unwrap()), "").len()
    };
    assert_eq!((hits(json!(46)), hits(json!(45)), hits(json!(null))), (1, 0, 0));
}

#[test]
fn a_form_that_the_bidder_fills_in_is_left_out() {
    let d = load("form", json!([row(json!({}))])).unwrap();
    let text = "FORM 1: DECLARATION BY THE BIDDER\nWe accept the red clause.\nName: ____________\nSignature: ____________";
    assert!(run(&d, None, text).is_empty());
}

// 13 and 14
#[test]
fn only_high_points_go_to_the_legal_cell() {
    let d = load("vetting", json!([row(json!({})), row(json!({"id": "LEG-91", "point": "b", "severity": "medium"}))])).unwrap();
    let mut all = run(&d, None, "A red clause.");
    all.extend(check_text(&d, "the the"));
    assert_eq!(legal_vetting(&all).iter().map(|f| f.rule.as_str()).collect::<Vec<_>>(), ["LEG-90"]);
    assert!(legal_vetting(&all[1..]).is_empty());
}

// 16
#[test]
fn other_checks_do_not_change() {
    let (with, without) = (Data::load(&dir()).unwrap(), load("none", json!([])).unwrap());
    let p = project("central", "gem", json!({}));
    let text = "The the sole arbitrator is appointed by the purchaser. ____";
    assert_eq!(check_text(&with, text), check_text(&without, text));
    assert_eq!(check_document(&with, Some(&p), text).unwrap(), check_document(&without, Some(&p), text).unwrap());
    assert_eq!(check_terms(&with, &p).unwrap(), check_terms(&without, &p).unwrap());
    assert_eq!(serde_json::to_string(&compute(&with, &p)).unwrap(), serde_json::to_string(&compute(&without, &p)).unwrap());
    assert!(run(&without, Some(&p), text).is_empty());
}

#[test]
fn no_row_is_marked_as_verified_or_reads_like_a_verdict() {
    let d = Data::load(&dir()).unwrap();
    for r in &d.legal.rows {
        assert!(!r.verified && !r.checked_by_lawyer, "{}: only the owner sets this", r.id);
        assert!(!r.to_check.trim().is_empty(), "{}", r.id);
        for s in [&r.message, &r.risk, &r.safer_wording] {
            assert!(!s.contains('\u{20b9}') && !s.to_lowercase().contains("illegal"), "{}: {s}", r.id);
        }
    }
}

/// The sections that the rows name are sections of the master skeleton.
#[test]
fn each_row_names_a_known_section() {
    let d = Data::load(&dir()).unwrap();
    let skeleton: Value = serde_json::from_str(&fs::read_to_string(dir().join("templates/master-skeleton.json")).unwrap()).unwrap();
    let known: Vec<&str> = skeleton["parts"].as_array().unwrap().iter().flat_map(|p| p["sections"].as_array().unwrap()).filter_map(|s| s["id"].as_str()).collect();
    for r in &d.legal.rows {
        assert!(known.contains(&r.clause_type.as_str()), "{}: {}", r.id, r.clause_type);
    }
}

/// Nivid's own clauses must not bring up a high legal point.
#[test]
fn a_draft_of_nivid_has_no_high_legal_point() {
    let d = Data::load(&dir()).unwrap();
    let t = Templates::load(&d, &dir()).unwrap();
    for (set, channel, value) in [("central", "gem", 0.7), ("central", "gem", 40.0), ("central", "outside_gem", 5.0), ("up", "outside_gem", 40.0), ("up", "gem", 5.0)] {
        let p = project(set, channel, json!({"value_cr": value, "warranty_months": 36, "delivery_days": 90, "modules": ["installation", "om", "manpower", "software"], "document": {"type": "turnkey", "values": {}}}));
        // The draft runs the legal check itself, with what its other checks found.
        let f: Vec<_> = draft(&d, &t, &p, None).unwrap().findings.into_iter().filter(|f| f.kind == Kind::Legal && f.severity == "high").map(|f| (f.rule, f.detail)).collect();
        assert!(f.is_empty(), "{set} {channel} {value}: {f:?}");
    }
}

// 25
#[test]
fn the_order_on_arbitration_binds_on_gem_and_only_suggests_to_a_state_elsewhere() {
    let d = Data::load(&dir()).unwrap();
    let text = "All disputes under this contract shall be referred to arbitration.";
    let one = |set: &str, channel: &str| run(&d, Some(&project(set, channel, json!({}))), text).into_iter().filter(|f| f.message.contains("arbitration")).map(|f| (f.rule, f.severity)).collect::<Vec<_>>();
    assert_eq!(one("up", "gem"), [("LEG-17".into(), "medium".into())]);
    assert_eq!(one("up", "outside_gem"), [("LEG-02".into(), "suggestion".into())]);
    assert_eq!(one("central", "outside_gem"), [("LEG-02".into(), "medium".into())]);
}

// ---------- what makes words safe ----------

fn sample(name: &str, trigger: Value, more: Value) -> Data {
    let mut r = row(json!({"triggers": [trigger]}));
    more.as_object().unwrap().iter().for_each(|(k, v)| r[k] = v.clone());
    load(name, json!([r])).unwrap()
}

#[test]
fn words_that_change_the_meaning_count_only_in_the_same_sentence() {
    let d = sample("unless", json!({"kind": "text", "pattern": "red clause", "unless": "(?i)\\bno\\b"}), json!({}));
    let n = |t: &str| run(&d, None, t).len();
    assert_eq!(n("There is no red clause."), 0);
    assert_eq!(n("There is a red clause. There is no fee."), 1);
    assert_eq!(n("There is a red clause.\nThere is no fee."), 1);
    assert_eq!(n("There is no red clause. There is a red clause."), 1, "each sentence is read on its own");
    // The full stop of "Rs." does not end the sentence.
    assert_eq!(n("With no fee of Rs. 5 for a red clause."), 0);
}

#[test]
fn a_safeguard_after_without_does_not_count() {
    let d = sample("denial", json!({"kind": "text", "pattern": "red clause", "except": "(?i)\\bnotice\\b"}), json!({}));
    let n = |t: &str| run(&d, None, t).len();
    assert_eq!(n("A red clause after a notice."), 0);
    assert_eq!(n("A red clause without any notice."), 1);
    assert_eq!(n("Without delay, a notice is sent before the red clause."), 0, "the denial ends at the comma");
    assert_eq!(n("A red clause.\n1\n2\n3\nA notice."), 1, "it stands too far away");
}

#[test]
fn a_clause_that_settles_the_point_can_stand_anywhere() {
    let figure = json!({"kind": "figure", "figure": "payment_days", "above": 45});
    let d = sample("settled", figure, json!({"settled_by": "small firms are paid in 45 days"}));
    let mut p = project("central", "gem", json!({}));
    p.terms.as_mut().unwrap().payment_days = Some(60);
    assert_eq!(run(&d, Some(&p), "Scope.").len(), 1);
    assert!(run(&d, Some(&p), "Scope.\n1\n2\n3\n4\nAll small firms are paid in 45 days.").is_empty());
}

#[test]
fn a_sentence_over_two_lines_is_read_as_one() {
    let d = sample("lines", json!({"kind": "text", "pattern": "red clause"}), json!({}));
    let text = "This is a red\nclause of the bid.\nEnd.";
    let f = run(&d, None, text);
    assert_eq!(f.len(), 1);
    assert_eq!(&text[f[0].at.clone().unwrap()], "red\nclause");
    assert_eq!(run(&d, None, "Colour: red\r\n\r\nclause of the bid").len(), 0, "an empty line ends it");
    assert!(run(&d, None, "Colour is red.\nclause of the bid").is_empty());
    assert!(run(&d, None, "Red | red\nclause | none").is_empty(), "rows of a table stay apart");
}

#[test]
fn an_unknown_type_is_told() {
    let d = Data::load(&dir()).unwrap();
    assert!(check_legal(&d, "", &LegalContext { project: None, kind: Some("no_such_type"), whole: true, findings: &[] }).is_err());
}

#[test]
fn odd_text_does_not_stop_the_check() {
    let d = Data::load(&dir()).unwrap();
    for t in ["", "\n\n", ".", ";;;. . .", "\u{0939}\u{093f}\u{0928}\u{094d}\u{0926}\u{0940} blacklisted.\u{0964} \u{1f600} shall be\r\nblacklisted", "a\u{a0}b.\u{a0}\u{20b9}"] {
        run(&d, None, t);
    }
}
