//! Compares a finished RFP with the draft that Nivid makes from a project file.
//! The report holds only section names, item names, places and counts, unless `--open` is given.
//!
//! cargo run --example benchmark -- final.docx --project p.json [--profile w.json] --label S5

use clap::Parser;
use nivid_engine::compare::{Request, WordList, compare};
use nivid_engine::{Data, Profile, Templates, draft};
use std::fs::read;
use std::path::{Path, PathBuf};

#[derive(Parser)]
struct Options {
    /// The finished RFP (.docx).
    file: PathBuf,
    #[arg(long)]
    project: PathBuf,
    #[arg(long)]
    profile: Option<PathBuf>,
    /// The name for the RFP in the report.
    #[arg(long)]
    label: String,
    /// Shows the titles of the RFP as they are. Keep such a report on this computer.
    #[arg(long)]
    open: bool,
    #[arg(long)]
    json: bool,
}

fn main() -> Result<(), String> {
    let o = Options::parse();
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = here.join("../data");
    let get = |f: &Path| read(f).map_err(|e| format!("Cannot read {}: {e}", f.display()));
    let data = Data::load(&folder)?;
    let templates = Templates::load(&data, &folder)?;
    let words: WordList = serde_json::from_slice(&get(&here.join("benchmark/words.json"))?).map_err(|e| format!("words.json: {e}"))?;
    let project = serde_json::from_slice(&get(&o.project)?).map_err(|e| format!("{}: {e}", o.project.display()))?;
    let profile = o.profile.as_deref().map(|f| Profile::load(&data, f)).transpose()?;
    let made = draft(&data, &templates, &project, profile.as_ref())?;
    let skeleton: serde_json::Value = serde_json::from_slice(&get(&folder.join("templates/master-skeleton.json"))?).map_err(|e| e.to_string())?;
    let all = skeleton["parts"].as_array().into_iter().flatten().flat_map(|p| p["sections"].as_array().into_iter().flatten());
    let has = |s: &&serde_json::Value| s["seen_in"].as_array().is_some_and(|l| l.iter().any(|x| x == o.label.as_str()));
    let studied = all.filter(has).filter_map(|s| s["id"].as_str().map(str::to_string)).collect::<Vec<_>>();
    if studied.is_empty() {
        eprintln!("No reference RFP in the study has the label {}. Sections without a title are not found.", o.label);
    }
    let result = compare(&data, &templates, &words, &get(&o.file)?, &made, &Request { label: &o.label, studied, open: o.open })?;
    let shown = if o.json { serde_json::to_string_pretty(&result).map_err(|e| e.to_string())? } else { result.markdown() };
    println!("{shown}");
    Ok(())
}
