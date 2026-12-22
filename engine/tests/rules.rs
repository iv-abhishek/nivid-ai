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
    for f in ["tiers.json", "formulas.json"] {
        std::fs::copy(src.join(f), dir.join(f)).unwrap();
    }
    std::fs::write(
        dir.join("rules.json"),
        r#"{"rules":[{"id":"X1","check":"text_pattern","pattern":"(","severity":"high","message":"m"}]}"#,
    )
    .unwrap();
    let err = Data::load(&dir).map(|_| ()).unwrap_err();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(err.contains("X1"), "{err}");
}
