//! Department profile (TASK-005). Numbers in the test names' comments follow the task's test table.
//! Every department and person here is made up.

use nivid_engine::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const TODAY: &str = "2026-12-23";
const OFFICER: &str = "Zorawar Quillfeather";
const SECOND_OFFICER: &str = "Meenakshi Brambleton";
const HINDI: &str = "नमूना विभाग";
const HINDI_OFFICER: &str = "काल्पनिक व्यक्ति";

/// A one-pixel PNG.
const PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01,
    0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
    0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];
/// The start and end of a JPEG file.
const JPEG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, b'J', b'F', b'I', b'F', 0x00, 0x01, 0x01, 0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0xFF, 0xD9];

// ---------- helpers ----------

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn data() -> Data {
    Data::load(&data_dir()).unwrap()
}

fn table_json(file: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(data_dir().join(file)).unwrap()).unwrap()
}

/// A temporary folder, removed when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("nivid-profile-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    fn file(&self, name: &str, content: impl AsRef<[u8]>) -> PathBuf {
        let path = self.0.join(name);
        std::fs::write(&path, content).unwrap();
        path
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn load_with(name: &str, file: &str, edit: impl Fn(&mut Value)) -> Data {
    let dir = Folder::new(&format!("data-{name}"));
    for f in std::fs::read_dir(data_dir()).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()) {
        std::fs::copy(&f, dir.0.join(f.file_name().unwrap())).unwrap();
    }
    let mut v = table_json(file);
    edit(&mut v);
    dir.file(file, v.to_string());
    Data::load(&dir.0).unwrap()
}

/// The label of the entity type that follows its rule set, as the data names it.
fn department_label() -> String {
    let t = table_json("terms.json");
    let d = t["entity_types"].as_array().unwrap().iter().find(|e| e["follows_rule_set"] == true).unwrap();
    d["label"].as_str().unwrap().to_lowercase()
}

fn other_bodies() -> Vec<String> {
    let t = table_json("terms.json");
    let all = t["entity_types"].as_array().unwrap().iter().filter(|e| e["follows_rule_set"] != true);
    all.map(|e| e["id"].as_str().unwrap().to_string()).collect()
}

fn minimal() -> Profile {
    Profile { name: "Office of Imaginary Affairs".into(), rule_set: "central".into(), ..Default::default() }
}

fn entity(set: &str, kind: &str) -> Profile {
    Profile { rule_set: set.into(), entity_type: Some(kind.into()), ..minimal() }
}

fn officer(id: &str, name: Option<&str>, designation: &str, office: Option<&str>) -> Officer {
    Officer { id: id.into(), name: name.map(Into::into), designation: designation.into(), office: office.map(Into::into) }
}

fn block(id: &str) -> SignatureBlock {
    SignatureBlock { officer: id.into() }
}

fn with_officers() -> Profile {
    Profile {
        officers: vec![officer("first", Some(OFFICER), "Deputy Keeper", Some("Lantern Wing")), officer("second", Some(SECOND_OFFICER), "Chief Keeper", None)],
        signature_blocks: vec![block("second"), block("first")],
        ..minimal()
    }
}

fn order(date: &str, channel: Option<Channel>) -> Adoption {
    Adoption { document: "Made-up board resolution 7".into(), date: date.into(), para: Some("3".into()), page: Some(2), channel }
}

/// Every field is given. The logo file must be beside the profile.
fn full() -> Profile {
    Profile {
        entity_type: Some("society".into()),
        gfr_adoption: Some(order("2026-06-01", Some(Channel::Gem))),
        office: Some("Lantern Wing".into()),
        address: Some("12 Nowhere Road, Testville".into()),
        issuing_level: Some(IssuingLevel::District),
        district: Some("Testville".into()),
        principal_place: Some("Testville".into()),
        logo: Some("logo.png".into()),
        header: Some("Office of Imaginary Affairs".into()),
        footer: Some("For testing only".into()),
        watermark: Some("DRAFT".into()),
        title_format: Some("{department}: {quantity} units of {title}".into()),
        show_officer_names: true,
        ratios: BTreeMap::from([("bidder_turnover".into(), 0.7), ("bidder_exp_qty_1".into(), 0.6)]),
        ..with_officers()
    }
}

fn errors(p: &Profile) -> Vec<String> {
    p.errors(&data(), Path::new("."))
}

/// All errors as one lower-case line. Fails if there is none.
fn refused(p: &Profile) -> String {
    let e = errors(p);
    assert!(!e.is_empty(), "the profile must be refused: {p:?}");
    e.join(" | ").to_lowercase()
}

fn load_text(name: &str, text: &str) -> Result<Profile, String> {
    let dir = Folder::new(name);
    Profile::load(&data(), &dir.file("profile.json", text))
}

fn project() -> Project {
    Project { value_cr: 10.0, quantity: 100.0, ..Default::default() }
}

/// A private advance of 90% with a guarantee. It trips PAY-03, a GFR row.
fn buying(set: &str, channel: Channel, date: &str) -> Project {
    let c = Choices {
        supply: Some(Supply::Goods),
        advance: Some(Advance { payee: Payee::Private, pct: Some(90.0), months: None, guarantee: true }),
        ..Choices::new(set, channel, Method::Bid, date)
    };
    Project { terms: Some(c), ..project() }
}

fn applied(p: &Profile, to: &Project) -> Project {
    p.apply(&data(), to).unwrap().project
}

fn findings(p: &Project) -> Vec<Finding> {
    check_terms(&data(), p).unwrap()
}

fn advance_severity(p: &Project) -> String {
    findings(p).into_iter().find(|f| f.rule == "PAY-03").expect("the GFR advance row is shown").severity
}

fn gfr_only_suggests(p: &Project) {
    let f = findings(p);
    let gfr: Vec<_> = f.iter().filter(|x| matches!(x.level, Some(2 | 3))).collect();
    assert!(gfr.iter().any(|x| x.rule == "PAY-03"), "{f:?}");
    assert!(gfr.iter().all(|x| x.severity == "suggestion" && !x.blocks_publish), "{gfr:?}");
}

fn lower(v: &[String]) -> String {
    v.join(" | ").to_lowercase()
}

fn no_officer_name(text: &str) {
    for name in [OFFICER, SECOND_OFFICER, HINDI_OFFICER] {
        for part in name.split(' ') {
            assert!(!text.to_lowercase().contains(&part.to_lowercase()), "an officer's name is shown: {text}");
        }
    }
}

// ---------- 1 to 6: saving, loading and refusing ----------

#[test]
fn t01_a_full_profile_is_saved_and_loaded_again_unchanged() {
    let dir = Folder::new("round-trip");
    dir.file("logo.png", PNG);
    let path = dir.0.join("profile.json");
    let p = full();
    assert_eq!(p.errors(&data(), &dir.0), Vec::<String>::new());
    p.save(&data(), &path).unwrap();
    assert_eq!(Profile::load(&data(), &path).unwrap(), p);
}

#[test]
fn t02_a_profile_without_a_name_is_refused_and_the_field_is_named() {
    assert!(load_text("no-name", r#"{"rule_set": "central"}"#).unwrap_err().to_lowercase().contains("name"));
    for blank in ["", "   "] {
        let p = Profile { name: blank.into(), ..minimal() };
        assert!(refused(&p).contains("name"), "'{blank}'");
        let text = serde_json::to_string(&p).unwrap();
        assert!(load_text("blank-name", &text).unwrap_err().to_lowercase().contains("name"), "'{blank}'");
    }
}

#[test]
fn t02_a_profile_without_a_rule_set_is_refused_and_the_field_is_named() {
    let names_it = |m: String| m.contains("rule set") || m.contains("rule_set");
    assert!(names_it(load_text("no-set", r#"{"name": "Office of Imaginary Affairs"}"#).unwrap_err().to_lowercase()));
    assert!(names_it(refused(&Profile { rule_set: String::new(), ..minimal() })));
}

#[test]
fn t03_a_rule_set_that_the_data_does_not_have_is_refused() {
    let p = Profile { rule_set: "nowhere".into(), ..minimal() };
    let message = refused(&p);
    assert!(message.contains("rule set") || message.contains("rule_set"), "{message}");
    assert!(load_text("unknown-set", &serde_json::to_string(&p).unwrap()).is_err());
}

#[test]
fn t04_a_name_and_a_rule_set_are_enough_and_missing_details_are_listed() {
    let p = load_text("minimal", r#"{"name": "Office of Imaginary Affairs", "rule_set": "central"}"#).unwrap();
    assert_eq!(p, minimal());
    assert!(errors(&p).is_empty());
    let missing = lower(&p.review(&data()).missing);
    for detail in ["entity type", "office", "address", "logo", "header", "footer", "watermark", "officer", "signature", "title"] {
        assert!(missing.contains(detail), "'{detail}' is not listed in: {missing}");
    }
    let none = full().review(&data()).missing;
    assert!(none.is_empty(), "nothing is missing from a full profile: {none:?}");
}

#[test]
fn t05_a_signature_block_for_an_officer_who_is_not_listed_is_refused() {
    let p = Profile { signature_blocks: vec![block("first"), block("third")], ..with_officers() };
    assert!(refused(&p).contains("signature"));
    assert!(errors(&with_officers()).is_empty());
    assert!(load_text("bad-block", &serde_json::to_string(&p).unwrap()).is_err());
}

#[test]
fn t06_an_unknown_placeholder_in_the_title_format_is_refused_and_named() {
    let p = Profile { title_format: Some("{department} - {budget_head}".into()), ..minimal() };
    assert!(refused(&p).contains("budget_head"));
    let known = Profile { title_format: Some("{department} {title} {quantity}".into()), ..minimal() };
    assert!(errors(&known).is_empty());
}

// ---------- 7 and 8: title and English only ----------

#[test]
fn t07_every_placeholder_in_the_title_format_is_replaced() {
    let p = Profile { title_format: Some("{department}: {quantity} x {title} ({department})".into()), ..minimal() };
    let name = &p.name;
    let whole = Project { quantity: 250.0, ..project() };
    assert_eq!(p.title("Desk lamps", &whole), Some(format!("{name}: 250 x Desk lamps ({name})")));
    let part = Project { quantity: 2.5, ..project() };
    assert_eq!(p.title("Cable", &part), Some(format!("{name}: 2.5 x Cable ({name})")));
    assert_eq!(minimal().title("Desk lamps", &whole), None, "no format, no title");
}

#[test]
fn t08_hindi_text_in_any_profile_field_blocks_the_publish_copy() {
    type Edit = fn(&mut Profile);
    let cases: [(&str, Edit, &[&str]); 10] = [
        ("name", |p| p.name = HINDI.into(), &["name"]),
        ("office", |p| p.office = Some(HINDI.into()), &["office"]),
        ("address", |p| p.address = Some(HINDI.into()), &["address"]),
        ("header", |p| p.header = Some(format!("Office {HINDI}")), &["header"]),
        ("footer", |p| p.footer = Some(HINDI.into()), &["footer"]),
        ("watermark", |p| p.watermark = Some(HINDI.into()), &["watermark"]),
        ("title format", |p| p.title_format = Some(format!("{HINDI} {{title}}")), &["title"]),
        ("designation", |p| p.officers[1].designation = HINDI.into(), &["officer", "2", "designation"]),
        ("officer name", |p| p.officers[1].name = Some(HINDI_OFFICER.into()), &["officer", "2", "name"]),
        ("officer office", |p| p.officers[1].office = Some(HINDI.into()), &["officer", "2", "office"]),
    ];
    assert!(with_officers().review(&data()).findings.is_empty(), "English text raises nothing");
    for (field, edit, words) in cases {
        let mut p = with_officers();
        edit(&mut p);
        let f = p.review(&data()).findings;
        assert_eq!(f.len(), 1, "{field}: {f:?}");
        assert_eq!((f[0].rule.as_str(), f[0].blocks_publish), ("R012", true), "{field}");
        let detail = f[0].detail.to_lowercase();
        for word in words {
            assert!(detail.contains(word), "{field}: '{word}' is not in '{detail}'");
        }
        no_officer_name(&format!("{:?}", f));
    }
}

// ---------- 9 to 13: ratios and rule set ----------

fn turnover_default(d: &Data) -> f64 {
    d.formula("bidder_turnover").unwrap().ratio.unwrap()
}

fn with_ratio(id: &str, ratio: f64) -> Profile {
    Profile { ratios: BTreeMap::from([(id.to_string(), ratio)]), ..minimal() }
}

fn ratio_used(d: &Data, p: &Project, id: &str) -> f64 {
    compute(d, p).into_iter().find(|f| f.id == id).unwrap().ratio
}

#[test]
fn t09_a_department_ratio_is_used_when_the_project_has_none() {
    let d = data();
    let ours = turnover_default(&d) / 2.0;
    let p = applied(&with_ratio("bidder_turnover", ours), &project());
    assert_eq!(ratio_used(&d, &p, "bidder_turnover"), ours);
    let figure = compute(&d, &p).into_iter().find(|f| f.id == "bidder_turnover").unwrap();
    assert!((figure.raw - p.value_cr * ours).abs() < 1e-9);
    assert_eq!((p.value_cr, p.quantity), (project().value_cr, project().quantity));
    assert!(p.terms.is_none(), "a profile does not make up terms");
}

#[test]
fn t10_the_project_ratio_wins_over_the_department_ratio() {
    let d = data();
    let (ours, theirs) = (turnover_default(&d) / 2.0, turnover_default(&d) / 4.0);
    let mut profile = with_ratio("bidder_turnover", ours);
    profile.ratios.insert("bidder_exp_val_1".into(), ours);
    let start = Project { ratio_overrides: BTreeMap::from([("bidder_turnover".into(), theirs)]), ..project() };
    let p = applied(&profile, &start);
    assert_eq!(ratio_used(&d, &p, "bidder_turnover"), theirs);
    assert_eq!(ratio_used(&d, &p, "bidder_exp_val_1"), ours, "the other ratios still come from the department");
}

#[test]
fn t11_a_department_ratio_above_its_warning_limit_still_warns() {
    let d = data();
    let rule = d.rules.iter().find(|r| r.check == "ratio_above" && r.target.as_deref() == Some("bidder_turnover")).unwrap();
    let raised = |ratio: f64| {
        let p = applied(&with_ratio("bidder_turnover", ratio), &project());
        check_figures(&d, &p, &figures_map(&compute(&d, &p))).iter().any(|f| f.rule == rule.id)
    };
    assert!(raised(rule.limit.unwrap() * 1.5));
    assert!(!raised(rule.limit.unwrap() / 2.0));
}

#[test]
fn t12_a_department_cannot_set_oem_turnover_or_an_unknown_formula() {
    let d = data();
    let open: Vec<&str> = d.formulas.iter().filter(|f| f.ratio.is_none()).map(|f| f.id.as_str()).collect();
    assert!(open.contains(&"oem_turnover"));
    for id in open {
        assert!(refused(&with_ratio(id, 2.0)).contains(id), "{id}");
    }
    let unknown = with_ratio("no_such_formula", 0.5);
    refused(&unknown);
    assert!(load_text("unknown-formula", &serde_json::to_string(&unknown).unwrap()).is_err());
}

#[test]
fn a_department_ratio_must_be_a_finite_number_above_zero() {
    for bad in [0.0, -0.5, f64::NAN, f64::INFINITY] {
        refused(&with_ratio("bidder_turnover", bad));
    }
    assert!(errors(&with_ratio("bidder_turnover", 0.3)).is_empty());
}

#[test]
fn t13_different_rule_sets_in_project_and_profile_are_refused() {
    let d = data();
    for (ours, theirs) in [("central", "up"), ("up", "central")] {
        let profile = Profile { rule_set: ours.into(), ..minimal() };
        assert!(profile.apply(&d, &buying(theirs, Channel::Gem, TODAY)).is_err(), "{ours} and {theirs}");
        assert_eq!(applied(&profile, &buying(ours, Channel::Gem, TODAY)).terms.unwrap().rule_set, ours);
    }
}

// ---------- 14: logo ----------

fn logo_errors(d: &Data, name: &str, file: &str, content: &[u8]) -> Vec<String> {
    let dir = Folder::new(&format!("logo-{name}"));
    dir.file(file, content);
    Profile { logo: Some(file.into()), ..minimal() }.errors(d, &dir.0)
}

#[test]
fn t14_a_logo_must_really_be_a_png_or_jpeg_file() {
    let d = data();
    assert!(logo_errors(&d, "png", "logo.png", PNG).is_empty());
    assert!(logo_errors(&d, "jpg", "logo.jpg", JPEG).is_empty());
    for (name, file, content) in [
        ("text-png", "logo.png", &b"this is only text"[..]),
        ("text-jpg", "logo.jpg", &b"this is only text"[..]),
        ("gif", "logo.png", &b"GIF89a\x01\x00\x01\x00\x00\x00\x00;"[..]),
        ("empty", "logo.png", &b""[..]),
    ] {
        assert!(lower(&logo_errors(&d, name, file, content)).contains("logo"), "{name}");
    }
    let missing = Profile { logo: Some("no-such-logo.png".into()), ..minimal() };
    assert!(refused(&missing).contains("logo"));
}

#[test]
fn t14_a_logo_above_the_size_limit_in_the_data_is_refused() {
    let sized = |bytes: usize| {
        let mut v = PNG.to_vec();
        v.resize(bytes, 0);
        v
    };
    let limit = table_json("profile.json")["logo_max_kb"].as_u64().unwrap() as usize;
    assert!(lower(&logo_errors(&data(), "big", "logo.png", &sized(limit * 1024 + 1))).contains("logo"));
    // The limit is read from the table, not built in.
    let small = load_with("logo-limit", "profile.json", |t| t["logo_max_kb"] = json!(1));
    assert!(lower(&logo_errors(&small, "over-small", "logo.png", &sized(2048))).contains("logo"));
    assert!(logo_errors(&data(), "under", "logo.png", &sized(2048)).is_empty());
}

#[test]
fn t14_the_logo_path_starts_at_the_profile_files_folder() {
    let dir = Folder::new("logo-folder");
    std::fs::create_dir_all(dir.0.join("art")).unwrap();
    dir.file("art/logo.png", PNG);
    let path = dir.0.join("profile.json");
    let p = Profile { logo: Some("art/logo.png".into()), ..minimal() };
    p.save(&data(), &path).unwrap();
    assert_eq!(Profile::load(&data(), &path).unwrap(), p);
}

// ---------- 15: nothing changes without a profile ----------

#[test]
fn t15_without_a_profile_the_buyer_is_a_department_as_before() {
    for (set, channel) in [("central", Channel::Gem), ("central", Channel::OutsideGem), ("up", Channel::Gem)] {
        let plain = buying(set, channel, TODAY);
        assert!(plain.terms.as_ref().unwrap().entity_type.is_none());
        assert!(plain.terms.as_ref().unwrap().gfr_adoption.is_none());
        assert_eq!(advance_severity(&plain), "high", "{set} {channel:?}");
        let mut named = plain.clone();
        named.terms.as_mut().unwrap().entity_type = Some("department".into());
        assert_eq!(findings(&plain), findings(&named), "{set} {channel:?}");
    }
    assert_eq!(advance_severity(&buying("up", Channel::OutsideGem, TODAY)), "suggestion");
}

#[test]
fn t15_a_project_file_without_the_new_fields_still_loads() {
    let text = r#"{"value_cr": 32, "quantity": 500, "terms": {"rule_set": "central", "channel": "gem", "method": "bid", "bid_date": "2026-12-23"}}"#;
    let c = serde_json::from_str::<Project>(text).unwrap().terms.unwrap();
    assert!(c.entity_type.is_none() && c.gfr_adoption.is_none());
}

#[test]
fn t15_a_profile_without_ratios_leaves_the_figures_as_they_were() {
    let d = data();
    assert_eq!(compute(&d, &applied(&minimal(), &project())), compute(&d, &project()));
}

// ---------- 16: officers' names stay out of messages ----------

#[test]
fn t16_a_file_that_cannot_be_read_does_not_show_an_officers_name() {
    let base = r#""name": "Office of Imaginary Affairs", "rule_set": "central""#;
    let cases = [
        ("type-flag", format!(r#"{{{base}, "show_officer_names": "{OFFICER}"}}"#)),
        ("type-list", format!(r#"{{{base}, "officers": "{OFFICER}"}}"#)),
        ("type-officer", format!(r#"{{{base}, "officers": ["{OFFICER}"]}}"#)),
        ("type-blocks", format!(r#"{{{base}, "signature_blocks": ["{OFFICER}"]}}"#)),
        ("key-top", format!(r#"{{{base}, "{OFFICER}": "Deputy Keeper"}}"#)),
        ("key-officer", format!(r#"{{{base}, "officers": [{{"id": "a", "designation": "Keeper", "{OFFICER}": 1}}]}}"#)),
        ("cut-short", format!(r#"{{{base}, "officers": [{{"id": "a", "name": "{OFFICER}""#)),
    ];
    for (name, text) in cases {
        let message = load_text(name, &text).expect_err(name);
        assert!(!message.is_empty(), "{name}");
        no_officer_name(&message);
    }
}

#[test]
fn t16_errors_about_a_profile_do_not_show_an_officers_name() {
    let dir = Folder::new("private");
    let mut unlisted = with_officers();
    // A name typed where the officer's id belongs.
    unlisted.signature_blocks = vec![block(OFFICER)];
    let mut hindi = with_officers();
    hindi.officers[0].name = Some(HINDI_OFFICER.into());
    hindi.signature_blocks = vec![block("nobody")];
    let mut no_designation = with_officers();
    no_designation.officers[0].designation = String::new();
    for p in [unlisted, hindi, no_designation] {
        let e = errors(&p);
        assert!(!e.is_empty());
        no_officer_name(&e.join(" "));
        no_officer_name(&p.save(&data(), &dir.0.join("profile.json")).unwrap_err());
        let file = dir.file("written.json", serde_json::to_string(&p).unwrap());
        no_officer_name(&Profile::load(&data(), &file).unwrap_err());
        let review = p.review(&data());
        no_officer_name(&format!("{:?} {:?} {:?}", review.findings, review.missing, review.notes));
    }
    let other = with_officers().apply(&data(), &buying("up", Channel::Gem, TODAY)).err().expect("different rule sets");
    no_officer_name(&other);
}

#[test]
fn an_officer_needs_a_designation_but_not_a_name() {
    let unnamed = Profile { officers: vec![officer("a", None, "Keeper", None)], ..minimal() };
    assert!(errors(&unnamed).is_empty());
    for blank in ["", "  "] {
        let p = Profile { officers: vec![officer("a", Some(OFFICER), blank, None)], ..minimal() };
        assert!(refused(&p).contains("designation"));
    }
}

#[test]
fn saving_an_invalid_profile_is_refused_and_the_old_file_stays() {
    let dir = Folder::new("keep-old");
    let path = dir.0.join("profile.json");
    minimal().save(&data(), &path).unwrap();
    let before = std::fs::read(&path).unwrap();
    for bad in [Profile { name: " ".into(), ..minimal() }, with_ratio("bidder_turnover", f64::NAN), Profile { signature_blocks: vec![block("x")], ..minimal() }] {
        assert!(bad.save(&data(), &path).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }
    let fresh = dir.0.join("never.json");
    assert!(Profile { rule_set: "nowhere".into(), ..minimal() }.save(&data(), &fresh).is_err());
    assert!(!fresh.exists());
}

#[test]
fn an_adopting_order_needs_a_document_and_a_real_date() {
    let with = |a: Adoption| Profile { gfr_adoption: Some(a), ..entity("central", "society") };
    assert!(errors(&with(order("2026-06-01", None))).is_empty());
    refused(&with(Adoption { document: " ".into(), ..order("2026-06-01", None) }));
    for date in ["", "01.06.2026", "2026-02-30"] {
        assert!(refused(&with(order(date, None))).contains("date"), "'{date}'");
    }
}

// ---------- 17 to 22: kinds of buyer ----------

#[test]
fn t17_for_a_society_a_gfr_row_is_a_suggestion_not_a_warning() {
    for set in ["central", "up"] {
        let through_profile = applied(&entity(set, "society"), &buying(set, Channel::Gem, TODAY));
        assert_eq!(through_profile.terms.as_ref().unwrap().entity_type.as_deref(), Some("society"));
        gfr_only_suggests(&through_profile);
        let mut typed = buying(set, Channel::Gem, TODAY);
        typed.terms.as_mut().unwrap().entity_type = Some("society".into());
        gfr_only_suggests(&typed);
    }
}

fn adopting(set: &str, channel: Option<Channel>) -> Profile {
    Profile { gfr_adoption: Some(order("2026-06-01", channel)), ..entity(set, "society") }
}

#[test]
fn t18_an_adopting_order_makes_gfr_rows_bind_from_its_date() {
    let profile = adopting("central", Some(Channel::Gem));
    let on = |date| applied(&profile, &buying("central", Channel::Gem, date));
    assert_eq!(on(TODAY).terms.unwrap().gfr_adoption, profile.gfr_adoption);
    assert_eq!(advance_severity(&on("2026-05-31")), "suggestion", "before the order");
    assert_eq!(advance_severity(&on("2026-06-01")), "high", "on the date of the order");
    assert_eq!(advance_severity(&on(TODAY)), "high");
}

#[test]
fn t18_an_adopting_order_binds_only_on_its_route() {
    for set in ["central", "up"] {
        for (route, other) in [(Channel::Gem, Channel::OutsideGem), (Channel::OutsideGem, Channel::Gem)] {
            let profile = adopting(set, Some(route));
            assert_eq!(advance_severity(&applied(&profile, &buying(set, route, TODAY))), "high", "{set} {route:?}");
            assert_eq!(advance_severity(&applied(&profile, &buying(set, other, TODAY))), "suggestion", "{set} {other:?}");
        }
        for channel in [Channel::Gem, Channel::OutsideGem] {
            let any = applied(&adopting(set, None), &buying(set, channel, TODAY));
            assert_eq!(advance_severity(&any), "high", "an order that names no route covers {channel:?}");
        }
    }
}

#[test]
fn t19_no_entity_type_is_listed_and_the_buyer_is_treated_as_a_department() {
    let p = minimal();
    let review = p.review(&data());
    assert!(lower(&review.missing).contains("entity type"));
    assert!(lower(&review.notes).contains(&department_label()), "{:?}", review.notes);
    let applied = p.apply(&data(), &buying("central", Channel::Gem, TODAY)).unwrap();
    assert!(lower(&applied.notes).contains(&department_label()), "{:?}", applied.notes);
    assert_eq!(findings(&applied.project), findings(&buying("central", Channel::Gem, TODAY)));
    let given = entity("central", "psu");
    assert!(!lower(&given.review(&data()).missing).contains("entity type"));
    assert!(!lower(&given.review(&data()).notes).contains(&department_label()));
}

#[test]
fn t19_the_note_uses_the_name_the_data_gives_a_department() {
    let d = load_with("label", "terms.json", |t| {
        let all = t["entity_types"].as_array_mut().unwrap();
        all.iter_mut().find(|e| e["follows_rule_set"] == true).unwrap()["label"] = json!("Wombat Office");
    });
    assert!(lower(&minimal().review(&d).notes).contains("wombat office"));
}

#[test]
fn t20_gfr_rows_bind_a_department_and_only_suggest_to_a_psu() {
    for set in ["central", "up"] {
        let start = buying(set, Channel::Gem, TODAY);
        assert_eq!(advance_severity(&applied(&entity(set, "department"), &start)), "high", "{set}");
        gfr_only_suggests(&applied(&entity(set, "psu"), &start));
    }
}

#[test]
fn t20_every_body_other_than_a_department_is_not_bound_without_an_order() {
    for set in ["central", "up"] {
        for kind in other_bodies() {
            gfr_only_suggests(&applied(&entity(set, &kind), &buying(set, Channel::Gem, TODAY)));
        }
    }
}

#[test]
fn t21_an_unknown_entity_type_is_refused() {
    let p = entity("central", "club");
    assert!(refused(&p).contains("entity"));
    assert!(load_text("unknown-entity", &serde_json::to_string(&p).unwrap()).is_err());
    // The same in a project file: the engine must not guess what kind of buyer it is.
    let mut typed = buying("central", Channel::Gem, TODAY);
    typed.terms.as_mut().unwrap().entity_type = Some("club".into());
    assert!(check_terms(&data(), &typed).is_err());
}

#[test]
fn t22_an_adopting_order_has_no_effect_for_a_department_and_the_engine_says_so() {
    for kind in [Some("department"), None] {
        let plain = Profile { rule_set: "up".into(), entity_type: kind.map(Into::into), ..minimal() };
        let recorded = Profile { gfr_adoption: Some(order("2026-06-01", None)), ..plain.clone() };
        assert!(errors(&recorded).is_empty(), "{kind:?}: allowed, but of no use");
        let before = plain.review(&data()).notes;
        let added: Vec<String> = recorded.review(&data()).notes.into_iter().filter(|n| !before.contains(n)).collect();
        assert!(lower(&added).contains("order") || lower(&added).contains("adopt"), "{kind:?}: {added:?}");
        for channel in [Channel::Gem, Channel::OutsideGem] {
            let start = buying("up", channel, TODAY);
            assert_eq!(findings(&applied(&recorded, &start)), findings(&applied(&plain, &start)), "{kind:?} {channel:?}");
        }
    }
}

// ---------- 23 and 24: signature lines and the real data ----------

#[test]
fn t23_the_designation_is_always_printed_and_the_name_only_if_ticked() {
    let mut p = with_officers();
    p.officers.push(officer("third", None, "Clerk", None));
    p.signature_blocks.push(block("third"));
    let lines = |v: &[&[&str]]| v.iter().map(|b| b.iter().map(|s| s.to_string()).collect()).collect::<Vec<Vec<String>>>();
    // The order is that of the signature blocks, not of the officers.
    assert_eq!(p.signature_lines(), lines(&[&["Chief Keeper"], &["Deputy Keeper", "Lantern Wing"], &["Clerk"]]));
    p.show_officer_names = true;
    assert_eq!(p.signature_lines(), lines(&[&[SECOND_OFFICER, "Chief Keeper"], &[OFFICER, "Deputy Keeper", "Lantern Wing"], &["Clerk"]]));
    assert!(minimal().signature_lines().is_empty());
}

#[test]
fn t24_every_body_other_than_a_department_has_a_value_and_a_source_in_every_rule_set() {
    let t = table_json("terms.json");
    let kinds = other_bodies();
    assert!(!kinds.is_empty());
    for set in t["rule_sets"].as_array().unwrap() {
        for kind in &kinds {
            let e = &set["entities"][kind.as_str()];
            let at = format!("{} {kind}", set["id"]);
            assert!(e["adopts_gfr"].is_boolean(), "{at}: no value");
            for field in ["document", "date"] {
                assert!(e["source"][field].as_str().is_some_and(|s| !s.trim().is_empty()), "{at}: no source {field}");
            }
        }
    }
}

// ---------- the real program ----------

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_nivid-engine")).arg("--data").arg(data_dir()).args(args).output().unwrap()
}

fn shown(out: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

fn written(dir: &Folder, name: &str, p: &impl serde::Serialize) -> String {
    dir.file(name, serde_json::to_string(p).unwrap()).to_str().unwrap().to_string()
}

#[test]
fn profile_check_passes_a_valid_profile_and_prints_what_is_missing() {
    let dir = Folder::new("cli-check");
    let out = run(&["profile", "check", &written(&dir, "profile.json", &minimal())]);
    let text = shown(&out).to_lowercase();
    assert!(out.status.success(), "{text}");
    for want in ["logo", "entity type", "footer"] {
        assert!(text.contains(want), "'{want}' is missing from:\n{text}");
    }
}

#[test]
fn profile_check_fails_on_errors_and_shows_no_officers_name() {
    let dir = Folder::new("cli-bad");
    let bad = Profile { title_format: Some("{budget_head}".into()), signature_blocks: vec![block(OFFICER)], ..with_officers() };
    let out = run(&["profile", "check", &written(&dir, "profile.json", &bad)]);
    let text = shown(&out);
    assert!(!out.status.success(), "{text}");
    assert!(text.contains("budget_head") && text.to_lowercase().contains("signature"), "every error is listed:\n{text}");
    no_officer_name(&text);
}

#[test]
fn compute_with_a_profile_uses_the_department_ratio() {
    let dir = Folder::new("cli-compute");
    let ours = turnover_default(&data()) / 2.0;
    let file = written(&dir, "profile.json", &with_ratio("bidder_turnover", ours));
    let used = |more: &[&str]| {
        let args = [&["compute", "--value", "10", "--qty", "100", "--profile", &file, "--json"][..], more].concat();
        let out = run(&args);
        assert!(out.status.success(), "{}", shown(&out));
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        v["figures"].as_array().unwrap().iter().find(|f| f["id"] == "bidder_turnover").unwrap()["ratio"].as_f64().unwrap()
    };
    assert_eq!(used(&[]), ours);
    let typed = turnover_default(&data()) / 4.0;
    assert_eq!(used(&["--ratio", &format!("bidder_turnover={typed}")]), typed, "the project's ratio wins");
}

#[test]
fn terms_with_a_profile_says_when_the_buyer_is_treated_as_a_department() {
    let dir = Folder::new("cli-terms");
    let file = written(&dir, "project.json", &buying("central", Channel::Gem, TODAY));
    let with = |name: &str, p: &Profile| {
        let out = run(&["terms", &file, "--profile", &written(&dir, name, p)]);
        assert!(out.status.success(), "{}", shown(&out));
        shown(&out).to_lowercase()
    };
    let unsaid = with("unsaid.json", &minimal());
    assert!(unsaid.contains(&department_label()), "{unsaid}");
    assert!(unsaid.contains("[high] pay-03"), "{unsaid}");
    let society = with("society.json", &entity("central", "society"));
    assert!(!society.contains(&department_label()), "{society}");
    assert!(society.contains("[suggestion] pay-03"), "{society}");
    let other = run(&["terms", &file, "--profile", &written(&dir, "up.json", &entity("up", "society"))]);
    assert!(!other.status.success());
    assert!(shown(&other).to_lowercase().contains("rule set"), "{}", shown(&other));
}

// ---------- gaps found in the review ----------

#[test]
fn a_body_that_the_data_marks_as_adopting_is_bound_on_that_route() {
    for (route, outside) in [(None, "high"), (Some("gem"), "suggestion")] {
        let d = load_with(&format!("entity-adopts-{outside}"), "terms.json", |t| {
            let sets = t["rule_sets"].as_array_mut().unwrap();
            let mine = &mut sets.iter_mut().find(|s| s["id"] == "central").unwrap()["entities"]["society"];
            mine["adopts_gfr"] = json!(true);
            mine["adopts_gfr_channel"] = json!(route);
        });
        let severity = |kind: &str, channel| {
            let p = entity("central", kind).apply(&d, &buying("central", channel, TODAY)).unwrap().project;
            check_terms(&d, &p).unwrap().into_iter().find(|f| f.rule == "PAY-03").unwrap().severity
        };
        assert_eq!(severity("society", Channel::Gem), "high");
        assert_eq!(severity("society", Channel::OutsideGem), outside);
        assert_eq!(severity("psu", Channel::Gem), "suggestion", "only the body that the data names");
    }
}

#[test]
fn exactly_one_entity_type_follows_its_rule_set() {
    for (name, first, second) in [("none", false, false), ("two", true, true)] {
        let dir = Folder::new(&format!("follows-{name}"));
        for f in std::fs::read_dir(data_dir()).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()) {
            std::fs::copy(&f, dir.0.join(f.file_name().unwrap())).unwrap();
        }
        let mut t = table_json("terms.json");
        t["rule_sets"].as_array_mut().unwrap().iter_mut().for_each(|s| s["entities"] = json!({}));
        t["entity_types"][0]["follows_rule_set"] = json!(first);
        t["entity_types"][1]["follows_rule_set"] = json!(second);
        dir.file("terms.json", t.to_string());
        assert!(Data::load(&dir.0).unwrap_err().contains("entity type"), "{name}");
    }
}

#[test]
fn a_logo_outside_the_profiles_folder_is_refused() {
    let dir = Folder::new("logo-outside");
    let inside = dir.0.join("inside");
    std::fs::create_dir_all(&inside).unwrap();
    let absolute = dir.file("logo.png", PNG);
    let mut paths = vec!["../logo.png".to_string(), absolute.to_str().unwrap().to_string()];
    if cfg!(windows) {
        paths.extend(["C:logo.png", r"\\server\share\logo.png", r"..\logo.png", r"\logo.png"].map(String::from));
    }
    for logo in paths {
        let p = Profile { logo: Some(logo.clone()), ..minimal() };
        assert!(lower(&p.errors(&data(), &inside)).contains("folder"), "{logo}");
    }
}

#[test]
fn a_blank_logo_counts_as_missing() {
    let p = Profile { logo: Some("  ".into()), ..minimal() };
    assert!(errors(&p).is_empty());
    assert!(lower(&p.review(&data()).missing).contains("logo"));
}

#[test]
fn a_different_body_or_order_in_project_and_profile_is_refused() {
    let p = adopting("central", None);
    let same = applied(&p, &buying("central", Channel::Gem, TODAY));
    assert!(p.apply(&data(), &same).is_ok(), "the same details are no conflict");
    let mut body = same.clone();
    body.terms.as_mut().unwrap().entity_type = Some("psu".into());
    assert!(p.apply(&data(), &body).err().unwrap().contains("entity type"));
    let mut another = same.clone();
    another.terms.as_mut().unwrap().gfr_adoption = Some(order("2020-01-01", None));
    assert!(p.apply(&data(), &another).err().unwrap().contains("order"));
}

#[test]
fn a_bad_adopting_order_in_a_project_file_is_refused() {
    for (document, date) in [("", "2026-01-01"), ("Made-up order", "2026-02-30")] {
        let mut p = buying("central", Channel::Gem, TODAY);
        let c = p.terms.as_mut().unwrap();
        c.entity_type = Some("society".into());
        c.gfr_adoption = Some(Adoption { document: document.into(), ..order(date, None) });
        assert!(check_terms(&data(), &p).unwrap_err().contains("order"), "{document} {date}");
    }
}

#[test]
fn an_officer_id_used_twice_is_refused() {
    let mut p = with_officers();
    p.officers[1].id = "first".into();
    p.signature_blocks = vec![block("first")];
    assert!(refused(&p).contains("twice"));
}

#[test]
fn hindi_in_the_adopting_order_is_flagged() {
    let mut p = adopting("central", None);
    p.gfr_adoption.as_mut().unwrap().document = HINDI.into();
    let f = p.review(&data()).findings;
    assert_eq!(f.len(), 1);
    assert!(f[0].rule == "R012" && f[0].blocks_publish);
}

#[test]
fn a_failed_save_leaves_no_temporary_file() {
    let dir = Folder::new("save-fails");
    let target = dir.0.join("profile.json");
    std::fs::create_dir_all(target.join("in-the-way")).unwrap();
    assert!(minimal().save(&data(), &target).is_err());
    let left: Vec<_> = std::fs::read_dir(&dir.0).unwrap().map(|f| f.unwrap().file_name()).collect();
    assert_eq!(left, ["profile.json"]);
}

#[test]
fn a_long_ratio_survives_saving() {
    let dir = Folder::new("long-ratio");
    let path = dir.0.join("profile.json");
    for n in 1..200 {
        let p = with_ratio("bidder_turnover", f64::from(n) / 211.0 + 1e-3 / f64::from(n));
        p.save(&data(), &path).unwrap();
        assert_eq!(Profile::load(&data(), &path).unwrap(), p);
    }
}

/// Some Windows editors put this mark at the start of a file.
#[test]
fn a_byte_order_mark_is_accepted() {
    let text = format!("\u{feff}{}", serde_json::to_string(&minimal()).unwrap());
    assert_eq!(load_text("bom", &text).unwrap(), minimal());
}

#[test]
fn printing_a_profile_for_debugging_hides_the_officers() {
    let mut p = with_officers();
    p.officers[0].id = OFFICER.into();
    p.signature_blocks = vec![block(OFFICER)];
    no_officer_name(&format!("{p:?} {:?} {:?}", p.officers[0], p.signature_blocks[0]));
}

#[test]
fn compute_prints_the_notes_of_a_profile() {
    let dir = Folder::new("cli-compute-notes");
    let file = written(&dir, "profile.json", &minimal());
    let text = shown(&run(&["compute", "--value", "10", "--qty", "100", "--profile", &file])).to_lowercase();
    assert!(text.contains("treated as") && text.contains(&department_label()), "{text}");
}

/// The project file itself can name the body and its order, without a profile.
#[test]
fn terms_says_that_an_order_has_no_effect_without_a_profile_too() {
    let dir = Folder::new("cli-terms-no-profile");
    let mut p = buying("central", Channel::Gem, TODAY);
    let plain = shown(&run(&["terms", &written(&dir, "plain.json", &p)]));
    assert!(!plain.contains("[note]"), "old project files print what they did before");
    p.terms.as_mut().unwrap().gfr_adoption = Some(order("2020-01-01", None));
    p.terms.as_mut().unwrap().entity_type = Some("department".into());
    assert!(shown(&run(&["terms", &written(&dir, "order.json", &p)])).contains("no effect"));
}

// ---------- TASK-005b: bodies under a State department ----------

/// Local bodies were added by the owner's decision of 23.12.2026.
const COVERED: [&str; 4] = ["society", "autonomous_body", "psu", "local_body"];

fn under(set: &str, kind: &str) -> Profile {
    Profile { under_state_department: Some(true), state_department: Some("Department of Lanterns".into()), ..entity(set, kind) }
}

fn lists_the_department(p: &Profile) -> bool {
    lower(&p.review(&data()).missing).contains("state department")
}

fn says_no_effect(notes: &[String]) -> bool {
    notes.iter().any(|n| n.contains("State department") && n.contains("no effect"))
}

#[test]
fn b01_a_body_under_a_state_department_is_bound_on_gem_as_the_department_is() {
    let start = buying("up", Channel::Gem, TODAY);
    let department = findings(&applied(&entity("up", "department"), &start));
    for kind in COVERED {
        let p = under("up", kind);
        assert!(errors(&p).is_empty());
        assert_eq!(findings(&applied(&p, &start)), department, "{kind}");
        assert_eq!(advance_severity(&applied(&p, &start)), "high", "{kind}");
        assert!(!lists_the_department(&p) && !says_no_effect(&p.review(&data()).notes), "{kind}");
    }
}

#[test]
fn b02_outside_gem_it_is_not_bound() {
    for kind in COVERED {
        gfr_only_suggests(&applied(&under("up", kind), &buying("up", Channel::OutsideGem, TODAY)));
    }
}

#[test]
fn b03_false_or_missing_only_suggests_and_is_listed() {
    for kind in COVERED {
        for given in [Some(false), None] {
            let p = Profile { under_state_department: given, ..entity("up", kind) };
            assert!(errors(&p).is_empty());
            assert!(lists_the_department(&p), "{kind} {given:?}");
            gfr_only_suggests(&applied(&p, &buying("up", Channel::Gem, TODAY)));
        }
    }
    for p in [entity("up", "department"), entity("central", "local_body"), entity("central", "society"), minimal()] {
        assert!(!lists_the_department(&p), "it would change nothing for {:?} in {}", p.entity_type, p.rule_set);
    }
}

#[test]
fn b04_the_department_must_be_named() {
    for name in [None, Some("  ".to_string())] {
        let p = Profile { state_department: name, ..under("up", "society") };
        assert!(refused(&p).contains("state department"));
    }
}

#[test]
fn b05_for_any_other_buyer_it_has_no_effect_and_the_engine_says_so() {
    let mut cases = vec![entity("up", "department"), Profile { rule_set: "up".into(), ..minimal() }, minimal()];
    cases.extend(COVERED.map(|kind| entity("central", kind)));
    for plain in cases {
        let ticked = Profile { under_state_department: Some(true), state_department: Some("Department of Lanterns".into()), ..plain.clone() };
        let what = format!("{:?} {}", plain.entity_type, plain.rule_set);
        assert!(says_no_effect(&ticked.review(&data()).notes), "{what}");
        for channel in [Channel::Gem, Channel::OutsideGem] {
            let start = buying(&plain.rule_set, channel, TODAY);
            let result = ticked.apply(&data(), &start).unwrap();
            assert!(says_no_effect(&result.notes), "{what}");
            assert_eq!(findings(&result.project), findings(&applied(&plain, &start)), "{what}");
        }
    }
}

#[test]
fn b06_it_binds_from_the_date_of_the_order() {
    let d = load_with("under-date", "terms.json", |t| {
        let up = t["rule_sets"].as_array_mut().unwrap().iter_mut().find(|s| s["id"] == "up").unwrap();
        up["entities"]["society"]["under_department"]["date"] = json!("2026-06-01");
    });
    for (date, expected) in [("2026-05-31", "suggestion"), ("2026-06-01", "high")] {
        let p = under("up", "society").apply(&d, &buying("up", Channel::Gem, date)).unwrap().project;
        let f = check_terms(&d, &p).unwrap().into_iter().find(|f| f.rule == "PAY-03").unwrap();
        assert_eq!(f.severity, expected, "{date}");
    }
}

#[test]
fn b07_which_bodies_are_covered_is_data() {
    let d = load_with("under-removed", "terms.json", |t| {
        let up = t["rule_sets"].as_array_mut().unwrap().iter_mut().find(|s| s["id"] == "up").unwrap();
        let moved = up["entities"]["society"].as_object_mut().unwrap().remove("under_department").unwrap();
        up["entities"]["psu"].as_object_mut().unwrap().remove("under_department");
        up["entities"]["local_body"]["under_department"] = moved;
    });
    for (kind, expected) in [("society", "suggestion"), ("psu", "suggestion"), ("local_body", "high")] {
        let p = under("up", kind).apply(&d, &buying("up", Channel::Gem, TODAY)).unwrap().project;
        let f = check_terms(&d, &p).unwrap().into_iter().find(|f| f.rule == "PAY-03").unwrap();
        assert_eq!(f.severity, expected, "{kind}");
    }
}

#[test]
fn b07_it_gives_no_more_than_the_state_has_adopted() {
    let d = load_with("under-not-adopted", "terms.json", |t| {
        let up = t["rule_sets"].as_array_mut().unwrap().iter_mut().find(|s| s["id"] == "up").unwrap();
        up["adopts_gfr"] = json!(false);
    });
    let p = under("up", "society").apply(&d, &buying("up", Channel::Gem, TODAY)).unwrap().project;
    let f = check_terms(&d, &p).unwrap().into_iter().find(|f| f.rule == "PAY-03").unwrap();
    assert_eq!(f.severity, "suggestion");
}

#[test]
fn b08_only_a_state_can_have_the_setting_and_its_date_must_be_real() {
    for (name, set, date) in [("central", "central", "2024-11-26"), ("date", "up", "2024-13-01")] {
        let dir = Folder::new(&format!("under-{name}"));
        for f in std::fs::read_dir(data_dir()).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()) {
            std::fs::copy(&f, dir.0.join(f.file_name().unwrap())).unwrap();
        }
        let mut t = table_json("terms.json");
        let set = t["rule_sets"].as_array_mut().unwrap().iter_mut().find(|s| s["id"] == set).unwrap();
        set["entities"]["society"]["under_department"] = json!({"document": "Made-up order", "date": date});
        dir.file("terms.json", t.to_string());
        assert!(Data::load(&dir.0).unwrap_err().contains("under_department"), "{name}");
    }
}

#[test]
fn b09_project_and_profile_must_agree() {
    let refused = |p: &Project| under("up", "society").apply(&data(), p).err().unwrap().contains("State department");
    assert!(refused(&says_under(Some(false), None)));
    assert!(refused(&says_under(Some(true), Some("Department of Wombats"))), "another department");
    // The profile fills in the name that the project leaves out.
    let filled = applied(&under("up", "society"), &says_under(Some(true), None));
    assert_eq!(filled.terms.unwrap().state_department.as_deref(), Some("Department of Lanterns"));
}

/// A UP project of a society that itself says whether a department is over it.
fn says_under(given: Option<bool>, name: Option<&str>) -> Project {
    let mut p = buying("up", Channel::Gem, TODAY);
    let c = p.terms.as_mut().unwrap();
    c.entity_type = Some("society".into());
    c.under_state_department = given;
    c.state_department = name.map(Into::into);
    p
}

#[test]
fn b09_a_project_can_say_it_without_a_profile_but_must_name_the_department() {
    assert_eq!(advance_severity(&says_under(Some(true), Some("Department of Lanterns"))), "high");
    for name in [None, Some(" ")] {
        let p = says_under(Some(true), name);
        assert!(check_terms(&data(), &p).unwrap_err().contains("State department"));
        assert!(securities(&data(), &p).unwrap_err().contains("State department"));
    }
}

#[test]
fn b09_the_projects_own_answer_is_kept_when_the_profile_is_silent() {
    let p = says_under(Some(true), Some("Department of Lanterns"));
    let silent = Profile { rule_set: "up".into(), ..minimal() };
    let result = silent.apply(&data(), &p).unwrap();
    assert_eq!(advance_severity(&result.project), "high");
    // The notes are about the project as filled in, not about the profile alone.
    assert!(result.notes.is_empty(), "{:?}", result.notes);
    let mut other = p.clone();
    other.terms.as_mut().unwrap().entity_type = Some("department".into());
    assert!(says_no_effect(&silent.apply(&data(), &other).unwrap().notes));
}

#[test]
fn naming_a_department_and_saying_there_is_none_is_refused() {
    let p = Profile { under_state_department: Some(false), ..under("up", "society") };
    assert!(refused(&p).contains("state department"));
    assert!(check_terms(&data(), &says_under(Some(false), Some("Department of Lanterns"))).is_err());
}

/// The order that covers these bodies is the one by which the State adopted GFR.
#[test]
fn the_covering_order_in_the_data_is_the_states_adopting_order() {
    let t = table_json("terms.json");
    let up = t["rule_sets"].as_array().unwrap().iter().find(|s| s["id"] == "up").unwrap();
    for kind in COVERED {
        let (covering, adopting) = (&up["entities"][kind]["under_department"], &up["adopts_gfr_source"]);
        assert_eq!(covering["date"], adopting["date"], "{kind}");
        if kind == "local_body" {
            // Covered by the owner's decision, so the source says so and names the order.
            let text = covering["document"].as_str().unwrap();
            assert!(text.starts_with("Owner's decision") && text.ends_with(adopting["document"].as_str().unwrap()), "{text}");
        } else {
            assert_eq!(covering, adopting, "{kind}");
        }
    }
}

#[test]
fn b10_hindi_in_the_departments_name_is_flagged() {
    let p = Profile { state_department: Some(HINDI.into()), ..under("up", "society") };
    let f = p.review(&data()).findings;
    assert_eq!(f.len(), 1);
    assert!(f[0].rule == "R012" && f[0].blocks_publish);
}

#[test]
fn b11_terms_says_when_the_field_in_a_project_file_has_no_effect() {
    let dir = Folder::new("cli-under");
    let mut p = buying("central", Channel::Gem, TODAY);
    assert!(!serde_json::to_string(&p).unwrap().contains("under_state_department"));
    p.terms.as_mut().unwrap().under_state_department = Some(true);
    p.terms.as_mut().unwrap().state_department = Some("Department of Lanterns".into());
    let text = shown(&run(&["terms", &written(&dir, "p.json", &p)]));
    assert!(text.contains("State department") && text.contains("no effect"), "{text}");
}
