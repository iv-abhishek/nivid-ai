//! Make in India and land border rows (TASK-014). Numbers follow the task's test table.
//! Limits are read from the data. Every name and figure of a purchase is made up.

use nivid_engine::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const TYPES: [&str; 2] = ["goods", "turnkey"];
const CHANNELS: [&str; 2] = ["gem", "outside_gem"];
/// Value in crore of one bid in each tier from T1 to T5.
const VALUES: [f64; 5] = [0.7, 2.0, 4.0, 8.0, 40.0];
const STEP: f64 = 0.0001;

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn data() -> Data {
    Data::load(&dir()).unwrap()
}

/// The data with some rows changed.
fn data_with(edit: impl Fn(&mut Value)) -> Data {
    static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let to = std::env::temp_dir().join(format!("nivid-local-{}-{}", std::process::id(), RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    std::fs::create_dir_all(&to).unwrap();
    for f in std::fs::read_dir(dir()).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()) {
        std::fs::copy(&f, to.join(f.file_name().unwrap())).unwrap();
    }
    let mut v: Value = serde_json::from_str(&std::fs::read_to_string(to.join("terms.json")).unwrap()).unwrap();
    edit(&mut v);
    std::fs::write(to.join("terms.json"), v.to_string()).unwrap();
    let d = Data::load(&to);
    std::fs::remove_dir_all(&to).unwrap();
    d.unwrap()
}

fn rows() -> Vec<Value> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(dir().join("terms.json")).unwrap()).unwrap();
    v["rows"].as_array().unwrap().iter().filter(|r| ours(r["id"].as_str().unwrap())).cloned().collect()
}

fn ours(id: &str) -> bool {
    id.starts_with("MII-") || id.starts_with("LB-")
}

/// A figure of one row.
fn limit(id: &str, field: &str) -> f64 {
    rows().iter().find(|r| r["id"] == id).unwrap_or_else(|| panic!("no row {id}"))[field].as_f64().unwrap_or_else(|| panic!("{id} has no {field}"))
}

fn project(kind: &str, set: &str, channel: &str, value: f64) -> Value {
    json!({"value_cr": value, "quantity": 120, "items": {"Item A": 120, "Item B": 5}, "warranty_months": 24, "delivery_days": 45, "modules": [],
        "terms": {"rule_set": set, "channel": channel, "method": "bid", "bid_date": "2026-12-26", "bid_validity_days": 60,
            "emd_pct": 2, "pbg_pct": 4, "payment_days": 9, "ra": false, "main_place": "Town A", "technology_transfer": false,
            "local_content": {"divisible": false}},
        "document": {"type": kind, "values": {"bid_title": "Supply of Item A"}}})
}

fn central(value: f64) -> Value {
    project("goods", "central", "gem", value)
}

fn small(kind: &str, set: &str, channel: &str) -> Value {
    let mut p = project(kind, set, channel, 0.004);
    p["small_purchase"] = json!(true);
    p["terms"]["method"] = json!(if channel == "gem" { "l1" } else { "direct" });
    p
}

/// The project with more of the local content choices.
fn with(mut p: Value, more: Value) -> Value {
    for (k, v) in more.as_object().unwrap() {
        p["terms"]["local_content"][k] = v.clone();
    }
    p
}

fn read(p: &Value) -> Project {
    serde_json::from_value(p.clone()).unwrap()
}

fn policy(p: &Value) -> LocalPolicy {
    local_policy(&data(), &read(p)).unwrap().expect("the rows cover this date")
}

fn make(p: &Value) -> Draft {
    let d = data();
    draft(&d, &Templates::load(&d, &dir()).unwrap(), &read(p), None).unwrap()
}

fn body(x: &Draft, id: &str) -> String {
    x.sections().find(|s| s.id == id).unwrap_or_else(|| panic!("no section {id}")).body.join("\n")
}

fn has(x: &Draft, id: &str) -> bool {
    x.sections().any(|s| s.id == id)
}

/// The findings of the new rows, by row.
fn found(p: &Value) -> Vec<Finding> {
    check_terms(&data(), &read(p)).unwrap().into_iter().filter(|f| ours(&f.rule)).collect()
}

fn ids(p: &Value) -> Vec<String> {
    found(p).into_iter().map(|f| f.rule).collect()
}

fn in_text(rule: &str, p: Option<&Value>, text: &str) -> Vec<Finding> {
    let p = p.map(read);
    check_document(&data(), p.as_ref(), text).unwrap().into_iter().filter(|f| f.rule == rule).collect()
}

// 1
#[test]
fn a_supplier_is_classed_as_the_rows_say() {
    use SupplierClass::*;
    let p = policy(&central(4.0));
    let (one, two) = (limit("MII-01", "min_pct"), limit("MII-02", "min_pct"));
    let cases = [(one + STEP, Class1), (one, Class1), (one - STEP, Class2), (two + STEP, Class2), (two, Class2), (two - STEP, NonLocal), (0.0, NonLocal), (100.0, Class1)];
    for (pct, want) in cases {
        assert_eq!(p.class_of("Item A", pct), want, "{pct}");
    }
}

// 2
#[test]
fn a_ministry_can_only_raise_the_local_content() {
    use SupplierClass::*;
    let one = limit("MII-01", "min_pct");
    let p = with(central(4.0), json!({"items": {"Item A": {"class_1_pct": one + 10.0}}}));
    assert_eq!(policy(&p).class_of("Item A", one + 5.0), Class2);
    assert_eq!(policy(&p).class_of("Item B", one + 5.0), Class1, "the other item keeps the general limit");
    let text = body(&make(&p), "mii");
    assert!(text.contains("60%") && text.contains("Item A"), "{text}");

    let two = limit("MII-02", "min_pct");
    for lower in [json!({"class_1_pct": one - 1.0}), json!({"class_2_pct": two - 1.0}), json!({"class_2_pct": one}), json!({"class_1_pct": 101})] {
        let p = with(central(4.0), json!({"items": {"Item A": lower}}));
        assert!(check_terms(&data(), &read(&p)).is_err(), "{lower}");
    }
    // An item that is not in the project is a slip of the pen.
    let p = with(central(4.0), json!({"items": {"Item X": {"class_1_pct": one + 10.0}}}));
    assert!(check_terms(&data(), &read(&p)).unwrap_err().contains("Item X"));
}

// 3
#[test]
fn an_accountants_certificate_is_due_only_above_the_limit() {
    for row in ["MII-18", "MII-19", "MII-24"] {
        assert_eq!(limit(row, "above_cr"), limit("MII-19", "above_cr"), "{row}");
    }
    let at = limit("MII-19", "above_cr");
    for (value, due) in [(at - STEP, false), (at, false), (at + STEP, true)] {
        let p = central(value);
        assert_eq!(policy(&p).certificate_in_contract, due, "{value}");
        let x = make(&p);
        // The self-certificate comes with every bid.
        assert!(body(&x, "form_local_content").to_lowercase().contains("we certify"), "{value}");
        for section in ["mii", "form_local_content"] {
            assert_eq!(body(&x, section).contains("accountant"), due, "{value} {section}");
        }
    }
}

// 4
#[test]
fn a_small_purchase_is_exempt_below_the_limit_only() {
    let limit = limit("MII-13", "below_cr");
    let below = policy(&central(limit - STEP));
    assert!(!below.applies);
    assert_eq!(below.exempt_by.as_deref(), Some("MII-13"));
    for value in [limit, limit + STEP] {
        assert!(policy(&central(value)).applies, "{value}");
    }
    // An exempt bid has no such section, and says why.
    let x = make(&central(limit - STEP));
    assert!(!has(&x, "mii") && !has(&x, "form_local_content"));
    assert!(x.notes.iter().any(|n| n.contains("MII-13")), "{:?}", x.notes);
    assert!(has(&make(&central(limit)), "mii"));
}

// 5
#[test]
fn a_research_institute_has_the_higher_limit_only_for_scientific_equipment() {
    let (usual, higher) = (limit("MII-13", "below_cr"), limit("MII-14", "below_cr"));
    assert!(higher > usual);
    let equipment = |v| with(central(v), json!({"cases": ["scientific_equipment"]}));
    assert_eq!(policy(&equipment(higher - STEP)).exempt_by.as_deref(), Some("MII-14"));
    assert!(policy(&equipment(higher)).applies);
    assert!(policy(&central(higher - STEP)).applies, "without scientific equipment");
    // Before the memorandum that raised the limit.
    let mut early = equipment(higher - STEP);
    early["terms"]["bid_date"] = json!("2025-07-07");
    assert!(policy(&early).applies);
    // Spares for a closed system are exempt at any value.
    assert_eq!(policy(&with(central(40.0), json!({"cases": ["closed_system"]}))).exempt_by.as_deref(), Some("MII-15"));
    let wrong = with(central(1.0), json!({"cases": ["no_such_case"]}));
    assert!(check_terms(&data(), &read(&wrong)).unwrap_err().contains("no_such_case"));
}

// 6
#[test]
fn a_non_local_supplier_needs_a_global_tender() {
    let limit = limit("MII-07", "below_cr");
    let all = json!(["class_1", "class_2", "non_local"]);
    assert_eq!(ids(&with(central(limit), json!({"may_bid": all}))), ["MII-05"]);
    assert!(ids(&with(central(limit), json!({"may_bid": all, "global_tender": true}))).is_empty());
    assert!(ids(&central(limit)).is_empty());
    // To shut out Class-II without a notification is not allowed either.
    assert_eq!(ids(&with(central(limit), json!({"may_bid": ["class_1"]}))), ["MII-05"]);

    // A global tender below the limit needs an approval.
    let global = |v, approved: bool| with(central(v), json!({"global_tender": true, "global_tender_approved": approved}));
    assert_eq!(ids(&global(limit - STEP, false)), ["MII-07"]);
    assert!(ids(&global(limit - STEP, true)).is_empty());

    let text = body(&make(&global(4.0, true)), "mii");
    assert!(text.contains("Non-local"), "{text}");
    assert!(!body(&make(&central(4.0)), "mii").contains("Non-local"));
}

// 6, for an item that a ministry has notified
#[test]
fn only_class_one_may_bid_for_a_notified_item() {
    let one = with(central(4.0), json!({"items": {"Item A": {"only_class_1": true}}}));
    let text = body(&make(&one), "mii");
    assert!(text.contains("For Item A, only Class-I local suppliers"), "{text}");
    let both = with(central(4.0), json!({"items": {"Item A": {"only_class_1": true}, "Item B": {"only_class_1": true}}}));
    assert_eq!(policy(&both).may_bid, [SupplierClass::Class1]);
    assert!(!body(&make(&both), "mii").contains("Class-II"), "{}", body(&make(&both), "mii"));
    assert_eq!(ids(&with(both.clone(), json!({"may_bid": ["class_1", "class_2"]}))), ["MII-06"]);
    // A global tender does not open a notified item.
    assert_eq!(policy(&with(both, json!({"global_tender": true, "global_tender_approved": true}))).may_bid, [SupplierClass::Class1]);
}

// 7
#[test]
fn another_margin_needs_a_recorded_approval() {
    let margin = limit("MII-08", "pct");
    assert!(ids(&with(central(4.0), json!({"margin_pct": margin}))).is_empty());
    for other in [margin - 5.0, margin + 5.0] {
        let mut p = with(central(4.0), json!({"margin_pct": other}));
        assert_eq!(ids(&p), ["MII-08"], "{other}");
        assert!(body(&make(&p), "mii").contains(&format!("{other}%")), "the draft shows what the department chose");
        p["terms"]["approvals"] = json!(["local_content"]);
        assert!(ids(&p).is_empty(), "{other}");
    }
    assert!(check_terms(&data(), &read(&with(central(4.0), json!({"margin_pct": 120})))).is_err());
}

/// The rows give what the department had to type before.
#[test]
fn the_draft_does_not_ask_for_what_an_order_sets() {
    for value in VALUES {
        let x = make(&project("turnkey", "central", "gem", value));
        for slot in ["mii_class", "local_content", "mii_margin", "local_penalty", "split_percent", "price_margin", "divisible", "technology_transfer"] {
            assert!(!x.missing.iter().any(|m| m.slot == slot), "{value}: {slot}");
        }
        let text = body(&x, "mii");
        for row in ["MII-01", "MII-02", "MII-08"] {
            assert!(text.contains(row), "{value}: the text names the row that is not verified: {text}");
        }
        for (row, field) in [("MII-01", "min_pct"), ("MII-02", "min_pct"), ("MII-08", "pct"), ("MII-20", "max_pct")] {
            assert!(text.contains(&format!("{}%", limit(row, field))), "{value}: {row}: {text}");
        }
    }
    // Typed limits are refused, so that a file cannot disagree with the rows.
    let mut p = central(4.0);
    p["document"]["values"]["mii_margin"] = json!(20);
    let d = data();
    assert!(draft(&d, &Templates::load(&d, &dir()).unwrap(), &read(&p), None).unwrap_err().contains("mii_margin"));
}

#[test]
fn the_steps_of_the_preference_follow_the_quantity() {
    let share = format!("{}%", limit("MII-10", "lowest_share_pct"));
    for value in VALUES {
        let whole = make(&central(value));
        let split = make(&with(central(value), json!({"divisible": true})));
        assert!(!body(&whole, "mii").contains(&share) || share == format!("{}%", limit("MII-01", "min_pct")));
        assert!(body(&whole, "mii").contains("for the whole contract"));
        assert!(body(&split, "mii").contains(&format!("gets {share} of the quantity")), "{}", body(&split, "mii"));
        assert!(!has(&whole, "split_award"), "{value}");
        assert_eq!(has(&split, "split_award"), split.tier == "T5", "{value}");
        // Not answered yet: it is asked once.
        let mut open = central(value);
        open["terms"]["local_content"] = json!({});
        let open = make(&open);
        assert_eq!(open.missing.iter().filter(|m| m.slot == "divisible").count(), 1, "{value}");
    }
    let t5 = make(&with(central(40.0), json!({"divisible": true})));
    assert!(body(&t5, "split_award").contains(&share) && !t5.not_written.contains(&"split_award".to_string()));
}

// 8
#[test]
fn every_template_has_the_land_border_text_and_form() {
    for set in ["central", "up"] {
        for kind in TYPES {
            for channel in CHANNELS {
                for value in VALUES {
                    let x = make(&project(kind, set, channel, value));
                    assert!(has(&x, "land_border") && has(&x, "form_land_border"), "{set} {kind} {channel} {value}");
                }
                let x = make(&small(kind, set, channel));
                let outside = channel == "outside_gem";
                assert_eq!(x.tier, "T0");
                assert_eq!((has(&x, "short_land_border"), has(&x, "form_land_border")), (outside, outside), "{set} {kind} {channel} T0");
                if outside {
                    let s = x.sections().find(|s| s.id == "short_land_border").unwrap();
                    let form = x.sections().find(|s| s.id == "form_land_border").unwrap();
                    assert!(s.refers_to.contains(&form.number), "the sentence names the certificate");
                }
            }
        }
    }
}

#[test]
fn the_land_border_text_names_agents_and_the_registration() {
    let x = make(&central(4.0));
    let text = body(&x, "land_border");
    for words in ["agent", "beneficial owner", "consortium", "subsidiary", "Competent Authority", "when the bid is accepted"] {
        assert!(text.contains(words), "{words}: {text}");
    }
    assert!(body(&x, "form_land_border").contains("agent"));
}

// 9
#[test]
fn a_document_without_the_land_border_declaration_cannot_be_published() {
    let text = "Notice inviting bids\n\nThe bidder supplies 120 units within 45 days.\n";
    let with_form = format!("{text}\nWe certify that we are not from a country which shares a land border with India.\n");
    for set in ["central", "up"] {
        for channel in CHANNELS {
            let p = project("goods", set, channel, 4.0);
            let f = in_text("LB-07", Some(&p), text);
            assert_eq!(f.len(), 1, "{set} {channel}");
            assert!(f[0].blocks_publish && f[0].severity == "high" && f[0].kind == Kind::Missing);
            assert!(in_text("LB-07", Some(&p), &with_form).is_empty(), "{set} {channel}");
        }
    }
    // The clause alone is not the undertaking.
    let clause = format!("{text}\nA bidder from a country that shares a land border with India may bid only if it is registered.\n");
    assert_eq!(in_text("LB-07", Some(&central(4.0)), &clause).len(), 1);
    // On GeM, GeM takes the certificate for a small purchase. Outside, the buyer does.
    assert!(in_text("LB-07", Some(&small("goods", "central", "gem")), text).is_empty());
    assert_eq!(in_text("LB-07", Some(&small("goods", "central", "outside_gem")), text).len(), 1);
    // Without a buyer, no rule can be said to bind.
    assert!(in_text("LB-07", None, text).is_empty());
    // Before the order.
    let mut early = central(4.0);
    early["terms"]["bid_date"] = json!("2023-02-22");
    assert!(in_text("LB-07", Some(&early), text).is_empty());
    // A draft of our own always has it.
    for x in [make(&central(4.0)), make(&small("goods", "up", "outside_gem"))] {
        assert!(!x.findings.iter().any(|f| f.rule == "LB-07"), "{:?}", x.blocked);
    }
}

#[test]
fn a_draft_whose_form_is_gone_is_blocked() {
    let d = data();
    let p = read(&central(4.0));
    let x = make(&central(4.0));
    // As the text shows it: the lines of a table stay together.
    let form = x.sections().find(|s| s.id == "form_land_border").unwrap().body.join("\n\n");
    let without = x.text().replace(&form, "");
    assert_ne!(without, x.text());
    let f = check_document(&d, Some(&p), &without).unwrap();
    assert!(f.iter().any(|f| f.rule == "LB-07" && f.blocks_publish));
}

// 10
#[test]
fn the_sub_contract_condition_is_for_turnkey_only() {
    for (kind, shown) in [("turnkey", true), ("goods", false)] {
        for channel in CHANNELS {
            let x = make(&project(kind, "central", channel, 4.0));
            for section in ["land_border", "form_land_border"] {
                assert_eq!(body(&x, section).contains("sub-contract"), shown, "{kind} {channel} {section}");
            }
            assert_eq!(body(&x, "land_border").contains("raw material"), shown, "{kind} {channel}: buying parts is not sub-contracting");
        }
    }
}

// 11
#[test]
fn a_possible_transfer_of_technology_adds_the_certificate() {
    for (answer, shown) in [(json!(true), true), (json!(false), false)] {
        let mut p = central(4.0);
        p["terms"]["technology_transfer"] = answer;
        let x = make(&p);
        for section in ["land_border", "form_land_border"] {
            assert_eq!(body(&x, section).to_lowercase().contains("transfer of technology"), shown, "{section}");
        }
        assert!(!x.missing.iter().any(|m| m.slot == "technology_transfer"));
    }
    let mut p = central(4.0);
    p["terms"]["technology_transfer"] = Value::Null;
    let x = make(&p);
    let m = x.missing.iter().find(|m| m.slot == "technology_transfer").expect("the department decides");
    assert!(m.question.contains("transfer of technology"), "{}", m.question);
    assert!(!x.notes.iter().any(|n| n.contains("transfer of technology")), "nothing is suggested for an unknown item");

    // The library knows that a computer belongs to a sector of the order.
    p["items"] = json!({"Item A": 120});
    p["specifications"] = json!({"Item A": {"item": "desktop_computer"}});
    let sector = "Electronics and Microelectronics";
    let suggested = |p: &Value| make(p).notes.iter().any(|n| n.contains("transfer of technology") && n.contains(sector) && n.contains("Item A"));
    assert!(suggested(&p), "{:?}", make(&p).notes);
    p["specifications"] = json!({"Item A": {"item": "chair"}});
    assert!(!suggested(&p));
}

// 12
#[test]
fn a_state_buyer_on_gem_chooses_whether_to_follow_make_in_india() {
    let d = data();
    let wrong = |p: Value| with(p, json!({"margin_pct": 5, "may_bid": ["class_1", "class_2", "non_local"]}));
    let binds = |p: &Value| found(p).iter().any(|f| f.rule.starts_with("MII-") && f.kind == Kind::Rule);
    let up = project("goods", "up", "gem", 4.0);
    assert!(!binds(&wrong(up.clone())), "not chosen yet");
    assert!(!policy(&up).binding);
    assert!(!binds(&wrong(with(up.clone(), json!({"follows": false})))));
    let yes = with(up.clone(), json!({"follows": true}));
    assert!(policy(&yes).binding && binds(&wrong(yes.clone())));
    // The land border rules bind either way.
    assert_eq!(in_text("LB-07", Some(&up), "The bidder supplies 120 units.").len(), 1);

    // Not decided: it is asked once, and GeM's own words on the choice are suggested.
    let x = make(&up);
    assert_eq!(x.missing.iter().filter(|m| m.slot == "follows_local_policy").count(), 1);
    assert!(found(&up).iter().any(|f| f.rule == "MII-25" && f.kind == Kind::Suggestion), "{:?}", ids(&up));
    // No: no section. Yes: the draft says so, as GeM asks.
    assert!(!has(&make(&with(up, json!({"follows": false}))), "mii"));
    assert!(body(&make(&yes), "mii").contains("follows the Make in India"), "{}", body(&make(&yes), "mii"));

    // A central buyer is bound and is not asked, also a company or an autonomous body.
    for entity in ["department", "psu", "autonomous_body", "society", "local_body"] {
        let mut p = wrong(central(4.0));
        p["terms"]["entity_type"] = json!(entity);
        assert!(binds(&p), "{entity}");
        assert!(!make(&p).missing.iter().any(|m| m.slot == "follows_local_policy"));
    }
    assert!(check_terms(&d, &read(&with(central(4.0), json!({"follows": false})))).is_err());
}

// 12, outside GeM
#[test]
fn outside_gem_a_state_buyer_is_only_advised_on_make_in_india() {
    let up = project("goods", "up", "outside_gem", 4.0);
    for p in [up.clone(), with(up.clone(), json!({"follows": true, "margin_pct": 5}))] {
        assert!(!policy(&p).binding);
        assert!(found(&p).iter().all(|f| !f.rule.starts_with("MII-") || f.kind == Kind::Suggestion), "{:?}", ids(&p));
    }
    assert!(found(&up).iter().any(|f| f.kind == Kind::Suggestion && f.rule == "MII-08"), "{:?}", ids(&up));
    assert_eq!(in_text("LB-07", Some(&up), "The bidder supplies 120 units.").len(), 1);
    for entity in ["psu", "society", "local_body"] {
        let mut p = up.clone();
        p["terms"]["entity_type"] = json!(entity);
        assert_eq!(in_text("LB-07", Some(&p), "The bidder supplies 120 units.").len(), 1, "{entity}");
    }
}

// 13
#[test]
fn a_replaced_order_is_named_with_the_one_in_force() {
    let (mii, lb) = ("19.07.2024", "23.02.2023");
    let cases = [
        ("Preference is given as per the Public Procurement (Preference to Make in India) Order 2017 dated 16.09.2020.", Some(mii)),
        ("DPIIT Order No. P-45021/2/2017-PP (BE-II) dated 16th September 2020 applies.", Some(mii)),
        ("PPP-MII Order dated 15/06/2017 and 28-05-2018", Some(mii)),
        ("Make in India order No. P-45021/2/2017-B.E.-II dated June 4, 2020.", Some(mii)),
        ("Bidders comply with Order F.No. 6/18/2019-PPD dated 23.07.2020 on Rule 144(xi).", Some(lb)),
        ("As per Order (Public Procurement No. 1) dated 23rd July, 2020 on countries which share a land border with India", Some(lb)),
        ("Restrictions under Rule 144(xi): Public Procurement Order No. 3 dated 24-07-2020", Some(lb)),
        ("Public Procurement (Preference to Make in India) Order 2017, as revised on 19.07.2024", None),
        ("PPP-MII Order 2017 dated 15.06.2017, as revised on 16.09.2020 and 19.07.2024", None),
        ("Order (Public Procurement No. 4) No. F.7/10/2021-PPD(1) dated 23.02.2023, in place of the order of 23.07.2020 on land border", None),
        ("The work order dated 16.09.2020 was completed.", None),
        ("The agency was set up on 23.07.2020.", None),
    ];
    for (text, want) in cases {
        let f = in_text("R030", None, text);
        assert_eq!(f.len(), usize::from(want.is_some()), "{text}: {f:?}");
        if let Some(date) = want {
            assert!(f[0].detail.contains(date), "{text}: {}", f[0].detail);
            assert_eq!(f[0].severity, "suggestion");
            assert!(f[0].kind == Kind::Suggestion && !f[0].blocks_publish);
        }
    }
    // On a bid of that time, the order was in force.
    let mut early = central(4.0);
    early["terms"]["bid_date"] = json!("2024-07-18");
    assert!(in_text("R030", Some(&early), cases[0].0).is_empty());
    assert_eq!(in_text("R030", Some(&early), cases[4].0).len(), 1);
}

// 14
#[test]
fn a_row_that_is_not_verified_shows_no_source() {
    for r in rows() {
        assert_eq!(r["verified"], false, "{}: only the owner verifies", r["id"]);
        assert!(r["source"]["page"].as_u64().unwrap() > 0 && !r["source"]["para"].as_str().unwrap().is_empty());
    }
    let p = with(central(4.0), json!({"margin_pct": 5, "global_tender": true}));
    let f = found(&p);
    assert_eq!(f.len(), 2);
    let mut all = f;
    all.extend(in_text("LB-07", Some(&p), "The bidder supplies 120 units."));
    for f in &all {
        assert_eq!((f.verified, &f.reference), (Some(false), &None), "{}", f.rule);
        for shown in [&f.message, &f.detail] {
            assert!(!shown.contains("para") && !shown.contains("page") && !shown.contains("P-45021") && !shown.contains("F.7/10"), "{shown}");
        }
    }
    // Once the owner has verified a row, its finding has the citation.
    let d = data_with(|t| t["rows"].as_array_mut().unwrap().iter_mut().filter(|r| r["id"] == "MII-08").for_each(|r| r["verified"] = json!(true)));
    let f = check_terms(&d, &read(&p)).unwrap();
    let cited = f.iter().find(|f| f.rule == "MII-08").unwrap().reference.clone().unwrap();
    assert!(cited.contains("para 6, page 5"), "{cited}");
}

// 15
#[test]
fn the_margin_is_the_same_in_the_auction_rows() {
    let margin = format!("within {}% of a non-MII L1", limit("MII-08", "pct"));
    let v: Value = serde_json::from_str(&std::fs::read_to_string(dir().join("terms.json")).unwrap()).unwrap();
    for id in ["RA-03", "RA-04"] {
        let row = v["rows"].as_array().unwrap().iter().find(|r| r["id"] == id).unwrap();
        assert!(row["notes"].as_array().unwrap().iter().any(|n| n.as_str().unwrap().contains(&margin)), "{id}");
    }
}

// 16
#[test]
fn a_make_in_india_clause_must_name_the_proof() {
    let clause = "Make in India: only Class-I and Class-II local suppliers may bid.";
    let silent = [
        clause.to_string(),
        format!("{clause}\n\nThe bidder gives a certificate from a Chartered Accountant for its turnover."),
        "Purchase preference is given to a Class I local supplier.".into(),
        "The minimum local content is 50%.".into(),
    ];
    for text in &silent {
        let f = in_text("R031", None, text);
        assert_eq!(f.len(), 1, "{text}");
        assert_eq!((f[0].severity.as_str(), f[0].kind, f[0].blocks_publish), ("medium", Kind::Missing, false));
    }
    let named = [
        format!("{clause} The bidder gives a self-certificate of its local content."),
        format!("{clause}\n\nLocal content is shown by self certification."),
        "A bidder / OEM claiming Class-II Local Supplier status shall submit, with the bid, a certificate from a Chartered Accountant (CA) stating the percentage of local content.".into(),
        format!("{clause}\n\nLocal content: certificate of the statutory auditor or cost auditor."),
        format!("{clause}\n\nDeclaration of local content as per Annexure 5."),
        // Not a clause on this policy.
        "Local bodies are exempt.".into(),
        "The supplier has a local office. Goods are made in India or abroad.".into(),
    ];
    for text in &named {
        assert!(in_text("R031", None, text).is_empty(), "{text}");
    }
    // Our own drafts name it.
    for value in VALUES {
        assert!(!make(&central(value)).findings.iter().any(|f| f.rule == "R031"), "{value}");
    }
}

// 17
#[test]
fn the_certificate_from_class_two_bidders_is_a_choice() {
    let words = "certificate from a chartered accountant";
    let plain = make(&central(4.0));
    assert!(!body(&plain, "mii").to_lowercase().contains(words));
    assert!(!plain.findings.iter().any(|f| f.rule == "MII-17"));

    let chosen = with(central(4.0), json!({"class_2_certificate": true}));
    let x = make(&chosen);
    assert!(body(&x, "mii").to_lowercase().contains(words), "{}", body(&x, "mii"));
    let f: Vec<_> = x.findings.iter().filter(|f| f.rule == "MII-17").collect();
    assert_eq!(f.len(), 1);
    assert!(f[0].message.contains("more than") && f[0].detail.contains("No reason is recorded"), "{:?}", f[0]);
    assert!(!f[0].blocks_publish);

    let x = make(&with(chosen, json!({"class_2_reason": "Bidders asked in the last bid."})));
    let f = x.findings.iter().find(|f| f.rule == "MII-17").unwrap();
    assert!(f.detail.contains("Bidders asked in the last bid."));
}

#[test]
fn every_proposed_row_is_there_once() {
    let ids: Vec<String> = rows().iter().map(|r| r["id"].as_str().unwrap().to_string()).collect();
    for (name, n) in [("MII", 25), ("LB", 14)] {
        for i in 1..=n {
            let id = format!("{name}-{i:02}");
            assert_eq!(ids.iter().filter(|x| **x == id).count(), 1, "{id}");
        }
    }
}

/// The five blanks that waited for these rows.
#[test]
fn a_full_document_asks_fewer_questions_than_before() {
    let mut p = project("turnkey", "central", "gem", 40.0);
    p["terms"]["local_content"] = json!({});
    p["terms"]["technology_transfer"] = Value::Null;
    let x = make(&p);
    let ours: Vec<&str> = x.missing.iter().map(|m| m.slot.as_str()).filter(|s| ["mii_class", "local_content", "mii_margin", "split_percent", "price_margin", "divisible", "technology_transfer", "follows_local_policy"].contains(s)).collect();
    assert_eq!(ours.len(), 2, "{ours:?}");
}

#[test]
fn an_answer_of_a_state_buyer_can_be_kept_in_the_profile() {
    let d = data();
    let t = Templates::load(&d, &dir()).unwrap();
    let who = Profile { name: "Office X".into(), rule_set: "up".into(), usual_answers: [("follows_local_policy".to_string(), json!("true"))].into(), ..Profile::default() };
    let x = draft(&d, &t, &read(&project("goods", "up", "gem", 4.0)), Some(&who)).unwrap();
    assert!(!x.missing.iter().any(|m| m.slot == "follows_local_policy"));
    assert_eq!(x.project.terms.unwrap().local_content.unwrap().follows, Some(true));
}

// ---------- from the independent review ----------

const COUNTRY: &str = "We certify that we are not from a country which shares a land border with India.";

#[test]
fn a_declaration_is_found_in_its_usual_forms() {
    let p = central(4.0);
    for text in [
        COUNTRY.to_string(),
        COUNTRY.replace("land border", "land\nborder"),
        COUNTRY.replace("land border", "land  border"),
        COUNTRY.replace("land border", "land-border"),
        "We, M/s ____ Pvt. Ltd., hereby certify that we do not belong to a country with which India shares land borders.".into(),
        "The undersigned certifies that the bidder is not from a country which shares a land border with India.".into(),
        "This is to certify that our firm does not belong to any country sharing land border with India.".into(),
        "It is certified that M/s ____ is not from a country which shares a land border with India.".into(),
        "I have read the clause on procurement from a bidder of a country which shares a land border with India; I certify that this bidder is not from such a country.".into(),
        "Declaration on land border\n\nWe certify that we are not from such a country.".into(),
        "ANNEXURE 7 - CERTIFICATE REGARDING BIDDERS FROM COUNTRIES WHICH SHARE A LAND BORDER WITH INDIA\n\nWe certify that we are not from such a country.".into(),
        "I/We hereby certify that:\n(a) the prices are firm;\n(b) we are not from a country which shares a land border with India;".into(),
        "Certificate under Rule 144(xi) of GFR\n\nTo: the purchaser\n\nWe certify that this bidder is not from such a country.".into(),
        "We are not from a country which shares a land border with India.".into(),
        "We, the partners of the firm named above, having our registered office at the address given below, hereby certify that we are not from a country sharing a land border with India.".into(),
        "We have read the condition on procurement. It covers any country which shares a land border with India. We certify that we are not from such a country.".into(),
        "We, the bidder, certify that we are not from a country which shares a land border with India.".into(),
    ] {
        assert!(in_text("LB-07", Some(&p), &text).is_empty(), "{text}");
    }
    for text in [
        "Bidders sharing a land border must be registered. For questions, we can be reached at the office.",
        "We do not ask for a land border declaration.",
        "The bidder undertakes to supply in 45 days.\nA bidder from a country that shares a land border with India needs a registration.",
        "The bidder gives the land border certificate in Annexure 4.",
        "(i) The bidder shall declare that it is not from a country which shares a land border with India.",
        "A Class I local supplier shall certify that it is not from a country which shares a land border with India.",
        "We require every bidder to certify that it is not from a country which shares a land border with India.",
        "We do not ask bidders to declare the land border position.",
        "3. Land border certificate\n\nForm 1: Bid letter\n\nWe have read the bid document and confirm our offer.",
        "Bidders from a country which shares a land border with India need a registration\nWe confirm that our offer is valid for 60 days.",
    ] {
        assert_eq!(in_text("LB-07", Some(&p), text).len(), 1, "{text}");
    }
}

#[test]
fn the_proof_of_local_content_is_read_in_context() {
    for text in [
        "Only Class-I local suppliers may bid.\n\nThe bidder submits a self-certificate in Form 5.",
        "The purchase is exempt from the Make in India order.",
        "Make in India preference: No",
        "| Make in India preference | No |",
        "Only Class-I local suppliers may bid.\n\nA certificate of the statutory auditor is given with the bid.",
        "Goods are delivered to the MII Hostel.",
        "The bidder certifies in the form at the end of this document its local\ncontent in percent.",
    ] {
        assert!(in_text("R031", None, text).is_empty(), "{text}");
    }
    for text in ["The Make in India policy applies and the bidder gives its GST certificate.", "MII purchase preference applies.", "The Make in India policy applies.\n\nThe bidder gives a self-declaration that it is not blacklisted.", "No certificate of local content is needed."] {
        assert_eq!(in_text("R031", None, text).len(), 1, "{text}");
    }
}

#[test]
fn a_replaced_order_is_found_in_other_ways_of_writing() {
    for text in ["MII order dated 16.09.2020", "Make in India order of 2020-09-16", "Preference is given under the Public Procurement (Preference to Make\nin India) Order dated 16.09.2020."] {
        assert_eq!(in_text("R030", None, text).len(), 1, "{text}");
    }
    for text in ["The Make in India event was held on 16.09.2020.", "MII policy applies to orders. The pre-bid meeting on 16.09.2020 is over."] {
        assert!(in_text("R030", None, text).is_empty(), "{text}");
    }
}

#[test]
fn a_draft_without_the_policy_does_not_ask_for_its_proof() {
    let mut old = central(4.0);
    old["terms"]["bid_date"] = json!("2024-07-18");
    for value in [4.0, 8.0, 40.0] {
        let left_out = with(project("goods", "up", "gem", value), json!({"follows": false}));
        let closed = with(project("goods", "central", "outside_gem", value), json!({"cases": ["closed_system"]}));
        for p in [left_out, closed, old.clone()] {
            let x = make(&p);
            assert!(!has(&x, "mii") && !x.findings.iter().any(|f| f.rule == "R031"), "{value}");
            assert!(!x.text().to_lowercase().contains("local content"), "{value}");
        }
    }
    assert!(body(&make(&central(8.0)), "form_pq_checklist").contains("local content"));
}

#[test]
fn a_small_purchase_that_is_not_exempt_gets_a_note() {
    let of = |value: f64| {
        let mut p = small("goods", "central", "outside_gem");
        p["value_cr"] = json!(value);
        make(&p).notes
    };
    let said = |notes: &[String]| notes.iter().any(|n| n.contains("applies to this purchase"));
    assert!(said(&of(0.09)) && !said(&of(0.04)), "{:?}", of(0.09));
}

#[test]
fn small_points_on_the_classes() {
    let every = with(central(4.0), json!({"items": {"Item A": {"only_class_1": true, "class_1_pct": 60}, "Item B": {"only_class_1": true}}, "class_2_certificate": true}));
    let x = make(&every);
    assert!(body(&x, "mii").contains("higher figure"), "{}", body(&x, "mii"));
    assert!(x.notes.iter().any(|n| n.contains("Only Class-I")), "{:?}", x.notes);
    assert_eq!(policy(&with(central(4.0), json!({"may_bid": ["class_1", "class_1"]}))).may_bid, [SupplierClass::Class1]);
    // An exempt purchase leaves nothing to decide.
    let mut p = project("goods", "up", "gem", 0.04);
    p["modules"] = json!([]);
    assert!(!ids(&p).contains(&"MII-25".to_string()), "{:?}", ids(&p));
}

#[test]
fn a_central_profile_cannot_leave_out_the_policy() {
    let of = |set: &str| -> Profile { serde_json::from_value(json!({"name": "Department A", "rule_set": set, "usual_answers": {"follows_local_policy": "false"}})).unwrap() };
    assert!(of("central").errors(&data(), &dir()).iter().any(|e| e.contains("central buyer")));
    assert!(of("up").errors(&data(), &dir()).is_empty());
}
