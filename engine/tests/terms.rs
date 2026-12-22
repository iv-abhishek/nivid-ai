//! EMD, PBG, payment and RA rules (TASK-003). The rules are dated rows in `data/terms.json`.

use nivid_engine::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn data() -> Data {
    Data::load(&data_dir()).expect("seed data loads")
}

/// The seed data with `terms.json` changed by `edit`.
fn load_with(name: &str, edit: impl Fn(&mut Value)) -> Result<Data, String> {
    let dir = std::env::temp_dir().join(format!("nivid-terms-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for file in std::fs::read_dir(data_dir()).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()) {
        std::fs::copy(&file, dir.join(file.file_name().unwrap())).unwrap();
    }
    let path = dir.join("terms.json");
    let mut terms: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    edit(&mut terms);
    std::fs::write(&path, terms.to_string()).unwrap();
    let loaded = Data::load(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
    loaded
}

// ---------- the rule table ----------

#[test]
fn every_row_has_a_source_and_waits_for_the_owner() {
    let d = data();
    assert!(d.terms.rows.len() > 15);
    for r in &d.terms.rows {
        assert!(!r.source.document.is_empty() && !r.source.para.is_empty() && r.source.page > 0, "{}", r.id);
        assert!(!r.verified, "{}: only the owner marks a row verified", r.id);
    }
}

#[test]
fn a_row_without_a_date_source_or_page_is_refused() {
    for (name, edit) in [
        ("no-date", (|r: &mut Value| drop(r.as_object_mut().unwrap().remove("effective_from"))) as fn(&mut Value)),
        ("bad-date", |r| r["effective_from"] = json!("2026-02-30")),
        ("wrong-order", |r| r["effective_to"] = json!("2001-01-01")),
        ("no-source", |r| drop(r.as_object_mut().unwrap().remove("source"))),
        ("no-para", |r| r["source"]["para"] = json!("")),
        ("no-page", |r| r["source"]["page"] = json!(0)),
        ("bad-kind", |r| r["kind"] = json!("no_such_kind")),
        ("bad-rule-set", |r| r["rule_sets"] = json!(["nowhere"])),
    ] {
        assert!(load_with(name, |t| edit(&mut t["rows"][0])).is_err(), "{name} was accepted");
    }
    let twice = load_with("twice", |t| {
        let copy = t["rows"][0].clone();
        t["rows"].as_array_mut().unwrap().push(copy);
    });
    assert!(twice.is_err(), "the same id twice was accepted");
    let range = load_with("range", |t| {
        let rows = t["rows"].as_array_mut().unwrap();
        let row = rows.iter_mut().find(|r| r["kind"] == "range" && r["min_pct"].is_number()).unwrap();
        row["min_pct"] = json!(50);
    });
    assert!(range.is_err(), "a range from 50% down was accepted");
}

#[test]
fn a_row_counts_only_within_its_dates() {
    let d = data();
    let row = d.terms.rows.iter().find(|r| r.effective_to.is_some()).expect("an expired order is in the table");
    let (from, to) = (row.effective_from.as_str(), row.effective_to.as_deref().unwrap());
    assert!(row.in_force(from) && row.in_force(to));
    assert!(!row.in_force("2001-01-01") && !row.in_force("2026-12-23"));
}
