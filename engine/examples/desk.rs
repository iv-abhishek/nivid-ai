//! For the tests of the pages only: the desk on standard input and output, one JSON value per line.
//! It is not part of the app. `{"name": "save_word", "with": {"to": …}}` stands for the save window.
use nivid_engine::desk::Desk;
use nivid_engine::storage::CodeOnly;
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::Path;

fn main() {
    let folder = std::env::args().nth(1).expect("the folder of the storage");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut desk = Desk::new(&root.join("data"), &root.join("licences"), Path::new(&folder), Box::new(CodeOnly)).expect("the rule tables");
    for line in std::io::stdin().lock().lines() {
        let ask: Value = serde_json::from_str(&line.expect("a line")).expect("JSON");
        let done = match ask["name"].as_str() {
            Some("save_word") => desk.save_word(Path::new(ask["with"]["to"].as_str().expect("a file")), true),
            _ => desk.call(ask),
        };
        let answer = done.map_or_else(|e| json!({"error": e}), |v| json!({"ok": v}));
        println!("{answer}");
        std::io::stdout().flush().expect("an open output");
    }
}
