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
fn a_pbg_that_ends_too_early_is_reported_without_a_project_file() {
    for pbg in ["The PBG shall be valid for 24 months.", "The PBG shall be valid for 36 months.", "The PBG shall remain valid until 6 months before the end of the warranty period."] {
        let f = only("R018", &format!("{WARRANTY}\n{pbg}"));
        assert_eq!(f.len(), 1, "{pbg}");
        assert!(f[0].severity == "high" && f[0].reference.is_none());
    }
    for pbg in ["The PBG shall be valid for 38 months.", "The PBG shall be valid till the end of the project.", "The PBG shall be valid for 2 months beyond the warranty period."] {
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

/// The owner's decision of 25.12.2026: the longest obligation and two months more.
#[test]
fn the_pbg_finding_states_the_period_that_is_needed() {
    let months = |warranty: u32, om: Option<u32>| Project { warranty_months: Some(warranty), om_months: om, ..central() };
    for (p, short, enough, needed) in [
        (months(60, None), 42, 62, "at least 62 months (60-month warranty + 2 months)"),
        (months(36, None), 37, 38, "at least 38 months (36-month warranty + 2 months)"),
        (months(36, Some(60)), 38, 62, "at least 62 months (60-month O&M + 2 months)"),
        (months(60, Some(36)), 61, 62, "at least 62 months (60-month warranty + 2 months)"),
    ] {
        let f = with("R018", &p, &format!("The PBG shall be valid for {short} months."));
        assert_eq!(f.len(), 1, "{needed}");
        assert!(f[0].detail.contains(needed), "{}", f[0].detail);
        assert!(f[0].source.is_some(), "the row behind the two months is named");
        assert!(with("R018", &p, &format!("The PBG shall be valid for {enough} months.")).is_empty(), "{needed}");
    }
    let f = only("R018", "The comprehensive warranty is 5 years.\nThe PBG shall be valid up to Go-Live + 42 months.");
    assert!(f.len() == 1 && f[0].detail.contains("at least 62 months (60-month warranty + 2 months)"), "{f:?}");
}

/// The owner's decision of 26.12.2026: from the award to the end of the last obligation.
#[test]
fn delivery_and_om_after_the_warranty_count_for_the_pbg() {
    let p = |after| Project { delivery_days: Some(183), warranty_months: Some(36), om_months: Some(60), om_after_warranty: after, ..central() };
    for (after, short, enough, needed) in [
        (Some(true), 103, 104, "at least 104 months (6-month delivery + 36-month warranty + 60-month O&M + 2 months)"),
        (Some(false), 67, 68, "at least 68 months (6-month delivery + 60-month O&M + 2 months)"),
        // Not known yet: no more is asked than is sure.
        (None, 67, 68, "at least 68 months (6-month delivery + 60-month O&M + 2 months)"),
    ] {
        let f = with("R018", &p(after), &format!("The PBG shall be valid for {short} months."));
        assert!(f.len() == 1 && f[0].detail.contains(needed), "{f:?}");
        assert!(with("R018", &p(after), &format!("The PBG shall be valid for {enough} months.")).is_empty(), "{needed}");
    }
    // Go-live is after the delivery, so the delivery is not counted again.
    let f = with("R018", &p(Some(true)), "The PBG shall be valid up to Go-Live + 97 months.");
    assert!(f.len() == 1 && f[0].detail.contains("at least 98 months (36-month warranty + 60-month O&M + 2 months)"), "{f:?}");
    assert!(with("R018", &p(Some(true)), "The PBG shall be valid up to Go-Live + 98 months.").is_empty());
    assert!(with("R018", &p(Some(true)), "The PBG shall be valid for 60 days beyond the completion of all contractual obligations.").is_empty());
}

#[test]
fn the_om_period_of_the_text_counts_for_the_pbg() {
    let f = only("R018", &format!("{WARRANTY}\nOperation and maintenance for five (5) years.\nThe PBG shall be valid for 38 months."));
    assert!(f.len() == 1 && f[0].detail.contains("at least 62 months (60-month O&M + 2 months)"), "{f:?}");
}

#[test]
fn without_a_warranty_the_contract_period_counts_for_the_pbg() {
    let f = only("R018", "The contract period is 24 months.\nThe PBG shall be valid for 24 months.");
    assert!(f.len() == 1 && f[0].detail.contains("at least 26 months (24-month contract period + 2 months)"), "{f:?}");
    quiet("R018", &["The contract period is 24 months.\nThe PBG shall be valid for 26 months."]);
    let p = Project { delivery_days: Some(90), ..central() };
    let f = with("R018", &p, "The PBG shall be valid for 3 months.");
    assert!(f.len() == 1 && f[0].detail.contains("at least 5 months"), "{f:?}");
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

// ---------- found by the independent review ----------

fn quiet(rule: &str, texts: &[&str]) {
    let loud: Vec<_> = texts.iter().flat_map(|t| only(rule, t)).map(|f| f.detail).collect();
    assert!(loud.is_empty(), "{loud:#?}");
}

fn one_each(rule: &str, texts: &[&str]) {
    for t in texts {
        assert_eq!(only(rule, t).len(), 1, "{t}");
    }
}

#[test]
fn ordinary_sentences_do_not_block_the_publish_copy() {
    quiet("R020", &[
        "The tanks to be filled with water before testing.",
        "Vacancies are to be filled within 15 days.",
        "The SIM card to be inserted in the device shall be 4G.",
        "The delivery slots to be confirmed by the consignee before dispatch.",
        "Installation to be confirmed in writing by the bidder.",
        "The price is to be filled in by the vendor.",
        "The form is to be filled in by the authorised signatory of the bidder.",
        "Test samples are sent to NABL to confirm the grade.",
        "The bidder shall request the department to confirm receipt of goods.",
        "Receipt is to be confirmed by the department after inspection.",
        "The list includes desks, chairs, etc......",
        "Desks, chairs and so on\u{2026}\u{2026}",
        "Introduction ............ iv",
    ]);
    one_each("R020", &[
        "Hosting: to be confirmed.",
        "| To be confirmed\nThe number of sites is open. |",
        "The network is new. PURCHASER to confirm sizes.",
        "To confirm: number of sites",
        "The value is Rs. __ lakh.",
        "The value is [\u{25cf}].",
        "The value is _ _ _ _ lakh.",
        "The agency shall cover \u{2026}\u{2026} districts.",
    ]);
}

#[test]
fn any_annexure_is_a_form_unless_it_is_the_buyers_own() {
    for title in ["Price Bid", "Bidder Details", "Indemnity Bond", "Pre-bid Queries", "MAF", "Non-Disclosure Agreement"] {
        quiet("R020", &[&format!("Annexure 7: {title}\nName: ______")]);
    }
    quiet("R020", &["Form T-1: Bidder Particulars\nName: ______", "TECH-1: Covering Letter\nName: ______", "CHECKLIST FOR BIDDERS\nName: ______", "LETTER OF BID\nName: ______"]);
    one_each("R020", &["Annexure 7: Scope of Work\nSites: ______", "Annexure 7: District-wise Quantity\nSites: ______", "Annexure 7: Technical Specifications\nSites: ______"]);
}

#[test]
fn a_sentence_neither_starts_nor_ends_a_form() {
    quiet("R020", &[
        "Annexure 2: Covering Letter\nSection 5 of the RFP is accepted by us.\nSignature: ______",
        "Annexure 2: Covering Letter\nSchedule A items are quoted.\nSignature: ______",
    ]);
    one_each("R020", &[
        "Annexure 1 gives the bid form.\nThe EMD is Rs. ______ lakh.",
        "Annexure 1: Bid Form\nName: ____\n5. SCOPE OF WORK\nThe number of sites is ______.",
        "Annexure 1: Bid Form\nName: ____\nTERMS OF REFERENCE\nThe number of sites is ______.",
        "Annexure 1: Bid Form\nName: ____\nChapter 4\nThe number of sites is ______.",
    ]);
}

#[test]
fn a_year_is_not_360_days() {
    let text = |pbg: &str| format!("{WARRANTY}\nThe PBG shall be valid for {pbg}.");
    assert_eq!(only("R018", &text("1150 days")).len(), 1);
    assert!(only("R018", &text("1155 days")).is_empty());
    for (pbg, n) in [("1150 days", 1), ("1155 days", 0), ("37 months", 1), ("38 months", 0)] {
        assert_eq!(with("R018", &central(), &text(pbg)).len(), n, "{pbg}");
    }
}

#[test]
fn other_figures_near_a_label_are_not_its_value() {
    for (right, others) in [
        ("The comprehensive warranty shall be for 3 years.", vec![
            "The warranty starts 30 days after delivery.",
            "Warranty replacement time | 15 days",
            "Any warranty defects are fixed in 7 days.",
            "During the warranty the bidder shall visit every 3 months.",
            "The warranty certificate is given in 10 days.",
            "Extended warranty of 2 years is optional.",
            "After the expiry of the warranty of the lamp. It lasts 9 years.",
        ]),
        ("PBG | 5%", vec![
            "The PBG shall be between 3% and 5%.",
            "The PBG is 3% to 5% in most bids.",
            "On submission of the PBG, 80% of the payment is released.",
            "The PBG shall be released after 50% of the work.",
            "Additional performance security of 10% for very low bids.",
        ]),
        ("Bid validity | 180 days", vec!["The bid validity may be extended by 30 days.", "The buyer may extend the bid validity for a further 60 days."]),
        ("Delivery period | 45 days", vec![
            "The delivery period may be extended by up to 15 days.",
            "If the delivery period is exceeded by more than 10 days, damages apply.",
            "Phase 1 delivery period | 20 days",
            "Delivery period | 45 days from the contract\nThe delivery shall be completed within 45 days of installation.",
        ]),
        ("EMD | Rs. 64 lakh", vec!["The EMD at 2% of the estimated cost of Rs. 32 crore is due.", "The EMD refund fee is Rs. 500.", "Lot 2 EMD | Rs. 5 lakh", "The EMD. Rs. 9 lakh is the fee."]),
    ] {
        for o in others {
            quiet("R017", &[&format!("{right}\n{o}")]);
        }
    }
    one_each("R017", &["EMD | Rs. 64 lakh\nEMD of 3% of the Estimated Bid Value, i.e. Rs. 72 lakh.", "EMD | Rs. 64 lakh\nThe EMD is Rs. 66 lakh."]);
}

#[test]
fn values_are_read_in_full() {
    quiet("R017", &[
        "Warranty | 1 year 6 months\nThe warranty is 18 months.",
        "Warranty | 2.5 years\nThe warranty is 30 months.",
        "EMD | Rs. 1 crore 20 lakh\nThe EMD is Rs. 1.2 crore.",
        "EMD | Rs. 50 thousand\nThe EMD is Rs. 50,000.",
        "EMD | Rs. 0.5 million\nThe EMD is Rs. 5 lakh.",
        "Delivery period | twenty-one days\nThe delivery shall be completed within 3 weeks.",
        "Warranty | twenty four months\nThe warranty is 2 years.",
        "Bid validity | one hundred and eighty days\nThe bid validity is 180 days.",
        "Bid validity | 92 days\nThe bid validity is 3 months.",
        "Warranty | 5-7 years\nThe warranty is 5 years.",
        "Contents\nWarranty 9 years 12\nScope 13\nWarranty | 5 years",
        "Delivery period | 45 days\nSchedule A: Items\nLantern warranty | 1 year\nWarranty | 2 years\nWarranty | 3 years",
    ]);
    one_each("R017", &["Delivery period | 15 days\nThe delivery shall be completed within 15 working days.", "Delivery period | 2 weeks\nDelivery period | 10 days"]);
}

#[test]
fn only_the_validity_of_the_pbg_is_compared_with_the_warranty() {
    let text = |pbg: &str| format!("{WARRANTY}\n{pbg}");
    for pbg in [
        "A PBG valid for the full contract period shall be given within 15 days of award.",
        "If the PBG is not valid, it shall be extended within 7 days.",
        "The PBG shall be valid for the project with a claim period of 12 months.",
        "The PBG shall be valid for 4 years from the date of contract.",
        "The PBG shall be valid up to Go-Live + 38 months.",
    ] {
        quiet("R018", &[&text(pbg)]);
    }
    one_each("R018", &[&text("The PBG shall be valid up to Go-Live + 35 months."), &format!("Comprehensive warranty of 1 year.\n{}", text("The PBG shall be valid for 24 months."))]);
    let f = with("R018", &central(), &text("The PBG shall be valid for 10 days beyond the warranty period."));
    assert!(f[0].level.is_some() && f[0].level_label.is_some());
    let schedule = format!("{WARRANTY}\nSee Schedule A.\nSchedule A: Items\nLantern\nWarranty | repair in 7 days\nOn expiry of the warranty | 10% | paid in 30 days");
    quiet("R018", &[&schedule]);
}

#[test]
fn titles_are_seen_in_the_ways_they_are_written() {
    for t in ["Annexure 5: Delivery Plan for May 2026", "- Annexure 5: Bid Form", "Page 7 Annexure 5: Form", "**Annexure 5: Bid Form**", "\u{201c}Annexure 5\u{201d}", "| Annexure 5 | Bid Letter |"] {
        quiet("R016", &[&format!("See Annexure 5.\n{t}\nName:")]);
    }
    // "Annexure 5" alone in a cell is a mention, not a second title.
    quiet("R016", &["Format |\nAnnexure 5\nAnnexure 5: Bid Form\nName:"]);
    quiet("R016", &["Contents\nTender for lamps\nLamps and posts\nAnnexure 5: Form 9\nScope 2\nScope\nUse Annexure 5.\nAnnexure 5: Form\nName:"]);
    quiet("R016", &["Annexure 1: Form\nName:\nSection 4\nUse Annexure 1."]);
}

#[test]
fn mentions_are_read_in_the_ways_they_are_written() {
    let titles = "Annexure 1: Form\nAnnexure 2: Form\nAnnexure 3: Form";
    for m in ["Annexure 1, 2 and 3", "Annexure 1 to 3", "Annexures 1\u{2013}3", "Annexure 1 to Annexure 3"] {
        quiet("R016", &[&format!("Submit {m}.\n{titles}")]);
    }
    quiet("R016", &["Submit Annexures A to C.\nAnnexure A: Form\nAnnexure B: Form\nAnnexure C: Form"]);
    quiet("R016", &["See the annexure. I agree.", "Follow Schedule III, Companies Act 2013.", "It is attached as an annexure A copy is needed.", "Annexure 1 of the GeM ATC applies."]);
}

#[test]
fn the_contents_list_ends_where_the_text_begins() {
    for head in ["Index", "List of Contents", "Contents"] {
        quiet("R020", &[&format!("{head}\nTender for lamps\nLamp office\nIntroduction ............ 5\nScope ............ ii")]);
    }
    one_each("R020", &["Contents\nScope 2\nEMD 3\nThe number of sites is ____ in 2026"]);
    quiet("R016", &["Contents\nAnnexure 1: BID FORM\nUse Annexure 1.\nAnnexure 1: Bid Form"]);
}

#[test]
fn a_very_long_line_is_read_in_good_time() {
    let start = std::time::Instant::now();
    found(&"The EMD and the warranty and the PBG are due and training is held ".repeat(600));
    assert!(start.elapsed().as_secs() < 10, "{:?}", start.elapsed());
}

#[test]
fn joined_tests_need_a_second_test_on_value() {
    for t in ["Quantity may vary. a) pack goods and (b) deliver goods.", "Delivery of full quantity: a) unloading and b) stacking at site."] {
        assert!(text_rules(t).is_empty(), "{t}");
    }
}

#[test]
fn only_the_time_limit_of_the_event_is_read() {
    let right = "First training | Within 45 days from the contract";
    quiet("R019", &[
        &format!("{right}\nThe first training report shall be sent within 7 days."),
        &format!("{right}\nThe first training material shall be given within 10 days."),
    ]);
    one_each("R019", &[
        "Go-live shall happen within 120 days.\nGo-Live period | 90 days from the contract",
        "Installation and commissioning | Within 60 days\nInstallation shall be completed within 45 days.",
    ]);
    let f = only("R019", "First training | Within 45 days from the contract\nThe first training is within 60 days.");
    assert!(f[0].detail.contains("45 days") && f[0].detail.contains("60 days"));
}

#[test]
fn smaller_points_of_reading() {
    // A contents entry that wraps does not end the list.
    quiet("R016", &["Contents\nIntroduction 1\nA title that goes on\nAnnexure 5: A long name for the form 9\nScope 2\nUse Annexure 5.\nAnnexure 5: Form\nName:"]);
    quiet("R016", &["Use Annexure IV.\nAnnexure 4: Form\nName:"]);
    one_each("R017", &["Warranty | 2.5 years\nThe warranty is 3 years."]);
    // A value in the cell before the label belongs to something else.
    quiet("R017", &["Warranty | 5 years\n| Support 3 years | Warranty terms apply |"]);
    // From when a warranty runs is not compared, only how long it lasts.
    quiet("R017", &["Warranty | 3 years from delivery\nThe warranty is 3 years from installation."]);
    one_each("R018", &[&format!("{WARRANTY}\nThe PBG shall be valid for 24 months after the date of contract.")]);
    let right = "First training | Within 45 days from the contract";
    quiet("R019", &[
        &format!("{right}\nThe first training is held within 20 to 30 days."),
        &format!("{right}\nThe first training is given at the site. All bills are paid within 9 days."),
        &format!("{right}\nThe first training {}is held within 9 days.", "at the site of the office ".repeat(6)),
    ]);
}

// ---------- found by the second review ----------

/// The blank is reported, but only as a question to the user.
fn asks(texts: &[&str]) {
    for t in texts {
        let f = only("R020", t);
        assert!(f.len() == 1 && !f[0].blocks_publish && f[0].severity == "medium", "{t}: {f:?}");
    }
}

fn blocks(texts: &[&str]) {
    for t in texts {
        assert!(only("R020", t).iter().any(|f| f.blocks_publish), "{t}");
    }
}

#[test]
fn a_blank_in_the_buyers_own_annexure_is_never_passed_over() {
    for title in [
        "Delivery Schedule", "Technical Requirements", "Bid Data Sheet", "Special Conditions of Contract", "Terms & Conditions", "Eligibility Criteria",
        "Evaluation Criteria", "Payment Schedule", "Penalties", "Project Timeline", "List of Consignees", "List of Hospitals", "Site Details",
    ] {
        blocks(&[&format!("Annexure 7: {title}\nThe number of sites is ______.")]);
    }
    // It may be the buyer's or the bidder's to fill: the user is asked, once for each annexure.
    for title in ["BOQ", "Bill of Quantities", "Site Survey Sheet", "Compliance to Technical Specifications", "Acceptance of Terms and Conditions", "Service Level Agreement"] {
        asks(&[&format!("Annexure 7: {title}\nQuantity: ______\nRate: ______")]);
    }
}

#[test]
fn forms_under_other_headings_do_not_block() {
    for title in ["Schedule C: Price Bid", "Schedule 2: Schedule of Rates", "Section 6: Bid Forms", "Section VII: Contract Forms", "Part III: Forms", "FORM A", "Self-Declaration"] {
        quiet("R020", &[&format!("{title}\nName: ______")]);
    }
}

#[test]
fn a_form_ends_only_at_a_real_heading() {
    let form = "Annexure 2: Covering Letter";
    quiet("R020", &[
        &format!("{form}\nWe enclose:\nAnnexure 3 (Bid Capacity)\nSignature: ______\nAnnexure 3: Bid Capacity Statement"),
        &format!("{form}\nSection 4 of the RFP applies\nSignature: ______"),
        &format!("{form}\nChapter 4 terms accepted\nSignature: ______"),
        &format!("{form}\nTERMS AND CONDITIONS ACCEPTED\nSignature: ______"),
        &format!("{form}\nLocation of the main factory\nSignature: ______"),
    ]);
    blocks(&[&format!("{form}\nName: ____\n6. EVALUATION CRITERIA\nSites: ______"), &format!("{form}\nName: ____\nSection 4: Evaluation\nSites: ______")]);
    // Such a line may also be a line of the form.
    asks(&[&format!("{form}\nName: ____\n5. Scope of Work\nSites: ______"), &format!("{form}\nName: ____\nPayment Terms\nSites: ______")]);
}

#[test]
fn a_pbg_that_runs_past_the_obligations_or_is_renewed_does_not_end_early() {
    let text = |pbg: &str| format!("{WARRANTY}\nThe PBG shall {pbg}.");
    for pbg in [
        "remain valid for 60 days from the date of completion of all contractual obligations of the supplier including warranty obligations",
        "be valid for 60 days from the date of expiry of the warranty",
        "be valid for 1 year and shall be renewed every year till the end of the warranty",
    ] {
        quiet("R018", &[&text(pbg)]);
    }
    for pbg in ["PBG validity | 24 months", "Validity of PBG | 24 months", "The PBG shall be valid for not less than 24 months."] {
        one_each("R018", &[&format!("{WARRANTY}\n{pbg}")]);
    }
    for row in ["Warranty | 1 yr", "Warranty (OEM) | 1 year", "1 year OEM warranty"] {
        one_each("R018", &[&format!("{WARRANTY}\nSee Schedule A.\nSchedule A: Items\nLantern\n{row}")]);
    }
}

#[test]
fn usual_wordings_of_a_figure_are_read() {
    for (right, others) in [
        ("EMD | Rs. 64 lakh", vec!["EMD payable by the bidder is Rs. 72 lakh.", "The bidder shall deposit Rs. 72 lakh as EMD."]),
        ("PBG | 5%", vec!["The supplier shall furnish 3% of the contract value as PBG.", "The PBG value shall be 3%.", "Performance Security: 3 (three) percent"]),
        ("Bid validity | 180 days", vec!["Bids must be valid for 120 days.", "Validity of bid | 120 days", "Tender validity shall not be less than 120 days."]),
        ("Warranty | 3 years", vec![
            "The warranty shall be provided for 5 years.", "Warranty period from the date of installation: 5 years", "It has 5 years OEM warranty.", "It has 5 years on-site comprehensive warranty.",
        ]),
        ("Delivery period | 45 days", vec!["Delivery: within 60 days", "Delivery time | 60 days", "The goods shall be delivered within 60 days."]),
    ] {
        for o in others {
            one_each("R017", &[&format!("{right}\n{o}")]);
        }
    }
    // The value of the figure before is not this one's.
    quiet("R017", &["EMD | 2%\nPBG | 5%\nEMD 2% PBG 5%", "Warranty | 3 years\nWarranty services within 2 days.", "Delivery period | 45 days\nDefective goods shall be delivered within 7 days."]);
}

#[test]
fn more_notes_and_blanks() {
    blocks(&["Number of sites: TBC", "Number of sites: to be decided later", "Sites (to be confirmed later)", "Bid opens on __/__/2026."]);
    quiet("R020", &["Signature of the bidder: ______", "Bidder's Name: ________"]);
}

#[test]
fn who_fills_a_part_follows_its_title() {
    blocks(&[
        "Schedule A: Lamps\nSites: ______",
        "Annexure 7\nScope of Work\nSites: ______",
        "Section 5 is about the Bid Forms\nSites: ______",
    ]);
    // Asked once for each annexure.
    assert_eq!(only("R020", "Annexure 7: BOQ\nQuantity: ______\nAnnexure 8: Site Survey Sheet\nSites: ______\nFloors: ______").len(), 2);
}

#[test]
fn the_pbg_is_checked_for_a_buyer_without_a_row_of_its_own() {
    for terms in [r#"{"rule_set": "up", "channel": "outside_gem", "method": "bid", "bid_date": "2026-12-23"}"#, r#"{"rule_set": "central", "channel": "gem", "method": "bid", "bid_date": "2025-06-01"}"#] {
        let project: Project = serde_json::from_str(&format!(r#"{{"value_cr": 20, "quantity": 100, "warranty_months": 36, "terms": {terms}}}"#)).unwrap();
        let found = |months: u32| check_document(&data(), Some(&project), &format!("The warranty is 36 months.\nThe PBG shall be valid for {months} months.")).unwrap().into_iter().find(|f| f.rule == "R018");
        let f = found(36).unwrap_or_else(|| panic!("nothing for {terms}"));
        assert!(f.detail.contains("at least 38 months"), "{}", f.detail);
        assert!(f.source.is_none() && f.row.is_none(), "it is not shown as the rule of this buyer");
        assert!(found(38).is_none());
    }
}
