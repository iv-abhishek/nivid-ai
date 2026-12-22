use clap::{Parser, Subcommand};
use nivid_engine::*;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "nivid-engine", about = "Nivid AI engine core: tiers, PQ formulas, rule checks")]
struct Cli {
    /// Folder holding tiers.json, formulas.json and rules.json
    #[arg(long, default_value = "../data")]
    data: PathBuf,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Work out the tier and PQ figures for a project
    Compute {
        /// Estimated bid value in Rs. crore
        #[arg(long)]
        value: f64,
        /// Main bid quantity (labs, classrooms, units)
        #[arg(long)]
        qty: f64,
        /// OEM item quantity, e.g. --item desktop=3500 (repeatable)
        #[arg(long = "item")]
        items: Vec<String>,
        /// Override a formula ratio, e.g. --ratio oem_turnover=2 (repeatable)
        #[arg(long = "ratio")]
        ratios: Vec<String>,
        /// Round crore values down instead of to the nearest step (optional)
        #[arg(long)]
        round_down: bool,
        /// Print JSON instead of a table
        #[arg(long)]
        json: bool,
    },
    /// Check a document's text (plain text file) for rule findings
    CheckText {
        file: PathBuf,
        /// Procurement type, e.g. goods or services. Needed for the wrong-type clause check
        #[arg(long = "type")]
        kind: Option<String>,
    },
}

fn pairs(v: &[String]) -> BTreeMap<String, f64> {
    v.iter()
        .filter_map(|s| s.split_once('=').and_then(|(k, x)| x.parse().ok().map(|n| (k.to_string(), n))))
        .collect()
}

fn main() {
    let cli = Cli::parse();
    let data = Data::load(&cli.data).unwrap_or_else(|e| {
        eprintln!("Cannot load data: {e}");
        std::process::exit(2)
    });
    match cli.cmd {
        Cmd::Compute { value, qty, items, ratios, round_down, json } => {
            let p = Project { value_cr: value, quantity: qty, items: pairs(&items), ratio_overrides: pairs(&ratios), small_purchase: false, round_down };
            let t = tier(&data, &p);
            let figs = compute(&data, &p);
            let findings = check_figures(&data, &p, &figures_map(&figs));
            if json {
                println!("{}", serde_json::json!({"tier": t.id, "figures": figs, "findings": findings}));
                return;
            }
            println!("Tier {} - {} ({}, about {}-{} pages)\n", t.id, t.label, t.output, t.pages[0], t.pages[1]);
            for f in &figs {
                let v = match f.unit {
                    Unit::Crore => format!("Rs. {:.2} Cr", f.value),
                    Unit::Units => format!("{} units", f.value),
                };
                println!("{:<62} {:>16}   (ratio {})", f.label, v, f.ratio);
            }
            if !findings.is_empty() {
                println!("\nFindings:");
                for x in &findings {
                    println!("[{}] {} {} - {}", x.severity, x.rule, x.message, x.detail);
                }
            }
        }
        Cmd::CheckText { file, kind } => {
            let text = std::fs::read_to_string(&file).expect("readable text file");
            let mut f = check_text(&data, &text);
            match &kind {
                Some(k) => f.extend(check_clause_types(&data, k, &text).unwrap_or_else(|e| {
                    eprintln!("{e}");
                    std::process::exit(2)
                })),
                None => eprintln!("Note: no --type given, so wrong-type clauses were not checked."),
            }
            for x in &f {
                println!("[{}] {} {}\n    > {}", x.severity, x.rule, x.message, x.detail);
            }
            println!("{} finding(s)", f.len());
        }
    }
}
