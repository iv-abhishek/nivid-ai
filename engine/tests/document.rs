//! Checks on a whole document (TASK-007). All text here is made up.

use nivid_engine::*;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn data() -> Data {
    Data::load(&dir()).expect("seed data loads")
}

/// A copy of the data with one file changed.
fn load_with(name: &str, file: &str, edit: impl Fn(&mut Value)) -> Result<Data, String> {
    let to = std::env::temp_dir().join(format!("nivid-document-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&to).unwrap();
    for f in std::fs::read_dir(dir()).unwrap().flatten().filter(|f| f.path().is_file()) {
        std::fs::copy(f.path(), to.join(f.file_name())).unwrap();
    }
    let mut v: Value = serde_json::from_str(&std::fs::read_to_string(to.join(file)).unwrap()).unwrap();
    edit(&mut v);
    std::fs::write(to.join(file), v.to_string()).unwrap();
    Data::load(&to)
}

fn found(text: &str) -> Vec<Finding> {
    check_document(&data(), None, text).unwrap()
}

fn only(rule: &str, text: &str) -> Vec<Finding> {
    found(text).into_iter().filter(|f| f.rule == rule).collect()
}

fn with(rule: &str, p: &Project, text: &str) -> Vec<Finding> {
    check_document(&data(), Some(p), text).unwrap().into_iter().filter(|f| f.rule == rule).collect()
}

fn central() -> Project {
    let c = Choices::new("central", Channel::Gem, Method::Bid, "2026-12-01");
    Project { value_cr: 20.0, quantity: 100.0, terms: Some(c), ..Project::default() }
}

// ---------- R016: annexures and schedules ----------

#[test]
fn an_annexure_the_body_never_mentions_is_reported() {
    let f = only("R016", "The bidder shall read this document.\nAnnexure 1: Covering Letter\nTo the Director");
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].severity, "medium");
    assert!(f[0].detail.contains("Annexure 1"), "{}", f[0].detail);
}

#[test]
fn a_schedule_that_is_not_in_the_document_is_reported_once() {
    let f = only("R016", "Deliver to the places in Schedule B.\nThe places in Schedule B may change.\nSchedule A: Items\nSee Schedule A.\nAs per Schedule A.");
    let missing: Vec<_> = f.iter().filter(|f| f.severity == "high").collect();
    assert_eq!(missing.len(), 1);
    assert!(missing[0].detail.contains("Schedule B"));
}

#[test]
fn the_contents_list_is_neither_a_title_nor_a_mention() {
    let text = "Table of Contents\n1. Scope 2\nAnnexure 1: Price Format 9\nSchedule Z 12\n1. Scope\nSupply of lanterns.\nAnnexure 1: Price Format\nPrice:";
    let f = only("R016", text);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].severity == "medium" && f[0].detail.contains("Annexure 1"));
    // A list with no page numbers.
    let text = "Contents\n1. Scope\n2. Annexure 1: Price Format\n1. Scope\nUse Annexure 1.\n2. Annexure 1: Price Format\nPrice:";
    assert!(only("R016", text).is_empty());
}

#[test]
fn ways_of_writing_a_number_are_the_same_annexure() {
    for mention in ["Annexure 1", "Annexure-1", "ANNEXURE I", "Annexure No. 1", "annexure \u{2013} 1", "Annex 1"] {
        let text = format!("Use the format in {mention} for the bid.\nANNEXURE-I\nBid Form\nName:");
        assert!(only("R016", &text).is_empty(), "{mention}");
    }
}

#[test]
fn lists_and_ranges_of_annexures_are_read() {
    let titles = "Annexure 1: Form A\nAnnexure 2: Form B\nAnnexure 3: Form C\nAnnexure 4: Form D";
    assert!(only("R016", &format!("Submit Annexures 1, 2 and 3, and Annexure 4.\n{titles}")).is_empty());
    assert!(only("R016", &format!("Submit Annexures 1 to 4.\n{titles}")).is_empty());
    assert_eq!(only("R016", &format!("Submit Annexures 1 to 3.\n{titles}")).len(), 1);
    // "5 days" is not part of the list.
    assert!(only("R016", &format!("Submit Annexures 1 to 4.\nSubmit Annexure 4 and 5 copies.\n{titles}")).is_empty());
}

#[test]
fn an_annexure_of_another_document_is_not_missing() {
    for line in [
        "The declaration is as per Annexure II of the Government Order.",
        "See Annexure III to the Make in India Order dated 01.01.2024.",
        "Follow Schedule B of the Act.",
    ] {
        assert!(only("R016", line).is_empty(), "{line}");
    }
    assert_eq!(only("R016", "See Annexure III for the order of work.").len(), 1);
}

#[test]
fn a_mention_inside_another_annexure_is_not_the_body() {
    let text = "Submit Annexure 1.\nAnnexure 1: Covering Letter\nWe enclose Annexure 2.\nAnnexure 2: Bid Form\nName:";
    let f = only("R016", text);
    assert_eq!(f.len(), 1);
    assert!(f[0].detail.contains("Annexure 2"));
}

// ---------- R017: figures ----------

#[test]
fn two_emd_amounts_are_reported_with_both_places() {
    let f = only("R017", "EMD | Rs. 64 lakh\nThe bidder shall pay an EMD of Rs. 72,00,000 online.");
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].severity, "high");
    assert!(f[0].detail.contains("Rs. 64 lakh") && f[0].detail.contains("Rs. 72,00,000"), "{}", f[0].detail);
}

#[test]
fn the_same_figure_written_in_two_ways_is_not_reported() {
    for text in [
        "EMD | Rs. 64 lakh\nThe bidder shall pay an EMD of Rs. 64,00,000 online.",
        "EMD | Rs. 0.64 crore\nThe EMD is Rs. 64 lakh.",
        "Bid validity | 180 days\nThe bid validity shall be 180 (one hundred and eighty) days.",
        "The bid validity is ninety (90) days.\nBid validity | 3 months",
        "Warranty | 3 years comprehensive on-site warranty\nThe comprehensive warranty shall be for 36 months.",
        "PBG | 5% of the contract value\nThe bidder shall submit a Performance Bank Guarantee of 5 per cent.",
    ] {
        assert!(only("R017", text).is_empty(), "{text}: {:?}", only("R017", text));
    }
}

#[test]
fn each_figure_is_compared() {
    for (name, text) in [
        ("PBG", "PBG | 5% of the contract value\nThe bidder shall submit a Performance Bank Guarantee of 3%."),
        ("Bid validity", "Bid validity | 180 days\nThe bid validity shall be 120 days."),
        ("EMD validity", "The EMD shall remain valid for 60 days beyond the bid validity.\nThe EMD guarantee is valid for 45 days beyond the bid validity."),
        ("EMD validity", "The EMD shall remain valid for 60 days beyond the bid validity.\nThe EMD guarantee is valid for 60 days from the bid due date."),
        ("Warranty", "Comprehensive warranty of 5 years.\nThe bidder shall give 3 years comprehensive on-site warranty."),
        ("Delivery", "Delivery period | 45 days\nThe delivery shall be completed within 60 days of the contract."),
    ] {
        let f = only("R017", text);
        assert_eq!(f.len(), 1, "{text}: {f:?}");
        assert!(f[0].detail.starts_with(name), "{}", f[0].detail);
    }
}

#[test]
fn a_figure_that_is_not_given_is_not_guessed() {
    for text in [
        "EMD | As per GeM bid document\nThe EMD is Rs. 64 lakh.",
        "The EMD shall be paid online. The bidder turnover shall be Rs. 10 crore.\nEMD | Rs. 64 lakh",
        "The EMD will be returned within 15 days.\nThe EMD shall remain valid for 45 days beyond the bid validity.",
    ] {
        assert!(only("R017", text).is_empty(), "{text}: {:?}", only("R017", text));
    }
}

#[test]
fn the_text_is_compared_with_the_project_file() {
    let mut p = central();
    let c = p.terms.as_mut().unwrap();
    (c.emd_pct, c.pbg_pct, c.bid_validity_days) = (Some(2.0), Some(5.0), Some(180));
    (p.warranty_months, p.delivery_days) = (Some(36), Some(60));
    let same = "EMD | Rs. 40 lakh\nPBG | 5%\nBid validity | 180 days\nWarranty | 3 years comprehensive warranty\nDelivery period | 60 days";
    assert!(with("R017", &p, same).is_empty(), "{:?}", with("R017", &p, same));
    for line in ["EMD | Rs. 50 lakh", "PBG | 3%", "Bid validity | 90 days", "Comprehensive warranty of 5 years", "Delivery period | 30 days"] {
        let f = with("R017", &p, line);
        assert_eq!(f.len(), 1, "{line}");
        assert!(f[0].detail.contains("project file"), "{}", f[0].detail);
    }
}

// ---------- R018: PBG and warranty ----------

const WARRANTY: &str = "The bidder shall give a comprehensive warranty of 3 years.";

#[test]
fn a_pbg_that_ends_before_the_warranty_is_reported_without_any_rule_row() {
    for pbg in ["The PBG shall be valid for 24 months.", "The PBG shall remain valid until 6 months before the end of the warranty period."] {
        let f = only("R018", &format!("{WARRANTY}\n{pbg}"));
        assert_eq!(f.len(), 1, "{pbg}");
        assert!(f[0].severity == "high" && f[0].reference.is_none());
    }
    for pbg in ["The PBG shall be valid for 36 months.", "The PBG shall be valid till the end of the project.", "The PBG shall be valid for 1 day beyond the warranty period."] {
        assert!(only("R018", &format!("{WARRANTY}\n{pbg}")).is_empty(), "{pbg}");
    }
}

#[test]
fn the_pbg_limit_comes_from_the_rule_row() {
    let text = |n: u32| format!("{WARRANTY}\nThe PBG shall remain valid for {n} days beyond the warranty period.");
    assert!(with("R018", &central(), &text(60)).is_empty());
    let f = with("R018", &central(), &text(59));
    assert_eq!(f.len(), 1);
    assert_eq!((f[0].verified, f[0].reference.clone()), (Some(false), None));
    assert!(f[0].source.is_some() && f[0].detail.contains("2 months"), "{:?}", f[0]);
    let changed = load_with("pbg", "terms.json", |t| {
        for r in t["rows"].as_array_mut().unwrap().iter_mut().filter(|r| r["id"] == "PBG-07") {
            r["months"] = 4.into();
        }
    })
    .unwrap();
    let f = check_document(&changed, Some(&central()), &text(60)).unwrap();
    assert!(f.iter().any(|f| f.rule == "R018" && f.detail.contains("4 months")), "{f:?}");
}

#[test]
fn an_item_with_another_warranty_is_named() {
    let text = format!("{WARRANTY}\nSee Schedule A.\nSchedule A: Specifications\nGarden Lantern\nWarranty | 1 year\nStone Bench\nWarranty | 3 years");
    let f = only("R018", &text);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].severity, "medium");
    assert!(f[0].detail.contains("Garden Lantern"), "{}", f[0].detail);
    let mut p = central();
    p.warranty_months = Some(36);
    p.item_warranty_months = [("Garden Lantern".to_string(), 12), ("Stone Bench".to_string(), 36)].into();
    let f = with("R018", &p, "Scope of work.");
    assert_eq!(f.len(), 1);
    assert!(f[0].detail.contains("Garden Lantern"));
}

// ---------- R019: time limits ----------

#[test]
fn one_event_with_two_time_limits_is_reported() {
    for (name, text) in [
        ("First training", "The first training shall be held within 45 days of installation.\n1st Training | Within 90 days from the contract"),
        ("First training", "The first training shall be held within 45 days from installation.\n1st Training | Within 45 days from the contract"),
        ("Go-live", "Go-Live period | 90 days from the contract\nDelay in Go-Live | 120 days from the contract"),
        ("Service centres", "The OEM shall have service centres at division level.\nDeclaration of district-wise service centres"),
    ] {
        let f = only("R019", text);
        assert_eq!(f.len(), 1, "{text}: {f:?}");
        assert_eq!(f[0].severity, "medium");
        assert!(f[0].detail.starts_with(name), "{}", f[0].detail);
    }
}

#[test]
fn different_events_or_equal_limits_are_not_reported() {
    for text in [
        "First training | Within 45 days from the contract\nRefresher training | Within 120 days from the contract",
        "First training | Within 45 days from the contract\nThe first training shall be held within 45 days.",
        "The first training lasts 2 days.\nFirst training | Within 45 days from the contract",
        "The OEM shall have service centres at district level.\nDeclaration of district-wise service centres",
    ] {
        assert!(only("R019", text).is_empty(), "{text}: {:?}", only("R019", text));
    }
}

// ---------- R020: blanks and drafting notes ----------

#[test]
fn blanks_and_drafting_notes_block_the_publish_copy() {
    for text in [
        "The turnover shall be at least Rs. ____ crore.",
        "Number of sites | ___",
        "The agency shall cover ........ districts.",
        "Number of sites: to be confirmed by the buyer.",
        "The list is to be filled in before publication.",
        "The buyer to confirm the hosting.",
    ] {
        let f = only("R020", text);
        assert_eq!(f.len(), 1, "{text}");
        assert!(f[0].severity == "high" && f[0].blocks_publish);
    }
}

#[test]
fn blanks_for_the_bidder_and_plain_sentences_are_not_reported() {
    for text in [
        "Annexure 1: Bid Form\nName: ______ Signature: ______",
        "Annexure 2: Covering Letter\nRef: ............ Date: ............",
        "The bidder shall confirm the delivery date.",
        "The form is to be filled in by the bidder.",
        "GeM Bid No.: GEM/2026/B/______   Dated: ______",
        "Contents\nIntroduction ............ 5\nScope ............ 7",
    ] {
        assert!(only("R020", text).is_empty(), "{text}: {:?}", only("R020", text));
    }
}

/// The contents list names forms. The text after it is not inside a form.
#[test]
fn a_form_named_in_the_contents_list_does_not_hide_a_blank() {
    let text = "Table of Contents\nAnnexure 1: Bid Form 9\nData sheet\nBid value | Rs. ____ crore\nAnnexure 1: Bid Form\nName: ____";
    assert_eq!(only("R020", text).len(), 1);
    let insert = "Table of Contents\nAnnexure 1: Bid Form 9\nData sheet\nThe bid opens on [insert date].";
    assert!(check_text(&data(), insert).iter().any(|f| f.rule == "R015"));
}

// ---------- R021: rupee symbol ----------

#[test]
fn the_rupee_symbol_gives_one_finding_with_the_count() {
    let text = "Pay \u{20b9}5 now.\n".repeat(25);
    let f = only("R021", &text);
    assert_eq!(f.len(), 1);
    assert!(f[0].severity == "advisory" && f[0].detail.contains("25"), "{}", f[0].detail);
    assert!(only("R021", "Pay Rs. 5 now.").is_empty());
}

// ---------- fixes to older checks ----------

fn text_rules(text: &str) -> Vec<String> {
    check_text(&data(), text).into_iter().map(|f| f.rule).collect()
}

#[test]
fn joined_tests_are_found_across_the_lines_of_one_cell() {
    let cell = "Experience | a) work orders of the following quantity:\n1. One order of 80\n2. Two orders of 50\nand\nb) work orders of the following value | Copies";
    assert_eq!(text_rules(cell), ["R013"]);
    let cells = "Experience | work orders of the following quantity | and b) work orders of a value";
    assert!(text_rules(cells).is_empty());
    let apart = "The quantity is 80.\n\nThe bidder shall pack the goods and b) deliver them.";
    assert!(text_rules(apart).is_empty());
}

#[test]
fn blanks_marked_xxx_are_allowed_in_a_guarantee_form_only() {
    let line = "We guarantee an amount of Rs. XXX only.";
    assert!(text_rules(&format!("Annexure 4: Format for Bank Guarantee\n{line}")).is_empty());
    assert_eq!(text_rules(line), ["R009"]);
    assert_eq!(text_rules("Annexure 4: Format for Bank Guarantee\nBank: TBD, Rs. XXX"), ["R009"]);
}

#[test]
fn key_personnel_fit_a_turnkey_bid_with_staff() {
    let line = "CVs of key personnel shall be submitted.";
    let run = |modules: Option<Vec<String>>, kind| check_clause_types_with(&data(), kind, modules.as_deref(), line).unwrap();
    for m in ["om", "manpower"] {
        assert!(run(Some(vec![m.into()]), "turnkey").is_empty(), "{m}");
    }
    assert_eq!(run(Some(vec!["training".into()]), "turnkey").len(), 1);
    assert_eq!(run(Some(vec![]), "turnkey").len(), 1);
    let f = run(None, "turnkey");
    assert!(f.len() == 1 && f[0].detail.contains("module"), "{f:?}");
    assert!(check_clause_types_with(&data(), "turnkey", Some(&["omm".to_string()]), line).unwrap_err().contains("omm"));
}

// ---------- data ----------

#[test]
fn a_bad_pattern_or_name_in_the_data_is_refused() {
    let bad = load_with("pattern", "document.json", |d| d["figures"][0]["label"] = "(".into());
    assert!(bad.unwrap_err().contains("document.json"));
    let bad = load_with("field", "document.json", |d| d["figures"][0]["lable"] = "x".into());
    assert!(bad.unwrap_err().contains("document.json"));
}

// ---------- found in the trial on real RFPs ----------

#[test]
fn an_item_is_named_by_its_heading_and_not_by_a_line_of_a_cell() {
    let text = format!("{WARRANTY}\nSee Schedule A.\nSchedule A: Specifications\nGarden Lantern\n| 1 | Ports | 2 USB\n1 socket |\n| 2 | Warranty | 1 year |");
    let f = only("R018", &text);
    assert!(f.len() == 1 && f[0].detail.starts_with("Garden Lantern"), "{f:?}");
}

#[test]
fn other_times_near_the_word_warranty_are_not_the_warranty() {
    let pbg = format!("{WARRANTY}\nSee Schedule A.\nSchedule A: Items\nLantern\nThe PBG is valid for the warranty period plus 60 days.");
    assert!(only("R018", &pbg).is_empty(), "{:?}", only("R018", &pbg));
    let balance = format!("{WARRANTY}\nA new part carries the balance warranty of the lantern or 90 days, whichever is longer.");
    assert!(only("R017", &balance).is_empty(), "{:?}", only("R017", &balance));
}

#[test]
fn a_form_goes_on_through_its_own_parts() {
    for text in [
        "Annexure 3: Declarations by the Bidder\nWe, M/s ______, declare this.",
        "Annexure 4: Inspection Checklist\nPart A: Check\nLot: ______\nPart B: Result\nPassed: ______",
        "Annexure 5: Warranty Service Job Sheet\nJob No.: ______",
        "Annexure 6: Asset Register\nDistrict: ______",
    ] {
        assert!(only("R020", text).is_empty(), "{text}");
    }
    let ends = "Annexure 4: Inspection Checklist\nLot: ______\nSection 5: Scope\nThe number of sites is ______.";
    assert_eq!(only("R020", ends).len(), 1);
}
