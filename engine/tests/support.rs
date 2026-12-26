//! Help desk and staff during the warranty, tables of answers, and neutral specification lines (TASK-015f).
//! Every name and figure is made up. Nothing here comes from a real bid.

use nivid_engine::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn project(kind: &str, value: f64, modules: &[&str]) -> Value {
    json!({
        "value_cr": value, "quantity": 30, "warranty_months": 36, "delivery_days": 90, "modules": modules,
        "terms": {"rule_set": "central", "channel": "gem", "method": "bid", "bid_date": "2026-12-23", "supply": "goods", "emd_pct": 2, "pbg_pct": 3, "ra": false},
        "document": {"type": kind, "values": {}}
    })
}

fn with(mut p: Value, support: Option<bool>, values: Value) -> Value {
    if let Some(x) = support {
        p["warranty_support"] = json!(x);
    }
    p["document"]["values"] = values;
    p
}

fn attempt(p: &Value) -> Result<Draft, String> {
    let d = Data::load(&data_dir()).unwrap();
    let t = Templates::load(&d, &data_dir()).unwrap();
    draft(&d, &t, &serde_json::from_value(p.clone()).unwrap(), None)
}

fn make(p: &Value) -> Draft {
    attempt(p).unwrap()
}

fn has(x: &Draft, id: &str) -> bool {
    x.parts.iter().flat_map(|p| &p.sections).any(|s| s.id == id)
}

fn body(x: &Draft, id: &str) -> String {
    x.parts.iter().flat_map(|p| &p.sections).find(|s| s.id == id).unwrap_or_else(|| panic!("no section {id}")).body.join("\n")
}

fn asked(x: &Draft, slot: &str) -> bool {
    x.missing.iter().any(|m| m.slot == slot)
}

const SUPPORT: [&str; 6] = ["helpdesk", "sla_table", "penalty_rules", "manpower", "labour_compliance", "form_cv"];

// 1
#[test]
fn yes_brings_in_help_desk_and_staff_without_an_om_period() {
    let p = project("turnkey", 40.0, &["installation"]);
    let (yes, no) = (make(&with(p.clone(), Some(true), json!({}))), make(&with(p, Some(false), json!({}))));
    for id in SUPPORT {
        assert!(has(&yes, id) && !has(&no, id), "{id}");
    }
    assert!(!has(&yes, "om") && !has(&yes, "payment_recurring") && !has(&yes, "pmu"));
    for slot in ["om_period", "om_start"] {
        assert!(!asked(&yes, slot), "{slot}");
    }
    let pbg = |x: &Draft| x.filled.iter().find(|f| f.slot == "pbg_validity_months").map(|f| f.value.clone());
    assert!(pbg(&yes).is_some());
    assert_eq!(pbg(&yes), pbg(&no), "help during the warranty does not lengthen the PBG");
    assert!(!asked(&yes, "warranty_support") && !asked(&no, "warranty_support"));
}

// 2
#[test]
fn the_question_is_asked_once_and_only_where_the_answer_changes_the_draft() {
    let open = make(&project("turnkey", 40.0, &["installation"]));
    let q: Vec<_> = open.missing.iter().filter(|m| m.slot == "warranty_support").collect();
    assert_eq!(q.len(), 1);
    assert_eq!(q[0].question, "Is a help desk or staff needed during the warranty?");
    assert!(q[0].from_project && q[0].ask == Ask::First && q[0].sections.len() == 1);
    assert!(!has(&open, "helpdesk"), "nothing is assumed");
    assert!(asked(&make(&project("turnkey", 40.0, &["om"])), "warranty_support"), "staff could still come in");
    assert!(!asked(&make(&project("turnkey", 40.0, &["om", "manpower"])), "warranty_support"));
    assert!(!asked(&make(&project("goods", 0.7, &[])), "warranty_support"), "a small bid has no such section");
}

// 3
#[test]
fn the_answer_fits_the_type_and_the_size_of_the_bid() {
    let goods = make(&with(project("goods", 40.0, &[]), Some(true), json!({})));
    assert!(has(&goods, "helpdesk") && has(&goods, "sla_table") && !has(&goods, "manpower"));
    assert!(goods.notes.iter().any(|n| n.contains("no section on staff")), "{:?}", goods.notes);
    let small = make(&with(project("goods", 0.7, &[]), Some(true), json!({})));
    assert!(!has(&small, "helpdesk") && small.notes.iter().any(|n| n.contains("no section on a help desk")), "{:?}", small.notes);
    let full = make(&with(project("turnkey", 40.0, &[]), Some(true), json!({})));
    assert!(!full.notes.iter().any(|n| n.contains("no section on staff") || n.contains("no section on a help desk")));
    // Named roles belong to a bid with staff.
    let named = |support| make(&with(project("turnkey", 40.0, &[]), Some(support), json!({"need_statement": "Key personnel run the rooms."})));
    let hits = |x: &Draft| x.findings.iter().filter(|f| f.detail.starts_with("Key personnel")).count();
    assert_eq!((hits(&named(true)), hits(&named(false))), (0, 1));
}

// 4
#[test]
fn deductions_during_the_warranty_do_not_rest_on_a_bill_that_does_not_exist() {
    let p = |modules: &[&str], support| make(&with(project("turnkey", 40.0, modules), support, json!({})));
    let warranty = p(&[], Some(true));
    assert!(!body(&warranty, "penalty_rules").contains("billing cycle") && !asked(&warranty, "breach_cycles"));
    assert!(asked(&warranty, "support_cap_percent") && asked(&warranty, "support_deduction_from"));
    assert!(!body(&warranty, "helpdesk").contains("bill"));
    assert!(body(&warranty, "labour_compliance").contains("when the purchaser asks"));
    let om = p(&["om"], Some(false));
    assert!(body(&om, "penalty_rules").contains("billing cycle") && !asked(&om, "support_cap_percent"));
    let both = p(&["om"], Some(true));
    assert!(body(&both, "penalty_rules").contains("billing cycle") && asked(&both, "support_cap_percent"));
}

type Answers = Vec<(&'static str, Value)>;

/// Section, module, and an answer for each column with two rows.
fn tables() -> Vec<(&'static str, &'static str, Answers)> {
    vec![
        ("training", "training", vec![("training_topic", json!(["Use", "Upkeep"])), ("training_batches", json!(["2 of 20 people", "1 of 5 people"])), ("training_days", json!([1, 3]))]),
        ("manpower", "manpower", vec![("position_list", json!(["Leader", "Helper"])), ("position_count", json!([1, 4])), ("qualification", json!(["Degree X", "Diploma Y"]))]),
        ("sla_table", "om", vec![("sla_parameter", json!(["Repair", "Answer"])), ("sla_target", json!(["2 days", "1 hour"])), ("sla_penalty", json!(["Sum X", "Sum Y"]))]),
        ("sla_recurring", "recurring", vec![("recurring_sla_parameter", json!(["Line", "Cloud"])), ("recurring_sla_target", json!(["Always", "Mostly"])), ("recurring_sla_penalty", json!(["Sum X", "Sum Y"]))]),
    ]
}

fn rows(text: &str) -> Vec<Vec<String>> {
    text.lines().filter(|l| l.starts_with('|')).map(|l| l.trim_matches('|').split('|').map(|c| c.trim().to_string()).collect()).collect()
}

// 5
#[test]
fn answers_that_belong_together_stand_in_one_row() {
    for (id, module, answers) in tables() {
        let values: Value = answers.iter().map(|(k, v)| (k.to_string(), v.clone())).collect::<serde_json::Map<_, _>>().into();
        let x = make(&with(project("turnkey", 40.0, &[module]), None, values));
        let t = rows(&body(&x, id));
        assert_eq!(t.len(), 4, "{id}: a head, a line and two rows: {t:?}");
        for (n, row) in t[2..].iter().enumerate() {
            assert_eq!(row[0], (n + 1).to_string());
            for ((slot, all), cell) in answers.iter().zip(&row[1..]) {
                let want = &all[n];
                assert!(want.as_str().map_or_else(|| cell.starts_with(&want.to_string()), |w| cell == w), "{id} {slot}: '{cell}' for {want}");
                assert!(!asked(&x, slot), "{slot}");
            }
        }
    }
    let mut p = with(project("goods", 40.0, &[]), Some(false), json!({"milestone_name": "Delivery; Acceptance"}));
    p["terms"]["milestones"] = json!([70, 30]);
    let t = rows(&body(&make(&p), "payment_milestones"));
    assert_eq!(t[2..], [["1", "Delivery", "70%"], ["2", "Acceptance", "30%"]]);
}

// 6
#[test]
fn an_answer_that_does_not_fit_the_rows_is_asked_again_and_never_guessed() {
    let p = |v: Value| make(&with(project("turnkey", 40.0, &["manpower", "training"]), Some(false), v));
    // A total is not the number for each position.
    let x = p(json!({"position_list": ["Leader", "Helper"], "position_count": 5, "qualification": ["Degree X", "Diploma Y"]}));
    let t = rows(&body(&x, "manpower"));
    assert!(t[2..].iter().all(|r| r[2].contains("Number of staff") && r[2].starts_with('[')), "{t:?}");
    assert!(asked(&x, "position_count") && !x.filled.iter().any(|f| f.slot == "position_count"));
    assert!(x.notes.iter().any(|n| n.starts_with("Number of staff: 1 answer for 2 rows")), "{:?}", x.notes);
    // An empty place in the middle does not move the others up.
    let x = p(json!({"position_list": ["Leader", "Helper", "Clerk"], "position_count": [1, 2, 3], "qualification": ["Degree X", "", "Diploma Y"]}));
    let t = rows(&body(&x, "manpower"));
    assert!(t[2][3] == "Degree X" && t[3][3].starts_with('[') && t[4][3] == "Diploma Y", "{t:?}");
    assert!(asked(&x, "qualification"));
    // Without the names, the rows still show.
    let x = p(json!({"position_count": [1, 2]}));
    let t = rows(&body(&x, "manpower"));
    assert!(t.len() == 4 && t[2][1].starts_with('[') && t[3][2] == "2", "{t:?}");
    // One length can hold for every training, and one row keeps its whole answer.
    let x = p(json!({"training_topic": ["Use", "Upkeep"], "training_batches": ["2", "1"], "training_days": 3}));
    assert!(rows(&body(&x, "training"))[2..].iter().all(|r| r[3] == "3 days"));
    let x = p(json!({"position_list": "Leader", "position_count": 1, "qualification": "Degree X; 5 years of work"}));
    assert_eq!(rows(&body(&x, "manpower"))[2][3], "Degree X; 5 years of work");
}

#[test]
fn a_typed_text_never_moves_an_answer_to_another_row() {
    let p = |v: Value| make(&with(project("turnkey", 40.0, &["manpower"]), Some(false), v));
    let x = p(json!({"position_list": "Leader;;Clerk;", "position_count": [1, 2, 3], "qualification": "Degree X; 5 years; more"}));
    let t = rows(&body(&x, "manpower"));
    assert!(t.len() == 5 && t[2][1] == "Leader" && t[3][1].starts_with('[') && t[4][1] == "Clerk" && t[4][2] == "3", "{t:?}");
    assert!(asked(&x, "position_list"));
    // A semicolon can stand inside one answer, so the text is not cut into rows.
    assert!(asked(&x, "qualification") && t[2..].iter().all(|r| r[3].starts_with('[')), "{t:?}");
    let x = p(json!({"position_list": "Leader", "qualification": ["A", "B"]}));
    assert!(x.notes.iter().any(|n| n.contains("2 answers for 1 row of")), "{:?}", x.notes);
}

#[test]
fn usual_answers_are_never_set_beside_rows_of_the_project() {
    let d = Data::load(&data_dir()).unwrap();
    let t = Templates::load(&d, &data_dir()).unwrap();
    let who: Profile = serde_json::from_value(json!({"name": "Department A", "rule_set": "central", "usual_answers": {
        "sla_parameter": ["Repair", "Answer"], "sla_target": ["2 days", "1 hour"], "sla_penalty": ["P", "Q"],
        "milestone_name": ["Delivery", "Acceptance"], "milestone_percent": [60, 40], "qualification": "Degree X"
    }})).unwrap();
    let run = |p: Value| draft(&d, &t, &serde_json::from_value(p).unwrap(), Some(&who)).unwrap();
    let all = run(with(project("turnkey", 40.0, &["om"]), Some(false), json!({})));
    assert_eq!(rows(&body(&all, "sla_table"))[2], ["1", "Repair", "2 days", "P"]);
    assert_eq!(rows(&body(&all, "payment_milestones"))[3], ["2", "Acceptance", "40%"]);
    let mut p = with(project("turnkey", 40.0, &["om"]), Some(true), json!({"sla_parameter": ["Answer", "Repair"], "position_list": ["Leader"]}));
    p["terms"]["milestones"] = json!([30, 70]);
    let x = run(p);
    for slot in ["sla_target", "sla_penalty", "milestone_name", "qualification"] {
        assert!(asked(&x, slot), "{slot}");
    }
    assert!(!asked(&x, "sla_parameter") && !asked(&x, "milestone_percent"));
    assert_eq!(x.notes.iter().filter(|n| n.contains("the usual answer is not used")).count(), 4, "{:?}", x.notes);
}

#[test]
fn nothing_answered_gives_one_open_row_and_each_question_once() {
    let x = make(&project("turnkey", 40.0, &["manpower"]));
    let t = rows(&body(&x, "manpower"));
    assert!(t.len() == 3 && t[2][1..].iter().all(|c| c.starts_with('[')), "{t:?}");
    for slot in ["position_list", "position_count", "qualification"] {
        assert_eq!(x.missing.iter().filter(|m| m.slot == slot).count(), 1, "{slot}");
    }
}

#[test]
fn a_wrong_answer_for_a_table_is_refused() {
    let p = |v: Value| attempt(&with(project("turnkey", 40.0, &["manpower"]), None, v));
    assert!(p(json!({"position_list": ["A | B"]})).unwrap_err().contains("'|'"));
    assert!(p(json!({"position_count": [1, "two"]})).unwrap_err().contains("position_count"));
    assert!(p(json!({"position_count": [1, 1.5]})).unwrap_err().contains("whole number"));
    assert!(p(json!({"position_count": [1, -2]})).unwrap_err().contains("position_count"));
    // Only a blank of a table takes a list of numbers.
    assert!(p(json!({"minimum_staff": [1, 2]})).unwrap_err().contains("minimum_staff"));
}

// 7
#[test]
fn the_new_specification_lines_do_not_narrow_the_competition() {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(data_dir().join("items.json")).unwrap()).unwrap();
    let lines = |id: &str| v["items"].as_array().unwrap().iter().find(|i| i["id"] == id).unwrap()["parameters"].as_array().unwrap().clone();
    let new = [
        ("interactive_panel", &["colours", "body", "board_coating", "video"][..]),
        ("line_interactive_ups", &["efficiency", "temperature", "humidity"]),
        ("multifunction_printer", &["systems"]),
        ("chair", &["armrests"]),
        ("device_management", &["systems", "remote_help"]),
        ("learning_software", &["bookmarks"]),
    ];
    let narrow = ["intel", "amd", "windows", "android", "hevc", "pcie", "sff", "iso", "ce", "fcc", "exactly", "only"];
    for (item, ids) in new {
        let all = lines(item);
        for id in ids {
            let line = all.iter().find(|p| p["id"] == *id).unwrap_or_else(|| panic!("{item} {id}"));
            let text = format!("{} {}", line["label"], line["value"]).to_lowercase();
            assert!(!text.split(|c: char| !c.is_alphanumeric()).any(|w| narrow.contains(&w)), "{item} {id}: {text}");
            assert!(!line["value"].is_null(), "{item} {id}");
            assert!(!line["value"].is_number() || line["compare"] == "at_least" || line["compare"] == "at_most", "{item} {id} is an exact figure");
        }
    }
}
