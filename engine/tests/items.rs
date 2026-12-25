//! TASK-015c: the item library, the specifications, the BoQ and the price schedule.
//! All items, quantities and buyers here are made up.

use nivid_engine::*;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
}

struct Kit {
    data: Data,
    templates: Templates,
}

impl Kit {
    fn new() -> Kit {
        let data = Data::load(&dir()).unwrap();
        let templates = Templates::load(&data, &dir()).unwrap();
        Kit { data, templates }
    }

    fn draft(&self, p: &Value) -> Result<Draft, String> {
        draft(&self.data, &self.templates, &serde_json::from_value(p.clone()).unwrap(), None)
    }

    fn library(&self) -> &Library {
        &self.templates.library
    }

    fn version(&self, id: &str) -> String {
        self.library().items.iter().find(|i| i.id == id).unwrap().confirm.clone()
    }
}

fn project(value: f64, items: Value, specifications: Value) -> Value {
    json!({
        "value_cr": value, "quantity": 20, "items": items, "specifications": specifications,
        "warranty_months": 36, "delivery_days": 45, "modules": [],
        "terms": {"rule_set": "central", "channel": "gem", "method": "bid", "bid_date": "2026-12-26", "bid_validity_days": 60, "ra": false, "main_place": "Town A"},
        "document": {"type": "goods", "values": {"bid_title": "Supply of equipment"}},
    })
}

/// A desktop from the library with every value settled, and an item of the officer's own.
fn two_items(k: &Kit) -> Value {
    let entry = k.library().items.iter().find(|i| i.id == "desktop_computer").unwrap();
    let mut values = serde_json::Map::new();
    for p in entry.parameters.iter().filter(|p| p.value.is_none()) {
        values.insert(p.id.clone(), if p.compare.is_some() { json!(4) } else { json!("As the approved sample") });
    }
    project(
        2.0,
        json!({"Desktop for the lab": 20, "Reading stand": 7}),
        json!({
            "Desktop for the lab": {"item": "desktop_computer", "confirmed": entry.confirm, "values": values},
            "Reading stand": {"unit": "Nos.", "rows": [{"label": "Load it carries", "value": 12, "unit": "kg", "compare": "at_least"}, {"label": "Finish", "value": "Smooth, without sharp edges"}]},
        }),
    )
}

fn section<'a>(d: &'a Draft, id: &str) -> &'a DraftSection {
    d.sections().find(|s| s.id == id).unwrap_or_else(|| panic!("no section {id}"))
}

fn body(d: &Draft, id: &str) -> String {
    section(d, id).body.join("\n")
}

/// The cells of all table rows in a text, without the frame.
fn rows(text: &str) -> Vec<Vec<String>> {
    let cells = |l: &str| l.trim().trim_matches('|').split('|').map(|c| c.trim().to_string()).collect::<Vec<_>>();
    text.lines().filter(|l| l.starts_with('|') && !l.contains("---")).map(cells).collect()
}

fn found<'a>(d: &'a Draft, rule: &str) -> Vec<&'a Finding> {
    d.findings.iter().filter(|f| f.rule == rule).collect()
}

const SPEC_CHECKS: [&str; 4] = ["R026", "R027", "R028", "R029"];

// ---------- 1 ----------

#[test]
fn t1_the_same_items_and_quantities_stand_in_all_four_places() {
    let k = Kit::new();
    let d = k.draft(&two_items(&k)).unwrap();
    let want = [("Desktop for the lab", "20"), ("Reading stand", "7")];
    for id in ["supply_list", "price_schedule"] {
        let r = rows(&body(&d, id));
        let got: Vec<(&str, &str, &str)> = r[1..].iter().map(|c| (c[1].as_str(), c[2].as_str(), c[3].as_str())).collect();
        assert_eq!(got, want.map(|(i, q)| (i, q, "Nos.")), "{id}");
    }
    let specs = body(&d, "schedule_specs");
    for (item, quantity) in want {
        assert!(specs.lines().any(|l| l.contains(item) && l.contains(quantity)), "{item} in {specs}");
    }
    // Every line of the specification is a line of the form, in the same words and order.
    let wanted: Vec<String> = rows(&specs).into_iter().filter(|c| c[0] != "No.").map(|c| format!("{}: {}", c[1], c[2])).collect();
    let form: Vec<String> = rows(&body(&d, "form_compliance_sheet")).into_iter().filter(|c| c.len() == 6 && c[0] != "Item").map(|c| c[1].clone()).collect();
    assert!(wanted.len() > 8);
    assert_eq!(form, wanted);
    assert!(specs.contains("| At least 12 kg |"), "{specs}");
}

#[test]
fn the_price_schedule_holds_no_price() {
    let k = Kit::new();
    let d = k.draft(&two_items(&k)).unwrap();
    let r = rows(&body(&d, "price_schedule"));
    assert!(r[0].len() > 4);
    assert!(r[1..].iter().all(|c| c[4..].iter().all(String::is_empty)), "{r:?}");
}

#[test]
fn more_price_lines_stand_beside_those_of_the_items() {
    let k = Kit::new();
    let mut p = two_items(&k);
    p["document"]["values"]["price_lines"] = json!("Transport to the site");
    let text = body(&k.draft(&p).unwrap(), "price_schedule");
    assert!(text.contains("Transport to the site") && text.contains("| Reading stand |"), "{text}");
}

#[test]
fn a_small_purchase_has_the_list_and_the_specifications_too() {
    let k = Kit::new();
    let mut p = two_items(&k);
    p["value_cr"] = json!(0.02);
    p["small_purchase"] = json!(true);
    let d = k.draft(&p).unwrap();
    assert!(body(&d, "requirement_note").contains("| Reading stand | 7 | Nos. |"));
    assert!(body(&d, "schedule_specs").contains("| At least 12 kg |"));
}

// ---------- 2 ----------

#[test]
fn t2_the_library_holds_no_brand_buyer_place_quantity_or_price() {
    let k = Kit::new();
    let raw = fs::read_to_string(dir().join("items.json")).unwrap();
    let v: Value = serde_json::from_str(&raw).unwrap();
    let project_input = regex::Regex::new(r"(?i)\b(?:quantity|price|rs|crore|lakh|buyer|department|district|state|school|university|hospital|warranty)\b").unwrap();
    for i in v["items"].as_array().unwrap() {
        let mut own = i.clone();
        own.as_object_mut().unwrap().remove("gem_category");
        let text = own.to_string().to_lowercase().replace("solid state", "");
        assert!(!project_input.is_match(&text), "{}: {:?}", i["id"], project_input.find(&text));
        // Each line of a specification, as the checks would see it.
        for p in i["parameters"].as_array().unwrap() {
            let line = format!("| 1 | {} | {} |", p["label"].as_str().unwrap(), p["value"].as_str().unwrap_or(""));
            let hits: Vec<String> = check_document(&k.data, None, &line).unwrap().into_iter().map(|f| f.rule).collect();
            assert!(hits.is_empty(), "{} {line}: {hits:?}", i["id"]);
        }
        assert!(i["sources"]["independent"].as_u64().unwrap() >= 1, "{}", i["id"]);
        assert!(i["sources"]["independent"].as_u64() <= i["sources"]["files"].as_u64(), "{}", i["id"]);
    }
}

#[test]
fn every_item_of_the_library_gives_a_draft_without_a_finding_of_its_own() {
    let k = Kit::new();
    for i in &k.library().items {
        let d = k.draft(&project(2.0, json!({&i.name: 3}), json!({&i.name: {"item": i.id, "confirmed": i.confirm}}))).unwrap();
        let bad: Vec<_> = d.findings.iter().filter(|f| SPEC_CHECKS.contains(&f.rule.as_str()) || ["R009", "R010", "R012", "R015", "R020", "R021", "R025"].contains(&f.rule.as_str())).map(|f| (&f.rule, &f.detail)).collect();
        assert!(bad.is_empty(), "{}: {bad:?}", i.id);
        let empty = i.parameters.iter().filter(|p| p.value.is_none()).count();
        assert_eq!(d.missing.iter().filter(|m| m.label.contains(&i.name)).count(), empty, "{}", i.id);
    }
}

#[test]
fn a_projector_is_not_in_the_library_until_there_is_a_source() {
    assert!(!fs::read_to_string(dir().join("items.json")).unwrap().to_lowercase().contains("projector"));
}

// ---------- 3 ----------

#[test]
fn t3_a_starting_value_that_is_not_confirmed_is_marked_and_blocks() {
    let k = Kit::new();
    let mut p = two_items(&k);
    let clean = k.draft(&p).unwrap();
    assert!(!clean.text().contains("Not confirmed: specification"), "an own item needs no confirmation");
    assert!(found(&clean, "R025").is_empty());

    p["specifications"]["Desktop for the lab"].as_object_mut().unwrap().remove("confirmed");
    let d = k.draft(&p).unwrap();
    assert!(body(&d, "schedule_specs").contains("[Not confirmed: specification of Desktop for the lab]"));
    let f = found(&d, "R025");
    assert_eq!(f.len(), 0, "the draft lists its marks itself");
    assert!(d.blocked.iter().any(|b| b.contains("not confirmed")), "{:?}", d.blocked);
    // In a file, the mark is found and stops the publish copy.
    let marks = check_marks(&k.data, &d.text());
    assert!(marks.iter().any(|f| f.rule == "R025" && f.blocks_publish));
    for changed in ["Not confirmed: specification of Reading stand", "(not confirmed : specification of Reading stand"] {
        assert!(check_marks(&k.data, changed).iter().any(|f| f.rule == "R025"), "{changed}");
    }
    assert!(!check_marks(&k.data, "The bid is not confirmed until the specification is accepted.").iter().any(|f| f.rule == "R025"));
}

#[test]
fn a_mark_that_is_half_deleted_or_typed_again_still_counts() {
    let k = Kit::new();
    let hits = |text: &str| check_marks(&k.data, text).into_iter().filter(|f| f.blocks_publish).map(|f| f.rule).collect::<Vec<_>>();
    for (rule, text) in [
        ("R025", "[Not confirmed]"),
        ("R025", "[Not confirmed: specification]"),
        ("R025", "Quantity: 2 Nos. Not confirmed"),
        ("R025", "Quantity: 2 Nos. Not confirmed: specification"),
        ("R025", "Not confirmed - specification of Desk"),
        ("R025", "[Not confirmed yet: specification of X]"),
        ("R025", "[Not confirmed: specifications of X]"),
        ("R025", "[Not confirmed: the specification of X]"),
        ("R025", "[Not\u{a0}confirmed: specification of X]"),
        ("R022", "| 3 | Processor cores | [Missing] |"),
        ("R022", "| 3 | Processor cores | Missing: Processor cores |"),
        ("R022", "| 3 | Processor cores | missing - Processor cores |"),
        ("R022", "| Desk | Load: Missing: specification of Desk: Load |  |"),
        ("R022", "[Missing: specification of Desk: Load"),
        ("R022", "| 3 | Load | [Missing specification of Desk: Load] |"),
        ("R022", "| 3 | Load | [Missing Load] |"),
        ("R022", "| 3 | Load | (missing specification of Desk: Load |"),
    ] {
        assert_eq!(hits(text), [rule], "{text}");
    }
    for text in [
        "A bid with a missing specification of an item is rejected.",
        "The specification is missing: specification of the pump",
        "Missing: damaged goods are replaced within 7 days.",
        "| Item | Missing | Not confirmed | Remarks |",
        "| 2 | Missing items | Replaced within 7 days |",
        "The dates are not confirmed.",
        "Missing specification of an item leads to rejection.",
        "The award is not confirmed: the specification of the item may change.",
        "If the order is not confirmed within 3 days, it ends.",
    ] {
        assert!(hits(text).is_empty(), "{text}: {:?}", hits(text));
    }
}

#[test]
fn a_confirmation_holds_for_one_entry_only() {
    let k = Kit::new();
    let mut p = two_items(&k);
    p["specifications"]["Desktop for the lab"] = json!({"item": "server", "confirmed": k.version("desktop_computer")});
    assert!(k.draft(&p).unwrap().text().contains("[Not confirmed: specification of Desktop for the lab]"));
    // The code comes from the content, also if nobody changed the version.
    let to = std::env::temp_dir().join(format!("nivid-items-code-{}", std::process::id()));
    fs::create_dir_all(to.join("templates")).unwrap();
    for f in ["templates/sections.json", "templates/slots.json", "clauses.json"] {
        fs::copy(dir().join(f), to.join(f)).unwrap();
    }
    let mut v: Value = serde_json::from_str(&fs::read_to_string(dir().join("items.json")).unwrap()).unwrap();
    let mut code = |edit: &dyn Fn(&mut Value)| {
        edit(&mut v["items"][0]);
        fs::write(to.join("items.json"), v.to_string()).unwrap();
        Templates::load(&k.data, &to).unwrap().library.items[0].confirm.clone()
    };
    let first = code(&|_| {});
    assert_eq!(first, k.library().items[0].confirm);
    assert_eq!(code(&|i| i["note"] = json!("Another remark")), first, "a remark is not in the document");
    assert_ne!(code(&|i| i["parameters"][0]["label"] = json!("Another label")), first);
}

#[test]
fn suggestions_from_one_source_say_so_until_they_are_confirmed() {
    let k = Kit::new();
    let mut p = two_items(&k);
    let said = |p: &Value| k.draft(p).unwrap().notes.iter().any(|n| n.contains("one source only") && n.contains("Desktop for the lab"));
    assert!(!said(&p));
    p["specifications"]["Desktop for the lab"].as_object_mut().unwrap().remove("confirmed");
    assert!(said(&p));
}

#[test]
fn a_confirmation_ends_when_the_library_entry_changes() {
    let k = Kit::new();
    let mut p = two_items(&k);
    p["specifications"]["Desktop for the lab"]["confirmed"] = json!("desktop_computer@00000000");
    let d = k.draft(&p).unwrap();
    assert!(d.text().contains("[Not confirmed: specification of Desktop for the lab]"));
    assert!(d.notes.iter().any(|n| n.contains("Desktop for the lab") && n.contains("changed")), "{:?}", d.notes);
}

#[test]
fn an_empty_parameter_is_asked_for_and_blocks() {
    let k = Kit::new();
    let id = "desktop_computer";
    let d = k.draft(&project(2.0, json!({"Desktop": 2}), json!({"Desktop": {"item": id, "confirmed": k.version(id)}}))).unwrap();
    let entry = k.library().items.iter().find(|i| i.id == id).unwrap();
    let empty: Vec<_> = entry.parameters.iter().filter(|p| p.value.is_none()).collect();
    assert!(!empty.is_empty());
    for p in empty {
        let mark = format!("[Missing: specification of Desktop: {}]", p.label);
        assert!(body(&d, "schedule_specs").contains(&mark), "{mark}");
        let m = d.missing.iter().find(|m| mark.contains(&format!(": {}]", m.label))).unwrap_or_else(|| panic!("{mark} is not listed"));
        assert!(m.question.contains(&p.label) && m.question.contains("Desktop") && m.from_project);
        assert!(!m.sections.is_empty());
        for changed in [mark.trim_matches(['[', ']']).to_string(), mark.trim_end_matches(']').to_string()] {
            assert!(check_marks(&k.data, &changed).iter().any(|f| f.rule == "R022"), "{changed}");
        }
    }
    assert!(!d.blocked.is_empty());
}

// ---------- 4 ----------

#[test]
fn t4_an_own_item_works_the_same_and_claims_no_gem_category() {
    let k = Kit::new();
    let d = k.draft(&two_items(&k)).unwrap();
    let about = |item: &str| d.notes.iter().filter(|n| n.contains("GeM category") && n.contains(item)).cloned().collect::<Vec<_>>().join(" ");
    assert!(about("Reading stand").contains("not confirmed"), "{:?}", d.notes);
    let category = k.library().items.iter().find(|i| i.id == "desktop_computer").unwrap().gem_category.clone().unwrap();
    assert!(about("Desktop for the lab").contains(&category.name) && about("Desktop for the lab").contains(&category.read_on));
    // It is a remark for the officer, not text of the document.
    assert!(!d.text().contains("GeM category"));

    let mut p = two_items(&k);
    p["terms"]["channel"] = json!("outside_gem");
    assert!(!k.draft(&p).unwrap().notes.iter().any(|n| n.contains("GeM category")));
}

#[test]
fn an_item_without_a_specification_is_asked_for() {
    let k = Kit::new();
    let mut p = two_items(&k);
    p["items"]["Wall clock"] = json!(3);
    let d = k.draft(&p).unwrap();
    assert!(d.missing.iter().any(|m| m.label.contains("Wall clock")));
    assert!(rows(&body(&d, "supply_list")).iter().any(|c| c[1] == "Wall clock" && c[2] == "3" && c[3].contains("[Missing")));
    assert!(body(&d, "schedule_specs").contains("Wall clock"));
}

// ---------- 5 ----------

#[test]
fn t5_a_value_changed_by_the_officer_is_kept_and_the_library_is_not_changed() {
    let k = Kit::new();
    let before = fs::read(dir().join("items.json")).unwrap();
    let mut p = two_items(&k);
    let spec = &mut p["specifications"]["Desktop for the lab"];
    spec["values"]["memory"] = json!(24);
    spec["values"]["ports"] = json!("Six USB ports and one display port");
    spec["leave_out"] = json!(["network"]);
    spec["rows"] = json!([{"label": "Colour", "value": "Black or grey"}]);
    let d = k.draft(&p).unwrap();
    let r = rows(&body(&d, "schedule_specs"));
    let row = |label: &str| r.iter().filter(|c| c[1] == label).map(|c| c[2].clone()).collect::<Vec<_>>();
    assert_eq!(row("Memory"), ["At least 24 GB"]);
    assert_eq!(row("Ports"), ["Six USB ports and one display port"]);
    assert_eq!(row("Colour"), ["Black or grey"]);
    assert!(row("Network").is_empty());
    // The numbers have no gap.
    let numbers: Vec<&str> = r.iter().take_while(|c| c[1] != "Load it carries").filter(|c| c[0] != "No.").map(|c| c[0].as_str()).collect();
    assert_eq!(numbers, (1..=numbers.len()).map(|n| n.to_string()).collect::<Vec<_>>());
    assert_eq!(fs::read(dir().join("items.json")).unwrap(), before);
}

#[test]
fn a_range_and_a_limit_read_well() {
    let k = Kit::new();
    let p = project(2.0, json!({"Meter": 1}), json!({"Meter": {"unit": "Nos.", "rows": [
        {"label": "Input voltage", "value": [140, 290], "unit": "V", "compare": "range"},
        {"label": "Noise", "value": 39.5, "unit": "dB", "compare": "at_most"},
        {"label": "Efficiency", "value": 90, "unit": "%", "compare": "at_least"},
        {"label": "Channels", "value": 2, "compare": "at_least"},
    ]}}));
    let text = body(&k.draft(&p).unwrap(), "schedule_specs");
    for want in ["| 140 to 290 V, or wider |", "| At most 39.5 dB |", "| At least 90% |", "| At least 2 |"] {
        assert!(text.contains(want), "{want} in {text}");
    }
}

// ---------- 6 ----------

fn own_row(label: &str, value: &str) -> Value {
    project(2.0, json!({"Unit A": 1}), json!({"Unit A": {"unit": "Nos.", "rows": [{"label": label, "value": value}]}}))
}

#[test]
fn t6_each_check_finds_its_case_and_leaves_a_clean_one() {
    let k = Kit::new();
    let cases = [
        ("R026", "Processor", "Intel Core i5 or higher"),
        ("R026", "Processor", "AMD Ryzen 5 or equivalent"),
        ("R027", "Operating system", "Windows 11 Pro"),
        ("R027", "Front glass", "Gorilla Glass 3"),
        ("R028", "Weight", "4.2 kg"),
        ("R028", "Screen size", "65 inch"),
        ("R028", "Dimensions", "600 x 450 x 725 mm"),
        ("R026", "Processor", "intel core i5"),
        ("R026", "Processor", "i5-13400 or higher"),
        ("R028", "Monitor size", "21.5 inch"),
        ("R028", "Display", "65 inch"),
        ("R028", "Weight (kg)", "4.2"),
        ("R029", "Certificates", "CE certified"),
        ("R029", "Certificates", "CE and FCC"),
        ("R029", "Certificates", "UL listed"),
    ];
    for (rule, label, value) in cases {
        let d = k.draft(&own_row(label, value)).unwrap();
        let hits: Vec<&str> = d.findings.iter().map(|f| f.rule.as_str()).filter(|r| SPEC_CHECKS.contains(r)).collect();
        assert_eq!(hits, [rule], "{label}: {value}");
        let f = found(&d, rule)[0];
        assert_eq!(f.severity, "advisory");
        assert!(!f.blocks_publish);
        assert!(d.text()[f.at.clone().unwrap()].chars().any(char::is_alphanumeric));
    }
    let clean = [
        ("Processor", "At least 6 cores, launched in the last two years"),
        ("Operating system", "Windows 11 or equivalent"),
        ("Front glass", "Toughened glass"),
        ("Weight", "At most 5 kg"),
        ("Weight", "Up to 5 kg"),
        ("Screen size", "65 inch or larger"),
        ("Length", "450 to 600 mm"),
        ("Certificates", "CE, FCC or equivalent"),
        ("Certificates", "BIS registration"),
        ("Output voltage", "230 V"),
        ("Paper size", "A4 and Legal"),
        ("Front glass", "Gorilla Glass 3 or equivalent"),
        ("Weight", "Not exceeding 5 kg"),
        ("Weight", "Should not exceed 5 kg"),
        ("Weight", "Less than 5 kg"),
        ("Weight", "5 kg or under"),
        ("Weight", "5 kg +/- 5%"),
        ("Screen size", "55 inch or bigger"),
        ("Screen size", "65 inch+"),
        ("Approval", "By the CE, PWD"),
        ("Works", "Doors and Windows 12 Nos."),
        ("Works with", "Windows and Android"),
        ("App", "For Android and iOS"),
    ];
    for (label, value) in clean {
        let d = k.draft(&own_row(label, value)).unwrap();
        let hits: Vec<_> = d.findings.iter().filter(|f| SPEC_CHECKS.contains(&f.rule.as_str())).map(|f| (&f.rule, &f.detail)).collect();
        assert!(hits.is_empty(), "{label}: {value}: {hits:?}");
    }
}

#[test]
fn a_name_that_comes_often_gives_one_finding() {
    let k = Kit::new();
    let text = "| 1 | Processor | Intel Core i5 |\n| 2 | Chipset | Intel |\n| 3 | Board | Intel |";
    let f: Vec<Finding> = check_document(&k.data, None, text).unwrap().into_iter().filter(|f| f.rule == "R026").collect();
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].detail.contains('3'), "{}", f[0].detail);
}

#[test]
fn a_list_of_abbreviations_asks_for_no_certificate() {
    let k = Kit::new();
    let found = |text: &str| check_document(&k.data, None, text).unwrap().iter().any(|f| f.rule == "R029");
    assert!(!found("| FCC | Federal Communications Commission |"));
    assert!(found("| 4 | FCC | Needed |"));
}

#[test]
fn a_comment_on_a_specification_says_that_no_rule_is_behind_it() {
    let k = Kit::new();
    let p = own_row("Processor", "Intel Core i5");
    let d = k.draft(&p).unwrap();
    let file = word::from_draft(&k.data, &k.templates, &d, None, None).unwrap();
    let project: Project = serde_json::from_value(p).unwrap();
    let r = word::review(&k.data, &file, &word::Options { kind: Some("goods"), project: Some(&project), record: None }).unwrap();
    let c = r.comments.iter().find(|c| c.findings.iter().any(|f| f.rule == "R026")).expect("a comment");
    assert!(c.paragraphs.join(" ").contains("Advisory \u{2013} no specific rule"), "{:?}", c.paragraphs);
}

// ---------- 7 ----------

#[test]
fn t7_an_unknown_id_in_the_project_is_refused_and_named() {
    let k = Kit::new();
    let one = |spec: Value| k.draft(&project(2.0, json!({"A": 1}), json!({"A": spec}))).unwrap_err();
    let row = |r: Value| one(json!({"unit": "Nos.", "rows": [r]}));
    let cases = [
        (one(json!({"item": "flying_carpet"})), "flying_carpet"),
        (one(json!({"item": "desktop_computer", "values": {"wings": 2}})), "wings"),
        (one(json!({"item": "desktop_computer", "leave_out": ["wings"]})), "wings"),
        (one(json!({"unit": "bushel"})), "bushel"),
        (row(json!({"label": "Load", "value": 2, "unit": "stone", "compare": "at_least"})), "stone"),
        (row(json!({"label": "Load", "value": 2, "unit": "kg"})), "Load"),
        (row(json!({"label": "Load", "value": [9, 2], "unit": "kg", "compare": "range"})), "Load"),
        (row(json!({"label": "Load", "value": [2, 9], "unit": "kg", "compare": "at_least"})), "Load"),
        (row(json!({"label": "Load", "value": 0, "unit": "kg", "compare": "at_least"})), "Load"),
        (row(json!({"label": "Load", "value": "a | b"})), "Load"),
        (row(json!({"label": " ", "value": "x"})), "label"),
        (one(json!({"item": "desktop_computer", "rows": [{"label": "Memory", "value": "x"}]})), "Memory"),
        (row(json!({"label": "Load", "value": true})), "Load"),
        (row(json!({"label": "Load", "value": [1, 2, 3], "compare": "range"})), "Load"),
        (row(json!({"label": "Load", "value": 0.000001, "unit": "kg", "compare": "at_least"})), "Load"),
        (row(json!({"label": "Load", "value": [0.00001, 5], "unit": "kg", "compare": "range"})), "Load"),
        (row(json!({"label": "Load", "value": "4", "unit": "kg", "compare": "at_least"})), "Load"),
        (k.draft(&project(2.0, json!({"X": 1, "x ": 2}), json!({"X": {"unit": "Nos."}}))).unwrap_err(), "'x '"),
        (k.draft(&project(2.0, json!({"A": 1}), json!({"B": {"unit": "Nos."}}))).unwrap_err(), "'B'"),
        (k.draft(&project(2.0, json!({"A [x]": 1}), json!({"A [x]": {"unit": "Nos."}}))).unwrap_err(), "A [x]"),
    ];
    for (error, name) in cases {
        assert!(error.contains(name), "{name}: {error}");
    }
}

#[test]
fn a_wrong_library_fails_to_load_and_names_the_fault() {
    let data = Data::load(&dir()).unwrap();
    let to = std::env::temp_dir().join(format!("nivid-items-{}", std::process::id()));
    fs::create_dir_all(to.join("templates")).unwrap();
    for f in ["templates/sections.json", "templates/slots.json", "clauses.json"] {
        fs::copy(dir().join(f), to.join(f)).unwrap();
    }
    let good: Value = serde_json::from_str(&fs::read_to_string(dir().join("items.json")).unwrap()).unwrap();
    let load = |edit: &dyn Fn(&mut Value)| {
        let mut v = good.clone();
        edit(&mut v);
        fs::write(to.join("items.json"), v.to_string()).unwrap();
        Templates::load(&data, &to).map(|_| ())
    };
    assert!(load(&|_| {}).is_ok());
    type Edit<'a> = &'a dyn Fn(&mut Value);
    let cases: [(Edit, &str); 9] = [
        (&|v| v["items"][0]["unit"] = json!("bushel"), "bushel"),
        (&|v| v["items"][0]["parameters"][0]["unit"] = json!("stone"), "stone"),
        (&|v| v["items"][0]["group"] = json!("no_group"), "no_group"),
        (&|v| v["items"][1]["id"] = v["items"][0]["id"].clone(), "twice"),
        (&|v| v["items"][0]["parameters"][1]["id"] = v["items"][0]["parameters"][0]["id"].clone(), "twice"),
        (&|v| v["items"][0]["parameters"][1]["label"] = v["items"][0]["parameters"][0]["label"].clone(), "twice"),
        (&|v| v["items"][0]["parameters"] = json!([]), "parameter"),
        (&|v| v["items"][0]["colour"] = json!("red"), "colour"),
        (&|v| v["items"][0]["parameters"][0] = json!({"id": "x", "label": "X", "value": 5}), "'X'"),
    ];
    for (edit, name) in cases {
        let e = load(edit).unwrap_err();
        assert!(e.contains(name) && e.contains("items.json"), "{name}: {e}");
    }
}

// ---------- 8 and 9 ----------

#[test]
fn t8_the_oem_figures_use_the_same_names_and_quantities() {
    let k = Kit::new();
    let mut p = two_items(&k);
    p["ratio_overrides"] = json!({"oem_supply_qty_cum": 1.0});
    let p: Project = serde_json::from_value(p).unwrap();
    let names: BTreeSet<String> = compute(&k.data, &p).into_iter().filter_map(|f| f.item).collect();
    {
        assert_eq!(names, p.items.keys().cloned().collect());
    }
    let d = k.draft(&serde_json::to_value(&p).unwrap()).unwrap();
    let listed: BTreeSet<String> = rows(&body(&d, "supply_list"))[1..].iter().map(|c| c[1].clone()).collect();
    assert_eq!(listed, p.items.keys().cloned().collect());
}

#[test]
fn t9_an_old_project_file_gives_the_same_draft_as_before() {
    let k = Kit::new();
    let mut old = two_items(&k);
    old.as_object_mut().unwrap().remove("specifications");
    let d = k.draft(&old).unwrap();
    assert!(body(&d, "supply_list").contains("Items and quantities: Desktop for the lab: 20; Reading stand: 7"));
    assert!(body(&d, "schedule_specs").contains("[Missing: Specifications]"));
    assert_eq!(rows(&body(&d, "form_compliance_sheet")).iter().filter(|c| c[0] == "3").count(), 1, "three empty lines for the bidder");
}

// ---------- the Word file and the program ----------

#[test]
fn the_word_file_shows_open_marks_in_the_tables() {
    let k = Kit::new();
    let d = k.draft(&project(2.0, json!({"Desktop": 2}), json!({"Desktop": {"item": "desktop_computer"}}))).unwrap();
    let file = word::from_draft(&k.data, &k.templates, &d, None, None).unwrap();
    let r = word::review(&k.data, &file, &word::Options { kind: Some("goods"), project: None, record: None }).unwrap();
    assert!(r.findings.iter().any(|f| f.rule == "R025"));
    let missing = r.findings.iter().filter(|f| f.rule == "R022" && f.detail.contains("Desktop")).count();
    assert_eq!(missing, d.missing.iter().filter(|m| m.label.contains("Desktop")).count());
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(file)).unwrap();
    let mut xml = String::new();
    std::io::Read::read_to_string(&mut zip.by_name("word/document.xml").unwrap(), &mut xml).unwrap();
    let cells: Vec<&str> = xml.split("<w:tc>").skip(1).map(|c| c.split("</w:tc>").next().unwrap()).filter(|c| c.contains("[Missing")).collect();
    assert!(!cells.is_empty() && cells.iter().all(|c| c.contains("NividMark")));
}

#[test]
fn the_program_lists_the_library() {
    let run = |json: bool| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_nivid-engine"));
        c.arg("--data").arg(dir()).arg("items");
        if json {
            c.arg("--json");
        }
        let o = c.output().unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8(o.stdout).unwrap()
    };
    let text = run(false);
    let v: Value = serde_json::from_str(&run(true)).unwrap();
    let all = v["items"].as_array().unwrap();
    assert!(all.len() > 20);
    for i in all {
        assert!(text.contains(i["id"].as_str().unwrap()) && text.contains(i["name"].as_str().unwrap()));
    }
}
