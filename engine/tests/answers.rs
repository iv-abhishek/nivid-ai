//! Fewer questions (TASK-015d). Numbers follow the task's test table.
//! Every name and figure is made up. Nothing here comes from a real bid.

use nivid_engine::*;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn load() -> (Data, Templates) {
    let d = Data::load(&data_dir()).unwrap();
    let t = Templates::load(&d, &data_dir()).unwrap();
    (d, t)
}

fn all_modules() -> Vec<String> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(data_dir().join("modules.json")).unwrap()).unwrap();
    v["modules"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_string()).collect()
}

/// The fields of the task, and nothing else.
fn fields(modules: &[&str]) -> Value {
    json!({
        "value_cr": 40, "quantity": 30,
        "items": {"Desktop": 20, "Printer": 10},
        "specifications": {
            "Desktop": {"unit": "Nos.", "rows": [{"label": "Memory", "value": 16, "unit": "GB", "compare": "at_least"}]},
            "Printer": {"unit": "Nos.", "rows": [{"label": "Speed", "value": "Fast enough for the office"}]}
        },
        "places": [
            {"name": "Town A", "quantities": {"Desktop": 12, "Printer": 4}},
            {"name": "Town B", "quantities": {"Desktop": 8, "Printer": 6}}
        ],
        "warranty_months": 36, "om_months": 24, "om_after_warranty": true, "delivery_days": 90, "warranty_support": false, "modules": modules,
        "terms": {"rule_set": "central", "channel": "gem", "method": "bid", "bid_date": "2026-12-23", "bid_validity_days": 60,
                  "supply": "goods", "emd_pct": 2, "pbg_pct": 3, "ra": false, "main_place": "Town A"},
        "document": {"type": "turnkey", "values": {
            "bid_title": "Computer rooms", "need_statement": "The rooms are old.", "end_user_department": "Office X",
            "query_deadline": "02.01.2027", "prebid_date": "05.01.2027, Town A", "bid_end_date": "20.01.2027, 3 pm",
            "training_topic": "Use of the rooms", "training_batches": "2 batches of 20 people", "training_days": 3, "recurring_components": "Internet, every month"
        }}
    })
}

fn everything() -> Value {
    let m = all_modules();
    fields(&m.iter().map(String::as_str).collect::<Vec<_>>())
}

const IT: [&str; 4] = ["installation", "training", "multi_location", "om"];

fn empty_profile() -> Profile {
    serde_json::from_value(json!({"name": "Department A", "rule_set": "central"})).unwrap()
}

/// A profile with an answer for every blank that a department usually answers in the same way.
fn full_profile(t: &Templates) -> Profile {
    let mut p = empty_profile();
    for s in t.slots.iter().filter(|s| s.usual) {
        let v = match (&s.unit, s.choices.keys().next()) {
            // A central buyer cannot leave the policy.
            _ if s.id == "follows_local_policy" => json!("true"),
            (_, Some(k)) => json!(k),
            (Some(_), _) => json!(5),
            _ if s.id == "milestone_percent" => json!([60, 40]),
            _ if s.id == "milestone_name" => json!(["Delivery", "Acceptance"]),
            _ => json!(format!("Usual words on {}", s.id.replace('_', " "))),
        };
        p.usual_answers.insert(s.id.clone(), v);
    }
    p
}

fn make(p: &Value, who: Option<&Profile>) -> Draft {
    let (d, t) = load();
    draft(&d, &t, &serde_json::from_value(p.clone()).unwrap(), who).unwrap()
}

fn asked(x: &Draft) -> BTreeSet<&str> {
    x.missing.iter().map(|m| m.slot.as_str()).collect()
}

fn filled<'a>(x: &'a Draft, slot: &str) -> &'a FilledValue {
    x.filled.iter().find(|f| f.slot == slot).unwrap_or_else(|| panic!("{slot} is not filled"))
}

fn without(mut p: Value, pointer: &str) -> Value {
    let (parent, key) = pointer.rsplit_once('/').unwrap();
    p.pointer_mut(parent).unwrap().as_object_mut().unwrap().remove(key).expect("it was there");
    p
}

// 1
#[test]
fn twenty_fields_and_an_empty_profile_give_a_draft_and_questions_without_repeats() {
    for p in [fields(&IT), everything()] {
        let x = make(&p, Some(&empty_profile()));
        assert!(!x.parts.is_empty() && !x.missing.is_empty());
        for (what, all) in [("question", x.missing.iter().map(|m| &m.question).collect::<Vec<_>>()), ("blank", x.missing.iter().map(|m| &m.slot).collect())] {
            let once: BTreeSet<_> = all.iter().collect();
            assert_eq!(once.len(), all.len(), "a {what} comes twice: {all:?}");
        }
        assert!(x.missing.iter().all(|m| !m.sections.is_empty() && m.question.ends_with(['?', '.'])));
        let order: Vec<Ask> = x.missing.iter().map(|m| m.ask).collect();
        assert!(order.is_sorted(), "{order:?}");
        assert!(order.contains(&Ask::Usual) && order.contains(&Ask::ThisBid));
    }
}

#[test]
fn what_the_fields_already_say_is_not_asked() {
    let x = make(&everything(), Some(&empty_profile()));
    let open = asked(&x);
    for slot in ["issue_date", "key_dates", "location_count", "site_count", "location_list", "location_quantity", "component_list", "compliance_items", "item_specification", "standards", "price_lines", "om_period", "om_start", "implementation_months", "service_years", "emd_validity_days", "payment_days", "pbg_validity_months", "department_name", "purchaser_name"] {
        assert!(!open.contains(slot), "{slot} is asked");
    }
    let text = x.text();
    for want in ["Date of issue: 23.12.2026", "Desktop; Printer", "| Town A | Desktop | 12 |", "| Town B | Printer | 6 |", "Last date for queries: 02.01.2027", "90 days", "24 months"] {
        assert!(text.contains(want), "'{want}' is not in the draft");
    }
}

// 2
#[test]
fn a_filled_profile_leaves_only_questions_of_this_bid() {
    let (_, t) = load();
    for (p, most) in [(everything(), 20), (fields(&IT), 13)] {
        let x = make(&p, Some(&full_profile(&t)));
        assert!(x.missing.iter().all(|m| m.ask == Ask::ThisBid), "{:?}", x.missing.iter().filter(|m| m.ask != Ask::ThisBid).map(|m| &m.slot).collect::<Vec<_>>());
        let open: Vec<&str> = asked(&x).into_iter().collect();
        assert!(open.len() <= most, "{}: {open:?}", open.len());
    }
}

// 3
#[test]
fn an_answer_for_one_bid_does_not_change_the_profile() {
    let (_, t) = load();
    let who = full_profile(&t);
    let before = who.clone();
    let mut p = everything();
    p["document"]["values"]["helpdesk_hours"] = json!("Day and night");
    let x = make(&p, Some(&who));
    assert_eq!(who, before);
    assert_eq!((filled(&x, "helpdesk_hours").value.as_str(), filled(&x, "helpdesk_hours").origin), ("Day and night", Origin::Field));
    assert!(!x.text().contains("Usual words on helpdesk hours"));
    let next = make(&everything(), Some(&who));
    assert_eq!((filled(&next, "helpdesk_hours").value.as_str(), filled(&next, "helpdesk_hours").origin), ("Usual words on helpdesk hours", Origin::Profile));
}

// 4
#[test]
fn a_usual_answer_that_breaks_a_rule_is_found_as_if_typed() {
    let rules = |x: &Draft| x.findings.iter().map(|f| (f.rule.clone(), f.detail.clone())).collect::<BTreeSet<_>>();
    let mut who = empty_profile();
    who.usual_answers.insert("payment_days".into(), json!(75));
    who.usual_answers.insert("milestone_percent".into(), json!([50, 30]));
    let by_profile = make(&everything(), Some(&who));
    let mut typed = everything();
    typed["terms"]["payment_days"] = json!(75);
    typed["terms"]["milestones"] = json!([50, 30]);
    let by_hand = make(&typed, Some(&empty_profile()));
    assert_eq!(rules(&by_profile), rules(&by_hand));
    assert!(rules(&by_profile).len() > rules(&make(&everything(), Some(&empty_profile()))).len());
}

#[test]
fn a_usual_contract_figure_is_used_only_where_the_draft_shows_one() {
    let mut who = empty_profile();
    who.usual_answers.insert("warranty_repair_days".into(), json!(400));
    let on_gem = make(&everything(), Some(&who));
    assert!(on_gem.findings.iter().chain(&[]).all(|f| !f.detail.contains("400")), "GeM's own terms stand there");
    assert!(!on_gem.notes.iter().any(|n| n.contains("own figure")));
    let mut outside = everything();
    outside["terms"]["channel"] = json!("outside_gem");
    assert!(make(&outside, Some(&who)).text().contains("400 days"));
}

// 5
#[test]
fn a_rule_value_comes_only_from_a_row_in_force_on_the_bid_date() {
    let x = make(&everything(), Some(&empty_profile()));
    for (slot, value) in [("emd_validity_days", "45 days"), ("payment_days", "10 days")] {
        let f = filled(&x, slot);
        assert_eq!((f.value.as_str(), f.origin, f.verified), (value, Origin::Rule, false));
        let row = f.detail.as_deref().unwrap();
        let section = x.sections().find(|s| s.body.iter().any(|l| l.contains(value) && !l.starts_with("[Not"))).unwrap();
        assert!(section.body.iter().any(|l| l.starts_with("[Not verified: ") && l.contains(row)), "{slot} {row}: {:?}", section.body);
    }
    let mut early = everything();
    early["terms"]["bid_date"] = json!("2025-06-01");
    let x = make(&early, Some(&empty_profile()));
    for slot in ["emd_validity_days", "payment_days"] {
        assert!(asked(&x).contains(slot), "{slot}");
        assert!(!x.filled.iter().any(|f| f.slot == slot));
    }
}

#[test]
fn an_advisory_row_fills_nothing() {
    // The only row on payment time for this buyer is out of date guidance.
    let mut p = everything();
    p["terms"]["rule_set"] = json!("up");
    p["terms"]["channel"] = json!("outside_gem");
    let who: Profile = serde_json::from_value(json!({"name": "Department A", "rule_set": "up"})).unwrap();
    assert!(asked(&make(&p, Some(&who))).contains("payment_days"));
}

// 6
#[test]
fn a_value_that_no_source_gives_is_asked() {
    let (_, t) = load();
    for who in [empty_profile(), full_profile(&t)] {
        let x = make(&everything(), Some(&who));
        // The OEM ratio is set for each RFP, never by a profile.
        for slot in ["oem_turnover", "objectives", "excluded_items", "function_list", "position_list"].into_iter() {
            assert!(asked(&x).contains(slot), "{slot}");
        }
        for m in &x.missing {
            assert!(!x.filled.iter().any(|f| f.slot == m.slot), "{} is both filled and asked", m.slot);
        }
    }
}

// 7
#[test]
fn every_filled_value_shows_its_origin() {
    let (d, t) = load();
    let x = make(&everything(), Some(&full_profile(&t)));
    for (slot, origin) in [
        ("bid_title", Origin::Field), ("issue_date", Origin::WorkedOut), ("implementation_months", Origin::WorkedOut), ("location_list", Origin::Field), ("department_name", Origin::Profile), ("escalation_levels", Origin::Profile),
        ("emd_validity_days", Origin::Rule), ("bidder_turnover", Origin::Formula), ("pbg_validity_months", Origin::Formula),
    ] {
        assert_eq!(filled(&x, slot).origin, origin, "{slot}");
    }
    let pbg = filled(&x, "pbg_validity_months");
    assert!(pbg.detail.as_deref().unwrap().contains("with rule PBG-") && !pbg.verified);
    // Every value that is printed has an origin.
    let mut p = everything();
    p["specifications"]["Desktop"] = json!({"item": "desktop_computer"});
    let p: Project = serde_json::from_value(p).unwrap();
    let y = draft(&d, &t, &p, Some(&empty_profile())).unwrap();
    assert_eq!(filled(&y, "item_specification").origin, Origin::Library);
    for s in &t.slots {
        let shown = x.sections().any(|sec| sec.body.iter().any(|l| l.starts_with(&format!("{}: ", s.label)) && !l.contains("[Missing")));
        assert!(!shown || x.filled.iter().any(|f| f.label == s.label), "{} has no origin", s.id);
    }
}

// 8
#[test]
fn a_field_that_is_left_out_comes_back_as_a_question() {
    let (d, t) = load();
    let who = empty_profile();
    // The first ones are needed to begin.
    for (pointer, word) in [("/value_cr", "value"), ("/quantity", "quantity"), ("/document/type", "type"), ("/terms/channel", "GeM"), ("/terms/method", "bought"), ("/terms/bid_date", "date")] {
        let r = read_project(&d, &t, &without(everything(), pointer), Some(&who)).unwrap();
        assert!(r.project.is_none(), "{pointer}");
        assert_eq!(r.questions.len(), 1, "{pointer}");
        assert!(r.questions[0].question.contains(word), "{pointer}: {}", r.questions[0].question);
    }
    let bare = read_project(&d, &t, &json!({}), None).unwrap();
    assert_eq!(bare.questions.len(), 7);
    for (pointer, slot) in [
        ("/document/values/bid_title", "bid_title"), ("/document/values/need_statement", "need_statement"), ("/places", "location_list"), ("/delivery_days", "delivery_days"),
        ("/warranty_months", "warranty_period"), ("/om_months", "om_period"), ("/om_after_warranty", "om_start"), ("/terms/emd_pct", "emd_percent"), ("/terms/pbg_pct", "pbg_percent"),
        ("/document/values/training_days", "training_days"), ("/document/values/recurring_components", "recurring_components"), ("/document/values/end_user_department", "end_user_department"),
        ("/specifications", "item_specification"),
    ] {
        let r = read_project(&d, &t, &without(everything(), pointer), Some(&who)).unwrap();
        let x = draft(&d, &t, &r.project.unwrap(), Some(&who)).unwrap();
        let same = |m: &MissingSlot| m.slot == slot || t.slots.iter().any(|s| s.id == slot && s.question == m.question);
        assert!(x.missing.iter().any(same), "{pointer}: {:?}", asked(&x));
    }
    // GeM shows the last date for bids. Outside GeM it is asked.
    let on_gem = without(everything(), "/document/values/bid_end_date");
    assert!(!asked(&make(&on_gem, Some(&who))).contains("bid_end_date"));
    let mut outside = on_gem.clone();
    outside["terms"]["channel"] = json!("outside_gem");
    assert!(asked(&make(&outside, Some(&who))).contains("bid_end_date"));
    let none = read_project(&d, &t, &without(everything(), "/items"), Some(&who)).unwrap().project.unwrap();
    let none = draft(&d, &t, &none, Some(&who)).unwrap_err();
    assert!(none.contains("item"), "a specification without its item is still refused: {none}");
    for pointer in ["/modules", "/terms/ra"] {
        let r = read_project(&d, &t, &without(everything(), pointer), Some(&who)).unwrap();
        draft(&d, &t, &r.project.unwrap(), Some(&who)).unwrap();
    }
}

#[test]
fn the_profile_gives_the_rule_set_and_one_item_gives_the_quantity() {
    let (d, t) = load();
    let mut p = without(without(everything(), "/terms/rule_set"), "/quantity");
    p["items"] = json!({"Desktop": 20});
    p["specifications"].as_object_mut().unwrap().remove("Printer");
    p.as_object_mut().unwrap().remove("places");
    let r = read_project(&d, &t, &p, Some(&empty_profile())).unwrap().project.unwrap();
    assert_eq!((r.quantity, r.terms.unwrap().rule_set.as_str()), (20.0, "central"));
    assert_eq!(read_project(&d, &t, &p, None).unwrap().questions.len(), 1);
}

#[test]
fn a_rule_set_is_known_in_any_letter_case() {
    let (d, t) = load();
    for name in ["UP", "up", " Up "] {
        let mut p = everything();
        p["terms"]["rule_set"] = json!(name);
        let who: Profile = serde_json::from_value(json!({"name": "Department A", "rule_set": name})).unwrap();
        let p = read_project(&d, &t, &p, Some(&who)).unwrap().project.unwrap();
        assert!(!draft(&d, &t, &p, Some(&who)).unwrap().parts.is_empty());
        let a: Intake = serde_json::from_value(json!({"rule_set": name})).unwrap();
        assert_eq!(a.rule_set.as_deref(), Some("up"));
    }
}

#[test]
fn zero_months_of_om_means_none() {
    let mut p = without(everything(), "/om_after_warranty");
    p["om_months"] = json!(0);
    let x = make(&p, Some(&empty_profile()));
    assert!(!x.sections().any(|s| s.id == "om"));
    assert!(!asked(&x).iter().any(|s| s.starts_with("om_")));
    assert!(x.notes.iter().any(|n| n.contains("om") && n.contains("zero")), "{:?}", x.notes);
    assert_eq!(filled(&x, "pbg_validity_months").value, "41 months", "3 months of delivery, 36 of warranty and 2 more");
    let mut both = p.clone();
    both["om_after_warranty"] = json!(true);
    assert_eq!(make(&both, Some(&empty_profile())).text(), x.text());
}

#[test]
fn places_that_do_not_add_up_are_not_printed_as_a_table() {
    let mut p = everything();
    p["places"][0]["quantities"]["Desktop"] = json!(11);
    let x = make(&p, Some(&empty_profile()));
    assert!(asked(&x).contains("location_quantity") && !x.text().contains("| Town A |"));
    assert!(x.notes.iter().any(|n| n.contains("Desktop") && n.contains("19") && n.contains("20")), "{:?}", x.notes);
    p["places"][0]["quantities"] = json!({});
    p["places"][1]["quantities"] = json!({});
    let x = make(&p, Some(&empty_profile()));
    assert!(x.text().contains("Town A; Town B") && asked(&x).contains("location_quantity"));
    let (d, t) = load();
    for bad in [json!([{"name": "Town A", "quantities": {"Lamp": 1}}]), json!([{"name": " "}]), json!([{"name": "Town A"}, {"name": "town a"}]), json!([{"name": "A | B"}]), json!([{"name": "A", "quantities": {"Desktop": -1}}])] {
        p["places"] = bad.clone();
        assert!(draft(&d, &t, &serde_json::from_value(p.clone()).unwrap(), None).is_err(), "{bad}");
    }
}

#[test]
fn places_are_read_from_a_table_file() {
    let got = places_from_csv("\u{feff}Place,Desktop,Printer\r\n\"Town A, North\",12,4\r\nTown \"\"B\"\",8,\r\n\r\n").unwrap();
    assert_eq!(got.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Town A, North", "Town \"\"B\"\""]);
    assert_eq!((got[0].quantities["Printer"], got[1].quantities.get("Printer")), (4.0, None));
    for (bad, why) in [("", "empty"), ("Place,Desktop\nTown A,many\n", "line 2"), ("Place,Desktop\nTown A,1,2\n", "line 2"), ("Place,Desktop,Desktop\nTown A,1,2\n", "twice"), ("Place\n\"Town A\n", "quotation")] {
        let e = places_from_csv(bad).unwrap_err();
        assert!(e.contains(why), "{bad:?}: {e}");
    }
}

#[test]
fn a_usual_answer_must_fit_its_blank() {
    let (d, t) = load();
    for (slot, value, why) in [("Secret Person", json!("x"), "Usual answer"), ("objectives", json!("x"), "objectives"), ("survey_days", json!("soon"), "survey_days"), ("payment_days", json!(-2), "payment_days"), ("milestone_percent", json!("half"), "milestone_percent")] {
        let mut who = empty_profile();
        who.usual_answers.insert(slot.into(), value);
        let e = who.usual_errors(&t).join("\n");
        assert!(e.contains(why) && !e.contains("Secret"), "{slot}: {e}");
        let refused = draft(&d, &t, &serde_json::from_value(everything()).unwrap(), Some(&who)).unwrap_err();
        assert!(refused.contains(why) && !refused.contains("Secret"), "{slot}: {refused}");
    }
    assert!(full_profile(&t).usual_errors(&t).is_empty());
}

#[test]
fn a_usual_answer_with_a_year_is_pointed_out_and_an_unused_one_is_not() {
    let mut who = empty_profile();
    who.usual_answers.insert("turnover_years".into(), json!("2023-24 to 2025-26"));
    who.usual_answers.insert("arbitrator_method".into(), json!("By agreement"));
    let x = make(&everything(), Some(&who));
    assert!(x.notes.iter().any(|n| n.contains("year") && n.contains("usual answer")), "{:?}", x.notes);
    assert!(!x.notes.iter().any(|n| n.contains("not used")), "{:?}", x.notes);
}

#[test]
fn an_answer_is_saved_only_when_asked_and_only_if_it_is_a_usual_one() {
    let (_, t) = load();
    let mut who = empty_profile();
    let mut p = everything();
    p["document"]["values"]["helpdesk_hours"] = json!("9 am to 6 pm");
    p["terms"]["payment_days"] = json!(20);
    let project: Project = serde_json::from_value(p).unwrap();
    assert!(!who.remember(&t, &project, "helpdesk_hours").unwrap(), "it was not there before");
    assert!(!who.remember(&t, &project, "payment_days").unwrap());
    assert_eq!(who.usual_answers.len(), 2);
    assert_eq!(who.usual_answers["payment_days"], json!(20));
    assert!(who.remember(&t, &project, "helpdesk_hours").unwrap(), "it replaces the old one");
    for no in ["need_statement", "escalation_levels", "ghost"] {
        assert!(who.remember(&t, &project, no).is_err(), "{no}");
    }
}

/// The program, in a folder of its own.
fn run(files: &[(&str, String)], args: &[&str]) -> (Output, PathBuf) {
    static RUN: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!("nivid-answers-{}-{}", std::process::id(), RUN.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(&dir).unwrap();
    for (name, text) in files {
        std::fs::write(dir.join(name), text).unwrap();
    }
    let out = Command::new(env!("CARGO_BIN_EXE_nivid-engine")).current_dir(&dir).arg("--data").arg(data_dir()).args(args).output().unwrap();
    (out, dir)
}

#[test]
fn the_program_asks_reads_places_and_saves_an_answer() {
    let text = |o: &Output| String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
    let profile = serde_json::to_string(&empty_profile()).unwrap();
    let mut p = without(everything(), "/places");
    p["document"]["values"]["helpdesk_hours"] = json!("9 am to 6 pm");
    let csv = "Place,Desktop,Printer\nTown C,20,10\n".to_string();
    let (out, dir) = run(&[("p.json", p.to_string()), ("w.json", profile.clone()), ("places.csv", csv)], &["draft", "p.json", "--profile", "w.json", "--places", "places.csv"]);
    let shown = text(&out);
    assert!(out.status.success() && shown.contains("| Town C | Desktop | 20 |"), "{shown}");
    assert!(shown.contains("[from rule EMD-05, not verified yet]") && shown.contains("[from profile]"), "{shown}");
    std::fs::remove_dir_all(dir).unwrap();

    let (out, dir) = run(&[("p.json", without(p.clone(), "/value_cr").to_string()), ("w.json", profile.clone())], &["draft", "p.json", "--profile", "w.json", "--word", "x.docx"]);
    assert!(!out.status.success() && text(&out).contains("estimated value") && !dir.join("x.docx").exists());
    std::fs::remove_dir_all(dir).unwrap();

    let (out, dir) = run(&[("p.json", p.to_string()), ("w.json", profile)], &["profile", "save-answers", "w.json", "--from", "p.json", "--answer", "helpdesk_hours"]);
    assert!(out.status.success(), "{}", text(&out));
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("w.json")).unwrap()).unwrap();
    assert_eq!(saved["usual_answers"], json!({"helpdesk_hours": "9 am to 6 pm"}));
    std::fs::remove_dir_all(dir).unwrap();
}

/// Word and the record see the same project as the draft.
#[test]
fn the_word_file_is_checked_with_the_filled_project() {
    let (d, t) = load();
    let mut who = empty_profile();
    who.usual_answers.insert("payment_days".into(), json!(75));
    let x = draft(&d, &t, &serde_json::from_value(everything()).unwrap(), Some(&who)).unwrap();
    assert_eq!(x.project.terms.as_ref().unwrap().payment_days, Some(75));
    let file = word::from_draft(&d, &t, &x, Some(&who), None).unwrap();
    let r = word::review(&d, &file, &word::Options { kind: Some("turnkey"), project: Some(&x.project), record: None }).unwrap();
    assert!(r.findings.iter().any(|f| f.detail.contains("75 days")));
}

/// The data of the project, with an edit to the table of terms.
fn load_terms(edit: impl Fn(&mut Vec<Value>)) -> (Data, Templates) {
    static RUN: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!("nivid-answers-data-{}-{}", std::process::id(), RUN.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(dir.join("templates")).unwrap();
    for sub in ["", "templates"] {
        for f in std::fs::read_dir(data_dir().join(sub)).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()) {
            std::fs::copy(&f, dir.join(sub).join(f.file_name().unwrap())).unwrap();
        }
    }
    let mut v: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("terms.json")).unwrap()).unwrap();
    edit(v["rows"].as_array_mut().unwrap());
    std::fs::write(dir.join("terms.json"), v.to_string()).unwrap();
    let d = Data::load(&dir).unwrap();
    let t = Templates::load(&d, &dir).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    (d, t)
}

#[test]
fn of_two_binding_rows_the_longer_emd_and_the_earlier_payment_count() {
    let (d, t) = load_terms(|rows| {
        for (id, new, days) in [("EMD-05", "EMD-91", 60), ("EMD-05", "EMD-92", 30), ("PAY-01", "PAY-91", 7), ("PAY-01", "PAY-92", 20)] {
            let mut row = rows.iter().find(|r| r["id"] == id).unwrap().clone();
            row["id"] = json!(new);
            row["days"] = json!(days);
            rows.push(row);
        }
    });
    let x = draft(&d, &t, &serde_json::from_value(everything()).unwrap(), Some(&empty_profile())).unwrap();
    assert_eq!((filled(&x, "emd_validity_days").value.as_str(), filled(&x, "emd_validity_days").detail.as_deref()), ("60 days", Some("EMD-91")));
    assert_eq!((filled(&x, "payment_days").value.as_str(), filled(&x, "payment_days").detail.as_deref()), ("7 days", Some("PAY-91")));
}

#[test]
fn the_pbg_period_names_no_rule_where_none_is_in_force_for_the_buyer() {
    let mut early = everything();
    early["terms"]["bid_date"] = json!("2025-06-01");
    let mut other = everything();
    other["terms"]["rule_set"] = json!("up");
    other["terms"]["channel"] = json!("outside_gem");
    let up: Profile = serde_json::from_value(json!({"name": "Department A", "rule_set": "up"})).unwrap();
    for (p, who) in [(early, empty_profile()), (other, up)] {
        let x = make(&p, Some(&who));
        let f = filled(&x, "pbg_validity_months");
        assert!(f.detail.as_deref().unwrap().contains("not a rule for this buyer") && !f.verified, "{f:?}");
        assert!(x.notes.iter().any(|n| n.starts_with("PBG period: no rule in force")), "{:?}", x.notes);
    }
    assert!(!make(&everything(), Some(&empty_profile())).notes.iter().any(|n| n.starts_with("PBG period")));
}

#[test]
fn a_security_that_is_not_due_shows_whether_its_row_is_verified() {
    let mut p = everything();
    p["value_cr"] = json!(0.02);
    p["terms"].as_object_mut().unwrap().remove("emd_pct");
    let x = make(&p, Some(&empty_profile()));
    let f = filled(&x, "emd_amount");
    assert_eq!((f.origin, f.verified), (Origin::Rule, false), "{f:?}");
}

#[test]
fn an_answer_that_contradicts_another_field_is_pointed_out() {
    let mut p = everything();
    p["document"]["values"]["location_count"] = json!(9);
    p["document"]["values"]["issue_date"] = json!("01/01/2020");
    let x = make(&p, Some(&empty_profile()));
    assert!(x.notes.iter().any(|n| n.contains("9") && n.contains("2.")), "{:?}", x.notes);
    assert!(x.notes.iter().any(|n| n.contains("01/01/2020") && n.contains("23.12.2026")), "{:?}", x.notes);
    p["document"]["values"]["issue_date"] = json!("2020-01-01");
    assert!(make(&p, Some(&empty_profile())).notes.iter().any(|n| n.contains("2020-01-01")));
    p["document"]["values"]["location_count"] = json!(2);
    p["document"]["values"]["issue_date"] = json!("23-12-2026");
    assert!(!make(&p, Some(&empty_profile())).notes.iter().any(|n| n.contains("Correct one of them")));
}

#[test]
fn the_places_are_asked_for_once() {
    let x = make(&without(everything(), "/places"), Some(&empty_profile()));
    let about: Vec<&str> = asked(&x).into_iter().filter(|s| ["location_count", "site_count", "delivery_points", "location_list", "location_quantity"].contains(s)).collect();
    assert_eq!(about, ["location_list"]);
}

#[test]
fn a_file_that_is_no_project_or_no_table_is_refused_in_plain_words() {
    let (d, t) = load();
    for bad in [json!([]), json!("x"), json!(3)] {
        assert!(read_project(&d, &t, &bad, None).unwrap_err().contains("not a project file"));
    }
    let who = empty_profile();
    assert_eq!(read_project(&d, &t, &json!({"terms": null}), Some(&who)).unwrap().questions.len(), 6);
    for (bad, why) in [("Place;Desktop\nTown A;20\n", "commas"), ("Place\tDesktop\nTown A\t20\n", "commas"), ("Place,Desktop\n", "no place"), ("Place,Desktop\nTown A,nan\n", "not a number"), ("Place,Desktop\nTown A,1e999\n", "not a number")] {
        let e = places_from_csv(bad).unwrap_err();
        assert!(e.contains(why), "{bad:?}: {e}");
    }
    assert_eq!(places_from_csv("Place,Desktop\rTown A,1\rTown B,2\r").unwrap().len(), 2);
}

#[test]
fn a_usual_answer_that_is_not_english_is_found_in_the_profile() {
    let d = load().0;
    let mut who = empty_profile();
    who.usual_answers.insert("helpdesk_hours".into(), json!("\u{0938}\u{0941}\u{092c}\u{0939}"));
    let shown = format!("{:?}", who.review(&d));
    assert!(shown.contains("usual answer 1"), "{shown}");
}

/// The later commands see the usual answers that the draft saw.
#[test]
fn a_later_review_does_not_close_a_point_because_the_project_lacks_a_usual_answer() {
    let mut p = everything();
    p["terms"].as_object_mut().unwrap().remove("milestones");
    let mut who = empty_profile();
    who.usual_answers.insert("milestone_percent".into(), json!([50, 30]));
    who.usual_answers.insert("payment_days".into(), json!(75));
    let points = |file: &Path| -> Vec<(String, String, String)> {
        let v: Value = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        let all = v["points"].as_array().unwrap().iter();
        let mut all: Vec<_> = all.map(|x| ["rule", "detail", "status"].map(|k| x[k].as_str().unwrap().to_string())).map(|[a, b, c]| (a, b, c)).collect();
        all.sort();
        all
    };
    let (out, dir) = run(&[("p.json", p.to_string()), ("w.json", serde_json::to_string(&who).unwrap())], &["draft", "p.json", "--profile", "w.json", "--word", "one.docx"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let first = points(&dir.join("one.nivid.json"));
    assert!(first.iter().any(|(_, detail, status)| detail.contains("80%") && status == "pending"), "{first:?}");
    let again = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_nivid-engine")).current_dir(&dir).arg("--data").arg(data_dir()).args(args).output().unwrap();
        assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    // With the project file alone, the record supplies the answers. A second round keeps them.
    again(&["review", "one.docx", "--type", "turnkey", "--project", "p.json", "--out", "two.docx"]);
    again(&["review", "two.docx", "--project", "p.json", "--out", "three.docx"]);
    for name in ["two.nivid.json", "three.nivid.json"] {
        assert_eq!(points(&dir.join(name)), first, "{name}");
    }
    // An answer that the project gives later wins over the one in the record.
    let mut later = p.clone();
    later["terms"]["milestones"] = json!([60, 40]);
    std::fs::write(dir.join("later.json"), later.to_string()).unwrap();
    again(&["review", "one.docx", "--project", "later.json", "--out", "four.docx"]);
    assert!(!points(&dir.join("four.nivid.json")).iter().any(|(_, detail, status)| detail.contains("80%") && status == "pending"));
    // Without a record, the profile supplies them.
    std::fs::write(dir.join("t.txt"), "Payment.").unwrap();
    let typed = {
        let mut p = p.clone();
        p["terms"]["payment_days"] = json!(75);
        p["terms"]["milestones"] = json!([50, 30]);
        p
    };
    std::fs::write(dir.join("typed.json"), typed.to_string()).unwrap();
    assert_eq!(again(&["check-text", "t.txt", "--type", "turnkey", "--project", "p.json", "--profile", "w.json"]), again(&["check-text", "t.txt", "--type", "turnkey", "--project", "typed.json"]));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_ratio_of_the_profile_and_its_rule_set_count_in_a_later_review() {
    let mut who = empty_profile();
    who.ratios.insert("bidder_turnover".into(), 3.0);
    let p = without(everything(), "/terms/rule_set");
    let (out, dir) = run(&[("p.json", p.to_string()), ("full.json", everything().to_string()), ("w.json", serde_json::to_string(&who).unwrap())], &["draft", "p.json", "--profile", "w.json", "--word", "one.docx"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    for (n, args) in [vec!["--project", "p.json", "--profile", "w.json"], vec!["--project", "full.json"]].iter().enumerate() {
        let name = format!("again{n}");
        let out = Command::new(env!("CARGO_BIN_EXE_nivid-engine")).current_dir(&dir).arg("--data").arg(data_dir()).args(["review", "one.docx", "--out", &format!("{name}.docx")]).args(args).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let state = |file: &str| -> Vec<Value> {
            let v: Value = serde_json::from_str(&std::fs::read_to_string(dir.join(file)).unwrap()).unwrap();
            v["points"].as_array().unwrap().iter().filter(|x| x["rule"] == "R001").map(|x| x["status"].clone()).collect()
        };
        let first = state("one.nivid.json");
        assert!(!first.is_empty() && first.iter().all(|s| s == "pending"), "{first:?}");
        assert_eq!(state(&format!("{name}.nivid.json")), first);
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_broken_usual_answer_is_named_as_one_of_the_profile_and_stops_the_saving() {
    let (d, t) = load();
    let mut who = empty_profile();
    who.usual_answers.insert("survey_days".into(), json!("soon"));
    assert!(draft(&d, &t, &serde_json::from_value(everything()).unwrap(), Some(&who)).unwrap_err().starts_with("In the profile: "));
    let mut p = everything();
    p["document"]["values"]["helpdesk_hours"] = json!("9 am to 6 pm");
    let before = serde_json::to_string(&who).unwrap();
    let (out, dir) = run(&[("p.json", p.to_string()), ("w.json", before.clone())], &["profile", "save-answers", "w.json", "--from", "p.json", "--answer", "helpdesk_hours"]);
    assert!(!out.status.success() && String::from_utf8_lossy(&out.stderr).contains("Nothing was saved"));
    assert_eq!(std::fs::read_to_string(dir.join("w.json")).unwrap(), before);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn key_dates_with_an_open_part_are_not_listed_as_filled() {
    let p = without(everything(), "/document/values/query_deadline");
    let x = make(&p, Some(&empty_profile()));
    assert!(asked(&x).contains("query_deadline") && !x.filled.iter().any(|f| f.slot == "key_dates"));
    assert_eq!(filled(&make(&everything(), Some(&empty_profile())), "key_dates").origin, Origin::WorkedOut);
}
