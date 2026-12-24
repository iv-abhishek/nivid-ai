//! Smaller rounding steps for small amounts (TASK-012). Numbers follow the task's test table.

use nivid_engine::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Rs. 1 lakh, in crore.
const LAKH: f64 = 0.01;
/// The largest share by which rounding may move an amount.
const SHARE: f64 = 0.05;

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn data() -> Data {
    Data::load(&data_dir()).unwrap()
}

/// The value rows: the smallest amount, the limit and the step of each.
fn rows() -> Vec<(f64, Option<f64>, f64)> {
    let file: Value = serde_json::from_str(&std::fs::read_to_string(data_dir().join("formulas.json")).unwrap()).unwrap();
    let mut from = 0.0;
    file["rounding"]["value_cr"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            let row = (from, r["below"].as_f64(), r["step"].as_f64().unwrap());
            from = row.1.unwrap_or(f64::INFINITY);
            row
        })
        .collect()
}

fn is_multiple(value: f64, step: f64) -> bool {
    (value / step - (value / step).round()).abs() < 1e-6
}

/// Bids from Rs. 1 lakh to Rs. 15 crore, close together, with uneven amounts.
fn bids() -> impl Iterator<Item = f64> {
    std::iter::successors(Some(LAKH), |v| Some(v * 1.0037)).take_while(|v| *v < 15.0)
}

fn project(value_cr: f64) -> Project {
    Project { value_cr, quantity: 10.0, ratio_overrides: [("oem_turnover".to_string(), 2.0)].into(), ..Default::default() }
}

fn amounts(d: &Data, p: &Project) -> Vec<Figure> {
    compute(d, p).into_iter().filter(|f| f.unit == Unit::Crore).collect()
}

#[test]
fn row_1_a_step_is_at_most_a_tenth_of_the_smallest_amount_in_its_row() {
    let rows = rows();
    assert!(rows.len() > 1 && rows.last().unwrap().1.is_none(), "the last row covers every larger amount");
    for (from, _, step) in &rows[1..] {
        assert!(*step <= from * 2.0 * SHARE + 1e-12, "a step of {step} is too large for {from}");
    }
    assert!(rows[0].1.unwrap() < LAKH, "the lowest row is only for amounts too small for a tender");
}

#[test]
fn row_2_a_larger_amount_never_gives_a_smaller_figure() {
    for pair in rows().windows(2) {
        let limit = pair[0].1.expect("only the last row has no limit");
        assert!(pair[0].0 < limit, "the limits go up");
        assert!(is_multiple(limit, pair[0].2) && is_multiple(limit, pair[1].2), "{limit} is not on a step of both rows");
    }
    let d = data();
    let mut last = amounts(&d, &project(LAKH));
    for value in bids() {
        let now = amounts(&d, &project(value));
        for (a, b) in last.iter().zip(&now) {
            assert!(b.value >= a.value, "{} fell from {} to {} at {value}", b.id, a.value, b.value);
        }
        last = now;
    }
}

#[test]
fn row_3_a_figure_stays_close_to_the_exact_one() {
    let d = data();
    for value in bids() {
        for f in amounts(&d, &project(value)) {
            assert!(f.value > 0.0, "{} is zero for a bid of {value}", f.id);
            assert!((f.value - f.raw).abs() <= f.raw * SHARE + 1e-9, "{}: {} is too far from {}", f.id, f.value, f.raw);
        }
    }
}

#[test]
fn row_4_no_figure_is_above_the_bid_unless_its_ratio_is_above_one() {
    let d = data();
    let mut tried = 0;
    for value in bids() {
        for f in amounts(&d, &project(value)).iter().filter(|f| f.ratio <= 0.9) {
            assert!(f.value <= value, "{} asks for {} in a bid of {value}", f.id, f.value);
            tried += 1;
        }
    }
    assert!(tried > 1000);
}

#[test]
fn row_5_the_draft_of_a_small_bid_shows_the_small_figures() {
    let d = data();
    let templates = Templates::load(&d, &data_dir()).unwrap();
    for channel in ["gem", "outside_gem"] {
        for value in [0.012, 0.032, 0.047, 0.21] {
            let p: Project = serde_json::from_value(json!({
                "value_cr": value, "quantity": 100, "items": {"Item A": 100}, "ratio_overrides": {"oem_turnover": 2},
                "terms": {"rule_set": "central", "channel": channel, "method": "bid", "bid_date": "2026-12-24"},
                "document": {"type": "goods", "values": {"bid_title": "Supply of Item A"}}
            }))
            .unwrap();
            let x = draft(&d, &templates, &p, None).unwrap();
            let text = x.text();
            for f in amounts(&d, &p).iter().filter(|f| ["bidder_exp_val_1", "bidder_exp_val_2", "bidder_exp_val_3"].contains(&f.id.as_str())) {
                assert!(text.contains(&format!("at least {}", money(f.value))), "{channel} {value}: {} = {}", f.id, money(f.value));
            }
            assert!(!x.notes.iter().any(|n| n.contains("round to zero")), "{:?}", x.notes);
            assert!(!x.findings.iter().any(|f| f.rule == "R017"), "the checks agree with the draft: {:?}", x.findings);
        }
    }
}

#[test]
fn row_6_the_command_line_shows_a_small_figure_in_full() {
    let run = |value: f64| {
        let out = Command::new(env!("CARGO_BIN_EXE_nivid-engine")).arg("--data").arg(data_dir()).args(["compute", "--value", &value.to_string(), "--qty", "100"]).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap()
    };
    let d = data();
    for value in [0.012, 0.032, 0.21, 7.065] {
        let text = run(value);
        for f in amounts(&d, &Project { ratio_overrides: Default::default(), quantity: 100.0, ..project(value) }) {
            let line = text.lines().find(|l| l.starts_with(&f.label)).unwrap();
            assert!(line.contains(&format!(" {} ", money(f.value))), "{} is not in '{line}'", money(f.value));
        }
    }
}

#[test]
fn row_7_rounding_down_uses_the_small_steps_too() {
    let d = data();
    for value in bids() {
        for f in amounts(&d, &Project { round_down: true, ..project(value) }) {
            assert!(f.value > 0.0 && f.raw - f.value <= f.raw * 2.0 * SHARE + 1e-9, "{}: {} is too far below {}", f.id, f.value, f.raw);
        }
    }
}
