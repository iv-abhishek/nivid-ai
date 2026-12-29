//! Templates by tier (TASK-008). Numbers follow the task's test table.
//! Every figure in a test project is made up. Nothing here comes from a real bid.

use nivid_engine::*;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const TIERS: [(&str, f64); 5] = [("T1", 0.7), ("T2", 2.0), ("T3", 4.0), ("T4", 8.0), ("T5", 40.0)];
const TYPES: [&str; 2] = ["goods", "turnkey"];

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn data() -> Data {
    Data::load(&data_dir()).unwrap()
}

fn templates(d: &Data) -> Templates {
    Templates::load(d, &data_dir()).unwrap()
}

fn read(name: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(data_dir().join(name)).unwrap()).unwrap()
}

/// The data with one file edited, loaded from a copy.
fn load_with(name: &str, file: &str, edit: impl Fn(&mut Value)) -> Result<(Data, Templates), String> {
    // Tests run side by side, so each call has a folder of its own, also when two use the same name.
    static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let run = RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("nivid-draft-{name}-{}-{run}", std::process::id()));
    std::fs::create_dir_all(dir.join("templates")).unwrap();
    for sub in ["", "templates"] {
        for f in std::fs::read_dir(data_dir().join(sub)).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()) {
            std::fs::copy(&f, dir.join(sub).join(f.file_name().unwrap())).unwrap();
        }
    }
    let path = dir.join(file);
    let mut v: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    edit(&mut v);
    std::fs::write(&path, v.to_string()).unwrap();
    let loaded = Data::load(&dir).and_then(|d| Templates::load(&d, &dir).map(|t| (d, t)));
    std::fs::remove_dir_all(&dir).unwrap();
    loaded
}

fn sections() -> Vec<Value> {
    let f = read("templates/sections.json");
    f["parts"].as_array().unwrap().iter().flat_map(|p| p["sections"].as_array().unwrap().clone()).collect()
}

fn list(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().map(|x| x.as_str().unwrap().to_string()).collect()).unwrap_or_default()
}

/// The text of a clause. A paragraph with a condition is an object.
fn paragraphs(clause: &Value) -> Vec<String> {
    let text = |p: &Value| p.as_str().or(p["text"].as_str()).map_or_else(|| [list(&p["columns"]), list(&p["rows"])].concat().join(" "), Into::into);
    let all = clause["text"].as_array().unwrap();
    all.iter().map(text).chain(all.iter().filter_map(|p| p["without"].as_str().map(Into::into))).collect()
}

fn all_modules() -> Vec<String> {
    read("modules.json")["modules"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_string()).collect()
}

fn project(kind: &str, value: f64, modules: &[String]) -> Value {
    json!({"value_cr": value, "quantity": 120, "items": {"Item A": 120}, "warranty_months": 24, "delivery_days": 45, "modules": modules,
        "terms": {"rule_set": "central", "channel": "gem", "method": "bid", "bid_date": "2026-12-23", "bid_validity_days": 60,
                  "emd_pct": 2, "pbg_pct": 4, "payment_days": 9, "ra": false, "main_place": "Town A"},
        "document": {"type": kind, "values": {"bid_title": "Supply of Item A"}}})
}

fn make_with(d: &Data, t: &Templates, p: Value) -> Draft {
    draft(d, t, &serde_json::from_value(p).unwrap(), None).unwrap()
}

fn make(p: Value) -> Draft {
    let d = data();
    make_with(&d, &templates(&d), p)
}

fn small(kind: &str) -> Value {
    let mut p = project(kind, 0.004, &[]);
    p["small_purchase"] = json!(true);
    p["terms"]["method"] = json!("l1");
    p
}

fn ids(x: &Draft) -> Vec<String> {
    x.sections().map(|s| s.id.clone()).collect()
}

fn is_form(id: &str) -> bool {
    id.starts_with("form_")
}

fn section<'a>(x: &'a Draft, id: &str) -> &'a DraftSection {
    x.sections().find(|s| s.id == id).unwrap_or_else(|| panic!("no section {id}"))
}

fn body(x: &Draft, id: &str) -> String {
    section(x, id).body.join("\n")
}

/// What a section's data says about a tier, type and set of modules.
fn fits(s: &Value, tier: &str, kind: &str, modules: &[String]) -> bool {
    let need = list(&s["modules"]);
    let has = |m: &String| modules.contains(m);
    let modules_fit = need.is_empty() || if s["all_modules"] == true { need.iter().all(has) } else { need.iter().any(has) };
    let with = list(&s["only_with"]);
    let company = with.is_empty() || sections().iter().any(|o| with.iter().any(|w| o["id"] == w.as_str()) && fits(o, tier, kind, modules));
    list(&s["tiers"]).contains(&tier.to_string()) && list(&s["types"]).contains(&kind.to_string()) && modules_fit && company
}

// 1
#[test]
fn each_tier_has_exactly_its_sections_in_order_and_without_a_gap() {
    let d = data();
    let t = templates(&d);
    for kind in TYPES {
        for modules in [vec![], all_modules()] {
            for (tier, value) in TIERS {
                let x = make_with(&d, &t, project(kind, value, &modules));
                assert_eq!(x.tier, tier);
                let all = sections();
                let body_ids: Vec<String> = ids(&x).into_iter().filter(|i| !is_form(i)).collect();
                let want: Vec<String> = all.iter().filter(|s| fits(s, tier, kind, &modules)).map(|s| s["id"].as_str().unwrap().to_string()).filter(|i| !is_form(i)).collect();
                assert_eq!(body_ids, want, "{kind} {tier}");
                let order: Vec<usize> = ids(&x).iter().map(|i| all.iter().position(|s| s["id"] == i.as_str()).unwrap()).collect();
                assert!(order.is_sorted(), "{kind} {tier}");
                numbered_without_gap(&x);
            }
        }
    }
}

fn numbered_without_gap(x: &Draft) {
    let (mut annexure, mut schedule, mut part_no) = (0, 0, 0);
    for part in &x.parts {
        assert!(!part.sections.is_empty(), "an empty part: {}", part.title);
        let mut n = 0;
        for s in &part.sections {
            if s.id == "cover" {
                assert_eq!(s.number, "");
            } else if is_form(&s.id) {
                annexure += 1;
                assert_eq!(s.number, format!("Annexure {annexure}"));
            } else if s.number.starts_with("Schedule") {
                assert_eq!(s.number, format!("Schedule {}", (b'A' + schedule) as char));
                schedule += 1;
            } else {
                if n == 0 {
                    part_no += 1;
                }
                n += 1;
                assert_eq!(s.number, format!("{part_no}.{n}"));
            }
        }
    }
}

// 2
#[test]
fn a_smaller_tier_has_no_core_section_that_a_larger_one_lacks() {
    let sets: Vec<BTreeSet<String>> = TIERS.iter().map(|(_, v)| ids(&make(project("goods", *v, &[]))).into_iter().collect()).collect();
    for w in sets.windows(2) {
        assert!(w[0].is_subset(&w[1]), "{:?}", w[0].difference(&w[1]).collect::<Vec<_>>());
        assert!(w[0].len() < w[1].len());
    }
}

// 3
#[test]
fn the_smallest_purchase_gets_its_five_parts_on_two_pages() {
    for kind in TYPES {
        let x = make(small(kind));
        assert_eq!(x.tier, "T0");
        assert_eq!(ids(&x), ["requirement_note", "schedule_specs", "delivery", "warranty", "short_atc"]);
        let numbers: Vec<&str> = x.sections().map(|s| s.number.as_str()).collect();
        assert_eq!(numbers, ["1", "2", "3", "4", "5"]);
        assert!(!x.text().contains("Annexure") && !x.text().contains("Schedule "), "{}", x.text());
        assert!(x.words <= x.page_words, "{} words, {} fit", x.words, x.page_words);
        assert!(body(&x, "warranty").contains("24 months"), "the period is nowhere else in this tier");
    }
}

// 4, 5
#[test]
fn the_largest_tier_has_every_section_that_fits_and_none_of_a_module_not_ticked() {
    let skeleton = read("templates/master-skeleton.json");
    let known: Vec<String> = skeleton["parts"].as_array().unwrap().iter().flat_map(|p| p["sections"].as_array().unwrap().iter().map(|s| s["id"].as_str().unwrap().to_string())).collect();
    let full: BTreeSet<String> = ids(&make(project("turnkey", 40.0, &all_modules()))).into_iter().collect();
    let left_out: Vec<&String> = known.iter().filter(|i| !full.contains(*i)).collect();
    assert!(left_out.is_empty(), "{left_out:?}");

    let goods: BTreeSet<String> = ids(&make(project("goods", 40.0, &all_modules()))).into_iter().collect();
    for s in sections() {
        let id = s["id"].as_str().unwrap();
        let wanted = list(&s["types"]).contains(&"goods".to_string()) && list(&s["tiers"]).contains(&"T5".to_string());
        assert_eq!(goods.contains(id), wanted, "{id}");
    }
    let plain = make(project("goods", 40.0, &[]));
    for s in sections().iter().filter(|s| !list(&s["modules"]).is_empty()) {
        assert!(!ids(&plain).iter().any(|i| s["id"] == i.as_str()), "{} needs a module", s["id"]);
    }
}

// 6
#[test]
fn a_module_adds_only_its_own_sections_at_the_depth_of_the_tier() {
    let before: BTreeSet<String> = ids(&make(project("goods", 0.7, &[]))).into_iter().collect();
    let after: BTreeSet<String> = ids(&make(project("goods", 0.7, &["installation".into()]))).into_iter().collect();
    assert!(before.is_subset(&after));
    let added: Vec<&String> = after.difference(&before).collect();
    assert!(!added.is_empty());
    for id in added {
        let s = sections().into_iter().find(|s| s["id"] == id.as_str()).unwrap();
        assert!(list(&s["modules"]).contains(&"installation".to_string()) && list(&s["tiers"]).contains(&"T1".to_string()), "{id}");
    }
}

// 7
#[test]
fn no_clause_belongs_to_another_type() {
    for kind in TYPES {
        for modules in [vec![], all_modules()] {
            let x = make(project(kind, 40.0, &modules));
            assert!(!x.findings.iter().any(|f| f.rule == "R014"), "{kind}: {:?}", x.findings);
        }
    }
    let goods = make(project("goods", 40.0, &all_modules()));
    for id in ["manpower", "pmu", "labour_compliance", "form_cv"] {
        assert!(!ids(&goods).iter().any(|i| i == id), "{id}");
    }
    assert!(goods.notes.iter().any(|n| n.contains("manpower")), "a ticked module that adds nothing is named: {:?}", goods.notes);
}

// 8
#[test]
fn a_type_without_a_template_says_so() {
    for t in read("procurement_types.json")["types"].as_array().unwrap().iter().filter(|t| !TYPES.contains(&t["id"].as_str().unwrap())) {
        let x = make(project(t["id"].as_str().unwrap(), 2.0, &[]));
        assert_eq!(x.not_covered.as_deref(), Some("No template yet \u{2013} needs reference RFPs of this type"));
        assert!(x.parts.is_empty() && !x.blocked.is_empty());
    }
    let d = data();
    let t = templates(&d);
    for bad in [json!({"type": "nonsense"}), json!({}), Value::Null] {
        let mut p = project("goods", 2.0, &[]);
        p["document"] = bad;
        assert!(draft(&d, &t, &serde_json::from_value(p).unwrap(), None).unwrap_err().contains("type"));
    }
}

// 9
#[test]
fn nothing_refers_to_a_section_that_is_left_out() {
    for kind in TYPES {
        for (_, value) in TIERS {
            for modules in [vec![], vec!["om".to_string()], all_modules()] {
                let x = make(project(kind, value, &modules));
                let labels: BTreeSet<&str> = x.sections().map(|s| s.number.as_str()).collect();
                for s in x.sections() {
                    for r in &s.refers_to {
                        assert!(labels.contains(r.as_str()), "{} refers to {r}", s.id);
                    }
                    assert!(!s.body.iter().any(|b| b.contains('{') || b.contains('}')), "{}: {:?}", s.id, s.body);
                }
            }
        }
    }
}

// 10
#[test]
fn every_form_and_schedule_is_mentioned() {
    for kind in TYPES {
        for (_, value) in TIERS {
            for modules in [vec![], all_modules()] {
                let x = make(project(kind, value, &modules));
                let found: Vec<_> = x.findings.iter().filter(|f| f.rule == "R016").collect();
                assert!(found.is_empty(), "{kind} {value}: {found:?}");
                for s in x.sections().filter(|s| is_form(&s.id) || s.number.starts_with("Schedule")) {
                    assert!(x.sections().any(|o| o.id != s.id && o.refers_to.contains(&s.number)), "{} is not mentioned", s.id);
                }
            }
        }
    }
}

// 11
#[test]
fn a_value_equals_its_source() {
    let d = data();
    let profile: Profile = serde_json::from_value(json!({"name": "Department A", "rule_set": "central", "title_format": "{department}: {title}"})).unwrap();
    let p: Project = serde_json::from_value(project("goods", 40.0, &[])).unwrap();
    let x = draft(&d, &templates(&d), &p, Some(&profile)).unwrap();
    assert_eq!(x.title, "Department A: Supply of Item A");
    let text = x.text();
    assert!(text.contains("Department A") && text.contains("45 days") && text.contains("24 months") && text.contains("60 days"));
    assert!(body(&x, "emd").contains("Rs. 80 lakh") && body(&x, "emd").contains("2%"), "{}", body(&x, "emd"));
    for f in compute(&d, &p).iter().filter(|f| f.id == "bidder_turnover") {
        assert!(body(&x, "pq_turnover").contains(&format!("Rs. {} crore", f.value)), "{}", body(&x, "pq_turnover"));
    }
    assert!(!x.missing.iter().any(|m| ["bid_title", "department_name", "delivery_days", "bidder_turnover", "emd_amount"].contains(&m.slot.as_str())));
}

#[test]
fn an_amount_is_exact_to_the_rupee() {
    let mut p = project("goods", 7.12345, &[]);
    p["terms"]["emd_pct"] = json!(1.5);
    let x = make(p);
    assert!(body(&x, "emd").contains("Rs. 10.68517 lakh") || body(&x, "emd").contains("Rs. 10.68518 lakh"), "{}", body(&x, "emd"));
    assert!(!x.findings.iter().any(|f| f.rule == "R017"), "{:?}", x.findings);
}

// 12
#[test]
fn a_missing_value_is_shown_and_listed_with_its_question() {
    let mut p = project("goods", 2.0, &[]);
    p.as_object_mut().unwrap().remove("delivery_days");
    p["terms"].as_object_mut().unwrap().remove("emd_pct");
    let x = make(p);
    for slot in ["delivery_days", "emd_percent"] {
        let m = x.missing.iter().find(|m| m.slot == slot).unwrap_or_else(|| panic!("{slot} is not listed"));
        assert!(m.question.ends_with('?') && !m.sections.is_empty());
        assert!(x.text().contains(&format!("[Missing: {}]", m.label)), "{}", m.label);
    }
    let shown: BTreeSet<&str> = x.missing.iter().map(|m| m.slot.as_str()).collect();
    assert_eq!(shown.len(), x.missing.len(), "each slot is listed once");
}

#[test]
fn a_blank_answer_is_missing_and_a_wrong_one_is_refused() {
    let d = data();
    let t = templates(&d);
    let with = |slot: &str, v: Value| {
        let mut p = project("goods", 2.0, &[]);
        p["document"]["values"][slot] = v;
        draft(&d, &t, &serde_json::from_value(p).unwrap(), None)
    };
    assert!(with("bid_title", json!("  ")).unwrap().missing.iter().any(|m| m.slot == "bid_title"));
    assert!(with("nonsense", json!("x")).unwrap_err().contains("nonsense"));
    assert!(with("delivery_days", json!(30)).unwrap_err().contains("delivery_days"), "it comes from the project, so it cannot differ");
    assert!(with("agreement_days", json!("soon")).unwrap_err().contains("agreement_days"), "a number is needed");
    // On GeM no separate agreement is signed, so the time for it is used only outside GeM.
    let mut p = project("goods", 2.0, &[]);
    p["terms"]["channel"] = json!("outside_gem");
    p["document"]["values"]["agreement_days"] = json!(1);
    let x = draft(&d, &t, &serde_json::from_value(p).unwrap(), None).unwrap();
    assert!(x.text().contains("1 day") && !x.text().contains("1 days"));
    let x = with("need_statement", json!("First line\n## 99. False heading")).unwrap();
    assert!(!x.markdown().lines().any(|l| l.contains("99") && l.starts_with('#')), "an answer cannot add a heading");
}

// 13
#[test]
fn the_same_figure_is_the_same_everywhere() {
    for kind in TYPES {
        for (_, value) in TIERS {
            for channel in ["gem", "outside_gem"] {
                let mut p = project(kind, value, &all_modules());
                p["terms"]["channel"] = json!(channel);
                p["document"]["values"]["pbg_validity_months"] = json!(30);
                let x = make(p);
                let bad: Vec<_> = x.findings.iter().filter(|f| ["R017", "R018", "R019"].contains(&f.rule.as_str())).collect();
                assert!(bad.is_empty(), "{kind} {value} {channel}: {bad:?}");
            }
        }
    }
}

// 14
#[test]
fn a_missing_value_or_unwritten_text_blocks_the_publish_copy() {
    let (d, t) = load_with("unwritten", "templates/sections.json", |v| {
        let sections = v["parts"].as_array_mut().unwrap().iter_mut().flat_map(|p| p["sections"].as_array_mut().unwrap());
        let s = sections.into_iter().find(|s| s["id"] == "award_criteria").unwrap();
        s["clauses"] = json!([]);
    })
    .unwrap();
    let x = make_with(&d, &t, project("goods", 40.0, &[]));
    assert!(!x.missing.is_empty() && x.not_written == ["award_criteria"], "{:?}", x.not_written);
    assert!(x.blocked.iter().any(|b| b.contains("missing")) && x.blocked.iter().any(|b| b.contains("no text")), "{:?}", x.blocked);
    for id in &x.not_written {
        assert!(body(&x, id).contains("[Text not written yet]"), "{id}");
    }
}

fn verify_all_clauses(v: &mut Value) {
    for c in v["clauses"].as_array_mut().unwrap() {
        c["verified"] = json!(true);
        c["reference"] = json!("Order A, para B");
    }
}

// 15
#[test]
fn an_unverified_clause_is_marked_and_blocks_until_it_is_verified() {
    let mut p = project("goods", 2.0, &[]);
    // Entered by hand, so that no unverified rule row fills it and adds a mark of its own.
    p["document"]["values"]["emd_validity_days"] = json!(45);
    let x = make(p.clone());
    let s = section(&x, "emd");
    assert!(!s.clauses.is_empty() && s.clauses.iter().all(|c| !c.verified && c.reference.is_none()));
    assert!(body(&x, "emd").contains("[Not verified: "));
    assert!(x.blocked.iter().any(|b| b.contains("clause")));

    let (d, t) = load_with("verified", "clauses.json", verify_all_clauses).unwrap();
    let x = make_with(&d, &t, p);
    let s = section(&x, "emd");
    assert!(s.clauses.iter().all(|c| c.verified && c.reference.as_deref() == Some("Order A, para B")));
    assert!(!body(&x, "emd").contains("Not verified"));
    assert!(!x.blocked.iter().any(|b| b.contains("clause")), "{:?}", x.blocked);
}

#[test]
fn a_draft_with_nothing_open_can_be_published() {
    let (d, t) = load_with("open", "clauses.json", verify_all_clauses).unwrap();
    let mut p = small("goods");
    p["terms"]["channel"] = json!("outside_gem");
    p["terms"]["technology_transfer"] = json!(false);
    let profile: Profile = serde_json::from_value(json!({"name": "Department A", "rule_set": "central"})).unwrap();
    let make = |p: &Value| draft(&d, &t, &serde_json::from_value(p.clone()).unwrap(), Some(&profile)).unwrap();
    for _ in 0..2 {
        let x = make(&p);
        for m in x.missing.iter().filter(|m| !m.from_project) {
            let slot = t.slots.iter().find(|s| s.id == m.slot).unwrap();
            p["document"]["values"][&m.slot] = if slot.unit.is_some() { json!(5) } else { json!("Text") };
        }
        if x.missing.iter().any(|m| m.from_project) {
            p["terms"]["contract"] = json!({"warranty_repair_days": 5, "spare_parts_years": 4, "ld_pct_per_week": 0.5, "ld_cap_pct": 10});
        }
    }
    let x = make(&p);
    assert!(x.blocked.is_empty(), "{:?} {:?}", x.blocked, x.missing);
}

#[test]
fn no_clause_in_the_library_is_marked_verified() {
    for c in read("clauses.json")["clauses"].as_array().unwrap() {
        assert_eq!(c["verified"], false, "{}", c["id"]);
        assert!(c["reference"].is_null(), "{}", c["id"]);
    }
}

// 16
#[test]
fn an_unknown_id_in_the_data_fails_to_load_and_is_named() {
    type Edit = fn(&mut Value);
    let cases: [(&str, &str, Edit); 11] = [
        ("slot", "templates/sections.json", |v| v["parts"][0]["sections"][1]["slots"] = json!(["ghost"])),
        ("clause", "templates/sections.json", |v| v["parts"][0]["sections"][1]["clauses"] = json!(["ghost"])),
        ("form", "templates/sections.json", |v| v["parts"][0]["sections"][1]["refers"] = json!(["ghost"])),
        ("module", "templates/sections.json", |v| v["parts"][0]["sections"][1]["modules"] = json!(["ghost"])),
        ("tier", "templates/sections.json", |v| v["parts"][0]["sections"][1]["tiers"] = json!(["ghost"])),
        ("type", "templates/sections.json", |v| v["parts"][0]["sections"][1]["types"] = json!(["ghost"])),
        ("rule", "templates/sections.json", |v| v["parts"][0]["sections"][1]["rules"] = json!(["ghost"])),
        ("point", "templates/sections.json", |v| v["parts"][0]["sections"][1]["gem_adds"] = json!(["ghost"])),
        ("text", "clauses.json", |v| v["clauses"][0]["text"] = json!(["See {ghost}."])),
        ("cross", "clauses.json", |v| v["clauses"][0]["text"] = json!(["See {section:ghost}."])),
        ("source", "templates/slots.json", |v| v["slots"][0]["source"] = json!("formula:ghost")),
    ];
    for (name, file, edit) in cases {
        let e = load_with(name, file, edit).err().unwrap_or_else(|| panic!("{name} loads"));
        assert!(e.contains("ghost"), "{name}: {e}");
    }
    let misspelt = |v: &mut Value| v["clauses"][3]["text"] = json!([{"text": "Text.", "wehn": "pbg_due"}]);
    assert!(load_with("misspelt", "clauses.json", misspelt).err().unwrap().contains("CL-04"));
    let twice = |v: &mut Value| {
        let first = v["clauses"][0].clone();
        v["clauses"].as_array_mut().unwrap().push(first);
    };
    assert!(load_with("twice", "clauses.json", twice).is_err());
}

// 17
#[test]
fn templates_and_clauses_hold_no_figure_name_or_symbol() {
    let sections_file = read("templates/sections.json");
    let mut texts: Vec<String> = Vec::new();
    for c in read("clauses.json")["clauses"].as_array().unwrap() {
        texts.extend(paragraphs(c));
        texts.push(c["title"].as_str().unwrap().into());
    }
    for p in sections_file["parts"].as_array().unwrap() {
        texts.push(p["title"].as_str().unwrap().into());
        texts.extend(p["sections"].as_array().unwrap().iter().map(|s| s["title"].as_str().unwrap().to_string()));
    }
    // "Two orders" is the shape of the experience formula. A number with a unit is a limit.
    let number_word = ["two", "three", "four", "five", "six", "seven", "ten", "fifteen", "thirty", "sixty", "ninety", "hundred"];
    let units = ["day", "days", "week", "weeks", "month", "months", "year", "years", "per", "percent", "times", "lakh", "crore"];
    for t in &texts {
        let t = &t.replace("L1", "the lowest bidder");
        // A slot's name may hold a number. The text around it may not.
        let outside: String = t.split('{').enumerate().map(|(n, s)| if n == 0 { s } else { s.split_once('}').unwrap().1 }).collect();
        assert!(!outside.chars().any(|c| c.is_ascii_digit() || c == '%' || c == '\u{20b9}'), "{t}");
        let words: Vec<String> = outside.to_lowercase().split(|c: char| !c.is_alphabetic()).map(Into::into).collect();
        assert!(!words.windows(2).any(|w| number_word.contains(&w[0].as_str()) && units.contains(&w[1].as_str())), "a limit in: {t}");
        for name in ["Pradesh", "Smart Class", "CSAUAT", "Madhyamik", "Lucknow", "Kennisor"] {
            assert!(!t.contains(name), "{t}");
        }
    }
}

// 18
#[test]
fn outside_gem_nothing_points_to_gem() {
    let gem_rows: BTreeSet<String> = read("terms.json")["rows"].as_array().unwrap().iter().filter(|r| r["channel"] == "gem").map(|r| r["id"].as_str().unwrap().to_string()).collect();
    for kind in TYPES {
        for mut p in [project(kind, 40.0, &all_modules()), small(kind)] {
            p["terms"]["channel"] = json!("outside_gem");
            let x = make(p.clone());
            assert!(!x.text().contains("GeM") && !x.text().contains("GTC"), "{}", x.text().lines().filter(|l| l.contains("GeM") || l.contains("GTC")).collect::<Vec<_>>().join("\n"));
            assert!(!x.sections().flat_map(|s| &s.rules).any(|r| gem_rows.contains(&r.id)));
            p["terms"]["channel"] = json!("gem");
            assert!(make(p).sections().flat_map(|s| &s.rules).any(|r| gem_rows.contains(&r.id)));
        }
    }
}

// 19
#[test]
fn a_covered_point_is_one_line_on_gem_and_a_full_clause_outside() {
    let mut p = project("goods", 40.0, &[]);
    let x = make(p.clone());
    let s = section(&x, "force_majeure");
    let line = &s.body[0];
    assert!(line.contains("General Terms and Conditions of GeM") && line.contains("Force majeure"), "{line}");
    assert!(s.clauses.is_empty() && !line.contains("para"), "no para for an unverified row");
    assert_eq!(s.body.len(), 2, "the line and its mark: {:?}", s.body);
    p["terms"]["channel"] = json!("outside_gem");
    p["terms"]["contract"] = json!({"fm_notice_days": 12, "fm_termination_days": 75});
    let x = make(p);
    assert!(body(&x, "force_majeure").contains("12 days") && body(&x, "force_majeure").contains("75 days"));
    assert_eq!(section(&x, "force_majeure").clauses.len(), 1);
}

#[test]
fn a_verified_row_gives_its_para() {
    let (d, t) = load_with("para", "terms.json", |v| {
        for r in v["rows"].as_array_mut().unwrap().iter_mut().filter(|r| r["point"] == "force_majeure") {
            r["verified"] = json!(true);
        }
    })
    .unwrap();
    let x = make_with(&d, &t, project("goods", 40.0, &[]));
    assert!(body(&x, "force_majeure").contains("para") && !body(&x, "force_majeure").contains("Not verified"));
}

// 20
#[test]
fn the_departments_own_clause_is_used_in_full_and_compared() {
    let rows = read("terms.json");
    let limit = rows["rows"].as_array().unwrap().iter().find(|r| r["point"] == "force_majeure").unwrap()["figures"][0]["value"].as_f64().unwrap();
    let mut p = project("goods", 40.0, &[]);
    p["document"]["own_clauses"] = json!(["force_majeure"]);
    p["terms"]["contract"] = json!({"fm_notice_days": limit + 5.0});
    let x = make(p.clone());
    let s = section(&x, "force_majeure");
    assert_eq!(s.clauses.len(), 1);
    assert!(s.body[0].len() > 60 && !body(&x, "force_majeure").contains("Terms and Conditions of GeM"));
    assert!(body(&x, "force_majeure").contains(&format!("{} days", limit + 5.0)));
    assert!(x.findings.iter().any(|f| f.rule.starts_with("CON-") && f.detail.contains("force majeure")), "{:?}", x.findings);

    p["document"]["own_clauses"] = json!([]);
    let x = make(p.clone());
    assert!(x.notes.iter().any(|n| n.contains("Notice of force majeure")), "the figure is not in the draft: {:?}", x.notes);
    let d = data();
    p["document"]["own_clauses"] = json!(["ghost"]);
    assert!(draft(&d, &templates(&d), &serde_json::from_value(p).unwrap(), None).unwrap_err().contains("ghost"));
}

// 21
#[test]
fn a_point_without_a_row_is_not_claimed() {
    let (d, t) = load_with("norow", "terms.json", |v| {
        for r in v["rows"].as_array_mut().unwrap().iter_mut().filter(|r| r["point"] == "force_majeure") {
            r["effective_from"] = json!("2099-01-01");
        }
    })
    .unwrap();
    let x = make_with(&d, &t, project("goods", 40.0, &[]));
    let text = body(&x, "force_majeure");
    assert!(text.contains("[Check: GTC cover not confirmed") && !text.contains("apply"), "{text}");
    assert!(x.not_confirmed.iter().any(|c| c.contains("Force majeure")));
    assert!(x.blocked.iter().any(|b| b.contains("not confirmed")));
}

#[test]
fn the_points_gem_does_not_cover_get_a_full_clause_on_gem() {
    let x = make(project("goods", 40.0, &[]));
    for id in ["risk_purchase", "quantity_variation", "subletting", "insurance", "confidentiality"] {
        assert_eq!(section(&x, id).clauses.len(), 1, "{id}");
        assert!(!body(&x, id).contains("Terms and Conditions of GeM"), "{id}");
        assert!(body(&x, id).contains("[Not verified: "), "{id}");
    }
}

#[test]
fn the_courts_follow_the_main_place_and_a_missing_one_is_asked_for() {
    let mut p = project("goods", 40.0, &[]);
    assert!(body(&make(p.clone()), "jurisdiction").contains("Town A"));
    p["terms"].as_object_mut().unwrap().remove("main_place");
    let x = make(p);
    assert!(x.missing.iter().any(|m| m.slot == "court_place"));
    assert!(body(&x, "jurisdiction").contains("[Missing: "));
}

#[test]
fn a_security_that_is_not_due_is_not_asked_for() {
    // Find a purchase for which the rules take no EMD, without naming the limit here.
    let d = data();
    let t = templates(&d);
    let mut seen = BTreeMap::new();
    for value in [0.004, 0.7, 40.0] {
        let mut p = project("goods", value, &[]);
        p["terms"].as_object_mut().unwrap().remove("emd_pct");
        let q: Project = serde_json::from_value(p).unwrap();
        let due = securities(&d, &q).unwrap()[0].status != Status::NotDue;
        let x = draft(&d, &t, &q, None).unwrap();
        assert_eq!(x.missing.iter().any(|m| m.slot == "emd_percent"), due, "{value}");
        assert_eq!(body(&x, "emd").contains("No earnest money deposit"), !due, "{value}");
        seen.insert(due, value);
    }
    assert_eq!(seen.len(), 2, "both cases are tested");
}

#[test]
fn spec_sections_and_the_integrity_pact_are_named() {
    let x = make(project("goods", 40.0, &all_modules()));
    let from_spec: Vec<&str> = x.sections().filter(|s| s.from_spec).map(|s| s.id.as_str()).collect();
    assert_eq!(from_spec, ["extended_warranty"]);
    assert!(x.notes.iter().any(|n| n.contains("ntegrity pact")), "{:?}", x.notes);
    assert!(body(&x, "code_of_integrity").contains("Integrity pact"));
}

#[test]
fn the_draft_reads_as_clean_text() {
    // Blanks are shown as [Missing: ...], so no check finds a leftover note or a repeated word.
    for kind in TYPES {
        for channel in ["gem", "outside_gem"] {
            let mut p = project(kind, 40.0, &all_modules());
            p["terms"]["channel"] = json!(channel);
            let x = make(p);
            let bad: Vec<_> = x.findings.iter().filter(|f| f.rule.starts_with('R')).collect();
            assert!(bad.is_empty(), "{kind} {channel}: {bad:#?}");
        }
    }
}

#[test]
fn a_rule_that_blocks_also_blocks_the_draft() {
    let mut p = project("goods", 2.0, &[]);
    p["document"]["values"]["need_statement"] = json!("\u{0915}\u{0916}");
    let x = make(p);
    assert!(x.findings.iter().any(|f| f.rule == "R012"));
    assert!(x.blocked.iter().any(|b| b.contains("R012")));
}

#[test]
fn the_program_prints_a_draft() {
    let file = std::env::temp_dir().join(format!("nivid-draft-cli-{}.json", std::process::id()));
    std::fs::write(&file, project("goods", 2.0, &[]).to_string()).unwrap();
    let run = |more: &[&str]| {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_nivid-engine")).arg("--data").arg(data_dir()).arg("draft").arg(&file).args(more).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap()
    };
    let text = run(&[]);
    assert!(text.starts_with("# Supply of Item A") && text.contains("Publish copy: blocked"), "{text}");
    let v: Value = serde_json::from_str(&run(&["--json"])).unwrap();
    assert_eq!(v["draft"]["tier"], "T2");
    std::fs::remove_file(&file).unwrap();
}

// ---------- gaps found by planting mistakes ----------

#[test]
fn a_section_that_needs_every_module_waits_for_all_of_them() {
    let s = sections().into_iter().find(|s| s["all_modules"] == true).expect("one such section");
    let (id, need) = (s["id"].as_str().unwrap().to_string(), list(&s["modules"]));
    assert!(need.len() > 1);
    for left_out in &need {
        let some: Vec<String> = need.iter().filter(|m| *m != left_out).cloned().collect();
        assert!(!ids(&make(project("turnkey", 40.0, &some))).contains(&id), "{id} without {left_out}");
    }
    assert!(ids(&make(project("turnkey", 40.0, &need))).contains(&id));
}

#[test]
fn a_form_comes_only_with_a_section_that_refers_to_it() {
    // Let the authorisation form hang on a section that needs a module.
    let (d, t) = load_with("form", "templates/sections.json", |v| {
        for s in v["parts"].as_array_mut().unwrap().iter_mut().flat_map(|p| p["sections"].as_array_mut().unwrap()) {
            match s["id"].as_str().unwrap() {
                "pq_maf" => {
                    s["refers"] = json!([]);
                    s["clauses"] = json!([]);
                }
                "training" => s["refers"] = json!(["form_maf"]),
                _ => {}
            }
        }
    })
    .unwrap();
    let has = |m: &[String]| ids(&make_with(&d, &t, project("goods", 40.0, m))).contains(&"form_maf".to_string());
    assert!(!has(&[]) && has(&["training".into()]));
}

#[test]
fn each_type_gets_its_own_clauses() {
    let used = |kind: &str| section(&make(project(kind, 40.0, &[])), "acceptance").clauses.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
    assert_eq!(used("turnkey"), ["CL-06"]);
    assert!(used("goods").is_empty(), "go-live belongs to turnkey, and GeM covers the inspection of goods");
}

#[test]
fn an_unverified_rule_blocks_and_a_reference_shows_only_when_verified() {
    let x = make(project("goods", 40.0, &[]));
    assert!(x.blocked.iter().any(|b| b.contains("rule that the draft rests on") || b.contains("rules that the draft rests on")), "{:?}", x.blocked);
    // A reference is written down, but the owner has not verified the clause.
    let (d, t) = load_with("unref", "clauses.json", |v| v["clauses"].as_array_mut().unwrap().iter_mut().for_each(|c| c["reference"] = json!("Order A"))).unwrap();
    let x = make_with(&d, &t, project("goods", 40.0, &[]));
    assert!(x.sections().flat_map(|s| &s.clauses).all(|c| c.reference.is_none()));
    assert!(x.sections().flat_map(|s| &s.rules).all(|r| r.reference.is_none()));
}

#[test]
fn a_rule_that_only_guides_is_still_listed() {
    let mut p = project("goods", 2.0, &[]);
    p["terms"]["rule_set"] = json!("up");
    p["terms"]["channel"] = json!("outside_gem");
    let d = data();
    let t = templates(&d);
    let q: Project = serde_json::from_value(p.clone()).unwrap();
    // The rows that only suggest something for this buyer.
    let suggested: BTreeSet<String> = check_terms(&d, &q).unwrap().into_iter().filter(|f| f.severity == "suggestion").map(|f| f.rule).collect();
    let x = draft(&d, &t, &q, None).unwrap();
    let listed: BTreeSet<String> = x.sections().flat_map(|s| &s.rules).map(|r| r.id.clone()).collect();
    assert!(!suggested.is_disjoint(&listed), "{suggested:?} {listed:?}");
}

#[test]
fn a_row_that_is_not_a_gem_term_does_not_let_the_draft_point_to_gem() {
    let (d, t) = load_with("level", "terms.json", |v| {
        for r in v["rows"].as_array_mut().unwrap().iter_mut().filter(|r| r["point"] == "force_majeure") {
            r["level"] = json!(2);
            r.as_object_mut().unwrap().remove("layer");
            r.as_object_mut().unwrap().remove("channel");
        }
    })
    .unwrap();
    let x = make_with(&d, &t, project("goods", 40.0, &[]));
    assert!(body(&x, "force_majeure").contains("not confirmed") && !body(&x, "force_majeure").contains("apply"));
}

#[test]
fn the_reverse_auction_and_the_pbg_follow_the_choice() {
    let with = |ra: Value| {
        let mut p = project("goods", 2.0, &[]);
        p["terms"]["ra"] = ra;
        make(p)
    };
    let no = with(json!(false));
    assert!(!body(&no, "reverse_auction").contains("is held after"), "one answer only");
    assert!(body(&no, "reverse_auction").contains("No reverse auction") && !no.missing.iter().any(|m| m.slot.starts_with("ra_")));
    let yes = with(json!(true));
    assert!(body(&yes, "reverse_auction").contains("is held after") && yes.missing.iter().any(|m| m.slot == "ra_rule"));
    let open = with(Value::Null);
    assert!(open.missing.iter().any(|m| m.slot == "ra_enabled"));

    let mut p = project("goods", 0.7, &[]);
    p["terms"]["method"] = json!("l1");
    p["terms"].as_object_mut().unwrap().remove("pbg_pct");
    let x = make(p);
    assert!(body(&x, "pbg").contains("No performance bank guarantee") && !x.missing.iter().any(|m| m.slot == "pbg_percent"));
}

#[test]
fn an_optional_value_is_left_out_without_a_mark() {
    let x = make(project("goods", 2.0, &[]));
    assert!(!body(&x, "cover").contains("Bid number") && !x.missing.iter().any(|m| m.slot == "bid_number"));
    let mut p = project("goods", 2.0, &[]);
    p["document"]["values"]["bid_number"] = json!("N/1");
    assert!(body(&make(p), "cover").contains("Bid number: N/1"));
}

// ---------- faults found by the independent review ----------

fn try_draft(p: Value) -> Result<Draft, String> {
    let d = data();
    draft(&d, &templates(&d), &serde_json::from_value(p).unwrap(), None)
}

#[test]
fn no_text_speaks_of_a_security_that_is_not_taken() {
    for kind in TYPES {
        for method in ["direct", "l1", "push_button"] {
            let mut p = project(kind, 40.0, &all_modules());
            p["terms"]["method"] = json!(method);
            p["terms"].as_object_mut().unwrap().remove("pbg_pct");
            p["terms"].as_object_mut().unwrap().remove("emd_pct");
            p["document"]["own_clauses"] = json!(["termination"]);
            let x = make(p);
            assert!(!ids(&x).iter().any(|i| i == "form_pbg" || i == "form_emd_bg"), "{method}");
            let text = x.text().replace("No performance bank guarantee is asked for", "").replace("No earnest money deposit is asked for", "").replace("Earnest money deposit", "the heading");
            for word in ["performance security", "deposit", "PBG format", "EMD bank guarantee"] {
                assert!(!text.contains(word), "{method}: {word}");
            }
            assert!(!x.missing.iter().any(|m| m.slot.starts_with("emd_") || m.slot.starts_with("pbg_")), "{:?}", x.missing);
        }
    }
    let x = make(project("goods", 40.0, &[]));
    assert!(x.text().contains("performance security") && ids(&x).contains(&"form_pbg".to_string()));
}

#[test]
fn a_security_left_out_on_an_unverified_rule_blocks() {
    let mut p = project("goods", 0.04, &[]);
    p["terms"].as_object_mut().unwrap().remove("emd_pct");
    let verified = |v: &mut Value| {
        for r in v["rows"].as_array_mut().unwrap().iter_mut().filter(|r| r["id"].as_str().unwrap().starts_with("CON-")) {
            r["verified"] = json!(true);
        }
    };
    let (d, t) = load_with("rest", "terms.json", verified).unwrap();
    let x = make_with(&d, &t, p);
    assert!(body(&x, "emd").contains("No earnest money deposit"));
    assert!(x.blocked.iter().any(|b| b.contains("rule")), "{:?}", x.blocked);
}

#[test]
fn an_impossible_value_is_refused() {
    let set = |edit: fn(&mut Value)| {
        let mut p = project("goods", 4.0, &[]);
        edit(&mut p);
        try_draft(p)
    };
    let bad: [fn(&mut Value); 9] = [
        |p| p["warranty_months"] = json!(0),
        |p| p["delivery_days"] = json!(0),
        |p| p["items"]["Item A"] = json!(-3),
        |p| p["quantity"] = json!(-1),
        |p| p["value_cr"] = json!(-1),
        |p| p["item_warranty_months"] = json!({"Item A": 0}),
        |p| p["terms"]["payment_days"] = json!(0),
        |p| p["document"]["values"]["agreement_days"] = json!(0),
        |p| p["document"]["values"]["variation_percent"] = json!(900),
    ];
    for (n, edit) in bad.into_iter().enumerate() {
        assert!(set(edit).is_err(), "case {n}");
    }
    assert!(set(|p| p["document"]["values"]["variation_percent"] = json!(0)).is_ok());
}

#[test]
fn an_item_with_its_own_warranty_is_named() {
    for channel in ["gem", "outside_gem"] {
        let mut p = project("goods", 40.0, &[]);
        p["terms"]["channel"] = json!(channel);
        p["items"] = json!({"Item A": 100, "Item B": 20});
        p["item_warranty_months"] = json!({"Item A": 36, "Item B": 24});
        let text = body(&make(p), "warranty");
        assert!(text.contains("Item A: 36 months") && text.contains("24 months") && !text.contains("Item B"), "{text}");
    }
    assert!(!body(&make(project("goods", 40.0, &[])), "warranty").contains("own warranty"));
}

#[test]
fn an_own_clause_is_set_beside_the_gem_term() {
    let mut p = project("goods", 40.0, &[]);
    p["document"]["own_clauses"] = json!(["assignment", "limitation_of_liability"]);
    let x = make(p.clone());
    for row in ["CON-28", "CON-18"] {
        assert!(x.notes.iter().any(|n| n.contains("Compare") && n.contains(row)), "{row}: {:?}", x.notes);
    }
    assert!(body(&x, "assignment").contains("GeM"), "GeM's consent is needed as well");
    p["document"]["own_clauses"] = json!(["precedence"]);
    assert!(try_draft(p).unwrap_err().contains("precedence"), "the buyer cannot change GeM's own order");
}

#[test]
fn service_level_caps_need_a_service_module() {
    assert!(!ids(&make(project("goods", 40.0, &[]))).contains(&"penalty_rules".to_string()));
    assert!(ids(&make(project("goods", 40.0, &["om".into()]))).contains(&"penalty_rules".to_string()));
    // Recurring service levels start in a larger tier than the cap.
    for value in [4.0, 8.0] {
        let used = ids(&make(project("goods", value, &["recurring".into()])));
        assert_eq!(used.contains(&"penalty_rules".to_string()), used.contains(&"sla_recurring".to_string()), "{value}");
    }
}

#[test]
fn an_arbitrator_is_asked_for_only_with_arbitration() {
    let mut p = project("goods", 40.0, &[]);
    p["terms"]["channel"] = json!("outside_gem");
    let asked = |p: &Value| make(p.clone()).missing.iter().map(|m| m.slot.clone()).filter(|s| ["arbitration", "arbitrator_method", "seat", "issuing_level"].contains(&s.as_str())).collect::<Vec<_>>();
    // The courts need to know which office it is, with or without arbitration.
    assert_eq!(asked(&p), ["issuing_level", "arbitration"]);
    assert_eq!(body(&make(p.clone()), "disputes").matches("[Missing: Arbitration]").count(), 1);
    p["document"]["values"]["arbitration"] = json!("no");
    assert!(body(&make(p.clone()), "disputes").contains("do not agree to arbitration"));
    assert_eq!(asked(&p), ["issuing_level"]);
    p["document"]["values"]["arbitration"] = json!("yes");
    // The usual seat follows from the office, so it is not asked for by itself.
    assert_eq!(asked(&p), ["issuing_level", "arbitrator_method"]);
    assert!(body(&make(p.clone()), "disputes").contains("[Missing: Seat of arbitration]"));
}

#[test]
fn the_small_purchase_outside_gem_has_its_own_terms() {
    let mut p = small("goods");
    p["terms"]["channel"] = json!("outside_gem");
    let x = make(p);
    assert_eq!(ids(&x), ["requirement_note", "schedule_specs", "delivery", "warranty", "short_terms", "short_land_border", "form_land_border"]);
    assert!(body(&x, "short_terms").contains("9 days") && body(&x, "short_terms").contains("late"));
    assert!(x.notes.iter().any(|n| n.contains("New and latest goods") && n.contains("Taxes")), "{:?}", x.notes);
}

#[test]
fn control_characters_do_not_reach_the_document() {
    let mut p = project("goods", 2.0, &[]);
    p["document"]["values"]["bid_title"] = json!("T\u{0}x");
    p["document"]["values"]["need_statement"] = json!("a\u{7}\u{202e}b");
    let x = make(p);
    assert!(x.title == "Tx" && x.text().contains("Need: ab"));
    assert!(!x.text().chars().any(|c| (c.is_control() && c != '\n') || c == '\u{202e}'));
}

#[test]
fn an_answer_or_choice_that_is_not_used_is_named() {
    let mut p = project("goods", 0.7, &[]);
    p["document"]["values"]["dispute_steps"] = json!("Step A");
    p["document"]["own_clauses"] = json!(["force_majeure"]);
    let x = make(p);
    assert!(x.notes.iter().any(|n| n.contains("Steps to settle disputes")) && x.notes.iter().any(|n| n.contains("force_majeure")), "{:?}", x.notes);
}

#[test]
fn an_open_choice_is_missing_and_not_unwritten() {
    let mut p = project("goods", 2.0, &[]);
    p["terms"]["ra"] = Value::Null;
    let x = make(p);
    assert!(!x.not_written.contains(&"reverse_auction".to_string()) && body(&x, "reverse_auction").contains("[Missing: "));
    let mut p = project("goods", 0.7, &[]);
    p["terms"]["ra"] = json!(true);
    assert!(make(p).missing.iter().any(|m| m.slot == "ra_rule"), "in the smallest tier too");
}

#[test]
fn no_tender_fee_is_asked_for_on_gem() {
    let mut p = project("goods", 2.0, &[]);
    assert!(body(&make(p.clone()), "tender_fee").contains("No tender fee"));
    p["terms"]["channel"] = json!("outside_gem");
    assert!(make(p).missing.iter().any(|m| m.slot == "tender_fee"));
}

#[test]
fn each_figure_comes_from_its_own_field() {
    let x = make(project("goods", 2.0, &[]));
    assert!(body(&x, "payment_conditions").contains("within 9 days"));
    assert!(body(&x, "bid_validity").contains("60 days"));
    assert!(body(&x, "delivery").contains("45 days"));
    assert!(body(&x, "pbg").contains("4%") && body(&x, "emd").contains("2%"));
}

// ---------- faults found by the second review ----------

#[test]
fn a_figure_is_never_at_least_zero() {
    for channel in ["gem", "outside_gem"] {
        let mut p = project("goods", 0.04, &[]);
        p["terms"]["channel"] = json!(channel);
        p["quantity"] = json!(1);
        p["items"] = json!({"Item A": 1});
        let x = make(p);
        let text = x.text();
        assert!(!text.contains("Rs. 0 ") && !text.contains("at least 0"), "{}", body(&x, "pq_experience"));
        assert!(x.notes.iter().any(|n| n.contains("round to zero")));
        assert!(!x.findings.iter().any(|f| f.rule == "R017"), "the checks agree with the draft: {:?}", x.findings);
    }
    assert!(!make(project("goods", 40.0, &[])).notes.iter().any(|n| n.contains("round to zero")));
}

#[test]
fn a_rate_of_zero_means_none_is_asked_for() {
    for (method, channel) in [("l1", "gem"), ("bid", "outside_gem")] {
        let mut p = project("goods", 2.0, &[]);
        p["terms"]["method"] = json!(method);
        p["terms"]["channel"] = json!(channel);
        p["terms"]["emd_pct"] = json!(0);
        p["terms"]["pbg_pct"] = json!(0);
        let x = make(p);
        assert!(body(&x, "emd").contains("No earnest money deposit") && body(&x, "pbg").contains("No performance bank guarantee"));
        assert!(!ids(&x).iter().any(|i| i == "form_pbg" || i == "form_emd_bg"));
        assert!(x.notes.iter().any(|n| n.contains("rate entered is zero")), "{:?}", x.notes);
    }
}

#[test]
fn a_contract_figure_or_ratio_that_makes_no_sense_is_refused() {
    let set = |key: &str, v: Value| {
        let mut p = project("goods", 40.0, &[]);
        p["terms"]["channel"] = json!("outside_gem");
        if key == "ratio" { p["ratio_overrides"] = v } else { p["terms"]["contract"] = json!({key: v}) }
        try_draft(p)
    };
    for (key, v) in [("fm_notice_days", json!(0)), ("ld_cap_pct", json!(900)), ("ld_pct_per_week", json!(0)), ("ratio", json!({"bidder_turnover": -1}))] {
        assert!(set(key, v).is_err(), "{key}");
    }
    assert!(set("ld_cap_pct", json!(10)).is_ok() && set("liability_cap_pct", json!(150)).is_ok());
}

#[test]
fn an_unknown_item_with_a_warranty_is_named() {
    let mut p = project("goods", 40.0, &[]);
    p["item_warranty_months"] = json!({"Item Z": 36});
    assert!(make(p).notes.iter().any(|n| n.contains("Item Z") && n.contains("not in the list")));
}

#[test]
fn a_type_without_a_template_says_so_first() {
    let mut p = project("consultancy", 2.0, &[]);
    p["quantity"] = json!(0);
    assert!(try_draft(p).unwrap().not_covered.is_some());
}

#[test]
fn a_point_that_the_text_deals_with_is_not_called_open() {
    let mut p = project("turnkey", 40.0, &all_modules());
    p["terms"]["channel"] = json!("outside_gem");
    let x = make(p);
    assert!(body(&x, "labour_compliance").contains("labour laws"));
    assert!(!x.notes.iter().any(|n| n.contains("Outside GeM") && n.contains("Labour")), "{:?}", x.notes);
}

// ---------- faults found by the third review ----------

#[test]
fn a_rate_of_zero_does_not_hide_the_rule_behind_it() {
    // EMD: too small for one. PBG: not taken for this way of buying.
    for (rate, value, method) in [("emd_pct", 0.04, "bid"), ("pbg_pct", 2.0, "l1")] {
        let with = |x: Option<f64>| {
            let mut p = project("goods", value, &[]);
            p["terms"]["method"] = json!(method);
            match x {
                Some(x) => p["terms"][rate] = json!(x),
                None => drop(p["terms"].as_object_mut().unwrap().remove(rate)),
            }
            make(p)
        };
        let (none, zero) = (with(None), with(Some(0.0)));
        assert_eq!(none.blocked, zero.blocked, "{rate}");
        assert!(!zero.notes.iter().any(|n| n.contains("no rule in the table covers it") && n.contains(if rate == "emd_pct" { "Earnest" } else { "Performance" })), "{:?}", zero.notes);
    }
}

#[test]
fn only_figures_that_the_draft_shows_are_named_as_unrounded() {
    assert!(!make(small("goods")).notes.iter().any(|n| n.contains("round to zero")));
}

// ---------- PBG period (owner's decision of 25.12.2026) ----------

#[test]
fn the_pbg_period_is_worked_out_from_the_obligations() {
    let period = |edit: &dyn Fn(&mut Value)| {
        let mut p = project("goods", 40.0, &[]);
        edit(&mut p);
        make(p).markdown().lines().find(|l| l.contains("The PBG stays valid for")).map(str::to_string).expect("the PBG clause")
    };
    // Award to delivery, then the last obligation, then the time of the rule row (two months).
    for (delivery, warranty, om, after, months) in [
        (183, 36, Some(60), Some(true), 104),
        (183, 36, Some(60), Some(false), 68),
        (183, 60, Some(36), Some(false), 68),
        (183, 60, None, None, 68),
        (30, 36, None, None, 39),
        (45, 36, Some(60), Some(true), 100),
    ] {
        let text = period(&|p| {
            p["delivery_days"] = json!(delivery);
            p["warranty_months"] = json!(warranty);
            p["om_months"] = json!(om);
            p["om_after_warranty"] = json!(after);
        });
        assert!(text.contains(&format!("valid for {months} months from the date of the award.")), "{text}");
    }
    // The department may ask for more. A shorter period is written, and then reported.
    let text = period(&|p| p["document"]["values"]["pbg_validity_months"] = json!(120));
    assert!(text.contains("valid for 120 months from"), "{text}");
    let mut p = project("goods", 40.0, &[]);
    p["document"]["values"]["pbg_validity_months"] = json!(10);
    assert!(make(p).findings.iter().any(|f| f.rule == "R018"));
}

#[test]
fn an_om_module_without_its_period_leaves_the_pbg_period_open() {
    let x = make(project("turnkey", 40.0, &["om".to_string()]));
    assert!(x.missing.iter().any(|m| m.slot == "pbg_validity_months"));
    let mut p = project("turnkey", 40.0, &["om".to_string()]);
    p["om_months"] = json!(60);
    p["om_after_warranty"] = json!(true);
    assert!(!make(p).missing.iter().any(|m| m.slot == "pbg_validity_months"));
}

#[test]
fn the_document_tells_the_period_and_the_start_of_om() {
    let mut p = project("turnkey", 40.0, &["om".to_string()]);
    p["om_months"] = json!(60);
    let open = make(p.clone()).markdown();
    assert!(open.contains("Period of operation and maintenance: 60 months") && open.contains("[Missing: Start of operation and maintenance]"));
    p["om_after_warranty"] = json!(true);
    assert!(make(p).markdown().contains("Start of operation and maintenance: after the warranty ends"));
}

#[test]
fn the_pbg_period_stays_open_until_the_order_and_the_delivery_are_known() {
    let missing = |edit: &dyn Fn(&mut Value)| {
        let mut p = project("turnkey", 40.0, &["om".to_string()]);
        p["om_months"] = json!(60);
        edit(&mut p);
        make(p).missing.into_iter().map(|m| m.slot).collect::<Vec<_>>()
    };
    let both = |ids: &[String], other: &str| ids.iter().any(|m| m == "pbg_validity_months") && ids.iter().any(|m| m == other);
    let found = missing(&|_| {});
    assert!(both(&found, "om_start"), "{found:?}");
    let found = missing(&|p| {
        p["om_after_warranty"] = json!(false);
        p["delivery_days"] = json!(null);
    });
    assert!(both(&found, "delivery_days"), "{found:?}");
    // Without the warranty the last obligation is not known, with O&M or without it.
    let found = missing(&|p| {
        p["om_after_warranty"] = json!(true);
        p["warranty_months"] = json!(null);
    });
    assert!(both(&found, "warranty_period"), "{found:?}");
    let found = missing(&|p| {
        p["om_months"] = json!(null);
        p["modules"] = json!([]);
        p["warranty_months"] = json!(null);
    });
    assert!(both(&found, "warranty_period"), "{found:?}");
    // An answer about the order says that there is O&M, so its period is asked.
    let found = missing(&|p| {
        p["om_months"] = json!(null);
        p["modules"] = json!([]);
        p["om_after_warranty"] = json!(true);
    });
    assert!(both(&found, "om_period"), "{found:?}");
    // The warranty of an item is enough.
    let found = missing(&|p| {
        p["om_after_warranty"] = json!(true);
        p["warranty_months"] = json!(null);
        p["item_warranty_months"] = json!({"Item A": 36});
    });
    assert!(!found.iter().any(|m| m == "pbg_validity_months"), "{found:?}");
    // Without O&M the order does not matter, and no one is asked.
    let found = missing(&|p| {
        p["om_months"] = json!(null);
        p["modules"] = json!([]);
    });
    assert!(!found.iter().any(|m| m == "om_start" || m == "pbg_validity_months"), "{found:?}");
}

#[test]
fn the_longest_warranty_of_an_item_counts_for_the_pbg() {
    let mut p = project("goods", 40.0, &[]);
    p["delivery_days"] = json!(30);
    p["item_warranty_months"] = json!({"Item A": 48});
    assert!(make(p).markdown().contains("valid for 51 months from"));
}

#[test]
fn the_draft_and_the_check_agree_on_the_pbg_period() {
    for after in [true, false] {
        for delivery in [1, 14, 30, 45, 90, 183, 365, 400] {
            for (warranty, om) in [(12, 12), (36, 60), (60, 36), (7, 1)] {
                let mut p = project("goods", 40.0, &[]);
                p["delivery_days"] = json!(delivery);
                p["warranty_months"] = json!(warranty);
                p["om_months"] = json!(om);
                p["om_after_warranty"] = json!(after);
                let f = make(p).findings;
                assert!(!f.iter().any(|f| ["R017", "R018", "R019"].contains(&f.rule.as_str())), "{after} {delivery} {warranty} {om}: {f:?}");
            }
        }
    }
}
