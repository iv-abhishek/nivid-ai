//! Binding rules decide. Obsolete or guidance documents only suggest: they never warn or block.

use nivid_engine::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const TODAY: &str = "2026-12-23";
/// A made-up guidance document, so the tests hold for any such document.
const GUIDE: &str = "Test Guide 1999";
const LABEL: &str = "Suggestion \u{2013} based on Test Guide 1999 (obsolete), for guidance only. Not a binding rule.";

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

/// The seed data with one file changed by `edit`.
fn load_with(name: &str, file: &str, edit: impl Fn(&mut Value)) -> Result<Data, String> {
    let dir = std::env::temp_dir().join(format!("nivid-strength-{name}-{}", std::process::id()));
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

/// A state row in force on every route, or an advisory one. `more` adds or replaces fields.
fn row(id: &str, strength: &str, more: Value) -> Value {
    let status = if strength == "advisory" { "obsolete" } else { "in_force" };
    let mut r = json!({
        "id": id, "topic": "pbg", "level": if strength == "advisory" { 5 } else { 4 }, "rule_sets": ["up"], "strength": strength, "source_status": status,
        "effective_from": "2026-01-01", "effective_to": null,
        "source": {"document": GUIDE, "date": "1999-01-01", "para": "1", "page": 7},
        "verified": false, "severity": "high", "message": format!("Message of {id}.")
    });
    more.as_object().unwrap().iter().for_each(|(k, v)| r[k] = v.clone());
    r
}

/// The findings of a table that holds only `rows`.
fn findings(name: &str, rows: &[Value], c: Choices) -> Vec<Finding> {
    let d = load_with(name, "terms.json", |t| t["rows"] = json!(rows)).unwrap();
    check_terms(&d, &Project { value_cr: 1.0, quantity: 10.0, terms: Some(c), ..Default::default() }).unwrap()
}

fn ids(f: &[Finding]) -> Vec<&str> {
    f.iter().map(|x| x.rule.as_str()).collect()
}

fn choices() -> Choices {
    Choices { supply: Some(Supply::Goods), ..Choices::new("up", Channel::OutsideGem, Method::Bid, TODAY) }
}

fn pbg(pct: f64) -> Choices {
    Choices { pbg_pct: Some(pct), ..choices() }
}

#[test]
fn a_row_without_a_strength_or_source_status_is_refused() {
    for (file, list) in [("terms.json", "rows"), ("rules.json", "rules")] {
        for field in ["strength", "source_status"] {
            let missing = load_with(&format!("no-{field}-{list}"), file, |t| drop(t[list][0].as_object_mut().unwrap().remove(field)));
            assert!(missing.unwrap_err().contains(field), "{file} without {field}");
            let wrong = load_with(&format!("bad-{field}-{list}"), file, |t| t[list][0][field] = json!("maybe"));
            assert!(wrong.is_err(), "{file} with a wrong {field}");
        }
        let obsolete = load_with(&format!("obsolete-{list}"), file, |t| t[list][0]["source_status"] = json!("obsolete"));
        assert!(obsolete.is_err(), "{file}: an obsolete document cannot be binding");
    }
}

#[test]
fn an_advisory_row_outside_its_range_only_suggests() {
    let guide = [row("A", "advisory", json!({"kind": "range", "min_pct": 5, "max_pct": 5}))];
    let f = findings("outside", &guide, pbg(3.0));
    let a = f.iter().find(|x| x.rule == "A").expect("the suggestion is shown");
    assert_eq!((a.severity.as_str(), a.label.as_deref(), a.blocks_publish), ("suggestion", Some(LABEL), false));
    assert_eq!((a.verified, &a.reference), (Some(false), &None), "not verified, so no citation");
    assert_eq!(a.detail, "PBG is 3%. Suggested: 5%.");
    assert!(!ids(&findings("inside", &guide, pbg(5.0))).contains(&"A"), "nothing to suggest");
}

#[test]
fn an_advisory_row_is_shown_where_no_binding_rule_covers_the_point() {
    let guide = [row("A", "advisory", json!({"kind": "range", "min_pct": 5, "max_pct": 5}))];
    assert_eq!(ids(&findings("alone", &guide, choices())), ["A"]);
    // The point still has no rule, and the engine keeps saying so.
    let f = findings("alone-set", &guide, pbg(3.0));
    assert_eq!(ids(&f), ["NO-RULE", "A"]);
    // It never becomes the range or the figure.
    let d = load_with("alone-figure", "terms.json", |t| t["rows"] = json!(guide)).unwrap();
    let s = &securities(&d, &Project { value_cr: 1.0, terms: Some(choices()), ..Default::default() }).unwrap()[1];
    assert_eq!((s.status, s.min_pct, s.max_pct, s.rows.len()), (Status::NoRule, None, None, 0));
}

/// Pairs on one point: the advisory row, the binding row, and whether the advisory row may show.
#[test]
fn a_binding_rule_always_wins() {
    let all = Choices {
        payment_days: Some(90),
        advance: Some(Advance { payee: Payee::Private, pct: Some(90.0), months: None, guarantee: false }),
        ra: Some(true),
        ra_rule: Some(RaRule::Half),
        ..choices()
    };
    let unfit = |id: &str| Choices { ra_conditions: BTreeMap::from([(id.to_string(), false)]), ..all.clone() };
    let (unfit_a, unfit_b) = (unfit("a"), unfit("b"));
    let no_ra = Choices { ra: None, ..all.clone() };
    let range = |lo: f64, hi: f64| json!({"kind": "range", "min_pct": lo, "max_pct": hi});
    let usual = |pct: f64, above: bool| json!({"kind": "usual_rate", "pct": pct, "only_above": above});
    let days = |n: u32| json!({"kind": "validity", "days": n, "beyond": "obligations"});
    let pay = |n: u32| json!({"topic": "payment", "kind": "pay_within", "days": n});
    let advance = |x: f64| json!({"topic": "payment", "kind": "advance_limit", "payee": "private", "max_pct": x});
    let months = |x: f64| json!({"topic": "payment", "kind": "advance_limit", "payee": "private", "max_months": x});
    let ra = |x: f64| json!({"topic": "ra", "kind": "ra_required_above", "above_cr": x});
    let suits = |id: &str| json!({"topic": "ra", "kind": "ra_conditions", "conditions": [{"id": id, "label": "x"}]});
    let half = |n: u32| json!({"topic": "ra", "kind": "ra_select", "rule": "half", "all_up_to": n, "share": 0.5, "notes": []});
    let note = json!({"kind": "note"});
    let none = json!({"kind": "not_due"});
    let small = |x: f64| json!({"kind": "none_below", "below_cr": x});
    for (i, (guide, rule, shown, c)) in [
        (range(5.0, 5.0), range(3.0, 5.0), true, &all),
        (range(5.0, 10.0), range(3.0, 5.0), false, &all),
        (range(1.0, 5.0), range(3.0, 5.0), false, &all),
        (range(5.0, 5.0), usual(3.0, false), false, &all),
        (range(3.0, 3.0), usual(3.0, false), true, &all),
        (range(2.0, 3.0), usual(3.0, true), true, &all),
        (usual(5.0, false), range(3.0, 5.0), true, &all),
        (usual(5.0, true), range(3.0, 5.0), false, &all),
        (range(5.0, 5.0), none.clone(), false, &all),
        (days(30), none.clone(), false, &all),
        (none.clone(), range(3.0, 5.0), false, &all),
        (none.clone(), days(60), false, &all),
        (none.clone(), small(0.05), false, &all),
        (none.clone(), small(2.0), true, &all),
        (days(30), days(60), false, &all),
        (days(60), days(60), true, &all),
        (note.clone(), range(3.0, 5.0), false, &all),
        (pay(30), pay(10), false, &all),
        (pay(10), pay(30), true, &all),
        (advance(40.0), advance(30.0), false, &all),
        (advance(20.0), advance(30.0), true, &all),
        (months(6.0), advance(30.0), false, &all),
        (ra(0.5), ra(0.1), false, &no_ra),
        (ra(0.1), ra(0.1), true, &no_ra),
        (suits("a"), suits("a"), true, &unfit_a),
        (suits("b"), suits("a"), false, &unfit_b),
        (suits("a"), ra(0.1), false, &unfit_a),
        (half(5), half(3), false, &all),
        (half(3), half(3), true, &all),
    ]
    .into_iter()
    .enumerate()
    {
        let rows = [row("A", "advisory", guide.clone()), row("B", "binding", rule.clone())];
        let f = findings(&format!("pair-{i}"), &rows, c.clone());
        assert_eq!(ids(&f).contains(&"A"), shown, "case {i}: {guide} against {rule}");
        // Without the binding rule the same row is shown, so it was hidden only by that rule.
        assert!(ids(&findings(&format!("solo-{i}"), &rows[..1], c.clone())).contains(&"A"), "case {i} alone");
        assert!(f.iter().filter(|x| x.rule == "A").all(|x| x.severity == "suggestion" && !x.blocks_publish), "case {i}");
    }
}

/// The number of bidders that go to RA comes from binding rules only.
#[test]
fn an_advisory_row_never_sets_the_ra_count() {
    let select = json!({"topic": "ra", "kind": "ra_select", "rule": "half", "all_up_to": 3, "share": 0.5, "notes": []});
    for (strength, counted) in [("advisory", false), ("binding", true)] {
        let d = load_with(&format!("ra-count-{strength}"), "terms.json", |t| t["rows"] = json!([row("A", strength, select.clone())])).unwrap();
        let p = Project { value_cr: 1.0, terms: Some(Choices { ra_rule: Some(RaRule::Half), ..choices() }), ..Default::default() };
        assert_eq!(ra_shortlist(&d, &p, 7).unwrap().is_some(), counted, "{strength}");
    }
}

#[test]
fn a_verified_advisory_row_gets_its_citation_but_stays_a_suggestion() {
    let guide = [row("A", "advisory", json!({"kind": "range", "min_pct": 5, "max_pct": 5, "verified": true}))];
    let f = findings("verified", &guide, choices());
    assert_eq!(f[0].severity, "suggestion");
    assert!(f[0].reference.as_ref().unwrap().contains("page 7"));
}

#[test]
fn guidance_that_is_not_obsolete_is_labelled_so() {
    let guide = [row("A", "advisory", json!({"kind": "note", "source_status": "in_force"}))];
    let f = findings("guidance", &guide, choices());
    assert_eq!(f[0].label.as_deref(), Some("Suggestion \u{2013} based on Test Guide 1999, for guidance only. Not a binding rule."));
}

/// The text and figure rules in `rules.json` follow the same handling.
#[test]
fn an_advisory_row_never_blocks_the_publish_copy() {
    let guide = json!({"level": 5, "strength": "advisory", "source_status": "obsolete", "document": GUIDE});
    let soften = |r: &mut Value| guide.as_object().unwrap().iter().for_each(|(k, v)| r[k] = v.clone());
    let find = |t: &mut Value, id: &str| t["rules"].as_array().unwrap().iter().position(|r| r["id"] == id).unwrap();
    let hindi = "निविदा";
    let d = Data::load(&data_dir()).unwrap();
    assert!(check_text(&d, hindi)[0].blocks_publish, "the binding rule blocks");
    let d = load_with("text", "rules.json", |t| {
        let i = find(t, "R012");
        soften(&mut t["rules"][i]);
    })
    .unwrap();
    let f = check_text(&d, hindi);
    assert_eq!((f[0].severity.as_str(), f[0].blocks_publish, f[0].label.as_deref()), ("suggestion", false, Some(LABEL)));
    assert!(load_with("no-document", "rules.json", |t| {
        t["rules"][0]["strength"] = json!("advisory");
        t["rules"][0]["level"] = json!(5);
    })
    .is_err(), "a suggestion must say what it is based on");

    // On one figure, an advisory limit shows only if it is the binding limit too.
    for (limit, shown) in [(0.5, false), (1.0, true)] {
        let d = load_with(&format!("figure-{limit}"), "rules.json", |t| {
            let i = find(t, "R001");
            let mut copy = t["rules"][i].clone();
            soften(&mut copy);
            copy["id"] = json!("A");
            copy["limit"] = json!(limit);
            t["rules"].as_array_mut().unwrap().push(copy);
        })
        .unwrap();
        let p = Project { value_cr: 10.0, quantity: 10.0, ..Default::default() };
        let f = check_figures(&d, &p, &BTreeMap::from([("bidder_turnover".to_string(), 20.0)]));
        assert_eq!(ids(&f).contains(&"A"), shown, "limit {limit}");
        assert!(ids(&f).contains(&"R001"));
    }
}

// ---------- the real table ----------

#[test]
fn obsolete_documents_in_the_table_only_suggest() {
    let d = Data::load(&data_dir()).unwrap();
    let old: Vec<_> = d.terms.rows.iter().filter(|r| r.source_status == SourceStatus::Obsolete).collect();
    assert!(old.len() > 5);
    assert!(old.iter().all(|r| r.strength == Strength::Advisory && !r.verified));
    // A choice far from the guidance on every point.
    let c = Choices {
        emd_pct: Some(9.0),
        pbg_pct: Some(9.0),
        payment_days: Some(90),
        advance: Some(Advance { payee: Payee::Private, pct: Some(90.0), months: None, guarantee: false }),
        ..choices()
    };
    let f = check_terms(&d, &Project { value_cr: 1.0, quantity: 10.0, terms: Some(c.clone()), ..Default::default() }).unwrap();
    let from_old: Vec<_> = f.iter().filter(|x| old.iter().any(|r| r.id == x.rule)).collect();
    assert!(from_old.len() > 5);
    assert!(from_old.iter().all(|x| x.severity == "suggestion" && !x.blocks_publish && x.reference.is_none()));
    let label = from_old[0].label.as_deref().unwrap();
    assert_eq!(label, "Suggestion \u{2013} based on UP Procurement Manual 2016 (obsolete), for guidance only. Not a binding rule.");
    // On GeM the binding rules cover the ground, and services are outside the document.
    for other in [Choices { channel: Channel::Gem, ..c.clone() }, Choices { supply: Some(Supply::Services), ..c }] {
        let f = check_terms(&d, &Project { value_cr: 1.0, quantity: 10.0, terms: Some(other), ..Default::default() }).unwrap();
        assert!(!f.iter().any(|x| old.iter().any(|r| r.id == x.rule)));
    }
}

/// Documents are data. The engine must not know any of them by name.
#[test]
fn the_engine_names_no_document() {
    let d = Data::load(&data_dir()).unwrap();
    let mut paths = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    let mut files = 0;
    while let Some(path) = paths.pop() {
        if path.is_dir() {
            paths.extend(std::fs::read_dir(path).unwrap().map(|f| f.unwrap().path()));
            continue;
        }
        files += 1;
        let text = std::fs::read_to_string(path).unwrap().to_lowercase();
        for r in &d.terms.rows {
            assert!(!text.contains(&r.source.document.to_lowercase()), "{}", r.source.document);
        }
        assert!(!text.contains("manual"));
    }
    assert!(files > 10, "{files}");
}

#[test]
fn a_binding_note_hides_advice_on_the_same_point_or_an_unnamed_one() {
    let note = |id: &str, strength: &str, point: Option<&str>| {
        row(id, strength, json!({"kind": "note", "point": point}))
    };
    for (n, (a, b, shown)) in [(Some("x"), Some("y"), true), (Some("x"), Some("x"), false), (None, Some("x"), false), (Some("x"), None, false), (None, None, false)].into_iter().enumerate() {
        let f = findings(&format!("point-{n}"), &[note("A", "advisory", a), note("B", "binding", b)], choices());
        assert_eq!(ids(&f).contains(&"A"), shown, "{a:?} {b:?}");
    }
}
