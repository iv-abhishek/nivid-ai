//! The engine must work for any department and any kind of purchase.

use nivid_engine::*;
use std::collections::BTreeMap;
use std::path::Path;

fn data() -> Data {
    Data::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")).expect("seed data loads")
}

fn one(key: &str, v: f64) -> BTreeMap<String, f64> {
    BTreeMap::from([(key.to_string(), v)])
}

#[test]
fn oem_turnover_has_no_default() {
    let d = data();
    let p = Project { value_cr: 6.0, quantity: 40.0, ..Default::default() };
    let figs = compute(&d, &p);
    assert!(figs.iter().all(|f| f.id != "oem_turnover"));
    assert!(check_figures(&d, &p, &figures_map(&figs)).is_empty());
    let open = undecided(&d, &p);
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].id, "oem_turnover");
    assert_eq!(open[0].allowed_ratios, [2.0, 4.0]);
}

#[test]
fn oem_turnover_follows_the_ratio_set_for_the_rfp() {
    let d = data();
    for (ratio, want) in [(2.0, 12.0), (4.0, 24.0)] {
        let p = Project { value_cr: 6.0, quantity: 40.0, ratio_overrides: one("oem_turnover", ratio), ..Default::default() };
        let figs = compute(&d, &p);
        assert_eq!(figures_map(&figs)["oem_turnover"], want);
        assert!(undecided(&d, &p).is_empty());
    }
}

#[test]
fn any_item_name_works() {
    let d = data();
    for item in ["ambulance", "hospital bed", "street light", "office chair"] {
        let p = Project { value_cr: 6.0, quantity: 40.0, items: one(item, 40.0), ..Default::default() };
        assert_eq!(figures_map(&compute(&d, &p))[&format!("oem_supply_qty_cum:{item}")], 32.0);
    }
}

/// Real bids belong in the golden tests only, not in the engine or its data.
#[test]
fn engine_and_data_name_no_department_or_bid() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let list = |dir: &str| std::fs::read_dir(root.join(dir)).unwrap().map(|f| f.unwrap().path());
    let files: Vec<_> = list("src").chain(list("../data")).collect();
    for file in files.iter().filter(|f| f.is_file()) {
        let text = std::fs::read_to_string(file).unwrap().to_lowercase();
        for word in ["madhyamik", "csauat", "basic education", "smart class", "desktop", "ifp"] {
            // The library lists kinds of goods. A name of a department or a bid is as wrong there as elsewhere.
            if file.ends_with("items.json") && word == "desktop" {
                continue;
            }
            assert!(!text.contains(word), "{} names '{word}'", file.display());
        }
    }
}
