//! TASK-010: the bidder forms of T1 and T2.

use nivid_engine::*;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

const TYPES: [&str; 2] = ["goods", "turnkey"];
const CHANNELS: [&str; 2] = ["gem", "outside_gem"];
/// Value in crore of a T1 and a T2 bid.
const VALUES: [f64; 2] = [0.7, 2.0];
const T1: [&str; 5] = ["form_bidder_info", "form_compliance_sheet", "form_blacklisting", "form_land_border", "form_local_content"];
const T2: [&str; 5] = ["form_covering_letter", "form_pbg", "form_maf", "form_experience", "form_financial"];

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn load(dir: &Path) -> Result<Templates, String> {
    Templates::load(&Data::load(&self::dir()).unwrap(), dir)
}

fn project(kind: &str, channel: &str, value: f64) -> Value {
    json!({"value_cr": value, "quantity": 120, "items": {"Item A": 120}, "warranty_months": 24, "delivery_days": 45, "modules": [],
        "terms": {"rule_set": "central", "channel": channel, "method": "bid", "bid_date": "2026-12-23", "bid_validity_days": 60,
            "emd_pct": 2, "pbg_pct": 4, "payment_days": 9, "ra": false, "main_place": "Town A"},
        "document": {"type": kind, "values": {"bid_title": "Supply of Item A", "turnover_years": "Years A to C", "pbg_validity_months": 31}}})
}

fn make(p: Value) -> Draft {
    draft(&Data::load(&dir()).unwrap(), &load(&dir()).unwrap(), &serde_json::from_value(p).unwrap(), None).unwrap()
}

fn all() -> impl Iterator<Item = (String, Draft)> {
    TYPES.into_iter().flat_map(|k| CHANNELS.into_iter().flat_map(move |c| VALUES.into_iter().map(move |v| (format!("{k} {c} {v}"), make(project(k, c, v))))))
}

fn forms(x: &Draft) -> impl Iterator<Item = &DraftSection> {
    x.sections().filter(|s| s.id.starts_with("form_"))
}

fn body(x: &Draft, id: &str) -> String {
    x.sections().find(|s| s.id == id).unwrap_or_else(|| panic!("no section {id}")).body.join("\n")
}

// 1
#[test]
fn every_form_of_a_small_bid_has_text() {
    for (name, x) in all() {
        let ids: Vec<&str> = forms(&x).map(|s| s.id.as_str()).collect();
        let want = |f: &&str| x.tier == "T2" || T1.contains(f);
        for f in T1.iter().chain(&T2).filter(|f| want(f)) {
            assert!(ids.contains(f), "{name}: {f}");
        }
        assert_eq!(ids.len(), if x.tier == "T2" { 10 } else { 5 }, "{name}");
        assert!(!x.not_written.iter().any(|s| s.starts_with("form_")), "{name}: {:?}", x.not_written);
    }
}

// 2
#[test]
fn a_form_raises_no_finding_of_the_document_checks() {
    for (name, x) in all() {
        let bad: Vec<_> = x.findings.iter().filter(|f| ["R009", "R013", "R015", "R016", "R017", "R018", "R019", "R020", "R021"].contains(&f.rule.as_str())).collect();
        assert!(bad.is_empty(), "{name}: {bad:#?}");
    }
}

// 3 and 4
#[test]
fn a_form_shows_the_same_values_as_the_body() {
    let x = make(project("goods", "gem", 2.0));
    for part in ["pbg", "form_pbg"] {
        assert!(body(&x, part).contains("4%") && body(&x, part).contains("31 months"), "{part}");
    }
    for part in ["pq_turnover", "form_financial"] {
        assert!(body(&x, part).contains("Years A to C"), "{part}");
    }
    assert!(body(&x, "form_covering_letter").contains("60 days"));
}

// 5
#[test]
fn a_form_speaks_of_gem_only_on_gem() {
    for (name, x) in all() {
        let text: String = forms(&x).flat_map(|s| s.body.clone()).collect();
        assert_eq!(text.contains("GeM"), name.contains(" gem "), "{name}");
    }
}

// 6
#[test]
fn a_form_speaks_of_a_security_only_if_it_is_taken() {
    let taken = body(&make(project("goods", "gem", 2.0)), "form_covering_letter");
    assert!(taken.contains("earnest money deposit") && taken.contains("performance bank guarantee"));
    let mut p = project("goods", "gem", 2.0);
    p["terms"]["method"] = json!("l1");
    p["terms"].as_object_mut().unwrap().remove("emd_pct");
    p["terms"].as_object_mut().unwrap().remove("pbg_pct");
    let x = make(p);
    assert!(!forms(&x).any(|s| s.id == "form_pbg"));
    let text: String = forms(&x).flat_map(|s| s.body.clone()).collect::<Vec<_>>().join("\n").to_lowercase();
    for word in ["earnest", "deposit", "emd", "pbg", "performance bank guarantee", "performance security"] {
        assert!(!text.contains(word), "{word}");
    }
}

// 7
#[test]
fn a_table_is_complete() {
    let x = make(project("turnkey", "gem", 2.0));
    let tables: Vec<&String> = forms(&x).flat_map(|s| &s.body).filter(|b| b.starts_with('|')).collect();
    assert!(tables.len() > 5);
    for t in tables {
        let cells: Vec<usize> = t.lines().map(|l| l.matches('|').count()).collect();
        assert!(cells.len() > 2 && cells.iter().all(|n| *n == cells[0]), "{t}");
        assert!(t.lines().nth(1).unwrap().chars().all(|c| "|- ".contains(c)), "{t}");
    }
    let experience = body(&x, "form_experience");
    assert!(experience.contains("| No. |") && experience.contains("\n| 1 |") && experience.contains("\n| 2 |"), "{experience}");
}

// 8
#[test]
fn a_wrong_table_fails_to_load_and_is_named() {
    let base: Value = serde_json::from_str(&fs::read_to_string(dir().join("clauses.json")).unwrap()).unwrap();
    let at = base["clauses"].as_array().unwrap().iter().position(|c| c["id"] == "FM-01").unwrap();
    let cases = [
        ("no_columns", json!({"rows": ["Name"]})),
        ("no_rows", json!({"columns": ["Name"]})),
        ("both", json!({"text": "Text.", "columns": ["Name"], "blank_rows": 2})),
        ("bar", json!({"columns": ["Name | Place"], "blank_rows": 2})),
        ("blank", json!({"columns": ["{bid_title}"], "blank_rows": 2})),
        ("empty", json!({})),
        ("line_break", json!({"columns": ["Name\rPlace", "Answer"], "blank_rows": 2})),
        ("separator", json!({"columns": ["Name\u{2028}Place", "Answer"], "blank_rows": 2})),
        ("empty_column", json!({"columns": ["Name", " "], "blank_rows": 2})),
        ("empty_row", json!({"columns": ["Name", "Answer"], "rows": [""]})),
        ("nothing_to_fill", json!({"columns": ["Name"], "rows": ["Signature"]})),
        ("without_no_optional", json!({"text": "Bid: {bid_title}", "without": "Bid:"})),
        ("without_empty", json!({"text": "Bid number: {bid_number}", "without": " "})),
        ("without_table", json!({"columns": ["Name", "Answer"], "blank_rows": 2, "without": "Name:"})),
        ("without_blank", json!({"text": "Bid number: {bid_number}", "without": "Bid number: {bid_title}"})),
    ];
    for (name, paragraph) in cases {
        let to = std::env::temp_dir().join(format!("nivid_forms_{name}_{}", std::process::id()));
        fs::create_dir_all(to.join("templates")).unwrap();
        for f in ["sections.json", "slots.json"] {
            fs::copy(dir().join("templates").join(f), to.join("templates").join(f)).unwrap();
        }
        fs::copy(dir().join("items.json"), to.join("items.json")).unwrap();
        let mut v = base.clone();
        v["clauses"][at]["text"] = json!([paragraph]);
        fs::write(to.join("clauses.json"), v.to_string()).unwrap();
        let e = load(&to).err().unwrap_or_else(|| panic!("{name} loads"));
        fs::remove_dir_all(&to).unwrap();
        assert!(e.contains("FM-01"), "{name}: {e}");
    }
}

// 9
#[test]
fn a_form_is_marked_and_blocks_until_it_is_verified() {
    let x = make(project("goods", "gem", 2.0));
    for s in forms(&x) {
        assert!(s.clauses.iter().all(|c| c.id.starts_with("FM-") && !c.verified && c.reference.is_none()) && s.clauses.len() == 1, "{}", s.id);
        assert!(s.body.iter().any(|b| b.contains(&format!("[Not verified: {}]", s.clauses[0].id))), "{}", s.id);
    }
    assert!(x.blocked.iter().any(|b| b.contains("clause")));
}

/// A line for the bidder is not a word, and nor is the frame of a table.
#[test]
fn blanks_and_table_frames_are_not_counted_as_words() {
    let x = make(project("goods", "gem", 2.0));
    let words = x.text().split_whitespace().filter(|w| w.chars().any(char::is_alphanumeric)).count();
    assert_eq!(x.words + x.form_words, words);
}

// 3
#[test]
fn the_pbg_form_holds_no_other_figure() {
    let x = make(project("goods", "gem", 2.0));
    let text = body(&x, "form_pbg").replace("FM-07", "").replace("Item A", "");
    let figures: Vec<&str> = text.split(|c: char| !c.is_ascii_digit()).filter(|w| !w.is_empty()).collect();
    assert_eq!(figures, ["4", "31"], "{text}");
}

// 10
#[test]
fn a_form_names_no_party() {
    let known = ["GeM", "PBG", "EMD", "OEM", "PAN", "GSTIN", "UDIN", "India", "Central", "State", "Government", "Rs", "No"];
    let file: Value = serde_json::from_str(&fs::read_to_string(dir().join("clauses.json")).unwrap()).unwrap();
    for c in file["clauses"].as_array().unwrap().iter().filter(|c| c["id"].as_str().unwrap().starts_with("FM-")) {
        for p in c["text"].as_array().unwrap() {
            let cells = [&p["columns"], &p["rows"]].into_iter().filter_map(Value::as_array).flatten();
            for t in [p, &p["text"], &p["without"]].into_iter().chain(cells).filter_map(Value::as_str) {
                // The first word of a sentence, or of a new label on the line, may have a capital.
                for part in t.split(['.', ':', '_']) {
                    for w in part.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).skip(1) {
                        assert!(known.contains(&w) || !w.starts_with(char::is_uppercase), "{}: '{w}' in {t}", c["id"]);
                    }
                }
            }
        }
    }
}

/// GeM voids a bid that rejects a seller for a suspension that has ended.
#[test]
fn on_gem_no_past_blacklisting_is_asked() {
    for channel in CHANNELS {
        let mut p = project("goods", channel, 2.0);
        p["document"]["values"]["declaration_period"] = json!("the last N years");
        let x = make(p);
        assert_eq!(x.text().contains("the last N years"), channel == "outside_gem", "{channel}");
        let asked = make(project("goods", channel, 2.0)).missing.iter().any(|m| m.slot == "declaration_period");
        assert_eq!(asked, channel == "outside_gem", "{channel}");
    }
}

#[test]
fn a_known_bid_number_is_printed_in_the_forms() {
    let x = make(project("goods", "gem", 2.0));
    assert!(body(&x, "form_bidder_info").contains("Bid number and date: ____________"));
    assert!(!x.missing.iter().any(|m| m.slot == "bid_number"));
    let mut p = project("goods", "gem", 2.0);
    p["document"]["values"]["bid_number"] = json!("N-1");
    let x = make(p);
    for s in forms(&x).filter(|s| s.id != "form_pbg") {
        let text = s.body.join("\n");
        assert!(text.contains("Bid number: N-1") && !text.contains("Bid number and date"), "{}", s.id);
    }
}

#[test]
fn the_forms_do_not_contradict_each_other_or_the_body() {
    let x = make(project("goods", "gem", 2.0));
    // A difference stated in the compliance sheet is not a breach of the covering letter.
    let sheet = x.sections().find(|s| s.id == "form_compliance_sheet").unwrap().number.clone();
    assert!(body(&x, "form_covering_letter").contains(&format!("except for the differences that we state in {sheet}")));
    // The body accepts audited accounts without a certificate.
    assert!(body(&x, "form_financial").contains("only if a certificate is given"));
    // The bank cannot shorten the guarantee with an earlier last date for a demand.
    assert!(body(&x, "form_pbg").contains("not earlier than the end of the validity"));
}
