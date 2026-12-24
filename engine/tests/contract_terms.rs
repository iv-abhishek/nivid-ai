//! What GeM's own terms cover (TASK-009). Numbers follow the task's test table.
//! Figures are read from the data, so a changed term does not break a test.

use nivid_engine::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const TODAY: &str = "2026-12-23";
const RUPEE: f64 = 1e-7;
/// Points the task file lists as covered, and those it lists as not covered.
const COVERED: [&str; 27] = [
    "document_order", "price_basis", "warranty", "warranty_repair", "spare_parts", "rejection_goods", "rejection_services", "rejected_goods",
    "delivery_place", "delivery_period", "extension_of_time", "delay_damages", "force_majeure", "disputes", "governing_law", "courts",
    "liability_limit", "termination_default", "indemnity", "bid_period", "bid_validity", "split_award",
    "acceptance_certificate", "taxes", "integrity_pact", "assignment", "labour_laws",
];
const NOT_COVERED: [&str; 5] = ["risk_purchase", "quantity_variation", "subcontracting", "insurance", "confidentiality"];

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn data() -> Data {
    Data::load(&data_dir()).unwrap()
}

fn load_with(name: &str, edit: impl Fn(&mut Value)) -> Result<Data, String> {
    let dir = std::env::temp_dir().join(format!("nivid-contract-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for f in std::fs::read_dir(data_dir()).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()) {
        std::fs::copy(&f, dir.join(f.file_name().unwrap())).unwrap();
    }
    let path = dir.join("terms.json");
    let mut v: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    edit(&mut v);
    std::fs::write(&path, v.to_string()).unwrap();
    let loaded = Data::load(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
    loaded
}

fn terms() -> Value {
    serde_json::from_str(&std::fs::read_to_string(data_dir().join("terms.json")).unwrap()).unwrap()
}

fn is_term(r: &Value) -> bool {
    r["kind"] == "contract_term"
}

fn term<'a>(t: &'a mut Value, point: &str) -> &'a mut Value {
    t["rows"].as_array_mut().unwrap().iter_mut().find(|r| is_term(r) && r["point"] == point).unwrap()
}

/// The figure the terms give, by its id.
fn figure(id: &str) -> f64 {
    let t = terms();
    let all = t["rows"].as_array().unwrap().iter().filter(|r| is_term(r)).flat_map(|r| r["figures"].as_array().cloned().unwrap_or_default());
    all.into_iter().find(|f| f["id"] == id).unwrap()["value"].as_f64().unwrap()
}

fn on_gem() -> Choices {
    Choices { supply: Some(Supply::Goods), ..Choices::new("central", Channel::Gem, Method::Bid, TODAY) }
}

fn project(c: Choices) -> Project {
    Project { value_cr: 1.0, quantity: 10.0, terms: Some(c), ..Default::default() }
}

fn with_figure(id: &str, x: f64) -> Project {
    project(Choices { contract: [(id.to_string(), x)].into(), ..on_gem() })
}

/// The comments that rest on a contract term.
fn comments(d: &Data, p: &Project) -> Vec<Finding> {
    let t = terms();
    let ids: Vec<String> = t["rows"].as_array().unwrap().iter().filter(|r| is_term(r)).map(|r| r["id"].as_str().unwrap().to_string()).collect();
    check_terms(d, p).unwrap().into_iter().filter(|f| ids.contains(&f.rule)).collect()
}

#[test]
fn t01_t10_every_point_is_covered_on_gem_for_every_buyer_at_level_1() {
    let d = data();
    for set in ["central", "up"] {
        for entity in [None, Some("department"), Some("society"), Some("psu"), Some("local_body")] {
            let c = Choices { rule_set: set.into(), entity_type: entity.map(Into::into), ..on_gem() };
            for point in COVERED {
                let found = cover(&d, &project(c.clone()), point).unwrap();
                assert!(found.confirmed, "{set} {entity:?} {point}");
                assert_eq!(found.rows.len(), 1, "{set} {entity:?} {point}");
                assert_eq!(found.rows[0].level, 1, "{point}");
            }
        }
    }
}

#[test]
fn t02_outside_gem_no_point_is_covered() {
    let d = data();
    for point in COVERED {
        let c = Choices { channel: Channel::OutsideGem, ..on_gem() };
        let found = cover(&d, &project(c), point).unwrap();
        assert!(!found.confirmed && found.rows.is_empty(), "{point}");
    }
    let c = Choices { channel: Channel::OutsideGem, contract: [("ld_cap_pct".to_string(), 50.0)].into(), ..on_gem() };
    assert!(comments(&d, &project(c)).is_empty());
}

#[test]
fn t03_a_point_the_terms_leave_out_is_not_confirmed_and_names_no_document() {
    let d = data();
    for point in NOT_COVERED {
        let found = cover(&d, &project(on_gem()), point).unwrap();
        assert!(!found.confirmed && found.rows.is_empty(), "{point}");
        let text = serde_json::to_string(&found).unwrap();
        assert!(!text.contains("GTC") && !text.contains("GeM"), "{text}");
    }
    assert!(cover(&d, &project(on_gem()), "no_such_point").unwrap_err().contains("no_such_point"));
}

#[test]
fn t04_the_terms_count_from_their_date() {
    let d = data();
    for (date, there) in [("2026-03-24", false), ("2026-03-25", true)] {
        let p = project(Choices { bid_date: date.into(), ..on_gem() });
        assert!(COVERED.iter().all(|x| cover(&d, &p, x).unwrap().confirmed == there), "{date}");
    }
}

#[test]
fn t05_a_cap_above_the_terms_gives_a_comment_with_both_figures() {
    let (d, cap) = (data(), figure("ld_cap_pct"));
    let all = comments(&d, &with_figure("ld_cap_pct", cap + 2.0));
    assert_eq!(all.len(), 1);
    assert!(all[0].detail.contains(&format!("{cap}%")) && all[0].detail.contains(&format!("{}%", cap + 2.0)), "{}", all[0].detail);
    assert!(!all[0].blocks_publish && all[0].severity != "advisory" && all[0].severity != "high");
    assert!(comments(&d, &with_figure("ld_cap_pct", cap)).is_empty(), "the same figure needs no comment");
}

#[test]
fn t06_a_longer_warranty_is_accepted_and_a_shorter_one_is_information() {
    let (d, standard) = (data(), figure("warranty_months") as u32);
    let of = |m| comments(&d, &Project { warranty_months: Some(m), ..project(on_gem()) });
    assert!(of(standard).is_empty() && of(standard * 3).is_empty());
    let short = of(standard - 1);
    assert_eq!(short.len(), 1);
    assert_eq!(short[0].severity, "advisory");
}

#[test]
fn t07_where_the_terms_allow_a_change_the_comment_is_information_only() {
    let (d, days) = (data(), figure("rejection_goods_days"));
    let all = comments(&d, &with_figure("rejection_goods_days", days + 5.0));
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].severity, "advisory");
    assert!(!all[0].blocks_publish);
    // The bid validity entered for the EMD is the same figure. A longer one is usual.
    let of = |n| comments(&d, &project(Choices { bid_validity_days: Some(n), ..on_gem() })).len();
    let least = figure("bid_validity_days") as u32;
    assert_eq!((of(least - 1), of(least), of(least + 60)), (1, 0, 0));
}

#[test]
fn t08_a_term_without_a_known_point_or_with_bad_figures_is_refused() {
    for (name, word, edit) in [
        ("unknown", "point", (|r: &mut Value| r["point"] = json!("made_up")) as fn(&mut Value)),
        ("none", "point", |r| drop(r.as_object_mut().unwrap().remove("point"))),
        ("topic", "topic", |r| r["topic"] = json!("payment")),
        ("negative", "figure", |r| r["figures"][0]["value"] = json!(-1.0)),
        ("twice", "figure", |r| r["figures"][1]["id"] = r["figures"][0]["id"].clone()),
    ] {
        let e = load_with(name, |t| edit(term(t, "delay_damages"))).unwrap_err();
        let id = term(&mut terms(), "delay_damages")["id"].as_str().unwrap().to_string();
        assert!(e.contains(&id) && e.contains(word), "{name}: {e}");
    }
    let e = load_with("points", |t| {
        let first = t["contract_points"][0].clone();
        t["contract_points"].as_array_mut().unwrap().push(first);
    });
    assert!(e.unwrap_err().contains("point"));
}

#[test]
fn t09_no_citation_until_the_owner_verifies() {
    let d = data();
    let t = terms();
    assert!(t["rows"].as_array().unwrap().iter().filter(|r| is_term(r)).all(|r| r["verified"] == false));
    for point in COVERED {
        let row = &cover(&d, &project(on_gem()), point).unwrap().rows[0];
        assert!(!row.verified && row.reference.is_none(), "{point}");
    }
    let f = &comments(&d, &with_figure("ld_cap_pct", 50.0))[0];
    assert!(f.reference.is_none() && f.verified == Some(false));
    let owner = load_with("verified", |t| term(t, "delay_damages")["verified"] = json!(true)).unwrap();
    let row = &cover(&owner, &project(on_gem()), "delay_damages").unwrap().rows[0];
    assert!(row.verified && row.reference.as_deref().unwrap().contains("15(iii)"));
}

fn need(entity: &str, value_cr: f64, on_gem: OnGem) -> Intake {
    Intake {
        what: Some("Reading desks".into()),
        kind: Some("goods".into()),
        rule_set: Some("central".into()),
        entity_type: Some(entity.into()),
        date: Some(TODAY.into()),
        quantity: Some(40.0),
        value_cr: Some(value_cr),
        on_gem: Some(on_gem),
        ..Intake::default()
    }
}

/// The GeM limit of a route, from its own row.
fn gem_limit(route: &str) -> f64 {
    let t = terms();
    let row = t["rows"].as_array().unwrap().iter().find(|r| r["kind"] == "route_limit" && r["level"] == 1 && r["route"] == route && r["only_for"].is_null());
    row.unwrap()["up_to_cr"].as_f64().unwrap()
}

#[test]
fn t11_the_purchase_limits_bind_a_body_that_has_not_adopted_gfr() {
    let d = data();
    for entity in ["society", "psu", "autonomous_body", "local_body"] {
        for (route, limit) in [("direct", gem_limit("direct")), ("l1", gem_limit("l1"))] {
            let of = |v: f64| {
                let r = intake(&d, &need(entity, v, OnGem::Yes)).unwrap();
                r.routes.into_iter().find(|o| o.id == route).unwrap()
            };
            let (at, above) = (of(limit), of(limit + RUPEE));
            assert_eq!(at.status, RouteStatus::Allowed, "{entity} {route}");
            assert_eq!(above.status, RouteStatus::NotAllowed, "{entity} {route}");
            assert!(!above.guidance_only);
            let level2 = above.rules.iter().filter(|f| f.level == Some(2)).collect::<Vec<_>>();
            assert!(!level2.is_empty() && level2.iter().all(|f| f.severity == "suggestion"), "{entity} {route}");
        }
    }
}

#[test]
fn t12_outside_gem_the_purchase_limits_do_not_apply() {
    let r = intake(&data(), &need("society", 0.02, OnGem::No)).unwrap();
    assert!(r.routes.iter().all(|o| o.guidance_only || o.status == RouteStatus::NoRule), "nothing binds this buyer outside GeM");
    assert!(r.routes.iter().flat_map(|o| &o.rules).all(|f| f.level != Some(1)));
}

#[test]
fn t13_an_automobile_has_no_direct_limit_for_such_a_body_either() {
    let d = data();
    let of = |class: &str| {
        let r = intake(&d, &Intake { item_class: Some(class.into()), ..need("society", 1.0, OnGem::Yes) }).unwrap();
        r.routes.into_iter().find(|o| o.id == "direct").unwrap()
    };
    assert_eq!(of("automobile").status, RouteStatus::Allowed);
    assert_eq!(of("other").status, RouteStatus::NotAllowed);
}

#[test]
fn t14_t15_the_courts_follow_the_main_place_of_business() {
    let d = data();
    let with = |main: Option<&str>, office: Option<&str>| {
        project(Choices { main_place: main.map(Into::into), registered_place: office.map(Into::into), ..on_gem() })
    };
    let two = with(Some("Lucknow"), Some("Kanpur"));
    let all = comments(&d, &two);
    assert_eq!(all.len(), 1);
    assert!(all[0].detail.contains("Lucknow") && all[0].detail.contains("Kanpur"), "{}", all[0].detail);
    assert!(!all[0].blocks_publish);
    assert_eq!(cover(&d, &two, "courts").unwrap().place.as_deref(), Some("Lucknow"));

    for (main, office) in [(Some("Lucknow"), Some(" lucknow ")), (Some("Lucknow"), None), (None, Some("Kanpur")), (None, None), (Some("  "), Some("Kanpur"))] {
        assert!(comments(&d, &with(main, office)).is_empty(), "{main:?} {office:?}");
    }
    let none = cover(&d, &with(None, Some("Kanpur")), "courts").unwrap();
    assert!(none.place.is_none(), "the registered address is never used in its place");
    assert_eq!(none.missing, ["Main place of business"]);
    assert!(cover(&d, &two, "courts").unwrap().missing.is_empty());
    assert!(cover(&d, &with(None, None), "warranty").unwrap().missing.is_empty(), "asked only where it matters");
}

#[test]
fn an_unknown_or_impossible_figure_is_refused() {
    let d = data();
    assert!(check_terms(&d, &with_figure("no_such_figure", 1.0)).unwrap_err().contains("no_such_figure"));
    assert!(check_terms(&d, &with_figure("ld_cap_pct", f64::NAN)).is_err());
    assert!(check_terms(&d, &with_figure("ld_cap_pct", -1.0)).is_err());
    // These two have a field of their own, so a second value could disagree with it.
    for id in ["warranty_months", "bid_validity_days"] {
        assert!(check_terms(&d, &with_figure(id, 24.0)).unwrap_err().contains(id));
    }
}

#[test]
fn a_dispute_follows_the_way_the_contract_was_placed() {
    let d = data();
    let row = |m| cover(&d, &project(Choices { method: m, ..on_gem() }), "disputes").unwrap().rows.remove(0);
    assert_eq!(row(Method::Direct).id, row(Method::L1).id);
    assert_ne!(row(Method::Direct).id, row(Method::Bid).id);
    assert!(row(Method::Bid).may_differ && !row(Method::Direct).may_differ);
}

#[test]
fn a_later_version_of_a_term_replaces_the_earlier_one() {
    let d = load_with("later", |t| {
        let mut new = term(t, "delay_damages").clone();
        new["id"] = json!("CON-NEW");
        new["effective_from"] = json!("2026-06-01");
        new["figures"][1]["value"] = json!(8.0);
        t["rows"].as_array_mut().unwrap().push(new);
    })
    .unwrap();
    let found = cover(&d, &project(on_gem()), "delay_damages").unwrap();
    assert_eq!(found.rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["CON-NEW"]);
    let before = cover(&d, &project(Choices { bid_date: "2026-05-01".into(), ..on_gem() }), "delay_damages").unwrap();
    assert_ne!(before.rows[0].id, "CON-NEW");
}

#[test]
fn old_project_files_still_load() {
    let c: Choices = serde_json::from_value(json!({"rule_set": "central", "channel": "gem", "method": "bid", "bid_date": TODAY})).unwrap();
    assert!(c.contract.is_empty() && c.main_place.is_none());
    let back = serde_json::to_value(&c).unwrap();
    assert!(back.get("contract").is_none() && back.get("main_place").is_none());
}

#[test]
fn a_figure_is_compared_in_the_direction_that_matters() {
    let d = data();
    // (figure, one less is accepted, one more is accepted)
    for (id, less, more) in [
        ("ld_cap_pct", false, false),
        ("fm_notice_days", false, false),
        ("warranty_repair_days", true, false),
        ("rejected_goods_days", true, false),
        ("spare_parts_years", false, true),
        ("bid_period_days", false, true),
    ] {
        let x = figure(id);
        let quiet = |v: f64| comments(&d, &with_figure(id, v)).is_empty();
        assert_eq!((quiet(x - 1.0), quiet(x), quiet(x + 1.0)), (less, true, more), "{id}");
    }
}

#[test]
fn the_comment_on_courts_says_which_place_the_draft_follows() {
    let c = Choices { main_place: Some("Lucknow".into()), registered_place: Some("Kanpur".into()), ..on_gem() };
    let all = comments(&data(), &project(c));
    assert!(all[0].detail.ends_with("The draft follows Lucknow."), "{}", all[0].detail);
}

#[test]
fn guidance_never_confirms_a_point() {
    // A central manual that covers risk purchase only suggests to a body that has not adopted GFR.
    let d = load_with("guidance", |t| {
        let mut r = term(t, "delivery_period").clone();
        r["id"] = json!("CON-90");
        r["point"] = json!("risk_purchase");
        r["level"] = json!(3);
        r.as_object_mut().unwrap().remove("layer");
        t["rows"].as_array_mut().unwrap().push(r);
    })
    .unwrap();
    let of = |entity: &str| cover(&d, &project(Choices { entity_type: Some(entity.into()), ..on_gem() }), "risk_purchase").unwrap().confirmed;
    assert!(of("department"));
    assert!(!of("society"));
}

#[test]
fn only_contract_terms_use_the_contract_topic() {
    let e = load_with("wrong-kind", |t| {
        let rows = t["rows"].as_array_mut().unwrap();
        rows.iter_mut().find(|r| r["id"] == "PBG-09").unwrap()["topic"] = json!("contract");
    });
    assert!(e.unwrap_err().contains("PBG-09"));
}

#[test]
fn terms_on_different_points_never_replace_each_other() {
    let d = load_with("points-apart", |t| term(t, "delay_damages")["effective_from"] = json!("2026-06-01")).unwrap();
    let p = project(on_gem());
    assert!(COVERED.iter().all(|x| cover(&d, &p, x).unwrap().confirmed), "a newer row on one point hides no other point");
    assert!(conflicts(&d, &p).unwrap().is_empty());
}

/// A copy of a term, changed and added to the table.
fn plus(name: &str, point: &str, edit: impl Fn(&mut Value)) -> Data {
    load_with(name, |t| {
        let mut r = term(t, point).clone();
        r["id"] = json!("CON-90");
        edit(&mut r);
        t["rows"].as_array_mut().unwrap().push(r);
    })
    .unwrap()
}

fn state_row(r: &mut Value) {
    r["level"] = json!(4);
    r["rule_sets"] = json!(["up"]);
    r.as_object_mut().unwrap().remove("layer");
}

fn up() -> Choices {
    Choices { rule_set: "up".into(), ..on_gem() }
}

#[test]
fn a_state_may_tighten_a_term_and_never_loosen_it() {
    let days = figure("bid_period_days");
    let at = |d: &Data, x: f64| comments(d, &project(Choices { contract: [("bid_period_days".to_string(), x)].into(), ..up() })).len();
    let named = |d: &Data, x: f64| check_terms(d, &project(Choices { contract: [("bid_period_days".to_string(), x)].into(), ..up() })).unwrap().iter().filter(|f| f.rule == "CON-90").count();
    let tighter = plus("tighter", "bid_period", |r| {
        state_row(r);
        r["figures"][0]["value"] = json!(days + 11.0);
    });
    assert_eq!((at(&tighter, days), named(&tighter, days), named(&tighter, days + 11.0)), (0, 1, 0));
    assert!(conflicts(&tighter, &project(up())).unwrap().is_empty());
    assert_eq!(cover(&tighter, &project(up()), "bid_period").unwrap().rows.len(), 2, "both bind");
    assert_eq!(cover(&tighter, &project(on_gem()), "bid_period").unwrap().rows.len(), 1, "for that State only");

    let looser = plus("looser", "bid_period", |r| {
        state_row(r);
        r["figures"][0]["value"] = json!(days - 5.0);
    });
    assert_eq!(cover(&looser, &project(up()), "bid_period").unwrap().rows.len(), 1);
    let clash = conflicts(&looser, &project(up())).unwrap();
    assert!(clash.len() == 1 && clash[0].row == "CON-90" && !clash[0].undecided, "{clash:?}");
}

#[test]
fn a_state_may_set_its_own_figure_where_the_terms_allow_another() {
    let d = plus("state-warranty", "warranty", |r| {
        state_row(r);
        r["figures"][0]["value"] = json!(24.0);
    });
    let p = Project { warranty_months: Some(12), ..project(up()) };
    assert!(check_terms(&d, &p).unwrap().iter().any(|f| f.rule == "CON-90" && f.level == Some(4)));
    assert!(conflicts(&d, &p).unwrap().is_empty());
}

#[test]
fn a_later_version_replaces_the_earlier_one_even_with_no_figure() {
    let later = |r: &mut Value| r["effective_from"] = json!("2026-06-01");
    let d = plus("later-courts", "courts", |r| {
        later(r);
        r["main_place"] = json!(false);
    });
    let p = project(Choices { main_place: Some("Lucknow".into()), registered_place: Some("Kanpur".into()), ..on_gem() });
    let found = cover(&d, &p, "courts").unwrap();
    assert_eq!(found.rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["CON-90"]);
    assert!(found.place.is_none() && comments(&d, &p).is_empty());

    let d = plus("later-same", "delay_damages", |r| {
        later(r);
        r["may_differ"] = json!(true);
    });
    let f: Vec<Finding> = check_terms(&d, &with_figure("ld_cap_pct", 8.0)).unwrap().into_iter().filter(|f| f.rule.starts_with("CON-")).collect();
    assert!(f.len() == 1 && f[0].severity == "advisory", "{f:?}");
}

#[test]
fn a_higher_layer_replaces_only_the_figures_it_gives() {
    let stc = |r: &mut Value| r["layer"] = json!("stc");
    let d = plus("stc-cap", "delay_damages", |r| {
        stc(r);
        r["figures"] = json!([{"id": "ld_cap_pct", "label": "Most that can be deducted", "value": 8.0, "unit": "%", "agrees": "same"}]);
    });
    let of = |id: &str, x: f64| check_terms(&d, &with_figure(id, x)).unwrap().into_iter().filter(|f| f.rule.starts_with("CON-")).map(|f| f.rule).collect::<Vec<_>>();
    assert!(of("ld_cap_pct", 8.0).is_empty(), "the STC figure decides");
    assert_eq!(of("ld_cap_pct", 5.0), ["CON-90"]);
    assert_eq!(of("ld_pct_per_week", 2.0), ["CON-12"], "the GTC rate still counts");
    assert!(conflicts(&d, &project(on_gem())).unwrap().is_empty());

    let d = plus("stc-courts", "courts", |r| {
        stc(r);
        r["main_place"] = json!(false);
    });
    assert_eq!(cover(&d, &project(on_gem()), "courts").unwrap().rows.len(), 1);
}

#[test]
fn a_misspelt_field_or_a_figure_on_two_points_is_refused() {
    for (name, point, old, new) in [("place", "courts", "main_place", "main_plce"), ("figures", "rejection_goods", "figures", "figure")] {
        let e = load_with(name, |t| {
            let r = term(t, point).as_object_mut().unwrap();
            let v = r.remove(old).unwrap();
            r.insert(new.into(), v);
        });
        assert!(e.unwrap_err().contains(new), "{name}");
    }
    let e = load_with("two-points", |t| {
        let f = term(t, "delay_damages")["figures"].clone();
        term(t, "force_majeure")["figures"] = f;
    });
    assert!(e.unwrap_err().contains("figure"));
}

#[test]
fn a_figure_no_rule_covers_is_said_to_have_no_rule() {
    let c = Choices { channel: Channel::OutsideGem, contract: [("ld_cap_pct".to_string(), 50.0)].into(), ..on_gem() };
    let all = check_terms(&data(), &project(c)).unwrap();
    assert!(all.iter().any(|f| f.rule == "NO-RULE" && f.detail.to_lowercase().contains("deducted")), "{all:?}");
    let on = check_terms(&data(), &with_figure("ld_cap_pct", 50.0)).unwrap();
    assert!(on.iter().all(|f| f.rule != "NO-RULE"));
}

#[test]
fn one_month_is_written_in_the_singular() {
    let all = comments(&data(), &Project { warranty_months: Some(1), ..project(on_gem()) });
    assert!(all[0].detail.contains("1 month in the draft") && all[0].detail.contains("12 months in the rule"), "{}", all[0].detail);
}

#[test]
fn a_state_may_go_below_a_figure_only_where_the_terms_allow_a_change() {
    let shorter = |r: &mut Value| {
        state_row(r);
        r["figures"][0]["value"] = json!(1.0);
    };
    for (point, allowed) in [("warranty", true), ("bid_period", false)] {
        let d = plus(&format!("below-{point}"), point, shorter);
        let p = project(up());
        assert_eq!(cover(&d, &p, point).unwrap().rows.len(), if allowed { 2 } else { 1 }, "{point}");
        assert_eq!(conflicts(&d, &p).unwrap().is_empty(), allowed, "{point}");
    }
}

#[test]
fn a_state_may_not_move_the_courts_to_another_place() {
    let d = plus("state-courts", "courts", |r| {
        state_row(r);
        r["main_place"] = json!(false);
    });
    let clash = conflicts(&d, &project(up())).unwrap();
    assert!(clash.len() == 1 && clash[0].row == "CON-90", "{clash:?}");
    assert_eq!(cover(&d, &project(up()), "courts").unwrap().rows.len(), 1);
}

#[test]
fn a_state_row_is_compared_with_the_figure_in_force_not_the_replaced_one() {
    let d = load_with("stc-and-state", |t| {
        let base = term(t, "delay_damages").clone();
        for (id, layer) in [("CON-90", true), ("CON-91", false)] {
            let mut r = base.clone();
            r["id"] = json!(id);
            r["figures"] = json!([{"id": "ld_cap_pct", "label": "Most that can be deducted", "value": 8.0, "unit": "%", "agrees": "same"}]);
            if layer { r["layer"] = json!("stc") } else { state_row(&mut r) }
            t["rows"].as_array_mut().unwrap().push(r);
        }
    })
    .unwrap();
    let found = cover(&d, &project(up()), "delay_damages").unwrap();
    assert_eq!(found.rows.len(), 3);
    assert!(conflicts(&d, &project(up())).unwrap().is_empty());
    let gtc = found.rows.iter().find(|r| r.id == "CON-12").unwrap();
    assert_eq!(gtc.replaced, ["Most that can be deducted"], "the user is told which figure of the message no longer counts");
    assert!(found.rows.iter().filter(|r| r.id != "CON-12").all(|r| r.replaced.is_empty()));
}

#[test]
fn a_later_row_replaces_only_the_figures_it_gives() {
    let d = plus("later-part", "delay_damages", |r| {
        r["effective_from"] = json!("2026-06-01");
        r["figures"] = json!([{"id": "ld_cap_pct", "label": "Most that can be deducted", "value": 8.0, "unit": "%", "agrees": "same"}]);
    });
    let of = |id: &str, x: f64| check_terms(&d, &with_figure(id, x)).unwrap().into_iter().filter(|f| f.rule.starts_with("CON-") || f.rule == "NO-RULE").map(|f| f.rule).collect::<Vec<_>>();
    assert_eq!(of("ld_pct_per_week", 2.0), ["CON-12"]);
    assert_eq!(of("ld_cap_pct", 5.0), ["CON-90"]);
    assert!(of("ld_cap_pct", 8.0).is_empty());
    assert!(conflicts(&d, &project(on_gem())).unwrap().is_empty(), "the earlier cap no longer counts");
}

#[test]
fn two_minimum_figures_of_one_date_can_both_be_followed() {
    let days = figure("bid_period_days");
    for other in [days - 5.0, days + 5.0] {
        let d = plus(&format!("two-minimums-{other}"), "bid_period", |r| r["figures"][0]["value"] = json!(other));
        assert!(conflicts(&d, &project(on_gem())).unwrap().is_empty(), "{other}");
    }
}

#[test]
fn two_rows_of_one_date_that_disagree_are_shown_as_undecided() {
    // Also where the terms let the buyer set another figure.
    let d = plus("same-date", "rejection_goods", |r| r["figures"][0]["value"] = json!(15.0));
    let clash = conflicts(&d, &project(on_gem())).unwrap();
    assert!(clash.len() == 1 && clash[0].undecided, "{clash:?}");
    assert_eq!(cover(&d, &project(on_gem()), "rejection_goods").unwrap().rows.len(), 2);
}

#[test]
fn one_figure_has_one_unit_and_one_field_in_every_row() {
    for (name, field, value) in [("input", "input", Value::Null), ("unit", "unit", json!(" days"))] {
        let e = load_with(&format!("shape-{name}"), |t| {
            let mut r = term(t, "warranty").clone();
            r["id"] = json!("CON-90");
            r["figures"][0][field] = value.clone();
            t["rows"].as_array_mut().unwrap().push(r);
        });
        assert!(e.unwrap_err().contains("CON-90"), "{name}");
    }
}

/// Each point with the rows that must answer it, for every way of buying on the portal.
#[test]
fn the_six_later_points_answer_for_every_buyer_and_every_way_of_buying() {
    let d = data();
    for method in [Method::Direct, Method::L1, Method::PushButton, Method::Bid] {
        // A change in tax counts from the end of the bid, or from the contract where there is no bid.
        let tax = if matches!(method, Method::Direct | Method::L1) { "CON-26" } else { "CON-25" };
        let expected: [(&str, &[&str]); 6] = [
            ("acceptance_certificate", &["CON-24"]),
            ("taxes", &[tax]),
            ("integrity_pact", &["CON-27"]),
            ("assignment", &["CON-28"]),
            ("labour_laws", &["CON-29"]),
            ("new_goods", &["CON-30", "CON-31"]),
        ];
        for set in ["central", "up"] {
            for entity in [None, Some("department"), Some("society"), Some("psu"), Some("autonomous_body"), Some("local_body")] {
                for supply in [None, Some(Supply::Goods), Some(Supply::Services)] {
                    let c = Choices { rule_set: set.into(), entity_type: entity.map(Into::into), supply, method, ..on_gem() };
                    let p = project(c.clone());
                    for (point, ids) in expected {
                        let rows = cover(&d, &p, point).unwrap().rows;
                        assert_eq!(rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ids, "{point} {method:?} {set} {entity:?} {supply:?}");
                        assert!(rows.iter().all(|r| r.level == 1 && !r.verified && r.reference.is_none() && !r.may_differ), "{point}");
                    }
                    assert!(conflicts(&d, &p).unwrap().iter().all(|x| !x.row.starts_with("CON-")), "two paras on one point do not disagree");
                    for (point, _) in expected {
                        let outside = project(Choices { channel: Channel::OutsideGem, ..c.clone() });
                        let before = project(Choices { bid_date: "2026-03-24".into(), ..c.clone() });
                        assert!(!cover(&d, &outside, point).unwrap().confirmed && !cover(&d, &before, point).unwrap().confirmed, "{point}");
                    }
                }
            }
        }
    }
    let t = terms();
    let message = |id: &str| t["rows"].as_array().unwrap().iter().find(|r| r["id"] == id).unwrap()["message"].as_str().unwrap().to_string();
    assert!(message("CON-25").contains("bid end date") && message("CON-26").contains("after the contract is awarded"));
}

#[test]
fn the_six_later_points_hold_no_figure() {
    let t = terms();
    for point in ["acceptance_certificate", "taxes", "integrity_pact", "assignment", "labour_laws", "new_goods"] {
        let rows: Vec<&Value> = t["rows"].as_array().unwrap().iter().filter(|r| is_term(r) && r["point"] == point).collect();
        assert!(!rows.is_empty() && rows.iter().all(|r| r.get("figures").is_none()), "{point}");
    }
}
