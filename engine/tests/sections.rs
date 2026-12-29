//! TASK-015b: the sections and forms of T3 to T5 have text.

use nivid_engine::*;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const TYPES: [&str; 2] = ["goods", "turnkey"];
const CHANNELS: [&str; 2] = ["gem", "outside_gem"];
const TIERS: [(&str, f64); 5] = [("T1", 0.7), ("T2", 2.0), ("T3", 4.0), ("T4", 8.0), ("T5", 40.0)];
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
            "emd_pct": 2, "pbg_pct": 4, "payment_days": 9, "ra": false, "main_place": "Town A", "location": {"issuing_level": "district", "district": "Town A"}},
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
        assert!(x.not_written.is_empty(), "{name}: {:?}", x.not_written);
        let bad: Vec<_> = x.findings.iter().filter(|f| f.rule.starts_with('R')).collect();
        assert!(bad.is_empty(), "{name}: {bad:#?}");
        let left_out: Vec<&String> = x.notes.iter().filter(|n| n.contains("a paragraph is left out")).collect();
        assert!(left_out.is_empty(), "{name}: {left_out:?}");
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
    for (kind, channel) in TYPES.into_iter().flat_map(|k| CHANNELS.map(|c| (k, c))) {
        for (tier, value) in TIERS.into_iter().filter(|(t, _)| ["T3", "T4"].contains(t)) {
            let mut p = project(kind, channel, value, &all_modules());
            p["warranty_support"] = json!(true);
            let x = make(p);
            assert!(x.words <= x.page_words, "{kind} {channel} {tier} with help during the warranty: {} words, {} fit", x.words, x.page_words);
        }
    }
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

/// Words for a figure. "One" and "first" are ordinary words.
const NUMBERS: [&str; 21] = [
    "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "fifteen", "twenty", "thirty", "sixty", "ninety", "hundred", "half", "percent", "lakh", "crore",
];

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
            for w in ["rule", "rules", "para", "gfr", "circular", "notification", "dated"].iter().chain(&NUMBERS) {
                assert!(!lower.iter().any(|l| l == w), "{}: '{w}' in {text}", c["id"]);
            }
            assert!(!lower.windows(2).any(|w| w[0] == "the" && w[1] == "act"), "{}: an act in {text}", c["id"]);
        }
    }
}

// 5
#[test]
fn a_module_that_is_off_leaves_nothing_behind() {
    // Words that are out of place when all of these modules are off.
    let signs: [(&[&str], &[&str]); 8] = [
        (&["software"], &["software", "source code"]),
        (&["om"], &["help desk", "operation and maintenance"]),
        (&["recurring"], &["recurring", "bandwidth"]),
        (&["om", "recurring"], &["billing cycle", "service level"]),
        (&["manpower"], &["project management unit", "form for each person"]),
        (&["training"], &["trainer"]),
        (&["installation", "multi_location"], &["survey"]),
        (&["installation"], &["premises"]),
    ];
    let all = sections();
    for (off, words) in &signs {
        let on: Vec<String> = all_modules().into_iter().filter(|m| !off.contains(&m.as_str())).collect();
        for (_, value) in &TIERS[2..] {
            for channel in CHANNELS {
                for modules in [Vec::new(), on.clone()] {
                    let x = make(project("turnkey", channel, *value, &modules));
                    for s in x.sections().filter(|s| NEW.contains(&s.id.as_str())) {
                        // A mark names the blank, not the text.
                        let text = own_text(s).to_lowercase();
                        for w in *words {
                            assert!(!text.contains(w), "{} speaks of '{w}' without {off:?}: {text}", s.id);
                        }
                    }
                }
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

/// The body without the marks.
fn own_text(s: &DraftSection) -> String {
    let mark = regex::Regex::new(r"\[[^\]]*\]").unwrap();
    s.body.iter().map(|l| mark.replace_all(l, "").into_owned()).collect::<Vec<_>>().join("\n")
}

#[test]
fn a_new_clause_has_the_title_of_its_section() {
    let clauses = new_clauses();
    for s in sections().iter().filter(|s| NEW.contains(&s["id"].as_str().unwrap())) {
        let c = clauses.iter().find(|c| s["clauses"] == json!([c["id"]])).expect("one clause");
        assert_eq!(c["title"], s["title"], "{}", c["id"]);
    }
}

/// A text of T3 that names a form of T4 sends the bidder to a page that is not there.
#[test]
fn no_new_text_names_a_section_that_the_draft_does_not_have() {
    let all = sections();
    each(|name, _, _, x| {
        let absent: Vec<String> = all.iter().filter(|s| !x.sections().any(|y| s["id"] == y.id.as_str())).map(|s| s["title"].as_str().unwrap().to_lowercase()).filter(|t| t.contains(' ')).collect();
        for s in x.sections().filter(|s| NEW.contains(&s.id.as_str())) {
            let text = own_text(s).to_lowercase();
            for t in &absent {
                assert!(!text.contains(t), "{name} {}: '{t}'", s.id);
            }
        }
    });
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
        ("pq_manpower_office", "minimum_staff", json!(21), "21"),
        ("sample_approval", "sample_days", json!(19), "19 days"),
        ("payment_recurring", "billing_cycle", json!("Cycle X"), "Cycle X"),
        ("sla_table", "sla_target", json!("Target X"), "Target X"),
        ("sla_recurring", "recurring_sla_target", json!("Target Y"), "Target Y"),
    ];
    let values: Vec<(&str, Value)> = answers.iter().map(|(_, slot, v, _)| (*slot, v.clone())).collect();
    let p = with(project("turnkey", "gem", 40.0, &all_modules()), &[("staff_needed", json!("yes")), ("sample_needed", json!("yes"))]);
    let empty = make(p.clone());
    let x = make(with(p, &values));
    for (id, slot, _, shown) in &answers {
        assert!(body(&x, id).contains(shown), "{id}: {}", body(&x, id));
        assert!(empty.missing.iter().any(|m| m.slot == *slot) && !x.missing.iter().any(|m| m.slot == *slot), "{slot}");
    }
    // Two sets of service levels, each with its own answers.
    assert!(!body(&x, "sla_recurring").contains("Target X") && !body(&x, "sla_table").contains("Target Y"));
}

#[test]
fn samples_come_only_after_the_award() {
    for kind in TYPES {
        for channel in CHANNELS {
            let x = make(with(project(kind, channel, 40.0, &all_modules()), &[("sample_needed", json!("yes"))]));
            assert!(body(&x, "sample_approval").contains("only after the award"));
            let text = x.text();
            let with_bid: Vec<&str> = text.split(['.', '\n']).map(str::trim).filter(|s| s.to_lowercase().contains("sample") && words_of(s).iter().any(|w| ["bid", "bids"].contains(&w.as_str()))).collect();
            assert_eq!(with_bid, ["No sample is asked for with the bid"], "{kind} {channel}");
        }
    }
}

#[test]
fn the_department_can_say_that_no_sample_and_no_number_of_staff_is_needed() {
    let of = |answer: Option<&str>| {
        let p = project("goods", "gem", 40.0, &[]);
        make(answer.map_or(p.clone(), |a| with(p, &[("sample_needed", json!(a)), ("staff_needed", json!(a))])))
    };
    let asked = |x: &Draft, slot: &str| x.missing.iter().any(|m| m.slot == slot);
    let (open, yes, no) = (of(None), of(Some("yes")), of(Some("no")));
    for (choice, detail) in [("sample_needed", "sample_count"), ("staff_needed", "minimum_staff")] {
        assert!(asked(&open, choice) && !asked(&open, detail));
        assert!(!asked(&yes, choice) && asked(&yes, detail));
        assert!(!asked(&no, choice) && !asked(&no, detail));
    }
    assert!(body(&no, "sample_approval").contains("No sample is needed after the award") && !body(&no, "sample_approval").contains("submits"));
    assert!(body(&no, "pq_manpower_office").contains("No minimum number of staff") && !body(&no, "pq_manpower_office").contains("at least"));
}

#[test]
fn on_gem_the_texts_leave_gems_own_points_to_gem() {
    let answers = [("matching_rule", json!("Step X")), ("price_change_laws", json!("Law X"))];
    for (channel, gem) in [("gem", true), ("outside_gem", false)] {
        let x = make(with(project("turnkey", channel, 40.0, &all_modules()), &answers));
        let (withdraws, law, marks) = (body(&x, "matching_rounds"), body(&x, "change_in_law"), body(&x, "technical_scoring_poc"));
        assert_eq!(withdraws.contains("only the steps that the terms of GeM allow"), gem);
        assert_eq!(withdraws.contains("Step X"), !gem);
        assert_eq!(law.contains("only as far as the terms of GeM allow"), gem);
        assert_eq!(law.contains("Law X") && law.contains("actual difference"), !gem);
        assert_eq!(marks.contains("the method shown in the bid on GeM allows it"), gem);
        if gem {
            assert!(!law.contains("actual difference") && !law.contains("Law X"), "{law}");
            assert!(withdraws.matches("match").count() == 1, "{withdraws}");
        }
    }
}

/// GeM forbids a fee for taking part. The only fees are those that the contractor pays for permits.
#[test]
fn no_new_text_asks_for_a_fee() {
    for c in new_clauses().iter().filter(|c| c["title"] != "Permits and approvals") {
        for text in strings(c) {
            assert!(!words_of(&text).iter().any(|w| ["fee", "fees"].contains(&w.as_str())), "{}: {text}", c["id"]);
        }
    }
}

/// Paid operation and maintenance can start after the warranty, and not every bid has service levels.
#[test]
fn recurring_payment_starts_with_the_service_and_names_levels_only_if_there_are_any() {
    let text = body(&make(project("goods", "gem", 4.0, &["recurring".into()])), "payment_recurring");
    assert!(text.contains("starts when the service starts") && text.contains("If this document sets service levels"), "{text}");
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
    // The bank pays in the cases of the EMD section, and in no other.
    let cases = "if the bidder withdraws the bid while it is valid, or does not sign the contract after the award.";
    let pays: Vec<&str> = form.lines().filter(|l| l.contains("promise to pay") || l.contains("also pay")).collect();
    assert!(pays.len() == 1 && pays[0].ends_with(cases), "{pays:?}");
    assert!(emd.contains("withdraws the bid while it is valid, or does not sign the contract after the award."), "{emd}");
    assert_eq!(form.matches("not sign").count(), 1);
    let mut none = p;
    none["document"]["values"].as_object_mut().unwrap().remove("emd_validity_days");
    none["terms"]["emd_pct"] = json!(0);
    let x = make(none);
    assert!(!x.sections().any(|s| s.id == "form_emd_bg"));
    for id in ["form_pq_checklist", "matching_rounds"] {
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

/// An abbreviation in the list is used, and one that is used is in the list. "CV" is a word of its own, and "II" is a number.
#[test]
fn the_list_of_abbreviations_fits_the_document() {
    for kind in TYPES {
        for (channel, rate) in [("gem", 2), ("gem", 0), ("outside_gem", 2), ("outside_gem", 0)] {
            for modules in [Vec::new(), all_modules()] {
                let mut p = project(kind, channel, 40.0, &modules);
                p["terms"]["emd_pct"] = json!(rate);
                p["terms"]["pbg_pct"] = json!(rate);
                let x = make(p);
                let line = |l: &&String| !l.starts_with('[') && l.contains(": ");
                let listed: BTreeSet<&str> = section(&x, "abbreviations").body.iter().filter(line).map(|l| l.split(": ").next().unwrap()).collect();
                let mut used: BTreeSet<String> = BTreeSet::new();
                for s in x.sections().filter(|s| s.id != "abbreviations") {
                    for l in s.body.iter().filter(|l| !l.starts_with('[')).chain([&s.title]) {
                        used.extend(l.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 1 && !["CV", "II"].contains(w) && w.chars().filter(|c| c.is_uppercase()).count() > 1 && !w.contains(|c: char| c.is_numeric())).map(String::from));
                    }
                }
                let used: BTreeSet<&str> = used.iter().map(String::as_str).collect();
                assert_eq!(listed, used, "{kind} {channel} {}", modules.len());
            }
        }
    }
}
