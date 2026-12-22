//! Golden figures from the owner's final Madhyamik table, December 2026.
//! The owner rounded by hand, so small differences are allowed and listed.
//! See them all: `cargo test --test golden -- --nocapture`

use nivid_engine::*;
use std::collections::BTreeMap;
use std::path::Path;

fn data() -> Data {
    Data::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")).expect("seed data loads")
}

fn map(pairs: &[(&str, f64)]) -> BTreeMap<String, f64> {
    pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
}

struct Bid {
    name: &'static str,
    value_cr: f64,
    quantity: f64,
    oem_ratio: f64,
    /// Desktop counts are ASSUMED: worked back from the OEM supply figure (supply / 0.8).
    /// IFP and TV counts are the bid quantity.
    items: &'static [(&'static str, f64)],
    expected: &'static [(&'static str, f64)],
}

const BIDS: [Bid; 4] = [
    Bid {
        name: "ICT Type-A",
        value_cr: 32.0,
        quantity: 500.0,
        oem_ratio: 4.0,
        items: &[("desktop", 3500.0), ("ifp", 500.0)],
        expected: &[
            ("bidder_turnover", 16.0),
            ("bidder_exp_qty_1", 400.0),
            ("bidder_exp_qty_2", 250.0),
            ("bidder_exp_qty_3", 200.0),
            ("bidder_exp_val_1", 25.5),
            ("bidder_exp_val_2", 16.0),
            ("bidder_exp_val_3", 12.5),
            ("oem_turnover", 128.0),
            ("oem_supply_qty_cum:desktop", 2800.0),
            ("oem_supply_qty_cum:ifp", 400.0),
        ],
    },
    Bid {
        name: "ICT Type-B",
        value_cr: 7.065,
        quantity: 157.0,
        oem_ratio: 4.0,
        items: &[("desktop", 625.0), ("ifp", 157.0)],
        expected: &[
            ("bidder_turnover", 3.5),
            ("bidder_exp_qty_1", 125.0),
            ("bidder_exp_qty_2", 80.0),
            ("bidder_exp_qty_3", 60.0),
            ("bidder_exp_val_1", 5.5),
            ("bidder_exp_val_2", 3.5),
            ("bidder_exp_val_3", 2.8),
            ("oem_turnover", 28.0),
            ("oem_supply_qty_cum:desktop", 500.0),
            ("oem_supply_qty_cum:ifp", 125.0),
        ],
    },
    Bid {
        name: "ICT Type-C",
        value_cr: 11.95,
        quantity: 478.0,
        oem_ratio: 4.0,
        items: &[("desktop", 938.0), ("tv", 478.0)],
        expected: &[
            ("bidder_turnover", 6.0),
            ("bidder_exp_qty_1", 380.0),
            ("bidder_exp_qty_2", 240.0),
            ("bidder_exp_qty_3", 190.0),
            ("bidder_exp_val_1", 9.5),
            ("bidder_exp_val_2", 6.0),
            ("bidder_exp_val_3", 4.8),
            ("oem_turnover", 48.0),
            ("oem_supply_qty_cum:desktop", 750.0),
            ("oem_supply_qty_cum:tv", 380.0),
        ],
    },
    Bid {
        name: "Smart Class",
        value_cr: 26.58,
        quantity: 2215.0,
        oem_ratio: 2.0,
        items: &[("ifp", 2215.0)],
        expected: &[
            ("bidder_turnover", 13.0),
            ("bidder_exp_qty_1", 1770.0),
            ("bidder_exp_qty_2", 1100.0),
            ("bidder_exp_qty_3", 900.0),
            ("bidder_exp_val_1", 21.0),
            ("bidder_exp_val_2", 13.0),
            ("bidder_exp_val_3", 10.5),
            ("oem_turnover", 53.0),
            ("oem_supply_qty_cum:ifp", 1700.0),
        ],
    },
];

fn project(b: &Bid) -> Project {
    Project {
        value_cr: b.value_cr,
        quantity: b.quantity,
        items: map(b.items),
        ratio_overrides: map(&[("oem_turnover", b.oem_ratio)]),
        ..Default::default()
    }
}

#[test]
fn figures_match_the_owners_table_within_tolerance() {
    let d = data();
    let mut bad = Vec::new();
    println!("| Bid | Figure | Exact | Engine | Owner | Difference |\n|---|---|---|---|---|---|");
    for b in &BIDS {
        let figs = compute(&d, &project(b));
        for (key, want) in b.expected {
            let f = figs
                .iter()
                .find(|f| match &f.item {
                    Some(i) => format!("{}:{i}", f.id) == *key,
                    None => f.id == *key,
                })
                .unwrap_or_else(|| panic!("{}: no figure {key}", b.name));
            let off = (f.value - want) / want;
            // 10% for quantities under 200. 5% for crore values, and for larger
            // quantities, where the task sets no limit.
            let allowed = if f.unit == Unit::Units && *want < 200.0 { 0.10 } else { 0.05 };
            if f.value != *want {
                println!("| {} | {key} | {:.3} | {} | {want} | {:+.1}% |", b.name, f.raw, f.value, off * 100.0);
            }
            if off.abs() > allowed {
                bad.push(format!("{} {key}: engine {}, owner {want}", b.name, f.value));
            }
        }
    }
    assert!(bad.is_empty(), "outside tolerance: {bad:#?}");
}

#[test]
fn tier_follows_the_bid_value() {
    let d = data();
    let cases = [
        (32.0, "T5"), (7.065, "T4"), (11.95, "T5"), (26.58, "T5"), (0.8, "T1"), (2.5, "T2"), (4.0, "T3"),
        // A value on the line stays in the lower tier.
        (1.0, "T1"), (3.0, "T2"), (5.0, "T3"), (10.0, "T4"), (10.01, "T5"),
    ];
    for (value_cr, want) in cases {
        let p = Project { value_cr, ..Default::default() };
        assert_eq!(tier(&d, &p).id, want, "Rs. {value_cr} Cr");
    }
    let small = Project { value_cr: 0.8, small_purchase: true, ..Default::default() };
    assert_eq!(tier(&d, &small).id, "T0");
}

/// The approved ratios must not be reported as over the limit just because of rounding.
#[test]
fn golden_bids_raise_only_the_expected_figure_rules() {
    let d = data();
    for b in &BIDS {
        let p = project(b);
        let want: &[&str] = if b.oem_ratio > 2.0 { &["R003"] } else { &[] };
        let engine = figures_map(&compute(&d, &p));
        let owner = map(b.expected);
        for (who, figs) in [("engine", engine), ("owner", owner)] {
            let got: Vec<String> = check_figures(&d, &p, &figs).into_iter().map(|f| f.rule).collect();
            assert_eq!(got, want, "{} with {who} figures", b.name);
        }
    }
}

/// Optional rounding: off unless the department asks for it.
#[test]
fn round_down_is_optional_and_matches_every_crore_figure() {
    let d = data();
    assert!(!Project::default().round_down);
    let mut checked = 0;
    for b in &BIDS {
        let normal = compute(&d, &project(b));
        let down = compute(&d, &Project { round_down: true, ..project(b) });
        for (n, f) in normal.iter().zip(&down) {
            if f.unit == Unit::Units {
                assert_eq!(n, f, "{}: quantities must not change", b.name);
            } else if let Some((_, want)) = b.expected.iter().find(|(k, _)| *k == f.id) {
                assert_eq!(f.value, *want, "{} {}", b.name, f.id);
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 20);
}

/// Projects saved before the option existed must still load, with it off.
#[test]
fn a_project_without_the_option_loads_with_it_off() {
    let p: Project = serde_json::from_str(r#"{"value_cr": 26.58, "quantity": 2215}"#).unwrap();
    assert!(!p.round_down);
}
