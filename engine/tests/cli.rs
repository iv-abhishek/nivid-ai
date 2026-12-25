//! Runs the real program.

use std::path::Path;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

fn terms(name: &str, project: &str, more: &[&str]) -> Output {
    // Tests run side by side, so each run has a file of its own, also when two use the same name.
    static RUN: AtomicUsize = AtomicUsize::new(0);
    let run = RUN.fetch_add(1, Ordering::Relaxed);
    let file = std::env::temp_dir().join(format!("nivid-cli-{name}-{}-{run}.json", std::process::id()));
    std::fs::write(&file, project).unwrap();
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
    let out = Command::new(env!("CARGO_BIN_EXE_nivid-engine")).arg("--data").arg(data).arg("terms").arg(&file).args(more).output().unwrap();
    std::fs::remove_file(&file).unwrap();
    out
}

const PROJECT: &str = r#"{"value_cr": 32, "quantity": 500, "terms": {
    "rule_set": "central", "channel": "gem", "method": "bid", "bid_date": "2026-12-23",
    "emd_pct": 2, "pbg_pct": 10, "ra": true, "ra_rule": "half"}}"#;

#[test]
fn terms_prints_figures_findings_and_the_not_verified_mark() {
    let out = terms("ok", PROJECT, &["--qualified", "7"]);
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(out.status.success(), "{text}");
    for want in ["Rs. 64 lakh", "allowed 0.5% to 5%", "not verified", "PBG-03", "4 of 7"] {
        assert!(text.contains(want), "'{want}' is missing from:\n{text}");
    }
    assert!(!text.contains("page "), "no citation for an unverified rule:\n{text}");
}

#[test]
fn terms_json_can_be_read_back() {
    let out = terms("json", PROJECT, &["--json"]);
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["securities"][0]["status"], "set");
    assert_eq!(v["findings"][0]["verified"], false);
    assert!(v["findings"][0]["reference"].is_null());
}

#[test]
fn a_mistake_in_the_file_stops_with_a_message() {
    for (name, bad) in [("typo", PROJECT.replace("emd_pct", "emd_percent")), ("set", PROJECT.replace("central", "nowhere")), ("json", "{".into())] {
        let out = terms(name, &bad, &[]);
        assert_eq!(out.status.code(), Some(2), "{name}");
        assert!(!out.stderr.is_empty(), "{name}");
    }
}

#[test]
fn the_help_says_which_type_fits_supply_with_installation() {
    for command in ["review", "check-text"] {
        let out = Command::new(env!("CARGO_BIN_EXE_nivid-engine")).args([command, "--help"]).output().unwrap();
        assert!(String::from_utf8_lossy(&out.stdout).contains("Use turnkey for supply with installation"), "{command}");
    }
}
