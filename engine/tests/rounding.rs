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
fn row_4_no_figure_is_above_the_bid_up_to_a_ratio_of_95_percent() {
    let d = data();
    let mut tried = 0;
    for value in bids() {
        for ratio in [0.5, 0.9, 0.95, 0.96, 1.0] {
            let mut p = project(value);
            p.ratio_overrides.insert("bidder_turnover".into(), ratio);
            for f in amounts(&d, &p).iter().filter(|f| f.ratio <= 1.0) {
                // Above 0.95 the exact figure is so close to the bid that rounding alone can pass it.
                let most = if f.ratio <= 0.95 { value } else { value * (1.0 + SHARE) };
                assert!(f.value <= most + 1e-9, "{} asks for {} in a bid of {value}, ratio {}", f.id, f.value, f.ratio);
                tried += 1;
            }
        }
    }
    assert!(tried > 1000);
}

#[test]
fn row_5_the_draft_of_a_small_bid_shows_the_small_figures() {
    let d = data();
    let templates = Templates::load(&d, &data_dir()).unwrap();
    let mut shown = 0;
    for channel in ["gem", "outside_gem"] {
        for value in [0.012, 0.032, 0.047, 0.21] {
            let p: Project = serde_json::from_value(json!({
                "value_cr": value, "quantity": 100, "items": {"Item A": 100}, "ratio_overrides": {"oem_turnover": 2},
                "terms": {"rule_set": "central", "channel": channel, "method": "bid", "bid_date": "2026-12-24", "emd_pct": 2, "pbg_pct": 4},
                "document": {"type": "goods", "values": {"bid_title": "Supply of Item A"}}
            }))
            .unwrap();
            let x = draft(&d, &templates, &p, None).unwrap();
            let text = x.text();
            for f in amounts(&d, &p).iter().filter(|f| ["bidder_exp_val_1", "bidder_exp_val_2", "bidder_exp_val_3"].contains(&f.id.as_str())) {
                assert!(text.contains(&format!("at least {}", money(f.value))), "{channel} {value}: {} = {}", f.id, money(f.value));
            }
            assert!(!x.notes.iter().any(|n| n.contains("round to zero")), "{:?}", x.notes);
            // GeM takes no EMD for the smallest bids; the draft then shows no amount.
            for s in securities(&d, &p).unwrap().iter().filter(|s| s.topic == Topic::Emd) {
                assert_eq!(text.contains(&money(value * 0.02)), s.status == Status::Set, "{channel} {value}: {s:?}");
                shown += usize::from(s.status == Status::Set);
            }
            assert!(!x.findings.iter().any(|f| f.rule == "R017"), "the checks agree with the draft: {:?}", x.findings);
            let wrong = check_figures(&d, &p, &figures_map(&compute(&d, &p)));
            assert!(wrong.is_empty(), "the engine's own figures break a rule: {wrong:?}");
        }
    }
    assert!(shown > 4, "an EMD is due in most of these");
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

#[test]
fn row_6_the_other_commands_and_messages_show_a_small_amount_in_full() {
    let project = json!({"value_cr": 0.012, "quantity": 10, "terms": {
        "rule_set": "central", "channel": "outside_gem", "method": "bid", "bid_date": "2026-12-24", "emd_pct": 2}});
    let file = std::env::temp_dir().join(format!("nivid-rounding-{}.json", std::process::id()));
    std::fs::write(&file, project.to_string()).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_nivid-engine")).arg("--data").arg(data_dir()).arg("terms").arg(&file).output().unwrap();
    std::fs::remove_file(&file).unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("Rs. 0.024 lakh = 2%"), "{text}");

    let p: Project = serde_json::from_value(project).unwrap();
    let found = check_document(&data(), Some(&p), "EMD Amount: Rs. 2,900").unwrap();
    let r = found.iter().find(|f| f.rule == "R017").expect("the amounts differ");
    assert!(r.detail.contains("Rs. 0.024 lakh"), "{}", r.detail);
}

#[test]
fn money_is_exact_to_the_rupee() {
    assert_eq!(money(7.1234567), "Rs. 7.1234567 crore");
    assert_eq!(money(0.0000001), "Rs. 0.00001 lakh");
    assert_eq!(money(1.0), "Rs. 1 crore");
}
