//! TASK-017 part 1: what the app asks the engine to do, from the first start to the Word draft.
//! The numbers are those of the task's test table. Every name and figure is made up.
use nivid_engine::desk::Desk;
use nivid_engine::storage::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("nivid desk-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    fn store(&self) -> PathBuf {
        self.0.join("store")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Stands for a Windows account.
struct Account(u8);

impl Guard for Account {
    fn protect(&self, key: &[u8]) -> Result<Vec<u8>, String> {
        Ok(std::iter::once(self.0).chain(key.iter().map(|b| b ^ self.0)).collect())
    }

    fn open(&self, kept: &[u8]) -> Result<Vec<u8>, String> {
        match kept.split_first() {
            Some((who, rest)) if *who == self.0 => Ok(rest.iter().map(|b| b ^ self.0).collect()),
            _ => Err("This is the key of another account.".into()),
        }
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn desk_of(store: &Path, who: u8) -> Desk {
    Desk::new(&root().join("data"), &root().join("licences"), store, Box::new(Account(who))).unwrap()
}

fn ask(d: &mut Desk, name: &str, with: Value) -> Result<Value, String> {
    d.call(json!({"name": name, "with": with}))
}

fn ok(d: &mut Desk, name: &str, with: Value) -> Value {
    ask(d, name, with.clone()).unwrap_or_else(|e| panic!("{name} {with}: {e}"))
}

/// The parts of the code that the first start asks for.
fn typed(made: &Value) -> Value {
    let code = made["code"].as_str().unwrap();
    made["ask"].as_array().unwrap().iter().map(|n| json!(code.split('-').nth(n.as_u64().unwrap() as usize - 1).unwrap().to_lowercase())).collect()
}

fn ready(store: &Path) -> Desk {
    let mut d = desk_of(store, 7);
    let made = ok(&mut d, "begin", json!(null));
    ok(&mut d, "confirm", json!({"typed": typed(&made)}));
    d
}

const ANSWERS: [(&str, &str); 14] = [
    ("what", "Office chairs for a training hall"), ("kind", "goods"), ("rule_set", "central"), ("entity_type", "department"), ("date", "2026-12-30"), ("quantity", "1,200"), ("value_cr", "0.9"),
    ("on_gem", "yes"), ("item_class", "other"), ("frequency", "once"), ("sanctioned", "yes"), ("ra", "no"), ("one_make", "no"), ("delivery_days", "60"),
];

fn answered(d: &mut Desk) -> String {
    let p = ok(d, "new_project", json!({"title": "Chairs for the training hall"}));
    for (question, value) in ANSWERS {
        ok(d, "answer", json!({"question": question, "value": value}));
    }
    ok(d, "answer", json!({"question": "parts", "value": ["installation"]}));
    p["id"].as_str().unwrap().to_string()
}

fn field<'a>(p: &'a Value, slot: &str) -> &'a Value {
    let all = ["open", "done", "filled", "optional"].iter().flat_map(|k| p["blanks"][k].as_array().unwrap());
    all.into_iter().find(|f| f["slot"] == slot).unwrap_or_else(|| panic!("no blank {slot}"))
}

fn files(at: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    for f in std::fs::read_dir(at).into_iter().flatten().flatten() {
        if f.path().is_dir() { out.extend(files(&f.path())) } else { out.push((f.path(), std::fs::read(f.path()).unwrap())) }
    }
    out
}

fn cli(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_nivid-engine")).arg("--data").arg(root().join("data")).args(args).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

// 2
#[test]
fn the_code_is_given_once_and_stands_in_no_file() {
    let f = Folder::new("code");
    let mut d = desk_of(&f.store(), 7);
    assert_eq!(ok(&mut d, "start", json!(null))["state"], "new");
    let made = ok(&mut d, "begin", json!(null));
    let code = made["code"].as_str().unwrap().to_string();
    assert_eq!(code.split('-').count(), 8);
    let wrong = ask(&mut d, "confirm", json!({"typed": ["0000", "0000"]})).unwrap_err();
    assert!(!wrong.contains(&code) && !wrong.contains(&code[..4]), "{wrong}");
    ok(&mut d, "confirm", json!({"typed": typed(&made)}));
    let start = ok(&mut d, "start", json!(null));
    assert_eq!(start["state"], "ready");
    assert!(!start.to_string().contains(&code[..9]));
    // A second code for a storage in use is never made.
    assert!(ask(&mut d, "begin", json!(null)).is_err());
    let id = ok(&mut d, "new_project", json!({"title": "Any"}))["id"].clone();
    drop(d);
    for (name, bytes) in files(&f.0) {
        for part in [code.clone(), code.replace('-', "")] {
            assert!(!bytes.windows(part.len()).any(|w| w.eq_ignore_ascii_case(part.as_bytes())), "{}", name.display());
        }
    }
    // Another account needs the code, and it works.
    let mut other = desk_of(&f.store(), 9);
    assert_eq!(ok(&mut other, "start", json!(null))["state"], "locked");
    assert!(ask(&mut other, "projects", json!(null)).is_err());
    assert!(ask(&mut other, "unlock", json!({"code": "AAAA"})).is_err());
    ok(&mut other, "unlock", json!({"code": code}));
    assert_eq!(ok(&mut other, "projects", json!(null))[0]["id"], id);
}

// 3
#[test]
fn a_code_that_was_not_confirmed_is_replaced_and_no_project_exists_before() {
    let f = Folder::new("again");
    let mut d = desk_of(&f.store(), 7);
    let first = ok(&mut d, "begin", json!(null));
    assert!(ask(&mut d, "new_project", json!({"title": "Too early"})).is_err());
    drop(d);
    let mut d = desk_of(&f.store(), 7);
    assert_eq!(ok(&mut d, "start", json!(null))["state"], "unconfirmed");
    assert!(ask(&mut d, "new_project", json!({"title": "Too early"})).is_err());
    assert!(ask(&mut d, "confirm", json!({"typed": typed(&first)})).is_err());
    let second = ok(&mut d, "begin", json!(null));
    assert_ne!(first["code"], second["code"]);
    ok(&mut d, "confirm", json!({"typed": typed(&second)}));
    assert_eq!(ok(&mut d, "projects", json!(null)), json!([]));
    drop(d);
    assert_eq!(ok(&mut desk_of(&f.store(), 7), "start", json!(null))["state"], "ready");
}

// 4
#[test]
fn the_app_and_the_command_line_say_the_same() {
    let f = Folder::new("same");
    let mut d = ready(&f.store());
    let id = answered(&mut d);
    ok(&mut d, "set", json!({"slot": "emd_percent", "value": "2"}));
    ok(&mut d, "set", json!({"slot": "warranty_period", "value": "36"}));
    ok(&mut d, "save_item", json!({"name": "Office chair", "quantity": "1200", "library": "chair", "confirmed": true}));
    ok(&mut d, "save_department", json!({"profile": {"name": "Department of Tests", "rule_set": "central", "entity_type": "department", "officers": [{"designation": "Director", "signs": true}]}}));
    let view = ok(&mut d, "project", json!(null));
    assert_eq!(view["problem"], Value::Null, "{}", view["problem"]);
    let word = f.0.join("app.docx");
    ok(&mut d, "check", json!(null));
    d.save_word(&word, false).unwrap();
    drop(d);

    let s = Storage::open(&f.store(), &Account(7)).unwrap();
    let (project, profile) = (f.0.join("project.json"), f.0.join("profile.json"));
    std::fs::write(&project, s.project(&id).unwrap().to_string()).unwrap();
    std::fs::write(&profile, json!(s.profile(&s.profiles().unwrap()[0].id).unwrap().0).to_string()).unwrap();
    let [project, profile] = [&project, &profile].map(|p| p.to_str().unwrap());
    let same: Value = serde_json::from_str(&cli(&["draft", project, "--profile", profile, "--json"])).unwrap();
    let list = |v: &Value, key: &str| -> Vec<String> { v.as_array().unwrap().iter().map(|x| x[key].as_str().unwrap().to_string()).collect() };
    let mut open = list(&view["blanks"]["open"], "label");
    open.extend(list(&view["blanks"]["elsewhere"], "label"));
    let mut want = list(&same["draft"]["missing"], "label");
    open.sort();
    want.sort();
    assert_eq!(open, want);
    assert!(!want.is_empty());
    let terms: Value = serde_json::from_str(&cli(&["terms", project, "--profile", profile, "--json"])).unwrap();
    for (n, s) in terms["securities"].as_array().unwrap().iter().enumerate() {
        assert_eq!(view["figures"]["securities"][n]["name"], if s["topic"] == "emd" { "EMD" } else { "PBG" });
        assert_eq!(view["figures"]["securities"][n]["verified"], s["verified"]);
    }
    let by_cli = f.0.join("cli.docx");
    cli(&["draft", project, "--profile", profile, "--word", by_cli.to_str().unwrap()]);
    let text = |p: &Path| word_text(&std::fs::read(p).unwrap());
    assert_eq!(text(&word), text(&by_cli));
}

fn word_text(bytes: &[u8]) -> Vec<String> {
    let doc = nivid_engine::word::Document::read(bytes).unwrap();
    let mut out: Vec<String> = doc.text().lines().map(String::from).collect();
    out.extend(doc.comments().iter().map(|c| c.text.clone()));
    out
}

// 5
#[test]
fn every_answer_is_still_there_after_the_window_closed() {
    let f = Folder::new("close");
    let mut d = ready(&f.store());
    let id = answered(&mut d);
    ok(&mut d, "set", json!({"slot": "warranty_period", "value": 24}));
    let before = ok(&mut d, "project", json!(null));
    drop(d);
    let mut d = desk_of(&f.store(), 7);
    let after = ok(&mut d, "open_project", json!({"id": id}));
    assert_eq!(before, after);
    assert_eq!(field(&after, "warranty_period")["value"], "24");
    // Typing makes one version for each time that the project is opened, not one for each answer.
    ok(&mut d, "set", json!({"slot": "warranty_period", "value": 36}));
    ok(&mut d, "set", json!({"slot": "warranty_period", "value": 48}));
    drop(d);
    let s = Storage::open(&f.store(), &Account(7)).unwrap();
    assert_eq!(s.versions(&id).unwrap().len(), 2);
    assert_eq!(s.project_version(&id, 1).unwrap()["warranty_months"], 24);
    assert_eq!(s.project(&id).unwrap()["warranty_months"], 48);
}

#[test]
fn a_version_that_another_window_saved_is_not_written_over() {
    let f = Folder::new("two");
    let mut d = ready(&f.store());
    let id = ok(&mut d, "new_project", json!({"title": "Two windows"}))["id"].as_str().unwrap().to_string();
    let theirs = json!({"value_cr": 3, "document": {"values": {"bid_title": "Two windows"}}});
    Storage::open(&f.store(), &Account(7)).unwrap().save_project(Some(&id), &theirs).unwrap();
    ok(&mut d, "answer", json!({"question": "what", "value": "Chairs"}));
    let s = Storage::open(&f.store(), &Account(7)).unwrap();
    assert_eq!(s.versions(&id).unwrap().len(), 3);
    assert_eq!(s.project_version(&id, 2).unwrap(), theirs);
}

// 6
#[test]
fn an_answer_that_is_not_allowed_changes_nothing() {
    let f = Folder::new("refuse");
    let mut d = ready(&f.store());
    answered(&mut d);
    let before = ok(&mut d, "project", json!(null));
    for (question, value) in [("date", json!("2026-02-31")), ("quantity", json!("-4")), ("quantity", json!("many")), ("value_cr", json!("0")), ("kind", json!("nothing")), ("ra", json!("perhaps")), ("delivery_days", json!("0"))] {
        let e = ask(&mut d, "answer", json!({"question": question, "value": value})).unwrap_err();
        assert!(!e.is_empty() && !e.contains("serde") && !e.contains("expected"), "{question}: {e}");
    }
    for (slot, value) in [("emd_percent", json!("150")), ("warranty_period", json!("-1")), ("warranty_period", json!("two")), ("ra_enabled", json!("maybe"))] {
        let e = ask(&mut d, "set", json!({"slot": slot, "value": value})).unwrap_err();
        assert!(!e.contains("expected") && !e.contains("invalid type"), "{slot}: {e}");
    }
    assert!(ask(&mut d, "set", json!({"slot": "no_such_blank", "value": "x"})).is_err());
    assert!(ask(&mut d, "save_item", json!({"name": "Chair | table", "quantity": "2"})).is_err());
    assert!(ask(&mut d, "save_item", json!({"name": "Chair", "quantity": "none"})).is_err());
    assert_eq!(ok(&mut d, "project", json!(null)), before);
    // Only the named functions can be called.
    assert!(ask(&mut d, "delete_everything", json!(null)).is_err());
}

// 7
#[test]
fn a_rule_that_is_not_verified_never_shows_a_citation() {
    let f = Folder::new("sources");
    let mut d = ready(&f.store());
    answered(&mut d);
    let view = ok(&mut d, "project", json!(null));
    let mut seen = 0;
    let figures = &view["figures"];
    let rows = figures["securities"].as_array().unwrap().iter().chain(view["blanks"]["filled"].as_array().unwrap());
    for row in rows.filter(|r| r["verified"] == false) {
        assert_eq!(row["source"], "Not verified yet", "{row}");
        seen += 1;
    }
    let found = ok(&mut d, "check", json!(null));
    let routes = view["route"]["routes"].as_array().unwrap().iter().flat_map(|r| r["rules"].as_array().unwrap());
    for x in found["findings"].as_array().unwrap().iter().chain(routes) {
        let source = x["source"].as_str().unwrap();
        assert!(x["verified"] == true || !source.contains("para") || source.starts_with("Suggestion"), "{x}");
        seen += usize::from(source == "Not verified yet");
    }
    assert!(seen > 2);
}

// 8, 9 and 16
#[test]
fn a_word_file_is_written_whole_or_not_at_all() {
    let f = Folder::new("word");
    let mut d = ready(&f.store());
    let id = answered(&mut d);
    let folder = f.0.join("Bid papers \u{0915}\u{0941}\u{0930}\u{094d}\u{0938}\u{0940}");
    std::fs::create_dir(&folder).unwrap();
    let to = folder.join("Draft \u{0916}.docx");
    d.save_word(&to, false).unwrap();
    let first = std::fs::read(&to).unwrap();
    // One that is there is replaced only after the question.
    assert!(d.save_word(&to, false).unwrap_err().contains("already there"));
    assert_eq!(std::fs::read(&to).unwrap(), first);
    ok(&mut d, "set", json!({"slot": "warranty_period", "value": "24"}));
    d.save_word(&to, true).unwrap();
    assert_ne!(std::fs::read(&to).unwrap(), first);
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "something was left behind");
    // A folder that is not there, or a name that is a folder.
    let before = ok(&mut d, "project", json!(null));
    assert!(d.save_word(&f.0.join("nowhere").join("a.docx"), false).is_err());
    let is_folder = folder.join("taken.docx");
    std::fs::create_dir(&is_folder).unwrap();
    std::fs::write(is_folder.join("mine.txt"), "mine").unwrap();
    assert!(d.save_word(&is_folder, true).is_err());
    assert_eq!(std::fs::read(is_folder.join("mine.txt")).unwrap(), b"mine");
    assert_eq!(ok(&mut d, "project", json!(null)), before);
    // The record of each file is in the storage, with its project.
    drop(d);
    let s = Storage::open(&f.store(), &Account(7)).unwrap();
    let kept = s.record(&marks(&to, &std::fs::read(&to).unwrap()).unwrap()).unwrap().expect("a record");
    assert_eq!(kept.project, Some(id));
}

#[cfg(windows)]
#[test]
fn a_file_that_word_has_open_stays_as_it_is() {
    use std::os::windows::fs::OpenOptionsExt;
    let f = Folder::new("busy");
    let mut d = ready(&f.store());
    answered(&mut d);
    let to = f.0.join("busy.docx");
    d.save_word(&to, false).unwrap();
    let before = std::fs::read(&to).unwrap();
    // Word lets others read, but not write or delete.
    let word = std::fs::OpenOptions::new().read(true).write(true).share_mode(1).open(&to).unwrap();
    assert!(d.save_word(&to, true).unwrap_err().contains("open in another program"));
    drop(word);
    assert_eq!(std::fs::read(&to).unwrap(), before);
}

#[cfg(unix)]
#[test]
fn a_folder_that_cannot_be_written_gives_a_clear_message() {
    use std::os::unix::fs::PermissionsExt;
    let f = Folder::new("readonly");
    let mut d = ready(&f.store());
    answered(&mut d);
    let folder = f.0.join("locked");
    std::fs::create_dir(&folder).unwrap();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o500)).unwrap();
    let e = d.save_word(&folder.join("a.docx"), false).unwrap_err();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert!(e.contains("cannot be written"), "{e}");
}

// 11
#[test]
fn a_damaged_storage_is_never_written_over() {
    let f = Folder::new("damaged");
    drop(ready(&f.store()));
    let file = f.store().join(STORAGE_FILE);
    let whole = std::fs::read(&file).unwrap();
    let mut bad = whole.clone();
    bad[5000..5100].fill(0);
    std::fs::write(&file, &bad).unwrap();
    let mut d = desk_of(&f.store(), 7);
    let start = ok(&mut d, "start", json!(null));
    assert_eq!(start["state"], "broken");
    assert!(start["message"].as_str().unwrap().contains("damaged"));
    assert!(ask(&mut d, "begin", json!(null)).is_err());
    assert!(ask(&mut d, "new_project", json!({"title": "No"})).is_err());
    assert_eq!(std::fs::read(&file).unwrap(), bad);
    // Without its main file, it is not taken for a first start.
    std::fs::remove_file(&file).unwrap();
    let mut d = desk_of(&f.store(), 7);
    assert_eq!(ok(&mut d, "start", json!(null))["state"], "broken");
    assert!(ask(&mut d, "begin", json!(null)).is_err());
    // Trying again after the file is back works without a new start of the app.
    std::fs::write(&file, &whole).unwrap();
    assert_eq!(ok(&mut d, "start", json!(null))["state"], "ready");
}

// 13
#[test]
fn text_that_looks_like_a_program_stays_text() {
    let f = Folder::new("html");
    let mut d = ready(&f.store());
    let text = "Chairs <img src=x onerror=alert(1)> & \"tables\"";
    let id = ok(&mut d, "new_project", json!({"title": text}))["id"].clone();
    assert_eq!(ok(&mut d, "projects", json!(null))[0]["title"], text);
    for (question, value) in ANSWERS {
        ok(&mut d, "answer", json!({"question": question, "value": value}));
    }
    let to = f.0.join("text.docx");
    d.save_word(&to, false).unwrap();
    assert!(word_text(&std::fs::read(&to).unwrap()).iter().any(|l| l.contains(text)));
    ok(&mut d, "delete_project", json!({"id": id}));
    assert_eq!(ok(&mut d, "projects", json!(null)), json!([]));
    assert!(ask(&mut d, "project", json!(null)).is_err());
}

#[test]
fn only_questions_that_are_still_needed_are_shown() {
    let f = Folder::new("needed");
    let mut d = ready(&f.store());
    ok(&mut d, "save_department", json!({"profile": {"name": "Department of Tests", "rule_set": "central", "entity_type": "department"}}));
    let p = ok(&mut d, "new_project", json!({"title": "Chairs"}));
    let ids = |p: &Value| -> Vec<String> { p["questions"].as_array().unwrap().iter().map(|q| q["id"].as_str().unwrap().to_string()).collect() };
    // The department has answered these two.
    assert!(!ids(&p).contains(&"rule_set".to_string()) && !ids(&p).contains(&"entity_type".to_string()));
    assert!(!ids(&p).contains(&"item_class".to_string()));
    let p = ok(&mut d, "answer", json!({"question": "kind", "value": "goods"}));
    assert!(ids(&p).contains(&"item_class".to_string()));
    // An answer stays on the page, so that it can be changed or taken back.
    assert!(p["questions"].as_array().unwrap().iter().any(|q| q["id"] == "kind" && q["value"] == "goods"));
    let p = ok(&mut d, "answer", json!({"question": "kind", "value": null}));
    assert!(!ids(&p).contains(&"item_class".to_string()));
}

#[test]
fn a_new_answer_that_closes_the_chosen_route_takes_the_suggested_one() {
    let f = Folder::new("route");
    let mut d = ready(&f.store());
    answered(&mut d);
    let p = ok(&mut d, "answer", json!({"question": "on_gem", "value": "no"}));
    let outside = p["route"]["routes"].as_array().unwrap().iter().find(|r| r["channel"] == "outside_gem").expect("a route outside GeM")["id"].clone();
    let p = ok(&mut d, "choose_route", json!({"id": outside}));
    assert_eq!(p["route"]["chosen"], outside);
    let p = ok(&mut d, "answer", json!({"question": "on_gem", "value": "yes"}));
    assert_eq!(p["route"]["chosen"], p["route"]["suggested"]);
    assert_eq!(p["route"]["reset"], true);
}

#[test]
fn taking_an_answer_back_asks_for_it_again() {
    let f = Folder::new("back");
    let mut d = ready(&f.store());
    answered(&mut d);
    assert_eq!(ok(&mut d, "project", json!(null))["can_draft"], true);
    let p = ok(&mut d, "answer", json!({"question": "value_cr", "value": ""}));
    assert_eq!(p["can_draft"], false);
    assert!(d.save_word(&f.0.join("no.docx"), false).is_err());
    assert_eq!(ok(&mut d, "answer", json!({"question": "value_cr", "value": "0.9"}))["can_draft"], true);
}

#[test]
fn items_come_from_the_library_or_from_the_officer() {
    let f = Folder::new("items");
    let mut d = ready(&f.store());
    answered(&mut d);
    let library = ok(&mut d, "library", json!(null));
    assert!(library["groups"].as_array().unwrap().iter().flat_map(|g| g["items"].as_array().unwrap()).any(|i| i["id"] == "ups" || i["id"] == "online_ups"));
    let p = ok(&mut d, "save_item", json!({"name": "UPS", "quantity": "4", "library": "online_ups"}));
    let item = &p["items"][0];
    assert_eq!((item["name"].as_str(), item["confirmed"].as_bool()), (Some("UPS"), Some(false)));
    let line = item["lines"][0]["id"].as_str().unwrap().to_string();
    let p = ok(&mut d, "save_item", json!({"old": "UPS", "name": "UPS for the server room", "quantity": "5", "library": "online_ups", "confirmed": true, "leave_out": [line], "rows": [{"label": "Colour", "value": "Black"}, {"label": "Weight", "compare": "at_most", "unit": "kg", "value": "80"}]}));
    assert_eq!(p["items"].as_array().unwrap().len(), 1);
    let item = &p["items"][0];
    assert_eq!((&item["name"], &item["quantity"], &item["confirmed"], &item["lines"][0]["used"]), (&json!("UPS for the server room"), &json!("5"), &json!(true), &json!(false)));
    assert_eq!(item["rows"][1]["value"], "80");
    ok(&mut d, "save_item", json!({"name": "Bench", "quantity": "12"}));
    assert!(ask(&mut d, "save_item", json!({"name": "Bench", "quantity": "3"})).unwrap_err().contains("Bench"));
    let p = ok(&mut d, "remove_item", json!({"name": "Bench"}));
    assert_eq!(p["items"].as_array().unwrap().len(), 1);
}

#[test]
fn the_department_keeps_its_logo_and_its_usual_answers() {
    let f = Folder::new("department");
    let mut d = ready(&f.store());
    assert_eq!(ok(&mut d, "department", json!(null))["profile"], Value::Null);
    assert!(ask(&mut d, "save_department", json!({"profile": {"name": "", "rule_set": "central"}})).unwrap_err().contains("name"));
    let v = ok(&mut d, "save_department", json!({"profile": {"name": "Department of Tests", "rule_set": "central", "office": "", "officers": [{"designation": "Director", "name": "Officer Example", "signs": true}, {"designation": "Clerk"}]}}));
    assert!(v["missing"].as_array().unwrap().contains(&json!("Office")));
    let officers = v["profile"]["officers"].as_array().unwrap();
    assert!(officers[0]["signs"] == true && officers[1]["signs"] == false);
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    assert!(d.set_logo(b"GIF89a").is_err());
    png.extend([0; 40]);
    let v = d.set_logo(&png).unwrap();
    assert!(v["logo"].as_str().unwrap().starts_with("data:image/png;base64,"));
    answered(&mut d);
    ok(&mut d, "set", json!({"slot": "payment_days", "value": "30"}));
    let p = ok(&mut d, "remember", json!({"slot": "payment_days"}));
    assert_eq!(field(&p, "payment_days")["remembered"], true);
    let v = ok(&mut d, "department", json!(null));
    assert_eq!(v["usual"][0]["slot"], "payment_days");
    assert!(v["logo"].is_string());
    let v = ok(&mut d, "forget_usual", json!({"slot": "payment_days"}));
    assert_eq!(v["usual"], json!([]));
    // A change on the page keeps what the page does not show.
    let mut p = v["profile"].clone();
    p["address"] = json!("1 Example Road");
    let v = ok(&mut d, "save_department", json!({"profile": p}));
    assert_eq!((v["profile"]["address"].as_str(), v["logo"].is_string()), (Some("1 Example Road"), true));
    assert_eq!(ok(&mut d, "remove_logo", json!(null))["logo"], Value::Null);
}

#[test]
fn the_about_page_has_the_dates_and_every_licence_text() {
    let f = Folder::new("about");
    let mut d = desk_of(&f.store(), 7);
    let about = ok(&mut d, "about", json!(null));
    assert!(about["rules"].as_array().unwrap().iter().any(|r| r["name"] == "terms" && r["date"].as_str().unwrap().len() == 10));
    let names: Vec<&str> = about["licences"].as_array().unwrap().iter().map(|n| n.as_str().unwrap()).collect();
    assert!(names.contains(&"SQLCipher") && names.contains(&"OpenSSL"), "{names:?}");
    for n in &names {
        assert!(ok(&mut d, "licence", json!({"name": n})).as_str().unwrap().len() > 100, "{n}");
    }
    assert!(ask(&mut d, "licence", json!({"name": "../data/terms"})).is_err());
}

// The findings of the first review.
#[test]
fn a_department_that_disagrees_with_the_project_never_locks_it() {
    let f = Folder::new("disagree");
    for (rule_set, entity) in [("central", "psu"), ("up", "department"), ("up", "psu")] {
        let mut d = ready(&f.0.join(format!("{rule_set} {entity}")));
        ok(&mut d, "new_project", json!({"title": "Chairs"}));
        for (question, value) in ANSWERS {
            ok(&mut d, "answer", json!({"question": question, "value": value}));
        }
        let saved = ask(&mut d, "save_department", json!({"profile": {"name": "Department of Examples", "rule_set": rule_set, "entity_type": entity}}));
        assert!(saved.is_ok(), "{saved:?}");
        let p = ok(&mut d, "project", json!(null));
        assert!(!p["problem"].is_null(), "{rule_set} {entity}");
        let asked: Vec<&str> = p["questions"].as_array().unwrap().iter().map(|q| q["id"].as_str().unwrap()).collect();
        assert!(asked.contains(&"rule_set") && asked.contains(&"entity_type") && asked.contains(&"what"), "{asked:?}");
        // Another answer still works, and a wrong one is still refused.
        ok(&mut d, "answer", json!({"question": "quantity", "value": "900"}));
        assert!(ask(&mut d, "answer", json!({"question": "date", "value": "2026-02-31"})).is_err());
        ok(&mut d, "answer", json!({"question": "rule_set", "value": rule_set}));
        let p = ok(&mut d, "answer", json!({"question": "entity_type", "value": entity}));
        assert!(p["problem"].is_null(), "{}", p["problem"]);
        assert!(!p["route"]["routes"].as_array().unwrap().is_empty());
    }
}

#[test]
fn a_project_from_the_command_line_keeps_its_route_until_the_questions_give_one() {
    let f = Folder::new("from-cli");
    let mut d = ready(&f.store());
    let id = answered(&mut d);
    drop(d);
    // As the command line saves it: without the answers of the first questions.
    let mut s = Storage::open(&f.store(), &Account(7)).unwrap();
    let mut value = s.project(&id).unwrap();
    value.as_object_mut().unwrap().remove("intake");
    s.save_project(Some(&id), &value).unwrap();
    drop(s);
    let mut d = desk_of(&f.store(), 7);
    assert_eq!(ok(&mut d, "open_project", json!({"id": id}))["can_draft"], true);
    let p = ok(&mut d, "answer", json!({"question": "what", "value": "Chairs for the hall"}));
    assert_eq!(p["can_draft"], true);
    assert!(!p["figures"].is_null());
}

#[test]
fn half_an_adopting_order_gets_its_own_message() {
    let f = Folder::new("order");
    let mut d = ready(&f.store());
    for (document, date, word) in [("Order 12", "", "date"), ("", "2026-04-01", "document")] {
        let e = ask(&mut d, "save_department", json!({"profile": {"name": "A", "rule_set": "central", "gfr_adoption": {"document": document, "date": date}}})).unwrap_err();
        assert!(e.contains(word), "{e}");
    }
}

#[test]
fn a_blank_never_shows_the_name_of_a_formula_or_a_row() {
    let f = Folder::new("names");
    let mut d = ready(&f.store());
    answered(&mut d);
    let p = ok(&mut d, "project", json!(null));
    for x in p["blanks"]["filled"].as_array().unwrap() {
        let source = x["source"].as_str().unwrap_or_default();
        assert!(!source.contains('_') && (x["origin"] != "formula" || x["verified"] == false || source.is_empty()), "{x}");
    }
}

#[test]
fn a_part_of_the_document_is_changed_alone() {
    let f = Folder::new("parts");
    let mut d = ready(&f.store());
    answered(&mut d);
    ok(&mut d, "set_module", json!({"id": "training", "on": true}));
    let p = ok(&mut d, "set_module", json!({"id": "installation", "on": false}));
    let on: Vec<&Value> = p["modules"].as_array().unwrap().iter().filter(|m| m["on"] == true).map(|m| &m["id"]).collect();
    assert_eq!(on, ["training"]);
    assert!(ask(&mut d, "set_module", json!({"id": "nothing", "on": true})).is_err());
}
