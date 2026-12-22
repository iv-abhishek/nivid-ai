//! Golden tests check behaviour and rules, not past figures typed by hand.
//! Ratios, steps and limits are read from `data/`; everything else is an input.
//! Four bids of December 2026 are example inputs only. Differences from the
//! figures their owner used are printed as a note and never fail a test:
//! `cargo test --test golden owner -- --nocapture`

use nivid_engine::*;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn data() -> Data {
    Data::load(&data_dir()).expect("seed data loads")
}

fn json(file: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(data_dir().join(file)).unwrap()).unwrap()
}

fn map(pairs: &[(&str, f64)]) -> BTreeMap<String, f64> {
    pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
}

struct Example {
    name: &'static str,
    value_cr: f64,
    quantity: f64,
    oem_ratio: f64,
    items: &'static [(&'static str, f64)],
    /// What the owner used, for the note only. No test depends on these.
    owner: &'static [(&'static str, f64)],
}

const EXAMPLES: [Example; 4] = [
    Example {
        name: "ICT Type-A",
        value_cr: 32.0,
        quantity: 500.0,
        oem_ratio: 4.0,
        items: &[("ifp", 500.0)],
        owner: &[
            ("bidder_turnover", 16.0),
            ("bidder_exp_qty_1", 400.0),
            ("bidder_exp_qty_2", 250.0),
            ("bidder_exp_qty_3", 200.0),
            ("bidder_exp_val_1", 25.5),
            ("bidder_exp_val_2", 16.0),
            ("bidder_exp_val_3", 12.5),
            ("oem_turnover", 128.0),
            ("oem_supply_qty_cum:ifp", 400.0),
        ],
    },
    Example {
        name: "ICT Type-B",
        value_cr: 7.065,
        quantity: 157.0,
        oem_ratio: 4.0,
        items: &[("ifp", 157.0)],
        owner: &[
            ("bidder_turnover", 3.5),
            ("bidder_exp_qty_1", 125.0),
            ("bidder_exp_qty_2", 80.0),
            ("bidder_exp_qty_3", 60.0),
            ("bidder_exp_val_1", 5.5),
            ("bidder_exp_val_2", 3.5),
            ("bidder_exp_val_3", 2.8),
            ("oem_turnover", 28.0),
            ("oem_supply_qty_cum:ifp", 125.0),
        ],
    },
    Example {
        name: "ICT Type-C",
        value_cr: 11.95,
        quantity: 478.0,
        oem_ratio: 4.0,
        items: &[("tv", 478.0)],
        owner: &[
            ("bidder_turnover", 6.0),
            ("bidder_exp_qty_1", 380.0),
            ("bidder_exp_qty_2", 240.0),
            ("bidder_exp_qty_3", 190.0),
            ("bidder_exp_val_1", 9.5),
            ("bidder_exp_val_2", 6.0),
            ("bidder_exp_val_3", 4.8),
            ("oem_turnover", 48.0),
            ("oem_supply_qty_cum:tv", 380.0),
        ],
    },
    Example {
        name: "Smart Class",
        value_cr: 26.58,
        quantity: 2215.0,
        oem_ratio: 2.0,
        items: &[("ifp", 2215.0)],
        owner: &[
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

fn project(e: &Example) -> Project {
    Project {
        value_cr: e.value_cr,
        quantity: e.quantity,
        items: map(e.items),
        ratio_overrides: map(&[("oem_turnover", e.oem_ratio)]),
        ..Default::default()
    }
}

/// The example bids, plus made-up projects from Rs. 1 lakh to about Rs. 219 Cr.
fn projects() -> Vec<Project> {
    let mut all: Vec<Project> = EXAMPLES.iter().map(project).collect();
    for i in 1..=400 {
        let n = f64::from(i);
        all.push(Project {
            value_cr: 0.01 + n * n * 0.00137,
            quantity: (n * n * 0.07).ceil(),
            items: map(&[("first item", n), ("second item", n * 13.0)]),
            ratio_overrides: map(&[("oem_turnover", if i % 2 == 0 { 2.0 } else { 4.0 })]),
            ..Default::default()
        });
    }
    all
}

/// The rounding step `formulas.json` gives for this figure.
fn step(rounding: &Value, unit: Unit, raw: f64) -> f64 {
    let table = if unit == Unit::Units { "quantity" } else { "value_cr" };
    let row = rounding[table].as_array().unwrap().iter().find(|r| r["below"].as_f64().is_none_or(|b| raw < b));
    row.expect("the last row covers every figure")["step"].as_f64().unwrap()
}

fn is_multiple(value: f64, step: f64) -> bool {
    (value / step - (value / step).round()).abs() < 1e-6
}

#[test]
fn every_formula_gives_ratio_times_base() {
    let d = data();
    let formulas = json("formulas.json")["formulas"].as_array().unwrap().clone();
    for p in projects() {
        let figs = compute(&d, &p);
        let mut expected = 0;
        for f in &formulas {
            let id = f["id"].as_str().unwrap();
            let ratio = f["ratio"].as_f64().unwrap_or_else(|| p.ratio_overrides[id]);
            let bases: Vec<(Option<String>, f64)> = match f["base"].as_str().unwrap() {
                "value" => vec![(None, p.value_cr)],
                "quantity" => vec![(None, p.quantity)],
                "item_quantity" => p.items.iter().map(|(k, q)| (Some(k.clone()), *q)).collect(),
                other => panic!("{id}: unknown base {other}"),
            };
            for (item, base) in bases {
                let got = figs.iter().find(|g| g.id == id && g.item == item).unwrap_or_else(|| panic!("no figure {id}"));
                assert_eq!(got.ratio, ratio, "{id}");
                assert!((got.raw - ratio * base).abs() < 1e-9, "{id}: {} is not {ratio} x {base}", got.raw);
                expected += 1;
            }
        }
        assert_eq!(figs.len(), expected, "no extra figures");
    }
}

#[test]
fn a_ratio_set_for_the_project_replaces_the_default() {
    let d = data();
    for f in &d.formulas {
        let p = Project {
            value_cr: 8.0,
            quantity: 300.0,
            items: map(&[("any item", 60.0)]),
            ratio_overrides: map(&[(&f.id, 0.25)]),
            ..Default::default()
        };
        let got = compute(&d, &p).into_iter().find(|g| g.id == f.id).unwrap();
        let base = match f.base.as_str() {
            "value" => 8.0,
            "quantity" => 300.0,
            _ => 60.0,
        };
        assert_eq!(got.raw, 0.25 * base, "{}", f.id);
    }
}

#[test]
fn rounding_follows_formulas_json() {
    let d = data();
    let rounding = &json("formulas.json")["rounding"];
    for p in projects() {
        for f in compute(&d, &p) {
            let step = step(rounding, f.unit, f.raw);
            assert!(is_multiple(f.value, step), "{} = {} is not on a step of {step}", f.id, f.value);
            assert!((f.value - f.raw).abs() <= step / 2.0 + 1e-6, "{}: {} is not the nearest step to {}", f.id, f.value, f.raw);
        }
    }
}

/// Item quantities are entered for each project; the supply asked for is 80% of them.
#[test]
fn oem_supply_is_80_percent_of_the_entered_quantity() {
    let d = data();
    let supply = |items: &[(&str, f64)]| {
        let p = Project { value_cr: 6.0, quantity: 10.0, items: map(items), ..Default::default() };
        figures_map(&compute(&d, &p))
    };
    for (qty, want) in [(10.0, 8.0), (40.0, 32.0), (100.0, 80.0), (157.0, 125.0), (1000.0, 800.0), (2215.0, 1770.0)] {
        assert_eq!(supply(&[("any item", qty)])["oem_supply_qty_cum:any item"], want, "80% of {qty}");
    }
    // Each item uses its own quantity, not the main bid quantity.
    let two = supply(&[("first item", 40.0), ("second item", 1000.0)]);
    assert_eq!(two["oem_supply_qty_cum:first item"], 32.0);
    assert_eq!(two["oem_supply_qty_cum:second item"], 800.0);
}

#[test]
fn tier_follows_the_bid_value() {
    let d = data();
    let cases = [
        (32.0, "T5"), (7.065, "T4"), (11.95, "T5"), (26.58, "T5"), (0.8, "T1"), (2.5, "T2"), (4.0, "T3"),
        // A value on the line stays in the lower tier; just above it is the next one.
        (1.0, "T1"), (1.01, "T2"), (3.0, "T2"), (3.01, "T3"), (5.0, "T3"), (5.01, "T4"), (10.0, "T4"), (10.01, "T5"),
    ];
    for (value_cr, want) in cases {
        let p = Project { value_cr, ..Default::default() };
        assert_eq!(tier(&d, &p).id, want, "Rs. {value_cr} Cr");
    }
    let small = Project { value_cr: 0.8, small_purchase: true, ..Default::default() };
    assert_eq!(tier(&d, &small).id, "T0");
}

/// R001, R002, R003 and R008: silent at the limit, raised at the next rounding step.
#[test]
fn ratio_rules_fire_just_above_their_limits() {
    let d = data();
    let rounding = &json("formulas.json")["rounding"];
    let rules = json("rules.json")["rules"].as_array().unwrap().clone();
    let mut checked = 0;
    for r in rules.iter().filter(|r| r["check"].as_str().unwrap().starts_with("ratio_above")) {
        let (id, target, limit) = (r["id"].as_str().unwrap(), r["target"].as_str().unwrap(), r["limit"].as_f64().unwrap());
        let fires = |p: &Project, figure: f64| check_figures(&d, p, &map(&[(target, figure)])).iter().any(|f| f.rule == id);
        for p in projects() {
            let (base, unit) = match d.formula(target).unwrap().base.as_str() {
                "value" => (p.value_cr, Unit::Crore),
                _ => (p.quantity, Unit::Units),
            };
            let at_limit = base * limit;
            let step = step(rounding, unit, at_limit);
            assert!(!fires(&p, at_limit), "{id} fired at its limit, {at_limit}");
            // The limit may itself be rounded up, so one full step above always counts.
            assert!(fires(&p, at_limit + step), "{id} missed {} against a limit of {at_limit}", at_limit + step);
            checked += 1;
        }
    }
    assert_eq!(checked, 4 * projects().len());
}

/// R004 to R007: equal figures are fine, one unit on the wrong side is not.
#[test]
fn work_order_rules_fire_when_the_order_is_wrong() {
    let d = data();
    let p = Project { value_cr: 50.0, quantity: 1000.0, ..Default::default() };
    let fired = |figs: &[(&str, f64)]| -> Vec<String> { check_figures(&d, &p, &map(figs)).into_iter().map(|f| f.rule).collect() };
    for (rule, kind) in [("R004", "qty"), ("R005", "val")] {
        let (cum, single) = (format!("bidder_exp_{kind}_cum"), format!("bidder_exp_{kind}_1"));
        assert!(fired(&[(&cum, 30.0), (&single, 30.0)]).is_empty(), "{rule} fired on equal figures");
        assert_eq!(fired(&[(&cum, 29.0), (&single, 30.0)]), [rule]);
    }
    for (rule, kind) in [("R006", "qty"), ("R007", "val")] {
        let [one, two, three] = [1, 2, 3].map(|n| format!("bidder_exp_{kind}_{n}"));
        assert!(fired(&[(&one, 30.0), (&two, 30.0), (&three, 30.0)]).is_empty(), "{rule} fired on equal figures");
        assert_eq!(fired(&[(&one, 30.0), (&two, 31.0), (&three, 20.0)]), [rule]);
        assert_eq!(fired(&[(&one, 30.0), (&two, 20.0), (&three, 21.0)]), [rule]);
    }
}

/// The engine's own figures must not break the rules because of rounding.
#[test]
fn computed_figures_raise_only_the_oem_reason_rule() {
    let d = data();
    for p in projects() {
        let want: &[&str] = if p.ratio_overrides["oem_turnover"] > 2.0 { &["R003"] } else { &[] };
        let got: Vec<String> = check_figures(&d, &p, &figures_map(&compute(&d, &p))).into_iter().map(|f| f.rule).collect();
        assert_eq!(got, want, "Rs. {} Cr, quantity {}", p.value_cr, p.quantity);
    }
}

/// Optional rounding: off unless the department asks for it. It never touches quantities.
#[test]
fn round_down_is_optional_and_follows_its_margin() {
    let d = data();
    assert!(!Project::default().round_down);
    let rounding = &json("formulas.json")["rounding"];
    let margin = rounding["round_down_margin"].as_f64().unwrap();
    let (mut down, mut up) = (0, 0);
    for p in projects() {
        let normal = compute(&d, &p);
        let lowered = compute(&d, &Project { round_down: true, ..p });
        for (n, f) in normal.iter().zip(&lowered) {
            if f.unit == Unit::Units {
                assert_eq!(n, f, "quantities must not change");
                continue;
            }
            let step = step(rounding, f.unit, f.raw);
            assert!(is_multiple(f.value, step), "{} is not on a step of {step}", f.value);
            if f.value > f.raw + 1e-6 {
                assert!(f.value - f.raw <= f.raw * margin + 1e-6, "{} rounded up to {}", f.raw, f.value);
                up += 1;
            } else {
                assert!(f.raw - f.value < step, "{} dropped more than a step, to {}", f.raw, f.value);
                down += 1;
            }
        }
    }
    assert!(down > 0 && up > 0, "both cases must be tried");
}

/// A note, not a check: how the engine's figures differ from the ones the owner used.
#[test]
fn note_differences_from_the_owners_figures() {
    let d = data();
    let (mut same, mut total) = (0, 0);
    println!("| Example | Figure | Exact | Engine | Owner | Difference |\n|---|---|---|---|---|---|");
    for e in &EXAMPLES {
        let figs = compute(&d, &project(e));
        for f in &figs {
            let key = f.item.as_ref().map_or(f.id.clone(), |i| format!("{}:{i}", f.id));
            let Some((_, owner)) = e.owner.iter().find(|(k, _)| *k == key) else { continue };
            total += 1;
            if f.value == *owner {
                same += 1;
            } else {
                println!("| {} | {key} | {:.3} | {} | {owner} | {:+.1}% |", e.name, f.raw, f.value, (f.value / owner - 1.0) * 100.0);
            }
        }
    }
    println!("{same} of {total} figures are the same.");
}

/// Projects saved before the option existed must still load, with it off.
#[test]
fn a_project_without_the_option_loads_with_it_off() {
    let p: Project = serde_json::from_str(r#"{"value_cr": 26.58, "quantity": 2215}"#).unwrap();
    assert!(!p.round_down);
}
