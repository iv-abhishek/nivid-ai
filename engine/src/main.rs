use clap::{Parser, Subcommand};
use nivid_engine::*;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(name = "nivid-engine", about = "Nivid AI engine core: tiers, PQ formulas, EMD, PBG, payment, RA and rule checks")]
struct Cli {
    /// Folder holding the rule and formula tables (JSON)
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
        /// Main bid quantity (units, sites, people, vehicles)
        #[arg(long)]
        qty: f64,
        /// OEM item quantity, e.g. --item 'office chair=200' (repeatable)
        #[arg(long = "item")]
        items: Vec<String>,
        /// Set a formula ratio for this RFP, e.g. --ratio oem_turnover=2 (repeatable)
        #[arg(long = "ratio")]
        ratios: Vec<String>,
        /// Round crore values down instead of to the nearest step (optional)
        #[arg(long)]
        round_down: bool,
        /// Department profile (JSON) that fills in what the project does not say
        #[arg(long)]
        profile: Option<PathBuf>,
        /// Print JSON instead of a table
        #[arg(long)]
        json: bool,
    },
    /// Work out EMD and PBG, and check the payment and RA choices, for a project file (JSON)
    Terms {
        file: PathBuf,
        /// Number of technically qualified bidders, to see how many go to RA
        #[arg(long)]
        qualified: Option<u32>,
        /// Department profile (JSON) that fills in what the project does not say
        #[arg(long)]
        profile: Option<PathBuf>,
        /// Print JSON instead of text
        #[arg(long)]
        json: bool,
    },
    /// From an answers file (JSON): what is still missing, the procurement type, routes and documents
    Intake {
        file: PathBuf,
        /// Department profile (JSON) that fills in the buyer
        #[arg(long)]
        profile: Option<PathBuf>,
        /// Print JSON instead of text
        #[arg(long)]
        json: bool,
    },
    /// Put a draft document together from a project file (JSON), as Markdown
    Draft {
        file: PathBuf,
        /// Department profile (JSON) that fills in what the project does not say
        #[arg(long)]
        profile: Option<PathBuf>,
        /// Print JSON instead of Markdown
        #[arg(long)]
        json: bool,
    },
    /// Check a document's text (plain text file) for rule findings
    CheckText {
        file: PathBuf,
        /// Procurement type, e.g. goods or services. Use turnkey for supply with installation, such as a fitted lab. Needed for the wrong-type clause check
        #[arg(long = "type")]
        kind: Option<String>,
        /// The project file, to compare its figures with the text and to know the buyer
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Check a Word file and write a copy with a comment for each finding. Your own file is not changed
    Review {
        file: PathBuf,
        /// Name of the copy. Without it, "- Nivid file copy" is added to the name of your file
        #[arg(long)]
        out: Option<PathBuf>,
        /// Procurement type, e.g. goods or services. Use turnkey for supply with installation, such as a fitted lab. Needed for the wrong-type clause check
        #[arg(long = "type")]
        kind: Option<String>,
        /// The project file, to compare its figures with the text and to check its terms
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Work with a department profile
    Profile {
        #[command(subcommand)]
        cmd: ProfileCmd,
    },
}

#[derive(Subcommand)]
enum ProfileCmd {
    /// List the errors, warnings and missing details of a profile file (JSON)
    Check { file: PathBuf },
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(2)
}

fn pairs(v: &[String]) -> BTreeMap<String, f64> {
    v.iter()
        .map(|s| {
            s.split_once('=')
                .and_then(|(k, x)| x.parse().ok().map(|n| (k.to_string(), n)))
                .unwrap_or_else(|| fail(&format!("'{s}' is not in the form name=number")))
        })
        .collect()
}

/// The citations if the owner has verified the rules, otherwise a clear mark.
fn mark(verified: bool, references: &[String], rows: &str) -> String {
    let source = if verified { references.join("; ") } else { "not verified".into() };
    if rows.is_empty() { format!(" ({source})") } else { format!(" ({source}: {rows})") }
}

fn load_profile(data: &Data, file: &Path) -> Profile {
    Profile::load(data, file).unwrap_or_else(|e| fail(&e))
}

fn load_project(file: &Path) -> Project {
    let text = std::fs::read_to_string(file).unwrap_or_else(|e| fail(&format!("Cannot read {}: {e}", file.display())));
    serde_json::from_str(&text).unwrap_or_else(|e| fail(&format!("{}: {e}", file.display())))
}

/// Writes a file, but never over one that is there.
fn write_new(to: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::{ErrorKind, Write};
    let mut file = std::fs::File::create_new(to).map_err(|e| match e.kind() {
        ErrorKind::AlreadyExists => format!("{} is already there. Give another name with --out.", to.display()),
        _ => format!("Cannot write {}: {e}", to.display()),
    })?;
    file.write_all(bytes).map_err(|e| format!("Cannot write {}: {e}", to.display()))
}

/// The project with the profile filled in, and notes if the profile or the project says what kind of buyer it is.
fn with_profile(data: &Data, file: Option<&Path>, p: Project) -> (Project, Option<Vec<String>>) {
    let Some(file) = file else {
        let notes = project_notes(data, &p);
        return (p, notes);
    };
    let applied = load_profile(data, file).apply(data, &p).unwrap_or_else(|e| fail(&e));
    (applied.project, Some(applied.notes))
}

fn print_notes(notes: &Option<Vec<String>>) {
    notes.iter().flatten().for_each(|n| println!("[note] {n}"));
}

/// Prints the result, with the notes if there are any to give.
fn print_json(mut out: serde_json::Value, notes: Option<Vec<String>>) {
    if let Some(n) = notes {
        out["notes"] = n.into();
    }
    println!("{out}");
}

fn print_finding(x: &Finding) {
    let rule = x.verified.map(|v| mark(v, x.reference.as_slice(), "")).unwrap_or_default();
    println!("[{}] {} {}{rule}", x.severity, x.rule, x.message);
    let level = match (x.level, &x.level_label, &x.source) {
        (Some(n), Some(name), Some(source)) => format!("Level {n}, {name}: {source}"),
        (_, name, _) => name.clone().unwrap_or_default(),
    };
    for line in [Some(x.detail.as_str()), Some(level.as_str()), x.label.as_deref()].into_iter().flatten().filter(|l| !l.is_empty()) {
        println!("    > {line}");
    }
}

fn print_security(s: &Security) {
    let name = if s.topic == Topic::Emd { "EMD" } else { "PBG" };
    let range = format!("allowed {}", range_text(s.min_pct, s.max_pct));
    let text = match (s.status, s.pct, s.amount_cr) {
        (Status::Set, Some(pct), Some(cr)) => format!("{} = {pct}% of the estimated value; {range}", money(cr)),
        (Status::NotDue, ..) => "not due".into(),
        (Status::NoRule, ..) => "the rule table does not cover this buyer, route and date".into(),
        _ => {
            let advice = s.recommended_pct.map(|r| format!("; {r}% recommended")).unwrap_or_default();
            format!("to be set; {range}{advice}")
        }
    };
    let source = if s.rows.is_empty() { String::new() } else { mark(s.verified, &s.references, &s.rows.join(", ")) };
    println!("{name}  {text}{source}");
    s.validity.iter().for_each(|v| println!("     - valid {v}"));
    s.notes.iter().for_each(|n| println!("     - {n}"));
}

fn print_route(o: &RouteOption, suggested: bool, shown: &mut BTreeSet<String>) {
    let state = match o.status {
        RouteStatus::Allowed if suggested => "suggested",
        RouteStatus::Allowed => "allowed",
        RouteStatus::Conditional => "only in these cases",
        RouteStatus::NotAllowed => "not allowed",
        RouteStatus::AgainstGuidance => "not suggested",
        RouteStatus::NoRule => "Advisory \u{2013} no specific rule",
    };
    let marks = [(o.exception, "exception"), (o.guidance_only, "guidance only")];
    let marks: String = marks.iter().filter(|(on, _)| *on).map(|(_, m)| format!(", {m}")).collect();
    println!("\n{}: {state}{marks}", o.label);
    o.reasons.iter().chain(&o.conditions).chain(&o.more_competitive).for_each(|t| println!("  - {t}"));
    for f in &o.rules {
        if shown.insert(f.rule.clone()) {
            print_finding(f);
        } else {
            println!("[{}] {} (shown above)", f.severity, f.rule);
        }
    }
}

fn print_intake(r: &IntakeResult) {
    if let Some(text) = &r.not_covered {
        println!("{text}");
        return;
    }
    r.missing.iter().for_each(|m| println!("[missing] {m}"));
    r.open.iter().filter(|q| !q.for_route).for_each(|q| println!("[to answer] {}", q.text));
    r.types.iter().for_each(|t| println!("Type: {} ({}). {}", t.label, t.method, t.reason));
    let mut shown = BTreeSet::new();
    r.routes.iter().for_each(|o| print_route(o, r.suggested.as_ref() == Some(&o.id), &mut shown));
    if let Some(t) = &r.tier {
        println!("\nTier {t}. Documents, in order:");
    }
    for d in &r.documents {
        println!("  - {}{}", d.label, d.note.as_ref().map(|n| format!(" ({n})")).unwrap_or_default());
    }
    r.findings.iter().for_each(print_finding);
    for c in &r.conflicts {
        println!("[conflict] {} (level {}) and {} (level {}) disagree.", c.row, c.level, c.against, c.against_level);
    }
    print_notes(&Some(r.notes.clone()));
}

/// The draft first, then what is still open.
fn print_draft(d: &Draft) {
    if let Some(text) = &d.not_covered {
        println!("{text}");
        return;
    }
    println!("{}\n---\n", d.markdown());
    println!("Tier {}. About {} words; {} fit the most pages of this tier. The bidder forms add about {} words.", d.tier, d.words, d.page_words, d.form_words);
    d.missing.iter().for_each(|m| println!("[missing] {} ({}): {}", m.label, m.sections.join(", "), m.question));
    d.not_written.iter().for_each(|s| println!("[no text yet] {s}"));
    d.not_confirmed.iter().for_each(|c| println!("[not confirmed] {c}"));
    d.findings.iter().for_each(print_finding);
    d.notes.iter().for_each(|n| println!("[note] {n}"));
    if d.blocked.is_empty() {
        println!("Publish copy: nothing stops it.");
    } else {
        println!("Publish copy: blocked. {}.", d.blocked.join(". "));
    }
}

fn main() {
    let cli = Cli::parse();
    let data = Data::load(&cli.data).unwrap_or_else(|e| fail(&format!("Cannot load data: {e}")));
    match cli.cmd {
        Cmd::Compute { value, qty, items, ratios, round_down, profile, json } => {
            let p = Project { value_cr: value, quantity: qty, items: pairs(&items), ratio_overrides: pairs(&ratios), small_purchase: false, round_down, terms: None, ..Project::default() };
            if let Some(id) = p.ratio_overrides.keys().find(|id| data.formula(id).is_none()) {
                fail(&format!("Unknown formula '{id}' in --ratio"));
            }
            let (p, notes) = with_profile(&data, profile.as_deref(), p);
            let t = tier(&data, &p);
            let open = undecided(&data, &p);
            let figs = compute(&data, &p);
            let findings = check_figures(&data, &p, &figures_map(&figs));
            if json {
                print_json(serde_json::json!({"tier": t.id, "figures": figs, "to_be_set": open.iter().map(|f| &f.id).collect::<Vec<_>>(), "findings": findings}), notes);
                return;
            }
            println!("Tier {} - {} ({}, about {}-{} pages)\n", t.id, t.label, t.output, t.pages[0], t.pages[1]);
            for f in &figs {
                let v = match f.unit {
                    Unit::Crore => money(f.value),
                    Unit::Units => format!("{} units", f.value),
                };
                println!("{:<62} {:>16}   (ratio {})", f.label, v, f.ratio);
            }
            for f in &open {
                let choices: Vec<String> = f.allowed_ratios.iter().map(|r| format!("{r} times")).collect();
                println!("{:<62} {:>16}   (usual choices: {})", f.label, "to be set", choices.join(", "));
            }
            if !findings.is_empty() {
                println!("\nFindings:");
                findings.iter().for_each(print_finding);
            }
            print_notes(&notes);
        }
        Cmd::Terms { file, qualified, profile, json } => {
            let text = std::fs::read_to_string(&file).unwrap_or_else(|e| fail(&format!("Cannot read {}: {e}", file.display())));
            let p: Project = serde_json::from_str(&text).unwrap_or_else(|e| fail(&format!("{}: {e}", file.display())));
            let (p, notes) = with_profile(&data, profile.as_deref(), p);
            let securities = securities(&data, &p).unwrap_or_else(|e| fail(&e));
            let findings = check_terms(&data, &p).unwrap_or_else(|e| fail(&e));
            let conflicts = conflicts(&data, &p).unwrap_or_else(|e| fail(&e));
            let shortlist = qualified.map(|n| ra_shortlist(&data, &p, n).unwrap_or_else(|e| fail(&e)));
            if json {
                print_json(serde_json::json!({"securities": securities, "ra_shortlist": shortlist.flatten(), "findings": findings, "conflicts": conflicts}), notes);
                return;
            }
            for s in &securities {
                print_security(s);
            }
            match shortlist {
                Some(Some(s)) => {
                    println!("RA   {} of {} qualified bidders{}", s.bidders, s.qualified, mark(s.verified, s.reference.as_slice(), &s.row));
                    s.notes.iter().for_each(|n| println!("     - {n}"));
                }
                Some(None) => println!("RA   the rule table does not cover this buyer, route and date"),
                None => {}
            }
            findings.iter().for_each(print_finding);
            for x in &conflicts {
                let end = if x.undecided { "disagree at the same level. Both are shown; decide which applies" } else { "disagree. The first is not applied" };
                println!("[conflict] {} (level {}) and {} (level {}) {end}.", x.row, x.level, x.against, x.against_level);
            }
            print_notes(&notes);
            println!("{} finding(s), {} conflict(s)", findings.len(), conflicts.len());
        }
        Cmd::Intake { file, profile, json } => {
            let text = std::fs::read_to_string(&file).unwrap_or_else(|e| fail(&format!("Cannot read {}: {e}", file.display())));
            let mut answers: Intake = serde_json::from_str(&text).unwrap_or_else(|e| fail(&format!("{}: {e}", file.display())));
            if let Some(p) = profile {
                answers = load_profile(&data, &p).apply_to_intake(&data, &answers).unwrap_or_else(|e| fail(&e));
            }
            let r = intake(&data, &answers).unwrap_or_else(|e| fail(&e));
            if json {
                println!("{}", serde_json::to_string(&r).unwrap_or_else(|e| fail(&e.to_string())));
            } else {
                print_intake(&r);
            }
        }
        Cmd::Draft { file, profile, json } => {
            let templates = Templates::load(&data, &cli.data).unwrap_or_else(|e| fail(&format!("Cannot load templates: {e}")));
            let who = profile.as_deref().map(|f| load_profile(&data, f));
            let (p, notes) = with_profile(&data, profile.as_deref(), load_project(&file));
            let d = draft(&data, &templates, &p, who.as_ref()).unwrap_or_else(|e| fail(&e));
            if json {
                println!("{}", serde_json::json!({"draft": d, "buyer_notes": notes}));
            } else {
                print_draft(&d);
                print_notes(&notes);
            }
        }
        Cmd::CheckText { file, kind, project } => {
            let text = std::fs::read_to_string(&file).expect("readable text file");
            let project = project.map(|p| load_project(&p));
            let modules = project.as_ref().and_then(|p| p.modules.as_deref());
            let mut f = check_text(&data, &text);
            f.extend(check_document(&data, project.as_ref(), &text).unwrap_or_else(|e| fail(&e)));
            match &kind {
                Some(k) => f.extend(check_clause_types_with(&data, k, modules, &text).unwrap_or_else(|e| fail(&e))),
                None => eprintln!("Note: no --type given, so wrong-type clauses were not checked."),
            }
            f.iter().for_each(print_finding);
            println!("{} finding(s)", f.len());
        }
        Cmd::Review { file, out, kind, project } => {
            let bytes = std::fs::read(&file).unwrap_or_else(|e| fail(&format!("Cannot read {}: {e}", file.display())));
            let project = project.map(|p| load_project(&p));
            let options = word::Options { kind: kind.as_deref(), project: project.as_ref() };
            let r = word::review(&data, &bytes, &options).unwrap_or_else(|e| fail(&format!("{}: {e}", file.display())));
            if kind.is_none() {
                eprintln!("Note: no --type given, so wrong-type clauses were not checked.");
            }
            let to = out.unwrap_or_else(|| {
                let name = file.file_stem().unwrap_or_default().to_string_lossy();
                file.with_file_name(format!("{name} - Nivid file copy.docx"))
            });
            write_new(&to, &r.file).unwrap_or_else(|e| fail(&e));
            println!("{} finding(s) in {} comment(s). Written to {}", r.findings.len(), r.comments.len(), to.display());
        }
        Cmd::Profile { cmd: ProfileCmd::Check { file } } => {
            let review = load_profile(&data, &file).review(&data);
            review.findings.iter().for_each(print_finding);
            review.missing.iter().for_each(|m| println!("[missing] {m}"));
            print_notes(&Some(review.notes));
            println!("No errors. {} warning(s), {} missing detail(s)", review.findings.len(), review.missing.len());
        }
    }
}
