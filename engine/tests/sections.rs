//! TASK-015b: the sections and forms of T3 to T5 have text.

use nivid_engine::*;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const TYPES: [&str; 2] = ["goods", "turnkey"];
const CHANNELS: [&str; 2] = ["gem", "outside_gem"];
const TIERS: [(&str, f64); 5] = [("T1", 0.7), ("T2", 2.0), ("T3", 4.0), ("T4", 8.0), ("T5", 40.0)];
/// No text until the rules on the split of an order are in the table (TASK-014).
const WAITS: [&str; 1] = ["split_award"];
/// The sections and forms that this task gives a text.
const NEW: [&str; 44] = [
    "abbreviations", "definitions", "compliant_bids", "proposal_costs_language", "technical_proposal_structure", "pq_manpower_office", "technical_scoring_poc", "matching_rounds",
    "site_survey", "functional_requirements", "device_management", "content_lms", "connectivity_hosting", "manpower", "pmu", "helpdesk", "om", "live_site_working", "governance",
    "data_protection", "ip", "change_in_law", "permits", "sample_approval", "third_party_audit", "change_control",
    "payment_recurring", "sla_table", "sla_recurring",
    "form_prebid", "form_pq_checklist", "form_emd_bg", "form_poa", "form_no_deviation", "form_total_responsibility", "form_oem_undertaking", "form_service_centres", "form_insolvency",
    "form_subletting", "form_cv", "form_manufacturing", "form_pdi_checklist", "form_asset_register", "form_site_survey",
];

static LOADED: LazyLock<(Data, Templates)> = LazyLock::new(|| {
    let d = Data::load(&dir()).unwrap();
    let t = Templates::load(&d, &dir()).unwrap();
    (d, t)
});

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn read(name: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(dir().join(name)).unwrap()).unwrap()
}

fn all_modules() -> Vec<String> {
    read("modules.json")["modules"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_string()).collect()
}

fn list(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().map(|x| x.as_str().unwrap().to_string()).collect()
}

fn sections() -> Vec<Value> {
    read("templates/sections.json")["parts"].as_array().unwrap().iter().flat_map(|p| p["sections"].as_array().unwrap().clone()).collect()
}

/// The clauses of the new sections, as the data file holds them.
fn new_clauses() -> Vec<Value> {
    let ids: BTreeSet<String> = sections().iter().filter(|s| NEW.contains(&s["id"].as_str().unwrap())).flat_map(|s| list(&s["clauses"])).collect();
    let out: Vec<Value> = read("clauses.json")["clauses"].as_array().unwrap().iter().filter(|c| ids.contains(c["id"].as_str().unwrap())).cloned().collect();
    assert_eq!(out.len(), NEW.len(), "one clause for each section");
    out
}

/// Every string of a clause that can reach the document.
fn strings(c: &Value) -> Vec<String> {
    let mut out = vec![c["title"].as_str().unwrap().to_string()];
    for p in c["text"].as_array().unwrap() {
        out.extend([p, &p["text"], &p["without"]].into_iter().filter_map(Value::as_str).map(String::from));
        out.extend(list(&p["columns"]));
        out.extend(list(&p["rows"]));
    }
    out
}

fn project(kind: &str, channel: &str, value: f64, modules: &[String]) -> Value {
    json!({"value_cr": value, "quantity": 120, "items": {"Item A": 120}, "warranty_months": 24, "delivery_days": 45, "modules": modules,
        "terms": {"rule_set": "central", "channel": channel, "method": "bid", "bid_date": "2026-12-26", "bid_validity_days": 60,
            "emd_pct": 2, "pbg_pct": 4, "payment_days": 9, "ra": false, "main_place": "Town A"},
        "document": {"type": kind, "values": {"bid_title": "Supply of Item A"}}})
}

fn make(p: Value) -> Draft {
    draft(&LOADED.0, &LOADED.1, &serde_json::from_value(p).unwrap(), None).unwrap()
}

fn with(mut p: Value, values: &[(&str, Value)]) -> Value {
    for (k, v) in values {
        p["document"]["values"][*k] = v.clone();
    }
    p
}

fn section<'a>(x: &'a Draft, id: &str) -> &'a DraftSection {
    x.sections().find(|s| s.id == id).unwrap_or_else(|| panic!("no section {id}"))
}

fn body(x: &Draft, id: &str) -> String {
    section(x, id).body.join("\n")
}

/// No module, each one alone, and all together.
fn module_sets() -> Vec<Vec<String>> {
    let all = all_modules();
    std::iter::once(Vec::new()).chain(all.iter().map(|m| vec![m.clone()])).chain([all.clone()]).collect()
}

fn each(mut check: impl FnMut(&str, &str, &[String], &Draft)) {
    for kind in TYPES {
        for channel in CHANNELS {
            for modules in module_sets() {
                for (tier, value) in TIERS {
                    let x = make(project(kind, channel, value, &modules));
                    assert_eq!(x.tier, tier);
                    check(&format!("{kind} {channel} {tier} {modules:?}"), tier, &modules, &x);
                }
            }
        }
    }
}

// 1, 2 and 6
#[test]
fn every_section_has_text_that_raises_no_finding() {
    each(|name, _, _, x| {
        let open: Vec<&String> = x.not_written.iter().filter(|s| !WAITS.contains(&s.as_str())).collect();
        assert!(open.is_empty(), "{name}: {open:?}");
        let bad: Vec<_> = x.findings.iter().filter(|f| f.rule.starts_with('R')).collect();
        assert!(bad.is_empty(), "{name}: {bad:#?}");
        assert_eq!(x.notes.iter().any(|n| n.contains("more than fit")), x.words > x.page_words, "{name}: {} words, {} fit", x.words, x.page_words);
    });
}

#[test]
fn a_body_that_is_too_long_is_named_with_the_number_of_words_over() {
    let x = make(with(project("goods", "gem", 4.0, &[]), &[("need_statement", json!("word ".repeat(6000)))]));
    let over = x.words - x.page_words;
    assert!(x.notes.iter().any(|n| n.contains(&format!("about {over} more than fit the pages of tier T3"))), "{:?}", x.notes);
}

#[test]
fn a_t3_or_t4_bid_fits_its_pages() {
    each(|name, tier, _, x| {
        assert!(!["T3", "T4"].contains(&tier) || x.words <= x.page_words, "{name}: {} words, {} fit", x.words, x.page_words);
    });
}

fn words_of(text: &str) -> Vec<String> {
    text.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect()
}

// 3
/// The reference files are not in the repository. Set NIVID_REFERENCE_RFPS to their folder and run with `--ignored`.
#[test]
#[ignore = "needs the reference RFPs, which are not in the repository"]
fn no_clause_shares_eight_words_in_a_row_with_a_reference_rfp() {
    let folder = std::env::var("NIVID_REFERENCE_RFPS").expect("NIVID_REFERENCE_RFPS is the folder with the files");
    let mut runs: BTreeSet<Vec<String>> = BTreeSet::new();
    let mut files = 0;
    for f in std::fs::read_dir(folder).unwrap().map(|f| f.unwrap().path()).filter(|f| f.extension().is_some_and(|e| e == "docx")) {
        let words = words_of(word::Document::read(&std::fs::read(&f).unwrap()).unwrap().text());
        assert!(words.len() > 1000, "{} is read", f.display());
        runs.extend(words.windows(8).map(<[String]>::to_vec));
        files += 1;
    }
    assert_eq!(files, 12);
    let bad: Vec<String> = read("clauses.json")["clauses"].as_array().unwrap().iter().flat_map(|c| {
        let hits = strings(c).iter().flat_map(|s| words_of(s).windows(8).filter(|w| runs.contains(*w)).map(|w| w.join(" ")).collect::<Vec<_>>()).collect::<Vec<_>>();
        hits.into_iter().map(|h| format!("{}: {h}", c["id"]))
    }).collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

// 4
#[test]
fn a_new_clause_holds_no_figure_name_or_citation_and_is_not_verified() {
    let known = ["GeM", "EMD", "PBG", "OEM", "GST", "GSTIN", "PAN", "India", "Rs", "English", "UDIN", "Government", "Marketplace"];
    for c in new_clauses() {
        assert_eq!((&c["verified"], &c["reference"]), (&json!(false), &Value::Null), "{}", c["id"]);
        for text in strings(&c) {
            assert!(!text.chars().any(|c| c.is_numeric() || c == '%' || c == '\u{20b9}'), "{}: a figure in {text}", c["id"]);
            // A blank is not a word of the clause.
            let plain: String = text.split('{').enumerate().map(|(n, s)| if n == 0 { s } else { s.split_once('}').unwrap().1 }).collect::<Vec<_>>().join(" x ");
            for sentence in plain.split(['.', ':', '_']) {
                for w in sentence.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).skip(1) {
                    assert!(known.contains(&w) || !w.starts_with(char::is_uppercase), "{}: '{w}' in {text}", c["id"]);
                }
            }
            let lower = words_of(&plain);
            for w in ["rule", "para", "gfr", "circular", "notification", "dated"] {
                assert!(!lower.iter().any(|l| l == w), "{}: '{w}' in {text}", c["id"]);
            }
        }
    }
}

// 5
#[test]
fn a_module_that_is_off_leaves_nothing_behind() {
    // Words that only a module brings.
    let signs = [
        ("software", vec!["software", "source code", "licence"]),
        ("om", vec!["help desk", "operation and maintenance", "service level"]),
        ("recurring", vec!["recurring", "billing cycle", "bandwidth", "service level"]),
        ("manpower", vec!["project management unit", "form for each person"]),
        ("training", vec!["trainer"]),
        ("multi_location", vec!["survey"]),
        ("installation", vec!["survey", "premises"]),
    ];
    let all = sections();
    let plain = make(project("turnkey", "gem", 40.0, &[]));
    for id in NEW.iter().filter(|id| plain.sections().any(|s| s.id == **id)) {
        let text = body(&plain, id).to_lowercase();
        for (module, words) in &signs {
            for w in words {
                assert!(!text.contains(w), "{id} speaks of '{w}' without {module}: {text}");
            }
        }
    }
    for off in all_modules() {
        let rest: Vec<String> = all_modules().into_iter().filter(|m| *m != off).collect();
        let x = make(project("turnkey", "gem", 40.0, &rest));
        let gone: Vec<&Value> = all.iter().filter(|s| !x.sections().any(|y| s["id"] == y.id.as_str())).collect();
        let used: BTreeSet<&str> = x.sections().flat_map(|s| s.clauses.iter().map(|c| c.id.as_str())).collect();
        let numbers: BTreeSet<&str> = x.sections().map(|s| s.number.as_str()).collect();
        for s in &gone {
            assert!(!list(&s["clauses"]).iter().any(|c| used.contains(c.as_str())) || !list(&s["modules"]).contains(&off), "{off}: {}", s["id"]);
            let title = s["title"].as_str().unwrap();
            assert!(!x.text().contains(&format!("({title})")), "{off}: something refers to {title}");
        }
        assert!(x.sections().flat_map(|s| &s.refers_to).all(|r| numbers.contains(r.as_str())), "{off}");
        let left_out: Vec<&String> = x.notes.iter().filter(|n| n.contains("a paragraph is left out")).collect();
        assert!(left_out.is_empty(), "{off}: {left_out:?}");
    }
}

// 7
#[test]
fn a_small_bid_uses_none_of_the_new_clauses() {
    let new: BTreeSet<String> = new_clauses().iter().map(|c| c["id"].as_str().unwrap().to_string()).collect();
    each(|name, tier, _, x| {
        let used = x.sections().flat_map(|s| &s.clauses).any(|c| new.contains(&c.id));
        assert_eq!(used, !["T1", "T2"].contains(&tier), "{name}");
    });
}

// ---------- what the texts say ----------

#[test]
fn the_answers_are_in_the_text() {
    let answers = [
        ("definitions", "end_user_department", json!("Office X"), "Office X"),
        ("technical_proposal_structure", "document_list", json!("Papers X"), "Papers X"),
        ("site_survey", "survey_days", json!(17), "17 days"),
        ("manpower", "position_list", json!("Post X"), "Post X"),
        ("helpdesk", "helpdesk_hours", json!("Hours X"), "Hours X"),
        ("data_protection", "hosting_location", json!("Place X"), "Place X"),
        ("sample_approval", "sample_days", json!(19), "19 days"),
        ("payment_recurring", "billing_cycle", json!("Cycle X"), "Cycle X"),
        ("sla_table", "sla_target", json!("Target X"), "Target X"),
        ("sla_recurring", "recurring_sla_target", json!("Target Y"), "Target Y"),
    ];
    let values: Vec<(&str, Value)> = answers.iter().map(|(_, slot, v, _)| (*slot, v.clone())).collect();
    let empty = make(project("turnkey", "gem", 40.0, &all_modules()));
    let x = make(with(project("turnkey", "gem", 40.0, &all_modules()), &values));
    for (id, slot, _, shown) in &answers {
        assert!(body(&x, id).contains(shown), "{id}: {}", body(&x, id));
        assert!(empty.missing.iter().any(|m| m.slot == *slot) && !x.missing.iter().any(|m| m.slot == *slot), "{slot}");
    }
    // Two sets of service levels, each with its own answers.
    assert!(!body(&x, "sla_recurring").contains("Target X") && !body(&x, "sla_table").contains("Target Y"));
}

#[test]
fn samples_come_only_after_the_award() {
    let text = body(&make(project("goods", "gem", 40.0, &[])), "sample_approval");
    assert!(text.contains("after the award") && text.contains("No sample is asked for with the bid"), "{text}");
}

#[test]
fn the_emd_guarantee_shows_the_values_and_the_cases_of_the_emd_section() {
    let p = with(project("goods", "gem", 40.0, &[]), &[("emd_validity_days", json!(33))]);
    let x = make(p.clone());
    let (form, emd) = (body(&x, "form_emd_bg"), body(&x, "emd"));
    let amount = emd.split("(EMD) of ").nth(1).unwrap().split(". This is").next().unwrap();
    assert!(amount.starts_with("Rs.") && form.contains(amount), "{amount}: {form}");
    let beyond = emd.split("stays valid for ").nth(1).unwrap().split(" beyond").next().unwrap();
    assert!(beyond.contains("days") && form.contains(&format!("{beyond} beyond")), "{beyond}: {form}");
    for case in ["withdraws", "does not sign the contract"] {
        assert!(emd.contains(case) && form.contains(case), "{case}");
    }
    let mut none = p;
    none["document"]["values"].as_object_mut().unwrap().remove("emd_validity_days");
    none["terms"]["emd_pct"] = json!(0);
    let x = make(none);
    assert!(!x.sections().any(|s| s.id == "form_emd_bg"));
    for id in ["abbreviations", "form_pq_checklist", "matching_rounds"] {
        let text = body(&x, id);
        assert!(!text.contains("EMD") && !text.to_lowercase().contains("deposit"), "{id}: {text}");
    }
}

#[test]
fn the_deviation_form_agrees_with_the_compliance_sheet() {
    let x = make(project("goods", "gem", 40.0, &[]));
    let sheet = &section(&x, "form_compliance_sheet").number;
    for id in ["form_no_deviation", "compliant_bids", "form_covering_letter"] {
        assert!(body(&x, id).contains(sheet.as_str()), "{id}");
    }
}

/// An abbreviation in the list is used, and one that is used is in the list. "CV" is a word of its own.
#[test]
fn the_list_of_abbreviations_fits_the_document() {
    for kind in TYPES {
        for channel in CHANNELS {
            for modules in [Vec::new(), all_modules()] {
                let x = make(project(kind, channel, 40.0, &modules));
                let line = |l: &&String| !l.starts_with('[') && l.contains(": ");
                let listed: BTreeSet<&str> = section(&x, "abbreviations").body.iter().filter(line).map(|l| l.split(": ").next().unwrap()).collect();
                let mut used: BTreeSet<String> = BTreeSet::new();
                for s in x.sections().filter(|s| s.id != "abbreviations") {
                    for l in s.body.iter().filter(|l| !l.starts_with('[')).chain([&s.title]) {
                        used.extend(l.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 1 && *w != "CV" && w.chars().filter(|c| c.is_uppercase()).count() > 1 && !w.contains(|c: char| c.is_numeric())).map(String::from));
                    }
                }
                let used: BTreeSet<&str> = used.iter().map(String::as_str).collect();
                assert_eq!(listed, used, "{kind} {channel} {}", modules.len());
            }
        }
    }
}
