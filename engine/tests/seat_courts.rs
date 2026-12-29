//! TASK-L1 part 2: the seat of arbitration and the courts. The numbers are those of the task's test table.
use nivid_engine::*;
use serde_json::{Value, json};
use std::path::PathBuf;

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn data() -> Data {
    Data::load(&dir()).unwrap()
}

/// `location` goes into the terms, `values` into the answers for the document.
fn project(set: &str, channel: &str, location: Value, values: Value) -> Value {
    let mut p = json!({"value_cr": 40.0, "quantity": 120, "items": {"Item A": 120}, "warranty_months": 24, "delivery_days": 45, "modules": [],
        "terms": {"rule_set": set, "channel": channel, "method": "bid", "bid_date": "2026-12-23", "bid_validity_days": 60,
                  "emd_pct": 2, "pbg_pct": 4, "payment_days": 9, "ra": false},
        "document": {"type": "goods", "values": {"bid_title": "Supply of Item A", "arbitration": "yes"}}});
    if !location.is_null() {
        p["terms"]["location"] = location;
    }
    for (k, v) in values.as_object().into_iter().flatten() {
        p["document"]["values"][k] = v.clone();
    }
    p
}

fn make(p: &Value) -> Draft {
    let d = data();
    let t = Templates::load(&d, &dir()).unwrap();
    draft(&d, &t, &serde_json::from_value(p.clone()).unwrap(), None).unwrap()
}

fn body(x: &Draft, id: &str) -> String {
    x.sections().find(|s| s.id == id).unwrap_or_else(|| panic!("no section {id}")).body.join("\n")
}

fn seat_and_courts(x: &Draft) -> (String, String) {
    (body(x, "disputes"), body(x, "jurisdiction"))
}

fn asked(x: &Draft) -> Vec<&str> {
    let ours = ["issuing_level", "state", "district", "head_office_city", "seat", "court_place"];
    x.missing.iter().map(|m| m.slot.as_str()).filter(|s| ours.contains(s)).collect()
}

fn legal(x: &Draft) -> Vec<&str> {
    x.findings.iter().filter(|f| f.kind == Kind::Legal).map(|f| f.rule.as_str()).collect()
}

fn to_confirm(x: &Draft, city: &str) -> bool {
    x.notes.iter().any(|n| n.contains(city) && n.contains("Confirm"))
}

fn both(x: &Draft, city: &str) {
    let (disputes, courts) = seat_and_courts(x);
    assert!(disputes.contains(&format!("The seat is {city},")), "{disputes}");
    assert!(courts.contains(&format!("Only the courts at {city} have jurisdiction.")), "{courts}");
    assert!(asked(x).is_empty(), "{:?}", asked(x));
    assert!(!legal(x).contains(&"LEG-15"));
}

#[test]
fn t17_a_district_buyer_gets_its_district_headquarters() {
    let x = make(&project("up", "outside_gem", json!({"issuing_level": "district", "district": "Town D"}), Value::Null));
    both(&x, "Town D");
    assert!(!to_confirm(&x, "Town D"));
    let f = x.filled.iter().find(|f| f.slot == "seat").unwrap();
    assert!(f.origin == Origin::WorkedOut && f.detail.as_ref().is_some_and(|d| d.contains("district headquarters")), "{f:?}");
}

#[test]
fn t18_t19_a_buyer_based_in_the_capital_gets_the_capital() {
    let d = data();
    for s in &d.legal_defaults.states {
        for capital in &s.capitals {
            let x = json!({"issuing_level": "state", "state": s.name, "head_office_city": format!(" {} ", capital.to_uppercase())});
            let c: Choices = serde_json::from_value(json!({"rule_set": "central", "channel": "outside_gem", "method": "bid", "bid_date": "2026-12-23", "location": x})).unwrap();
            let city = legal_city(&d, &c);
            assert_eq!((city.city.as_deref(), city.confirm), (Some(capital.as_str()), false), "{}", s.name);
        }
    }
    let x = make(&project("central", "outside_gem", json!({"issuing_level": "central", "head_office_city": "Delhi"}), Value::Null));
    both(&x, "New Delhi");
    assert!(!to_confirm(&x, "New Delhi"));
}

#[test]
fn t20_a_body_based_elsewhere_gets_its_head_office_as_a_suggestion() {
    for location in [json!({"issuing_level": "state", "state": data().legal_defaults.states[0].name, "head_office_city": "Town H"}), json!({"issuing_level": "central", "head_office_city": "Town H"})] {
        let x = make(&project("central", "outside_gem", location, Value::Null));
        both(&x, "Town H");
        assert!(to_confirm(&x, "Town H"), "{:?}", x.notes);
        let said: Vec<_> = x.notes.iter().filter(|n| n.contains("Town H")).collect();
        assert!(said.len() == 1 && said[0].contains("Seat of arbitration") && said[0].contains("Place of the courts"), "said once: {said:?}");
    }
}

#[test]
fn t21_a_seat_and_courts_in_different_cities_are_pointed_out() {
    let base = json!({"issuing_level": "district", "district": "Lucknow"});
    // The officer can change each of them.
    let x = make(&project("central", "outside_gem", base.clone(), json!({"court_place": "Kanpur"})));
    let (disputes, courts) = seat_and_courts(&x);
    assert!(disputes.contains("The seat is Lucknow,") && courts.contains("courts at Kanpur have"));
    assert!(legal(&x).contains(&"LEG-15"), "{:?}", legal(&x));
    let x = make(&project("central", "outside_gem", base.clone(), json!({"seat": "Kanpur"})));
    assert!(legal(&x).contains(&"LEG-15"));
    let x = make(&project("central", "outside_gem", base, json!({"seat": "Kanpur", "court_place": "Kanpur"})));
    both(&x, "Kanpur");
    assert_eq!(x.filled.iter().find(|f| f.slot == "seat").unwrap().origin, Origin::Field);
}

#[test]
fn t22_without_arbitration_only_the_courts_are_filled_in() {
    let x = make(&project("central", "outside_gem", json!({"issuing_level": "district", "district": "Town D"}), json!({"arbitration": "no"})));
    let (disputes, courts) = seat_and_courts(&x);
    assert!(courts.contains("courts at Town D") && !disputes.contains("Town D") && !disputes.to_lowercase().contains("seat"));
    assert!(!x.filled.iter().any(|f| f.slot == "seat"));
}

#[test]
fn t23_what_is_missing_is_asked_for_and_no_city_is_guessed() {
    let state = data().legal_defaults.states[0].clone();
    for (location, want) in [
        (Value::Null, vec!["issuing_level"]),
        (json!({"head_office_city": "Town H"}), vec!["issuing_level"]),
        (json!({"issuing_level": "district", "head_office_city": "Town H"}), vec!["district"]),
        (json!({"issuing_level": "district", "district": "  "}), vec!["district"]),
        (json!({"issuing_level": "state"}), vec!["state", "head_office_city"]),
        (json!({"issuing_level": "state", "state": state.name}), vec!["head_office_city"]),
        (json!({"issuing_level": "state", "head_office_city": "Town H"}), vec!["state"]),
        (json!({"issuing_level": "central"}), vec!["head_office_city"]),
    ] {
        let mut p = project("up", "outside_gem", location.clone(), Value::Null);
        // These are no answer to the question on the courts.
        p["terms"]["main_place"] = json!("Town M");
        let x = make(&p);
        assert_eq!(asked(&x), want, "{location}");
        let (disputes, courts) = seat_and_courts(&x);
        assert!(disputes.contains("[Missing: ") && courts.contains("[Missing: "), "{disputes} {courts}");
        for city in ["Town H", "Town M", state.capitals[0].as_str()] {
            assert!(!disputes.contains(city) && !courts.contains(city), "{location}: {city}");
        }
        assert!(x.missing.iter().filter(|m| want.contains(&m.slot.as_str())).all(|m| m.from_project && m.sections.len() == 2 && m.question.ends_with('?')));
    }
}

#[test]
fn t24_on_gem_the_courts_are_at_the_main_place_of_business() {
    let location = json!({"issuing_level": "central", "head_office_city": "New Delhi"});
    let mut p = project("central", "gem", location, Value::Null);
    p["document"]["own_clauses"] = json!(["disputes"]);
    let x = make(&p);
    assert!(asked(&x).contains(&"court_place") && !asked(&x).contains(&"issuing_level"));
    let (disputes, courts) = seat_and_courts(&x);
    assert!(courts.contains("[Missing: ") && disputes.contains("[Missing: ") && !courts.contains("New Delhi") && !disputes.contains("New Delhi"));
    p["terms"]["main_place"] = json!("Town M");
    let x = make(&p);
    let (disputes, courts) = seat_and_courts(&x);
    assert!(courts.contains("Town M") && disputes.contains("The seat is Town M,"), "{disputes}\n{courts}");
    let note = x.notes.iter().find(|n| n.contains("Confirm")).unwrap();
    assert!(note.starts_with("Seat of arbitration: Town M"), "only the seat is a suggestion: {note}");
    // On GeM, no other place of the courts can be entered.
    p["document"]["values"]["court_place"] = json!("Town X");
    let d = data();
    let t = Templates::load(&d, &dir()).unwrap();
    assert!(draft(&d, &t, &serde_json::from_value(p).unwrap(), None).is_err());
}

// ---------- the profile ----------

fn profile(edit: Value) -> Profile {
    let mut p = json!({"name": "Department A", "rule_set": "central"});
    edit.as_object().unwrap().iter().for_each(|(k, v)| p[k] = v.clone());
    serde_json::from_value(p).unwrap()
}

fn apply(who: &Profile, p: &Value) -> Applied {
    who.apply(&data(), &serde_json::from_value(p.clone()).unwrap()).unwrap()
}

#[test]
fn the_profile_gives_the_places_of_the_department() {
    let who = profile(json!({"issuing_level": "district", "district": "Town D", "principal_place": "Town M"}));
    let c = apply(&who, &project("central", "outside_gem", Value::Null, Value::Null)).project.terms.unwrap();
    assert_eq!((c.location.district.as_deref(), c.main_place.as_deref()), (Some("Town D"), Some("Town M")));
    // Two answers are not mixed: the project is about another office.
    let own = apply(&who, &project("central", "outside_gem", json!({"issuing_level": "central"}), Value::Null));
    let c = own.project.terms.unwrap();
    assert!(c.location.district.is_none());
    assert!(own.notes.iter().any(|n| n.contains("The project's own")), "{:?}", own.notes);
    let mut p = project("central", "gem", Value::Null, Value::Null);
    p["terms"]["main_place"] = json!("Town P");
    let own = apply(&who, &p);
    assert_eq!(own.project.terms.unwrap().main_place.as_deref(), Some("Town P"));
    assert!(own.notes.iter().any(|n| n.contains("The project's own")));
}

#[test]
fn the_profile_lists_only_the_places_that_its_level_needs() {
    let missing = |edit: Value| profile(edit).review(&data()).missing.join("; ").to_lowercase();
    let m = missing(json!({}));
    assert!(m.contains("level of the office") && m.contains("main place of business") && !m.contains("head office") && !m.contains("district"), "{m}");
    let m = missing(json!({"issuing_level": "state", "principal_place": "Town M"}));
    assert!(m.contains("state") && m.contains("head office") && !m.contains("main place") && !m.contains("level of the office"), "{m}");
    assert!(missing(json!({"issuing_level": "district"})).contains("district"));
}

#[test]
fn a_wrong_place_is_refused_and_not_quoted() {
    let d = data();
    for edit in [json!({"state": "Atlantis"}), json!({"district": "Atlantis | B"}), json!({"principal_place": "[Atlantis]"})] {
        let e = profile(edit.clone()).apply(&d, &Project::default()).err().unwrap_or_else(|| panic!("{edit}"));
        assert!(!e.contains("Atlantis"), "{e}");
    }
    let p: Project = serde_json::from_value(project("central", "outside_gem", json!({"state": "Atlantis"}), Value::Null)).unwrap();
    assert!(check_terms(&d, &p).is_err());
    assert!(serde_json::from_value::<Project>(project("central", "outside_gem", json!({"issuing_level": "village"}), Value::Null)).is_err());
}

#[test]
fn the_usual_courts_of_the_department_count_on_both_routes() {
    let (d, usual) = (data(), json!({"usual_answers": {"court_place": "Kanpur", "seat": "Kanpur"}, "issuing_level": "district", "district": "Lucknow"}));
    let t = Templates::load(&d, &dir()).unwrap();
    let make = |who: &Profile, p: &Value| draft(&d, &t, &apply(who, p).project, Some(who)).unwrap();
    both(&make(&profile(usual), &project("central", "outside_gem", Value::Null, Value::Null)), "Kanpur");
    // It can be the main place of business of a bid on GeM, so a draft says where it is from.
    let who = profile(json!({"usual_answers": {"court_place": "Kanpur"}, "issuing_level": "district", "district": "Lucknow"}));
    let x = make(&who, &project("central", "outside_gem", Value::Null, Value::Null));
    assert!(to_confirm(&x, "Kanpur") && legal(&x).contains(&"LEG-15"), "{:?}", x.notes);
    // The office is not asked for, because its answer would change nothing.
    let who = profile(json!({"usual_answers": {"court_place": "Kanpur", "seat": "Kanpur"}}));
    both(&make(&who, &project("central", "outside_gem", Value::Null, Value::Null)), "Kanpur");
    let x = make(&who, &project("central", "gem", Value::Null, Value::Null));
    assert!(body(&x, "jurisdiction").contains("Kanpur"));
}

#[test]
fn only_the_real_answer_on_the_courts_is_saved() {
    let d = data();
    let t = Templates::load(&d, &dir()).unwrap();
    let mut p = project("central", "outside_gem", Value::Null, json!({"court_place": "Kanpur"}));
    p["terms"]["main_place"] = json!("Town M");
    let save = |p: &Value| {
        let mut who = profile(json!({}));
        who.remember(&t, &serde_json::from_value(p.clone()).unwrap(), "court_place").map(|_| who.usual_answers["court_place"].clone())
    };
    // On GeM, it would be taken for the main place of business.
    assert!(save(&p).unwrap_err().contains("main place of business"));
    p["terms"]["main_place"] = json!("Kanpur");
    assert_eq!(save(&p).unwrap(), "Kanpur");
    p["terms"]["channel"] = json!("gem");
    p["terms"]["main_place"] = json!("Town M");
    assert_eq!(save(&p).unwrap(), "Town M");
}

#[test]
fn a_state_buyer_in_the_capital_gets_it_in_both_clauses() {
    let s = &data().legal_defaults.states[0].clone();
    let x = make(&project("central", "outside_gem", json!({"issuing_level": "state", "state": s.name, "head_office_city": s.capitals[0]}), Value::Null));
    both(&x, &s.capitals[0]);
    assert!(!to_confirm(&x, &s.capitals[0]));
}

#[test]
fn an_entered_city_is_checked_and_compared_without_capitals() {
    let d = data();
    let t = Templates::load(&d, &dir()).unwrap();
    for bad in [json!({"seat": "[Missing: x]"}), json!({"court_place": "A | B"}), json!({"court_place": 5}), json!({"seat": "12345"})] {
        let p = project("central", "outside_gem", json!({"issuing_level": "district", "district": "Town D"}), bad);
        assert!(draft(&d, &t, &serde_json::from_value(p).unwrap(), None).is_err());
    }
    let x = make(&project("central", "outside_gem", json!({"issuing_level": "district", "district": "lucknow"}), json!({"court_place": "kanpur"})));
    assert!(legal(&x).contains(&"LEG-15"), "{:?}", legal(&x));
}

#[test]
fn other_names_of_a_state_and_blank_answers_are_understood() {
    let d = data();
    for (name, capital) in [("Orissa", "Bhubaneswar"), ("nct of delhi", "New Delhi"), ("Jammu & Kashmir", "Jammu")] {
        let p: Project = serde_json::from_value(project("central", "outside_gem", json!({"issuing_level": "state", "state": name, "head_office_city": capital}), Value::Null)).unwrap();
        check_terms(&d, &p).unwrap();
        let c = legal_city(&d, p.terms.as_ref().unwrap());
        assert!(c.city.as_deref() == Some(capital) && !c.confirm, "{name}: {c:?}");
    }
    // Blank answers are no answers, so those of the profile are used.
    let who = profile(json!({"issuing_level": "district", "district": "Town D"}));
    let c = apply(&who, &project("central", "outside_gem", json!({"district": " "}), Value::Null)).project.terms.unwrap();
    assert_eq!(c.location.district.as_deref(), Some("Town D"));
    let same = apply(&who, &project("central", "outside_gem", json!({"issuing_level": "district", "district": " town d"}), Value::Null));
    assert!(!same.notes.iter().any(|n| n.contains("The project's own")), "{:?}", same.notes);
}

// ---------- the comments on a text ----------

fn found(p: &Value, text: &str) -> Vec<String> {
    let d = data();
    let p: Project = serde_json::from_value(p.clone()).unwrap();
    let on = LegalContext { project: Some(&p), kind: None, whole: false, findings: &[] };
    check_legal(&d, text, &on).unwrap().into_iter().map(|f| f.rule).filter(|r| r == "LEG-15" || r == "LEG-18").collect()
}

#[test]
fn cities_are_compared_by_name_and_not_by_spelling() {
    let p = project("central", "outside_gem", Value::Null, Value::Null);
    let seat = "The seat and venue of arbitration shall be ";
    let courts = "Courts at Kanpur shall have exclusive jurisdiction.";
    for t in [
        format!("{seat}Lucknow, and the language shall be English.\n{courts}"),
        format!("Seat of arbitration | Lucknow\n{courts}"),
        format!("Arbitration shall be held at LUCKNOW.\n{courts}"),
        "Arbitration follows the Act. The seat is Lucknow.\nThe courts of Kanpur shall have jurisdiction.".to_string(),
        "| Seat of arbitration | Lucknow |\n| Place of the courts | Kanpur |".to_string(),
        format!("{seat}Lucknow.\nAll disputes are subject to Kanpur jurisdiction only."),
        format!("{seat}Lucknow.\nJurisdiction shall be of Kanpur courts only."),
        format!("{seat}Lucknow.\nThe District Court, Kanpur shall have jurisdiction."),
        format!("{seat}Lucknow.\nThe High Court of Judicature at Allahabad shall have jurisdiction."),
        format!("{seat}Lucknow.\nThe courts at Kanpur (U.P.) alone shall have jurisdiction."),
        format!("{seat}Lucknow.\nOnly Kanpur courts shall have jurisdiction."),
        format!("Lucknow shall be the seat of arbitration.\n{courts}"),
        format!("The arbitration shall have its seat at Lucknow.\n{courts}"),
        format!("The seat of the arbitral tribunal shall be Lucknow.\n{courts}"),
        format!("The place of arbitration shall be the city of Lucknow.\n{courts}"),
        format!("Seat of arbitration – Lucknow\n{courts}"),
        format!("The seat of arbitration shall be “Lucknow”.\n{courts}"),
        format!("Arbitration venue: Lucknow\n{courts}"),
        format!("{seat}Lucknow.\n| Jurisdiction | Kanpur |"),
        format!("{seat}Lucknow.\nJurisdiction: Kanpur"),
        format!("{seat}Lucknow.\n| Jurisdiction of Courts | Kanpur |"),
        format!("{seat}Lucknow.\nLegal jurisdiction shall be Kanpur."),
        format!("{seat}Lucknow.\nAny suit about this contract shall be filed only in the competent court at Kanpur."),
        format!("{seat}Lucknow.\nThis contract is subject to the exclusive jurisdiction of the courts at Kanpur."),
        format!("The venue for arbitration shall be Lucknow.\n{courts}"),
        format!("The place for arbitration shall be at Lucknow.\n{courts}"),
        format!("The arbitral proceedings shall be held at Lucknow.\n{courts}"),
        format!("The arbitration shall be conducted in English at Lucknow.\n{courts}"),
        format!("The arbitration shall be held in the office of the Director at Lucknow.\n{courts}"),
        format!("{seat}Gomti Nagar, Lucknow, Uttar Pradesh.\n{courts}"),
        format!("The arbitration proceedings shall be conducted in English. {seat}Lucknow.\n{courts}"),
    ] {
        assert_eq!(found(&p, &t), ["LEG-15"], "{t}");
    }
    for t in [
        format!("{seat}Kanpur.\n{courts}"),
        format!("{seat}KANPUR.\n{courts}"),
        format!("{seat}New Delhi.\nCourts at Delhi shall have jurisdiction."),
        format!("{seat}Lucknow.\nCourts at Lucknow Bench shall have jurisdiction."),
        format!("{seat}Lucknow.\nThe courts in India have jurisdiction."),
        format!("{seat}Lucknow.\nThe courts of competent jurisdiction decide."),
        format!("{seat}Lucknow.\nThe Courts of Law decide."),
        "Seat Height | 450 mm\nCourts at Kanpur shall have jurisdiction.".to_string(),
        courts.to_string(),
        format!("The arbitration proceedings shall be conducted in English.\n{courts}"),
        format!("The arbitration shall be held in Hindi or English.\n{courts}"),
        format!("Seat of arbitration: As per GCC\n{courts}"),
        format!("Seat of arbitration: Not Applicable\n{courts}"),
        format!("Seat of arbitration: NA\n{courts}"),
        format!("Seat of arbitration: NIL\n{courts}"),
        format!("Seat of arbitration: Same as above\n{courts}"),
        format!("Seat of arbitration: Refer Clause 12\n{courts}"),
        format!("| Seat of arbitration | To be decided |\n{courts}"),
        format!("{seat}Mutually agreed.\n{courts}"),
        format!("{seat}Lucknow.\nThe courts at Kanpur or Lucknow shall have exclusive jurisdiction."),
        format!("{seat}Lucknow.\nThe courts at Gomti Nagar, Lucknow shall have jurisdiction."),
        format!("{seat}Kanpur or Lucknow.\nThe courts at Lucknow shall have jurisdiction."),
        format!("{seat}Gomti Nagar, Lucknow.\nThe District Court, Gomti Nagar, Lucknow shall have jurisdiction."),
        format!("{seat}Lucknow.\nThe Labour Court has jurisdiction over wages."),
        format!("{seat}Lucknow.\nThe Principal Civil Court of original jurisdiction decides."),
        format!("{seat}Lucknow.\nThe Fast Track Court has jurisdiction."),
        format!("{seat}Lucknow.\nThe Family Courts have jurisdiction."),
        format!("{seat}Lucknow.\nA Metropolitan Court has jurisdiction."),
        format!("{seat}Lucknow.\nSaid Courts have jurisdiction."),
        format!("{seat}Lucknow.\nNotwithstanding Court orders, jurisdiction is unchanged."),
        format!("{seat}Lucknow.\nCourts, Tribunals and Forums at Lucknow have jurisdiction."),
        format!("{seat}Lucknow.\nThe Bidder must not be debarred by any Court in Mumbai or any other jurisdiction."),
        format!("{seat}Lucknow.\nThe supplier delivers to the High Court, Allahabad, within the jurisdiction of the Registrar."),
        format!("{seat}Lucknow.\nJurisdiction: Disputes are settled as below."),
        format!("The arbitrator is named later. The members take its seat at Table No. 4 and the seat is Fixed to the floor.\n{courts}"),
        format!("{seat}The City of Kanpur.\n{courts}"),
        format!("{seat}The Office of the Director, Kanpur.\n{courts}"),
        format!("{seat}District Kanpur.\n{courts}"),
        format!("The seat is Ergonomic, height adjustable.\n{courts}"),
        format!("{seat}Delhi NCR.\nThe courts at New Delhi shall have jurisdiction."),
        format!("{seat}Bengaluru.\nThe courts at Bangalore Urban shall have jurisdiction."),
        format!("{seat}Lucknow.\nThe bidder is not insolvent by a Court of Law or the High Court of Delhi."),
        format!("{seat}Lucknow.\nThe Courts of Small Causes, the Court of Session and the court of First Instance have jurisdiction."),
        format!("{seat}Lucknow."),
    ] {
        assert!(found(&p, &t).is_empty(), "{t}");
    }
}

#[test]
fn on_gem_other_courts_than_those_of_the_main_place_are_pointed_out() {
    let mut p = project("up", "gem", Value::Null, Value::Null);
    let t = "Courts at Kanpur shall have jurisdiction.";
    assert!(found(&p, t).is_empty(), "the main place is not known");
    p["terms"]["main_place"] = json!("Lucknow");
    assert_eq!(found(&p, t), ["LEG-18"]);
    assert_eq!(found(&p, "Kanpur courts have jurisdiction."), ["LEG-18"]);
    assert_eq!(found(&p, "| Jurisdiction | Kanpur |"), ["LEG-18"]);
    for t in [
        "The bidder has a case in the High Court of Delhi.",
        "This follows an order of the High Court of Bombay.",
        "Supply to the District Court at Kanpur.",
        "Furniture for Court at Agra: 20 chairs",
        "The Court of Session, the Court of Wards and Courts of Civil Jurisdiction are meant.",
        "The Court of Arbitration and the Court of Directors have jurisdiction.",
        "No Court shall have jurisdiction over this.",
        "The District Courts have jurisdiction.",
        "Courts at Kanpur or Lucknow have jurisdiction.",
        "The Labour Court has jurisdiction.",
        "The bidder shall have no case in the High Court of Bombay, or any court of competent jurisdiction.",
        "The Bidder is not debarred by the High Court of Delhi or any authority with jurisdiction.",
    ] {
        assert!(found(&p, t).is_empty(), "{t}");
    }
    p["terms"]["main_place"] = json!("kanpur");
    assert!(found(&p, t).is_empty());
    p["terms"]["main_place"] = json!("Lucknow");
    p["terms"]["channel"] = json!("outside_gem");
    assert!(found(&p, t).is_empty());
}

/// Sentences that were written after the patterns, to try them.
#[test]
fn other_sentences_on_the_seat_and_the_courts() {
    let p = project("central", "outside_gem", Value::Null, Value::Null);
    let two_cities = [
        "Seat/Venue of arbitration: Lucknow\nThe courts at Kanpur shall have exclusive jurisdiction.",
        "The seat and the venue of the arbitration proceedings will be at Lucknow, India.\nThe courts at Kanpur shall have exclusive jurisdiction.",
        "The venue of arbitration will be Lucknow only.\nThe courts at Kanpur shall have exclusive jurisdiction.",
        "| 14 | Venue of Arbitration | Lucknow |\nThe courts at Kanpur shall have exclusive jurisdiction.",
        "Place of Arbitration - Lucknow (U.P.)\nThe courts at Kanpur shall have exclusive jurisdiction.",
        "The arbitration shall take place in Lucknow.\nThe courts at Kanpur shall have exclusive jurisdiction.",
        "The seat of arbitration shall be Lucknow.\nCourts in Kanpur alone will have the jurisdiction to try any matter.",
        "The seat of arbitration shall be Lucknow.\nThe contract shall be subject to the jurisdiction of Kanpur Courts.",
        "The seat of arbitration shall be Lucknow.\nThe Hon'ble High Court at Allahabad shall have sole jurisdiction.",
        "The seat of arbitration shall be Lucknow.\nLegal Jurisdiction | Kanpur, Uttar Pradesh",
        "The seat of arbitration shall be Lucknow.\nAll matters are subject to the exclusive jurisdiction of competent courts at Kanpur.",
        "The seat of arbitration shall be Lucknow.\nThe courts situated at Noida shall have jurisdiction.",
        "The seat of arbitration shall be Lucknow.\nDisputes are subject to New Delhi jurisdiction.",
    ];
    let fine = [
        "Venue of pre-bid meeting: Agra\nThe courts at Kanpur shall have exclusive jurisdiction.",
        "Place of delivery: Agra\nThe courts at Kanpur shall have exclusive jurisdiction.",
        "Venue of arbitration: As decided by the Purchaser\nThe courts at Kanpur shall have exclusive jurisdiction.",
        "The seat of arbitration shall be India.\nThe courts at Kanpur shall have exclusive jurisdiction.",
        "The place of arbitration shall be Uttar Pradesh.\nThe courts at Kanpur shall have exclusive jurisdiction.",
        "The seat of arbitration shall be at the Headquarters of the Purchaser.\nThe courts at Kanpur shall have exclusive jurisdiction.",
        "The venue of arbitration shall be the Conference Hall of the Purchaser.\nThe courts at Kanpur shall have exclusive jurisdiction.",
        "Venue of arbitration: Through Video Conferencing\nThe courts at Kanpur shall have exclusive jurisdiction.",
        "Arbitration shall be held in accordance with the Arbitration and Conciliation Act, 1996.\nThe courts at Kanpur shall have exclusive jurisdiction.",
        "Arbitration shall be conducted in Accordance with Rules.\nThe courts at Kanpur shall have exclusive jurisdiction.",
        "The seat of arbitration shall be Kanpur Nagar.\nThe courts at Kanpur shall have exclusive jurisdiction.",
        "Seat of arbitration: Kanpur / Lucknow\nThe courts at Kanpur shall have exclusive jurisdiction.",
        "The seat of arbitration shall be Lucknow.\nThe bidder has offices in Agra and Kanpur. Indian courts have jurisdiction.",
        "The seat of arbitration shall be Lucknow.\nInstallation at District Court, Agra, and at the High Court, Allahabad.",
        "The seat of arbitration shall be Lucknow.\nThe courts having territorial jurisdiction over Lucknow decide.",
        "The seat of arbitration shall be Lucknow.\nThe Commercial Courts Act, 2015 gives jurisdiction.",
        "The seat of arbitration shall be Lucknow.\nJurisdiction: As per the GTC of GeM",
        "The seat of arbitration shall be Lucknow.\nJurisdiction | Exclusive",
        "The seat of arbitration shall be Lucknow.\nThe Supreme Court of India has held that courts at the seat have jurisdiction.",
        "The seat of arbitration shall be Lucknow.\nThe Civil Courts at Lucknow shall have jurisdiction, and not the courts at Kanpur.",
        "The seat of arbitration shall be Lucknow.\nThe Registrar of Companies, Kanpur has jurisdiction.",
        "The seat of arbitration shall be Lucknow.\nThe Lokayukta and the Courts have jurisdiction.",
    ];
    let silent: Vec<&str> = two_cities.into_iter().filter(|t| found(&p, t) != ["LEG-15"]).collect();
    let wrong: Vec<&str> = fine.into_iter().filter(|t| !found(&p, t).is_empty()).collect();
    assert!(silent.is_empty() && wrong.is_empty(), "silent on: {silent:#?}\nfires on: {wrong:#?}");
}
