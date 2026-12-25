//! Rule checker tests. The flagged lines come from the owner's `_XX` RFP drafts.

use nivid_engine::*;
use std::collections::BTreeMap;
use std::path::Path;

fn data() -> Data {
    Data::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")).expect("seed data loads")
}

fn figure_rules(value_cr: f64, quantity: f64, figs: &[(&str, f64)]) -> Vec<String> {
    let p = Project { value_cr, quantity, ..Default::default() };
    let figs: BTreeMap<String, f64> = figs.iter().map(|(k, v)| (k.to_string(), *v)).collect();
    check_figures(&data(), &p, &figs).into_iter().map(|f| f.rule).collect()
}

fn text_rules(text: &str) -> Vec<String> {
    check_text(&data(), text).into_iter().map(|f| f.rule).collect()
}

#[test]
fn oem_turnover_at_4_times_needs_a_reason_only() {
    assert_eq!(figure_rules(32.0, 500.0, &[("oem_turnover", 128.0)]), ["R003"]);
}

#[test]
fn oem_turnover_at_5_times_is_over_the_limit() {
    assert!(figure_rules(32.0, 500.0, &[("oem_turnover", 160.0)]).contains(&"R002".to_string()));
}

/// 7.065 x 4 = 28.26, which rounds to 28.5. The next step up, 29, is really over.
#[test]
fn rounding_a_figure_at_the_limit_is_not_a_breach() {
    assert_eq!(figure_rules(7.065, 157.0, &[("oem_turnover", 28.5)]), ["R003"]);
    assert_eq!(figure_rules(7.065, 157.0, &[("oem_turnover", 29.0)]), ["R002", "R003"]);
}

#[test]
fn oem_turnover_at_2_times_is_clean() {
    assert!(figure_rules(32.0, 500.0, &[("oem_turnover", 64.0)]).is_empty());
}

#[test]
fn cumulative_below_single_order_is_flagged() {
    let r = figure_rules(32.0, 500.0, &[("bidder_exp_qty_cum", 300.0), ("bidder_exp_qty_1", 400.0)]);
    assert_eq!(r, ["R004"]);
}

#[test]
fn leftover_note_is_flagged() {
    assert_eq!(text_rules("Wireless Keyboard & Mouse (Should be removed)"), ["R009"]);
}

#[test]
fn hanging_or_is_flagged() {
    assert_eq!(text_rules("registered under the Limited Liability Partnership Act, 2008; or |"), ["R011"]);
}

#[test]
fn repeated_word_is_flagged() {
    assert_eq!(text_rules("The bidder shall not be blacklisted with any any Central or State department."), ["R010"]);
    assert_eq!(text_rules("The the bidder shall submit the form."), ["R010"]);
}

#[test]
fn repeats_that_are_not_mistakes_are_ignored() {
    assert!(text_rules("Yes | Yes | 10 10 | A A").is_empty());
    assert!(text_rules("The bidder shall submit it. It shall be signed.").is_empty());
}

#[test]
fn hindi_text_blocks_publishing() {
    let f = check_text(&data(), "Scope of work\nनिविदा documents shall be submitted online.");
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].rule, "R012");
    assert!(f[0].blocks_publish);
}

#[test]
fn and_between_quantity_and_value_tests_needs_a_decision() {
    let line = "a) the bidder shall have completed a cumulative work order of 250 quantities in the last 5 years And b) work orders of Rs. 16 Cr.";
    let f = check_text(&data(), line);
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].rule, "R013");
    assert!(f[0].decision);
}

#[test]
fn clean_english_text_gives_no_findings() {
    let text = "The bidder shall have an average annual turnover of Rs. 16.00 Cr in the last three financial years.\n\
                The bidder shall submit work orders and completion certificates.\n\
                Delivery shall be completed within 60 days from the date of the contract.\n";
    assert!(text_rules(text).is_empty());
}

/// A bad pattern in rules.json must fail at load, not crash in the middle of a check.
#[test]
fn invalid_rule_pattern_is_refused_at_load() {
    let dir = std::env::temp_dir().join(format!("nivid-rules-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
    for f in ["tiers.json", "formulas.json", "procurement_types.json"] {
        std::fs::copy(src.join(f), dir.join(f)).unwrap();
    }
    std::fs::write(
        dir.join("rules.json"),
        r#"{"rules":[{"id":"X1","check":"text_pattern","pattern":"(","level":"product","strength":"binding","source_status":"in_force","severity":"high","message":"m","why":"w","advice":"a"}]}"#,
    )
    .unwrap();
    let err = Data::load(&dir).map(|_| ()).unwrap_err();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(err.contains("X1"), "{err}");
}

#[test]
fn roman_numerals_are_not_leftover_notes() {
    for line in [
        "See Annexure XX and Section-XXX for the format.",
        "xix) Item wise GST % xx) Item wise GST amount xxi) Total",
        "(xx) The bidder shall submit the form.",
        "XX. Law governing the contract",
        "on this account.  XX.   Law governing the contract",
    ] {
        assert!(text_rules(line).is_empty(), "{line}");
    }
}

#[test]
fn placeholders_are_still_flagged() {
    for line in [
        "EMD of Rs. XX lakh",
        "Bid number GEM_XX",
        "EMD of Rs. XX.",
        "EMD of Rs.  XX.  The bidder shall pay it.",
        "Turnover (Rs. XX) is required",
        "within xxx days",
        "Annexure XX: EMD of Rs. XX lakh",
        "Annexure XX (should be removed)",
        "Annexure XXXX",
    ] {
        assert_eq!(text_rules(line), ["R009"], "{line}");
    }
}

#[test]
fn or_between_list_items_is_not_hanging() {
    for text in [
        "a) a company registered in India; or\nb) a partnership firm.",
        "(i) a company; or\n\n(ii) a firm.",
        "1. a company; or\n2. a firm.",
        "- a company; or\n- a firm.",
        "a) a company registered\nunder the Companies Act; or\nb) a firm.",
        "registered under the Companies Act; or\nthe Partnership Act.",
    ] {
        assert!(text_rules(text).is_empty(), "{text}");
    }
}

#[test]
fn or_with_no_next_item_is_still_hanging() {
    for text in [
        "b) a partnership firm; or",
        "b) a partnership firm; or\n\n",
        "b) a partnership firm; or\nPayment Terms",
        "b) a partnership firm; or\n5. Payment terms",
        "b) a partnership firm; or |\nc) next row",
    ] {
        assert_eq!(text_rules(text), ["R011"], "{text}");
    }
}

fn type_rules(kind: &str, text: &str) -> Vec<Finding> {
    check_clause_types(&data(), kind, text).unwrap()
}

#[test]
fn clauses_from_the_wrong_type_are_flagged() {
    for (kind, line, name) in [
        ("goods", "The bidder shall hold valid EPF and ESIC registration.", "EPF/ESIC"),
        ("goods", "Deliver to ESIC Hospital. EPF registration is mandatory.", "EPF/ESIC"),
        ("goods", "Payment shall not be below the minimum wages notified by the State.", "Minimum wages"),
        ("services", "The bidder shall submit MAF from the OEM.", "Manufacturer authorisation"),
        ("services", "Manufacturer\u{2019}s Authorization Form is mandatory.", "Manufacturer authorisation"),
        ("services", "The OEM shall have an average annual turnover of Rs. 10 Cr.", "OEM criteria"),
        ("facility", "The warranty shall be three years.", "Warranty"),
        ("turnkey", "CVs of key personnel shall be submitted.", "Key personnel"),
    ] {
        let f = type_rules(kind, line);
        assert!(!f.is_empty(), "{kind}: {line}");
        assert!(f.iter().all(|x| x.rule == "R014"));
        assert!(f.iter().any(|x| x.detail.starts_with(name)), "{f:?}");
    }
}

#[test]
fn clauses_that_fit_the_type_are_not_flagged() {
    for (kind, line) in [
        ("facility", "The bidder shall hold valid EPF and ESIC registration and pay minimum wages."),
        ("goods", "The bidder shall submit MAF. The warranty shall be three years. The OEM turnover shall be Rs. 10 Cr."),
        ("goods", "The keyboard shall be resident in the esic folder."),
        ("software", "The bidder shall submit MAF."),
        ("goods", "Deliver to ESIC Medical College and Hospital, Andheri, and ESI Hospital, Noida."),
    ] {
        assert!(type_rules(kind, line).is_empty(), "{kind}: {line}");
    }
}

#[test]
fn unknown_type_is_an_error() {
    assert!(check_clause_types(&data(), "good", "EPF").unwrap_err().contains("good"));
}

#[test]
fn insert_blanks_are_allowed_inside_bidder_forms() {
    for text in [
        "Tender No.:  ANNEXURE-C  BIDDER INFORMATION FORM  Date : [insert date of Bid Submission]",
        "Buyer added Forms   Page 11  Form No. 5  Dear Sir,  WE [insert: name of manufacturer]",
        "ANNEXURE - 13  INSURANCE SURETY BOND TOWARDS BID SECURITY  Bond No. [Insert Bond Number]",
        "Page 22 of 26  Format-3(b): Bank Guarantee  valid up to [Insert Date]",
        // One paragraph per line, with the title under the annexure number.
        "Annexure-IV\nPerformance Bank Guarantee\nTo the Director\nWe, [insert name of bank], agree.",
        "Bid Form\nDate: [insert date]",
        // The form runs on over the next page.
        "ANNEXURE - 14  SURETY BOND  No. 1\n\nIssued vide Staff Authority No. [Insert POA Number]",
    ] {
        assert!(text_rules(text).is_empty(), "{text}");
    }
}

#[test]
fn insert_blanks_outside_forms_are_flagged() {
    for text in [
        "The Pre-Bid Conference shall be held on [Insert Date] at [Insert Time].",
        "with a minimum coverage of [insert amount and currency].",
        "Annexure-A\nScope of Work\nThe agency shall cover [insert number] districts.",
        // A form ends where the next section starts.
        "Annexure-B\nBid Form\nDate: 1\nSection-II: Instructions\nThe bid opens on [insert date].",
        // Naming a form in a sentence does not start one.
        "Annexure-C shall be submitted with the bank guarantee.\nThe bid opens on [insert date].",
        "The bidder shall fill the Bid Form.\nThe bid opens on [insert date].",
        "Performance Bank Guarantee\nThe amount shall be [insert amount].",
    ] {
        assert_eq!(text_rules(text), ["R015"], "{text}");
    }
}

#[test]
fn other_leftover_notes_are_flagged_even_inside_forms() {
    assert_eq!(text_rules("Annexure-B\nBid Form\nBank: TBD"), ["R009"]);
    // The bidder fills this in (TASK-007, F2).
    assert!(text_rules("Annexure-B\nBid Form\nEMD of Rs. XX lakh").is_empty());
    assert_eq!(text_rules("Annexure-B\nBid Form\nDate (should be removed)"), ["R009"]);
}

// ---------- non-English references (owner's decision of 25.12.2026) ----------

fn non_english(text: &str) -> Vec<Finding> {
    check_text(&data(), text).into_iter().filter(|f| f.rule == "R012").collect()
}

#[test]
fn a_hindi_letter_number_is_only_an_advisory_comment() {
    for text in [
        "As per letter \u{92a}\u{924}\u{94d}\u{930}\u{93e}\u{902}\u{915} 1234/\u{936}\u{93f}0/2026-27 \u{926}\u{93f}\u{928}\u{93e}\u{902}\u{915} 12.05.2026, the purchase is approved.",
        "\u{92a}\u{924}\u{94d}\u{930}\u{93e}\u{902}\u{915}/\u{936}\u{93f}0/1234/2026 \u{926}\u{93f}\u{928}\u{93e}\u{902}\u{915} 12-05-2026",
        "\u{936}\u{93e}\u{938}\u{928}\u{93e}\u{926}\u{947}\u{936} \u{938}\u{902}\u{916}\u{94d}\u{92f}\u{93e} 45/\u{968}\u{966}\u{968}\u{96c}",
        "Exempt as per GO No.  11/2022/18-2-97(\u{932}0\u{909}0)/2016 \u{91f}\u{940}0\u{938}\u{940}0 dated 29 June 2022.",
        "Vide G.O. No. 20/2026/\u{915}\u{943}\u{936}\u{905}-67-1002(002)/12/2026 Part-3 dated 18-12-2026, the plan was approved.",
        "See G.O. No. 12/2026 titled \"\u{938}\u{94d}\u{92e}\u{93e}\u{930}\u{94d}\u{91f} \u{915}\u{94d}\u{932}\u{93e}\u{938}\".",
    ] {
        let f = non_english(text);
        assert_eq!(f.len(), 1, "{text}: {f:?}");
        assert_eq!((f[0].severity.as_str(), f[0].blocks_publish), ("advisory", false), "{text}");
        assert!(f[0].message.contains("reference"), "{}", f[0].message);
    }
}

#[test]
fn any_other_hindi_text_still_blocks() {
    for text in [
        // A sentence, a heading, a specification.
        "\u{928}\u{93f}\u{935}\u{93f}\u{926}\u{93e}\u{915}\u{930}\u{94d}\u{924}\u{93e} 3 \u{935}\u{930}\u{94d}\u{937} \u{915}\u{940} \u{935}\u{93e}\u{930}\u{902}\u{91f}\u{940} \u{926}\u{947}\u{917}\u{93e}",
        "\u{938}\u{94d}\u{92e}\u{93e}\u{930}\u{94d}\u{91f} \u{915}\u{94d}\u{932}\u{93e}\u{938}",
        "| \u{930}\u{948}\u{92e} | 8 GB |",
        // A sentence after a letter number.
        "\u{92a}\u{924}\u{94d}\u{930}\u{93e}\u{902}\u{915} 12/2026 \u{915}\u{947} \u{905}\u{928}\u{941}\u{938}\u{93e}\u{930} \u{915}\u{93e}\u{930}\u{94d}\u{92f} \u{939}\u{94b}\u{917}\u{93e}",
        // Quoted, but with no order named.
        "The bidder writes \"\u{938}\u{94d}\u{92e}\u{93e}\u{930}\u{94d}\u{91f} \u{915}\u{94d}\u{932}\u{93e}\u{938}\" on the cover.",
    ] {
        let f = non_english(text);
        assert!(f.iter().any(|f| f.blocks_publish && f.severity == "high"), "{text}: {f:?}");
    }
}

// ---------- key personnel ----------

#[test]
fn training_for_key_personnel_is_not_a_clause_about_the_bidders_staff() {
    let of = |text: &str| check_clause_types(&data(), "goods", text).unwrap().len();
    for text in [
        "The training of the key personnel should include the following.",
        "Ensure that training of all the key personnel\u{2019}s is in line with the schedule.",
        "The user manual and training certificates will be provided to the key personnel.",
    ] {
        assert_eq!(of(text), 0, "{text}");
    }
    for text in ["Attach the CVs of key personnel.", "Key personnel trained in networking shall be deployed.", "Training certificates of the key personnel shall be submitted."] {
        assert_eq!(of(text), 1, "{text}");
    }
}

#[test]
fn a_hindi_sentence_does_not_pass_as_a_reference() {
    let hindi = "\u{928}\u{93f}\u{935}\u{93f}\u{926}\u{93e}\u{915}\u{930}\u{94d}\u{924}\u{93e}";
    let sentence = [hindi; 12].join(" ");
    for text in [
        format!("Order No. 12: the bidder shall follow \"{sentence}\""),
        format!("Order No. 12 titled \"{sentence}\""),
        format!("Order No. 12: the bidder shall follow \"{hindi} {hindi}\""),
        format!("File No. 7/2026 {hindi}3{hindi} {hindi}5{hindi}"),
        format!("\u{938}\u{902}\u{916}\u{94d}\u{92f}\u{93e} 5 {hindi}8GB{hindi} 16GB{hindi}"),
        format!("Order No. 12 {hindi} titled \"{hindi}\""),
    ] {
        let f = non_english(&text);
        assert!(f.iter().any(|f| f.blocks_publish), "{text}: {f:?}");
    }
    assert!(non_english(&format!("Order No. 12 titled \"{hindi} {hindi}\"")).iter().all(|f| !f.blocks_publish));
}

#[test]
fn text_in_any_other_script_blocks() {
    for text in ["\u{4fdd}\u{4fee}", "\u{413}\u{430}\u{440}\u{430}\u{43d}\u{442}\u{438}\u{44f}", "\u{e01}\u{e32}\u{e23}", "\u{30ab}\u{30e1}\u{30e9}", "\u{5d0}\u{5d1}"] {
        assert!(non_english(text).iter().any(|f| f.blocks_publish), "{text}");
    }
    for text in ["4 \u{3a9} at 5 \u{b5}F \u{b1} 2 \u{b0}C \u{2264} \u{20b9} \u{2013} \u{2611} \u{201c}Caf\u{e9}\u{201d}", "\u{feff}Text \u{f0b7} item"] {
        assert!(non_english(text).is_empty(), "{text}");
    }
}

#[test]
fn a_reference_with_its_date_and_title_is_advisory() {
    let smart_class = "\u{938}\u{94d}\u{92e}\u{93e}\u{930}\u{94d}\u{91f} \u{915}\u{94d}\u{932}\u{93e}\u{938}";
    for text in [
        format!("As per G.O. No. 12/2026 dated 01.02.2026 \"{smart_class}\""),
        format!("As per G.O. No. 12/2026, \"{smart_class}\""),
        "Letter No. 45/\u{936}\u{93f}0/2026-27, \u{926}\u{93f}\u{928}\u{93e}\u{902}\u{915} 12.05.2026".to_string(),
    ] {
        let f = non_english(&text);
        assert!(!f.is_empty() && f.iter().all(|f| !f.blocks_publish), "{text}: {f:?}");
    }
    assert!(non_english(&format!("Letter No. 45 dated 12.05.2026, {smart_class}")).iter().any(|f| f.blocks_publish), "words without quotes");
}
