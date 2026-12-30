//! For the tests of the pages only: the desk on standard input and output, one JSON value per line.
//! It is not part of the app. `"to"` stands for what the officer chooses in a window for files.
use nivid_engine::desk::Desk;
use nivid_engine::storage::CodeOnly;
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

fn file(ask: &Value) -> PathBuf {
    ask["with"]["to"].as_str().expect("a file").into()
}

fn main() {
    let folder = std::env::args().nth(1).expect("the folder of the storage");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut desk = Desk::new(&root.join("data"), &root.join("licences"), Path::new(&folder), Box::new(CodeOnly)).expect("the rule tables");
    for line in std::io::stdin().lock().lines() {
        let ask: Value = serde_json::from_str(&line.expect("a line")).expect("JSON");
        let done = match ask["name"].as_str() {
            Some("save_word") => desk.save_word(&file(&ask), true),
            Some("choose_paper") => desk.open_paper(&file(&ask)),
            Some("save_paper") => {
                let agreed: Vec<String> = serde_json::from_value(ask["with"]["agreed"].clone()).unwrap_or_default();
                let made = desk.make_paper(ask["with"]["what"].as_str().unwrap_or_default(), &agreed);
                made.and_then(|m| match m["name"].as_str() {
                    Some(name) => desk.write_paper(&file(&ask).join(name), true),
                    None => Ok(m),
                })
            }
            Some("save_backup") => {
                let text = |k: &str| ask["with"][k].as_str().unwrap_or_default().to_string();
                desk.backup(&file(&ask), &text("password"), &text("again"), ask["with"]["project"].as_str())
            }
            Some("choose_backup") => desk.choose_backup(&file(&ask)),
            _ => desk.call(ask),
        };
        let answer = done.map_or_else(|e| json!({"error": e}), |v| json!({"ok": v}));
        println!("{answer}");
        std::io::stdout().flush().expect("an open output");
    }
}
