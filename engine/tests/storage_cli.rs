//! TASK-016: the storage from the command line, and reviews that keep their record in it.
use serde_json::json;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

struct Desk {
    dir: PathBuf,
    code: String,
}

impl Drop for Desk {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn project() -> String {
    json!({"value_cr": 48.7531, "quantity": 120, "items": {"item a": 120}, "warranty_months": 36, "modules": ["installation"],
        "terms": {"rule_set": "central", "channel": "gem", "method": "bid", "bid_date": "2026-12-30"},
        "document": {"type": "goods", "values": {"bid_title": "Secret laboratory"}}}).to_string()
}

impl Desk {
    /// A folder with a storage and a project file.
    fn new(name: &str) -> Desk {
        let dir = std::env::temp_dir().join(format!("nivid-storage-cli-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("p.json"), project()).unwrap();
        let mut desk = Desk { dir, code: String::new() };
        let out = desk.ok(&["--store", "s", "store", "new"], &[]);
        desk.code = out.lines().map(str::trim).find(|l| l.split('-').count() == 8).expect("the recovery code").to_string();
        desk
    }

    /// The program. On Windows the account opens the storage; elsewhere the code is asked for first.
    fn run(&self, args: &[&str], typed: &[&str]) -> (i32, String) {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
        let mut p = Command::new(env!("CARGO_BIN_EXE_nivid-engine")).current_dir(&self.dir).arg("--data").arg(data).args(args)
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let code = if cfg!(windows) || args.contains(&"new") || args.contains(&"recover") { vec![] } else { vec![self.code.as_str()] };
        // A program that asks for less has closed its input already.
        let _ = p.stdin.take().unwrap().write_all(code.iter().chain(typed).map(|l| format!("{l}\n")).collect::<String>().as_bytes());
        let out = p.wait_with_output().unwrap();
        (out.status.code().unwrap(), String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr))
    }

    fn ok(&self, args: &[&str], typed: &[&str]) -> String {
        let (code, text) = self.run(args, typed);
        assert_eq!(code, 0, "{args:?}: {text}");
        text
    }

    fn save(&self) -> String {
        let text = self.ok(&["--store", "s", "store", "save", "p.json"], &[]);
        text.strip_prefix("Saved as ").unwrap().split('.').next().unwrap().to_string()
    }
}

/// The lines that say what was found and decided, without names of files.
fn findings(text: &str) -> Vec<String> {
    text.lines().filter(|l| !l.contains("Written to") && !l.contains("record of this review") && !l.contains("belongs to no project")).map(str::to_string).collect()
}

#[test]
fn projects_can_be_saved_listed_opened_and_deleted() {
    let d = Desk::new("crud");
    let id = d.save();
    let list = d.ok(&["--store", "s", "store", "list"], &[]);
    assert!(list.contains(&id) && list.contains("Secret laboratory"), "{list}");
    assert!(d.ok(&["--store", "s", "store", "open", &id], &[]).contains("48.7531"));
    d.ok(&["--store", "s", "store", "open", &id, "--out", "out.json"], &[]);
    let back: serde_json::Value = serde_json::from_slice(&std::fs::read(d.dir.join("out.json")).unwrap()).unwrap();
    assert_eq!(back, serde_json::from_str::<serde_json::Value>(&project()).unwrap());
    // Never over a file that is there.
    assert_eq!(d.run(&["--store", "s", "store", "open", &id, "--out", "out.json"], &[]).0, 2);
    d.ok(&["--store", "s", "store", "delete", &id], &[]);
    assert_eq!(d.run(&["--store", "s", "store", "open", &id], &[]).0, 2);
    std::fs::write(d.dir.join("bad.json"), r#"{"budget": Secret laboratory}"#).unwrap();
    let (code, text) = d.run(&["--store", "s", "store", "save", "bad.json"], &[]);
    assert!(code == 2 && !text.contains("Secret"), "{text}");
}

#[test]
fn backup_restore_and_recovery_ask_for_the_secret() {
    let d = Desk::new("backup");
    let id = d.save();
    let words = "river lamp seven clouds";
    let (code, text) = d.run(&["--store", "s", "store", "backup", "b"], &[words, "river lamp seven cloud"]);
    assert!(code == 2 && !d.dir.join("b").exists() && !text.contains(words), "{text}");
    let text = d.ok(&["--store", "s", "store", "backup", "b", "--only", &id], &[words, words]);
    assert!(!text.contains(words) && !text.contains(&d.code), "{text}");
    d.ok(&["--store", "s", "store", "delete", &id], &[]);
    let (code, text) = d.run(&["--store", "s", "store", "restore", "b"], &["not the password"]);
    assert!(code == 2 && !text.contains("not the password"), "{text}");
    assert!(d.ok(&["--store", "s", "store", "restore", "b"], &[words]).contains("1 project(s)"));
    let (code, text) = d.run(&["--store", "s", "store", "recover"], &["AAAA-BBBB"]);
    assert!(code == 2 && !text.contains("AAAA"), "{text}");
    d.ok(&["--store", "s", "store", "recover"], &[&d.code.to_lowercase()]);
    // They are never an argument.
    for command in ["new", "backup", "restore", "recover"] {
        let help = d.run(&["store", command, "--help"], &[]).1;
        assert!(!help.contains("--password") && !help.contains("--code"), "{help}");
    }
}

#[test]
fn t17_t18_a_review_keeps_its_record_in_the_storage() {
    let d = Desk::new("review");
    let id = d.save();
    let inside = ["--store", "s", "--store-project", id.as_str()];
    let with = |args: &[&'static str]| -> Vec<&str> { inside.iter().copied().chain(args.iter().copied()).collect() };
    // The same steps with the record beside the file, and in the storage.
    let plain = d.ok(&["draft", "p.json", "--word", "a.docx"], &[]);
    let kept = d.ok(&with(&["draft", "p.json", "--word", "b.docx"]), &[]);
    assert_eq!(findings(&plain), findings(&kept));
    assert!(d.dir.join("a.nivid.json").exists() && !d.dir.join("b.nivid.json").exists());
    let plain = d.ok(&["summary", "a.docx"], &[]);
    let kept = d.ok(&["--store", "s", "summary", "b.docx"], &[]);
    assert_eq!(findings(&plain), findings(&kept));
    assert!(!kept.contains("record of the review is missing"), "{kept}");
    // The file copy finds its record under another name too.
    std::fs::rename(d.dir.join("b.docx"), d.dir.join("c.docx")).unwrap();
    d.ok(&["--store", "s", "review", "c.docx", "--out", "c2.docx"], &[]);
    // A final draft has no id of Nivid. Its place finds the record.
    let plain = d.ok(&["publish", "a.docx", "--final-draft", "--out", "af.docx"], &[]);
    let kept = d.ok(&["--store", "s", "publish", "c2.docx", "--final-draft", "--out", "bf.docx"], &[]);
    assert_eq!(findings(&plain), findings(&kept));
    assert_eq!(findings(&d.ok(&["summary", "af.docx"], &[])), findings(&d.ok(&["--store", "s", "summary", "bf.docx"], &[])));
    let beside: Vec<String> = std::fs::read_dir(&d.dir).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).filter(|n| n.ends_with(".nivid.json")).collect();
    assert_eq!(beside.len(), 2, "only those of the plain steps: {beside:?}");
    // Moved, it is still found.
    std::fs::rename(d.dir.join("bf.docx"), d.dir.join("moved.docx")).unwrap();
    assert!(!d.ok(&["--store", "s", "summary", "moved.docx"], &[]).contains("no record"));
    // Two drafts of the same text have a record each.
    let twin = d.save();
    d.ok(&["--store", "s", "--store-project", &twin, "draft", "p.json", "--word", "t.docx"], &[]);
    d.ok(&["--store", "s", "store", "delete", &twin], &[]);
    assert!(!d.ok(&["--store", "s", "summary", "c.docx", "--out", "c-again.docx"], &[]).contains("no record"));
    // Another storage does not have the record, and says so.
    let other = Desk::new("review-other");
    std::fs::copy(d.dir.join("c2.docx"), other.dir.join("c2.docx")).unwrap();
    std::fs::copy(d.dir.join("moved.docx"), other.dir.join("final.docx")).unwrap();
    assert!(other.ok(&["--store", "s", "summary", "final.docx"], &[]).contains("no record"));
    let text = other.ok(&["--store", "s", "summary", "c2.docx"], &[]);
    assert!(text.contains("no record") && text.contains("record of the review is missing"), "{text}");
    // The records go with the project.
    d.ok(&["--store", "s", "store", "delete", &id], &[]);
    let text = d.ok(&["--store", "s", "summary", "c2.docx", "--out", "later.docx"], &[]);
    assert!(text.contains("record of the review is missing"), "{text}");
}

#[test]
fn a_record_without_a_project_is_named_listed_and_deleted() {
    let d = Desk::new("loose");
    let text = d.ok(&["--store", "s", "draft", "p.json", "--word", "a.docx"], &[]);
    assert!(text.contains("belongs to no project") && text.contains("The Word file is not encrypted"), "{text}");
    let list = d.ok(&["--store", "s", "store", "list"], &[]);
    let line = list.lines().find(|l| l.contains("Secret laboratory")).expect("the record");
    d.ok(&["--store", "s", "store", "delete", line.split_whitespace().next().unwrap()], &[]);
    assert!(!d.ok(&["--store", "s", "store", "list"], &[]).contains("Secret laboratory"));
    // Wrong or useless options are not passed over.
    assert_eq!(d.run(&["--store", "s", "--store-project", "none", "summary", "a.docx"], &[]).0, 2);
    assert_eq!(d.run(&["--store", "s", "compute", "--value", "1", "--qty", "1"], &[]).0, 2);
    assert!(d.run(&["--store", "nowhere", "store", "list"], &[]).1.contains("no storage"));
}

#[test]
fn a_backup_without_a_password_gets_one() {
    let d = Desk::new("made");
    d.save();
    let text = d.ok(&["--store", "s", "store", "backup", "b"], &[""]);
    let made = text.lines().map(str::trim).find(|l| l.split('-').count() == 8).expect("a password").to_string();
    assert!(d.ok(&["--store", "s", "store", "restore", "b"], &[&made]).contains("0 project(s)"));
}

#[test]
fn an_unchanged_document_is_reviewed_as_with_the_record_beside_it() {
    let d = Desk::new("plain");
    // A document of the officer: a draft without what Nivid added.
    d.ok(&["draft", "p.json", "--word", "x.docx"], &[]);
    d.ok(&["publish", "x.docx", "--final-draft", "--out", "own.docx"], &[]);
    std::fs::remove_file(d.dir.join("own.nivid.json")).unwrap();
    let review = |to: &'static str, inside: bool| {
        let args = ["--store", "s", "review", "own.docx", "--type", "goods", "--out", to];
        findings(&d.ok(&args[if inside { 0 } else { 2 }..], &[])).into_iter().filter(|l| !l.contains("no record of a review")).collect::<Vec<_>>()
    };
    let plain = review("1.docx", false);
    assert_eq!(plain, review("2.docx", true));
    d.ok(&["--store", "s", "publish", "2.docx", "--final-draft", "--out", "2f.docx"], &[]);
    assert_eq!(plain, review("3.docx", true), "the second time as the first");
    // Word files stay open to others, as before.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |n: &str| std::fs::metadata(d.dir.join(n)).unwrap().permissions().mode();
        assert_eq!(mode("3.docx"), mode("p.json"));
    }
}

#[test]
fn a_profile_with_a_logo_can_be_taken_out_and_saved_again() {
    let d = Desk::new("logo");
    let from = d.dir.join("from");
    std::fs::create_dir_all(from.join("img")).unwrap();
    std::fs::write(from.join("img/l.png"), b"\x89PNG\r\n\x1a\nrest").unwrap();
    std::fs::write(from.join("w.json"), json!({"name": "Department of Tests", "rule_set": "central", "logo": "img/l.png"}).to_string()).unwrap();
    let text = d.ok(&["--store", "s", "store", "save", "from/w.json", "--profile"], &[]);
    let id = text.strip_prefix("Saved as ").unwrap().split('.').next().unwrap().to_string();
    std::fs::create_dir(d.dir.join("to")).unwrap();
    d.ok(&["--store", "s", "store", "open", &id, "--out", "to/w.json"], &[]);
    d.ok(&["--store", "s", "store", "save", "to/w.json", "--profile"], &[]);
    // The name comes from the file that the officer chose, not from the profile.
    assert!(d.dir.join("to/w logo.png").exists() && !d.dir.join("to/l.png").exists());
    // The logo is there already: nothing is written, not even the profile.
    std::fs::write(d.dir.join("to/other logo.png"), "mine").unwrap();
    assert_eq!(d.run(&["--store", "s", "store", "open", &id, "--out", "to/other.json"], &[]).0, 2);
    assert!(!d.dir.join("to/other.json").exists());
}

#[test]
fn another_document_at_the_same_place_does_not_get_the_old_record() {
    let d = Desk::new("place");
    d.ok(&["--store", "s", "draft", "p.json", "--word", "x.docx"], &[]);
    d.ok(&["--store", "s", "publish", "x.docx", "--final-draft", "--out", "f.docx"], &[]);
    let own = d.ok(&["--store", "s", "summary", "f.docx", "--out", "s1.docx"], &[]);
    assert!(!own.contains("[note] Another") && !own.contains("no record"), "{own}");
    let change = |edit: &dyn Fn(String) -> String| {
        let file = d.dir.join("f.docx");
        let mut from = zip::ZipArchive::new(std::io::Cursor::new(std::fs::read(&file).unwrap())).unwrap();
        let mut to = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for i in 0..from.len() {
            let mut part = from.by_index(i).unwrap();
            let name = part.name().unwrap().into_owned();
            let mut raw = Vec::new();
            part.read_to_end(&mut raw).unwrap();
            if name == "word/document.xml" {
                raw = edit(String::from_utf8(raw).unwrap()).into_bytes();
            }
            to.start_file(name.as_str(), zip::write::SimpleFileOptions::default()).unwrap();
            to.write_all(&raw).unwrap();
        }
        std::fs::write(file, to.finish().unwrap().into_inner()).unwrap();
    };
    // The officer adds a line: it is still the same document.
    change(&|xml| xml.replacen("<w:p>", "<w:p><w:r><w:t>One more line.</w:t></w:r></w:p><w:p>", 1));
    let text = d.ok(&["--store", "s", "summary", "f.docx", "--out", "s2.docx"], &[]);
    assert!(text.contains("was changed after Nivid made it") && !text.contains("no record"), "{text}");
    // Another document.
    change(&|xml| {
        let (start, end) = (xml.find("<w:body>").unwrap() + 8, xml.find("</w:body>").unwrap());
        format!("{}<w:p><w:r><w:t>Supply of garden tools for the office.</w:t></w:r></w:p>{}", &xml[..start], &xml[end..])
    });
    let text = d.ok(&["--store", "s", "summary", "f.docx", "--out", "s3.docx"], &[]);
    assert!(text.contains("Another document was at this place") && text.contains("no record"), "{text}");
}
