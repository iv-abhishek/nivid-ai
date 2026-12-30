mod store;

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
    /// Folder of the encrypted storage. The records of reviews are then kept there, not beside the Word file
    #[arg(long, global = true)]
    store: Option<PathBuf>,
    /// The id of the project in the storage that a review belongs to. Its records go with it
    #[arg(long, global = true, requires = "store")]
    store_project: Option<String>,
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
    /// Put a draft document together from a project file (JSON), as Markdown or as a Word file
    Draft {
        file: PathBuf,
        /// Department profile (JSON) that fills in what the project does not say
        #[arg(long)]
        profile: Option<PathBuf>,
        /// A table of places, saved as CSV: the place in the first column, then a column for each item
        #[arg(long)]
        places: Option<PathBuf>,
        /// Print JSON instead of Markdown
        #[arg(long, conflicts_with = "word")]
        json: bool,
        /// Write a Word file with this name, with a comment for each finding and each open question
        #[arg(long)]
        word: Option<PathBuf>,
    },
    /// List the item library: what can be picked for a specification, with its suggestions
    Items {
        /// Print JSON instead of text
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
        /// Department profile (JSON), if the draft was made with one. What the draft took from it before is in the record
        #[arg(long, requires = "project")]
        profile: Option<PathBuf>,
    },
    /// Point out the legal risks in a document's text (plain text file). This is not legal advice
    Legal {
        /// The text to look at
        #[arg(long)]
        text: PathBuf,
        /// The project file, to know the buyer, the route and the date
        #[arg(long)]
        project: Option<PathBuf>,
        /// Department profile (JSON), if the draft was made with one
        #[arg(long, requires = "project")]
        profile: Option<PathBuf>,
        /// Procurement type, e.g. goods or services
        #[arg(long = "type")]
        kind: Option<String>,
        /// The text is only a part of the document, so nothing is said about missing clauses
        #[arg(long)]
        part: bool,
    },
    /// Check a Word file and write a copy with a comment for each finding. Your own file is not changed.
    /// Do the same with the copy after you worked on it, and Nivid sees what you changed, kept or deleted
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
        /// Department profile (JSON), if the draft was made with one. What the draft took from it before is in the record
        #[arg(long, requires = "project")]
        profile: Option<PathBuf>,
        /// The record that Nivid saved with the copy. Not needed if it is still beside the copy
        #[arg(long)]
        record: Option<PathBuf>,
    },
    /// Write the decision summary for the competent authority. It is not for publication
    Summary {
        #[command(flatten)]
        from: Returned,
    },
    /// Write the copy for the public, without comments and without personal or machine data
    Publish {
        #[command(flatten)]
        from: Returned,
        /// Write the final draft instead: only Nivid's comments and pages are taken out
        #[arg(long)]
        final_draft: bool,
        /// Leave out your own comments that are still open
        #[arg(long, conflicts_with = "final_draft")]
        drop_my_comments: bool,
    },
    /// Work with the encrypted storage. Passwords and codes are asked for, never given here
    Store {
        #[command(subcommand)]
        cmd: store::StoreCmd,
    },
    /// Work with a department profile
    Profile {
        #[command(subcommand)]
        cmd: ProfileCmd,
    },
}

/// A Word file after the review.
#[derive(clap::Args)]
struct Returned {
    file: PathBuf,
    /// Name of the new file
    #[arg(long)]
    out: Option<PathBuf>,
    /// The record that Nivid saved with the copy. Not needed if it is still beside the copy
    #[arg(long)]
    record: Option<PathBuf>,
    /// Procurement type. Without it, the type of the review is used
    #[arg(long = "type")]
    kind: Option<String>,
    /// The project file. Without it, the project of the review is used
    #[arg(long)]
    project: Option<PathBuf>,
    /// Department profile (JSON), if the draft was made with one. What the draft took from it before is in the record
    #[arg(long, requires = "project")]
    profile: Option<PathBuf>,
}

#[derive(Subcommand)]
enum ProfileCmd {
    /// List the errors, warnings and missing details of a profile file (JSON)
    Check { file: PathBuf },
    /// Save answers of a project as usual answers of the department. Later bids fill them in
    SaveAnswers {
        file: PathBuf,
        /// The project file (JSON) that has the answers
        #[arg(long)]
        from: PathBuf,
        /// The blank to save, e.g. helpdesk_hours (repeatable)
        #[arg(long = "answer", required = true)]
        answers: Vec<String>,
    },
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
    write_with(std::fs::OpenOptions::new(), to, bytes)
}

/// The same, for a file that is not meant for others.
fn write_private(to: &Path, bytes: &[u8]) -> Result<(), String> {
    #[allow(unused_mut)]
    let mut how = std::fs::OpenOptions::new();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut how, 0o600);
    write_with(how, to, bytes)
}

fn write_with(mut how: std::fs::OpenOptions, to: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::{ErrorKind, Write};
    how.write(true).create_new(true);
    let mut file = how.open(to).map_err(|e| match e.kind() {
        ErrorKind::AlreadyExists => format!("{} is already there. Give another name.", to.display()),
        _ => format!("Cannot write {}: {e}", to.display()),
    })?;
    file.write_all(bytes).map_err(|e| format!("Cannot write {}: {e}", to.display()))
}

/// The project as the draft saw it, with what the profile fills in.
fn as_drafted(data: &Data, folder: &Path, project: Option<&Path>, profile: Option<&Path>) -> Option<Project> {
    let from = project?;
    let Some(file) = profile else { return Some(load_project(from)) };
    let templates = Templates::load(data, folder).unwrap_or_else(|e| fail(&format!("Cannot load templates: {e}")));
    let who = load_profile(data, file);
    let (p, _) = with_profile(data, Some(file), start(data, &templates, from, Some(&who), None, false));
    Some(with_usual(&templates, &p, &who).unwrap_or_else(|e| fail(&e)))
}

fn with_returned<T>(data: &Data, folder: &Path, keep: &mut Keep, from: &Returned, make: impl FnOnce(&[u8], &word::Options) -> T) -> T {
    let bytes = read_file(&from.file);
    let project = as_drafted(data, folder, from.project.as_deref(), from.profile.as_deref());
    let record = keep.record(&from.file, &bytes, from.record.as_deref());
    make(&bytes, &word::Options { kind: from.kind.as_deref(), project: project.as_ref(), record: record.as_ref() })
}

const COPY: &str = " - Nivid file copy";
const DRAFT: &str = " - Final draft";

/// The record of a Word file stands beside it.
fn record_of(file: &Path) -> PathBuf {
    file.with_extension("nivid.json")
}

fn load_record(file: &Path, given: Option<&Path>) -> Option<word::Record> {
    let from = given.map(Path::to_path_buf).or_else(|| Some(record_of(file)).filter(|r| r.exists()))?;
    let json = std::fs::read_to_string(&from).unwrap_or_else(|e| fail(&format!("Cannot read {}: {e}", from.display())));
    Some(word::Record::parse(&json).unwrap_or_else(|e| fail(&format!("{}: {e}", from.display()))))
}

/// The name of the user's own file, without what Nivid added to it, and the number of the copy.
fn own_name(file: &Path) -> (String, Option<u32>) {
    let name = file.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    if let Some((own, n)) = name.rsplit_once(COPY)
        && let Some(n) = if n.is_empty() { Some(1) } else { n.trim().parse().ok() }
    {
        return (own.into(), Some(n));
    }
    (name.strip_suffix(DRAFT).unwrap_or(&name).into(), None)
}

/// Where the records of reviews are kept: beside the Word file, or in the encrypted storage.
enum Keep {
    Beside,
    Storage(Box<nivid_engine::storage::Storage>, Option<String>),
}

impl Keep {
    /// The record of a Word file. None: there is none, and the review says so.
    fn record(&mut self, file: &Path, bytes: &[u8], given: Option<&Path>) -> Option<word::Record> {
        let Keep::Storage(s, project) = self else { return load_record(file, given) };
        let marks = store::marks(file, bytes).unwrap_or_else(|e| fail(&format!("{}: {e}", file.display())));
        let mut kept = s.record(&marks).unwrap_or_else(|e| fail(&e));
        if kept.as_ref().is_some_and(|k| k.changed && !k.record.fits(bytes).unwrap_or_else(|e| fail(&e))) {
            println!("[note] Another document was at this place before. Its record is not used.");
            kept = None;
        }
        // What comes out of this review belongs to the same project.
        *project = project.take().or(kept.as_ref().and_then(|k| k.project.clone()));
        if given.is_some() {
            return load_record(file, given);
        }
        if kept.is_none() {
            println!("[note] The storage has no record of a review for this file. If it was reviewed before, the earlier decisions are not known here.");
        }
        if kept.as_ref().is_some_and(|k| k.changed) {
            println!("[note] This file was changed after Nivid made it. The record of the file that Nivid made at this place is used.");
        }
        kept.map(|k| k.record)
    }

    /// Writes a Word file and keeps its record, or neither.
    fn write(&mut self, to: &Path, file: &[u8], record: &word::Record) {
        let Keep::Storage(s, project) = self else { return write_both(to, file, record) };
        write_new(to, file).unwrap_or_else(|e| fail(&e));
        let kept = store::marks(to, file).and_then(|marks| s.save_record(&marks, record, project.as_deref()));
        if let Err(e) = kept {
            // This file was made just now.
            let _ = std::fs::remove_file(to);
            fail(&e);
        }
    }

    /// What keeps a file copy apart from others with the same text. Beside the file, nothing is needed.
    /// The value says nothing about this computer, because the file copy goes to others.
    fn apart(&self) -> Option<String> {
        matches!(self, Keep::Storage(..)).then(|| nivid_engine::storage::new_id().unwrap_or_else(|e| fail(&e)))
    }

    fn say(&self, to: &Path) {
        match self {
            Keep::Beside => println!("The record of this review is in {}. Keep it. It holds text of your document and stays on this computer.", record_of(to).display()),
            Keep::Storage(_, project) => {
                println!("The record of this review is in the encrypted storage. The Word file is not encrypted, so that others can open it.");
                if project.is_none() {
                    println!("[note] The record belongs to no project. If you delete the project, the record stays, with figures of the project. \"store list\" shows it. To avoid this, give --store-project.");
                }
            }
        }
    }
}

/// Writes a Word file with its record beside it, or neither.
fn write_both(to: &Path, file: &[u8], record: &word::Record) {
    let beside = record_of(to);
    let json = serde_json::to_string_pretty(record).unwrap_or_else(|e| fail(&e.to_string()));
    if to.exists() {
        fail(&format!("{} is already there. Give another name.", to.display()));
    }
    write_new(&beside, json.as_bytes()).unwrap_or_else(|e| fail(&e));
    if let Err(e) = write_new(to, file) {
        // This record was made just now, and belongs to no file.
        let _ = std::fs::remove_file(&beside);
        fail(&e);
    }
}

/// Writes the draft as a Word file that is already reviewed, with its record beside it.
fn write_draft(data: &Data, keep: &mut Keep, t: &Templates, d: &Draft, file_of_project: &Path, who: Option<(&Profile, &Path)>, to: &Path) {
    let logo = who.and_then(|(w, file)| w.read_logo(file).unwrap_or_else(|e| fail(&e)));
    let file = word::from_draft(data, t, d, who.map(|(w, _)| w), logo.as_deref()).unwrap_or_else(|e| fail(&e));
    let options = word::Options { kind: Some(&d.kind), project: Some(&d.project), record: None };
    let mut r = word::review_apart(data, &file, &options, keep.apart().as_deref()).unwrap_or_else(|e| fail(&e));
    // A later review with the project file alone then sees what this draft saw.
    let text = std::fs::read_to_string(file_of_project).unwrap_or_else(|e| fail(&format!("Cannot read {}: {e}", file_of_project.display())));
    let typed: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|e| fail(&format!("{}: {e}", file_of_project.display())));
    r.record.usual = filled_in(&typed, &d.project);
    keep.write(to, &r.file, &r.record);
    println!("{} finding(s) in {} comment(s). Written to {}", r.findings.len(), r.comments.len(), to.display());
    keep.say(to);
    d.blocked.iter().for_each(|b| println!("[open] {b}"));
    print_questions(d);
    print_origins(d);
    if d.has_contents() {
        println!("In Word, click on the contents list and press F9 to see the page numbers.");
    }
}

fn read_file(file: &Path) -> Vec<u8> {
    std::fs::read(file).unwrap_or_else(|e| fail(&format!("Cannot read {}: {e}", file.display())))
}

/// How many points stand where, and what the officer should look at.
fn print_state(state: &word::Decisions) {
    let open = |s: &str| state.points.iter().filter(|p| p.status == word::Status::Pending && p.severity == s).count();
    println!("Pending decision: {} high, {} medium. Points in all: {}.", open("high"), open("medium"), state.points.len());
    state.open_comments.iter().for_each(|c| println!("[your open comment] {}", c.text.replace('\n', " ")));
    if !state.changes.is_empty() {
        println!("[note] {} tracked change(s) are still open.", state.changes.len());
    }
    state.notes.iter().for_each(|n| println!("[note] {n}"));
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

fn print_library(l: &Library) {
    for (group, items) in l.by_group() {
        println!("\n{group}");
        for i in items {
            println!("\n  {} ({}), to confirm: {}, version {}, in {} file(s), {} of them independent", i.id, i.name, i.confirm, i.version, i.sources.files, i.sources.independent);
            for p in &i.parameters {
                let seen = p.seen.as_ref().map(|s| format!(" (sources: {s})")).unwrap_or_default();
                println!("    {}: {} = {}{seen}", p.id, p.label, l.suggestion(p).unwrap_or_else(|| "to be entered".into()));
            }
            if !i.standards.is_empty() {
                println!("    standards: {}", i.standards.join("; "));
            }
            i.note.iter().for_each(|n| println!("    Note: {n}"));
        }
    }
}

/// The project of a draft. If something is not known without which no draft can begin, it is asked and the program ends.
fn start(data: &Data, t: &Templates, file: &Path, who: Option<&Profile>, places: Option<&Path>, json: bool) -> Project {
    let at = |e: String| -> ! { fail(&format!("{}: {e}", file.display())) };
    let text = std::fs::read_to_string(file).unwrap_or_else(|e| fail(&format!("Cannot read {}: {e}", file.display())));
    let raw: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|e| at(e.to_string()));
    let read = read_project(data, t, &raw, who).unwrap_or_else(|e| at(e));
    let Some(mut p) = read.project else {
        if json {
            println!("{}", serde_json::json!({"draft": null, "questions": read.questions}));
        }
        eprintln!("Answer these first. Then the draft can begin:");
        for q in &read.questions {
            let choices = if q.choices.is_empty() { String::new() } else { format!(" ({})", q.choices.join(", ")) };
            eprintln!("- {}: {}{choices}", q.field, q.question);
        }
        std::process::exit(2)
    };
    if let Some(table) = places {
        if !p.places.is_empty() {
            fail("The project file has places of its own. Use only one of the two.");
        }
        let text = String::from_utf8(read_file(table)).unwrap_or_else(|_| fail(&format!("{} is not in UTF-8. In your spreadsheet, save the table as \"CSV UTF-8\".", table.display())));
        p.places = places_from_csv(&text).unwrap_or_else(|e| fail(&e));
    }
    p
}

fn print_questions(d: &Draft) {
    for (ask, title) in [(Ask::First, "Answer these first:"), (Ask::ThisBid, "Only this bid can answer:"), (Ask::Usual, "Usual answers of the department. They can be saved in the profile:")] {
        let mut open = d.missing.iter().filter(|m| m.ask == ask).peekable();
        if open.peek().is_some() {
            println!("\n{title}");
        }
        open.for_each(|m| println!("[missing] {} ({}): {}", m.label, m.sections.join(", "), m.question));
    }
}

/// Where each value comes from. What was typed for this bid is not repeated.
fn print_origins(d: &Draft) {
    let shown: Vec<_> = d.filled.iter().filter(|f| f.origin != Origin::Field).collect();
    if !shown.is_empty() {
        println!("\nFilled in by Nivid. Look at each one:");
    }
    for f in shown {
        let from = match f.origin {
            Origin::Rule => "rule",
            Origin::Formula => "formula",
            Origin::Library => "library",
            Origin::WorkedOut => "other fields",
            Origin::Profile | Origin::Field => "profile",
        };
        let detail = f.detail.as_ref().map(|d| format!(" {d}")).unwrap_or_default() + if f.verified { "" } else { ", not verified yet" };
        if f.origin == Origin::Library {
            println!("[from {from}] {}", f.label);
        } else {
            println!("[from {from}{detail}] {}: {}", f.label, f.value);
        }
    }
}

/// The draft first, then what is still open.
fn print_draft(d: &Draft) {
    if let Some(text) = &d.not_covered {
        println!("{text}");
        return;
    }
    println!("{}\n---\n", d.markdown());
    println!("Tier {}. About {} words; {} fit the most pages of this tier. The bidder forms add about {} words.", d.tier, d.words, d.page_words, d.form_words);
    print_questions(d);
    print_origins(d);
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
    // Only these commands read or write records, so only they open the storage.
    let words = matches!(&cli.cmd, Cmd::Draft { word: Some(_), .. } | Cmd::Review { .. } | Cmd::Summary { .. } | Cmd::Publish { .. });
    if cli.store.is_some() && !words && !matches!(&cli.cmd, Cmd::Store { .. }) {
        fail("This command does not use the storage. Leave out --store.");
    }
    let mut keep = if words { store::keep(cli.store.as_deref(), cli.store_project) } else { Keep::Beside };
    match cli.cmd {
        Cmd::Store { cmd } => store::run(&data, cli.store.as_deref(), cmd),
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
        Cmd::Items { json } => {
            let templates = Templates::load(&data, &cli.data).unwrap_or_else(|e| fail(&format!("Cannot load templates: {e}")));
            if json {
                println!("{}", serde_json::json!(templates.library));
            } else {
                print_library(&templates.library);
            }
        }
        Cmd::Draft { file, profile, places, json, word } => {
            let templates = Templates::load(&data, &cli.data).unwrap_or_else(|e| fail(&format!("Cannot load templates: {e}")));
            let who = profile.as_deref().map(|f| load_profile(&data, f));
            let (p, notes) = with_profile(&data, profile.as_deref(), start(&data, &templates, &file, who.as_ref(), places.as_deref(), json));
            let d = draft(&data, &templates, &p, who.as_ref()).unwrap_or_else(|e| fail(&e));
            if let Some(to) = word {
                write_draft(&data, &mut keep, &templates, &d, &file, who.as_ref().zip(profile.as_deref()), &to);
                d.notes.iter().for_each(|n| println!("[note] {n}"));
                print_notes(&notes);
            } else if json {
                println!("{}", serde_json::json!({"draft": d, "buyer_notes": notes}));
            } else {
                print_draft(&d);
                print_notes(&notes);
            }
        }
        Cmd::CheckText { file, kind, project, profile } => {
            let text = std::fs::read_to_string(&file).expect("readable text file");
            let project = as_drafted(&data, &cli.data, project.as_deref(), profile.as_deref());
            let modules = project.as_ref().and_then(Project::clause_modules);
            let mut f = check_text(&data, &text);
            f.extend(check_marks(&data, &text));
            f.extend(check_document(&data, project.as_ref(), &text).unwrap_or_else(|e| fail(&e)));
            match &kind {
                Some(k) => f.extend(check_clause_types_with(&data, k, modules.as_deref(), &text).unwrap_or_else(|e| fail(&e))),
                None => eprintln!("Note: no --type given, so wrong-type clauses were not checked."),
            }
            f.iter().for_each(print_finding);
            println!("{} finding(s)", f.len());
        }
        Cmd::Legal { text, project, profile, kind, part } => {
            let text = std::fs::read_to_string(&text).unwrap_or_else(|e| fail(&format!("{}: {e}", text.display())));
            let project = as_drafted(&data, &cli.data, project.as_deref(), profile.as_deref());
            let mut found = check_text(&data, &text);
            found.extend(check_document(&data, project.as_ref(), &text).unwrap_or_else(|e| fail(&e)));
            if let Some(p) = &project {
                found.extend(check_figures(&data, p, &figures_map(&compute(&data, p))));
                if p.terms.is_some() {
                    found.extend(check_terms(&data, p).unwrap_or_else(|e| fail(&e)));
                }
            }
            let context = LegalContext { project: project.as_ref(), kind: kind.as_deref(), whole: !part, findings: &found };
            let legal = check_legal(&data, &text, &context).unwrap_or_else(|e| fail(&e));
            for f in &legal {
                print_finding(f);
                f.why.iter().for_each(|w| println!("    What can go wrong: {w}"));
                f.advice.iter().for_each(|a| println!("    Safer wording: {a}"));
            }
            println!("{} legal point(s), {} for the legal cell. This is not legal advice.", legal.len(), legal_vetting(&legal).len());
        }
        Cmd::Review { file, out, kind, project, profile, record } => {
            let bytes = read_file(&file);
            let project = as_drafted(&data, &cli.data, project.as_deref(), profile.as_deref());
            let record = keep.record(&file, &bytes, record.as_deref());
            let options = word::Options { kind: kind.as_deref(), project: project.as_ref(), record: record.as_ref() };
            let to = out.unwrap_or_else(|| {
                let (name, copy) = own_name(&file);
                let number = copy.map_or(String::new(), |n| format!(" {}", n + 1));
                file.with_file_name(format!("{name}{COPY}{number}.docx"))
            });
            let r = word::review_apart(&data, &bytes, &options, keep.apart().as_deref()).unwrap_or_else(|e| fail(&format!("{}: {e}", file.display())));
            if kind.is_none() && record.is_none() {
                eprintln!("Note: no --type given, so wrong-type clauses were not checked.");
            }
            keep.write(&to, &r.file, &r.record);
            println!("{} finding(s) in {} comment(s). Written to {}", r.findings.len(), r.comments.len(), to.display());
            keep.say(&to);
        }
        Cmd::Summary { from } => {
            let made = with_returned(&data, &cli.data, &mut keep, &from, |bytes, options| word::summary(&data, bytes, options)).unwrap_or_else(|e| fail(&format!("{}: {e}", from.file.display())));
            let to = from.out.unwrap_or_else(|| from.file.with_file_name(format!("{} - Decision summary.docx", own_name(&from.file).0)));
            write_new(&to, &made.file).unwrap_or_else(|e| fail(&e));
            print_state(&made.state);
            println!("Written to {}", to.display());
        }
        Cmd::Publish { from, final_draft: true, .. } => {
            let made = with_returned(&data, &cli.data, &mut keep, &from, |bytes, options| word::final_draft(&data, bytes, options)).unwrap_or_else(|e| fail(&format!("{}: {e}", from.file.display())));
            let to = from.out.unwrap_or_else(|| from.file.with_file_name(format!("{}{DRAFT}.docx", own_name(&from.file).0)));
            keep.write(&to, &made.file, &made.record);
            print_state(&made.state);
            println!("Written to {}", to.display());
        }
        Cmd::Publish { from, drop_my_comments, .. } => {
            let made = with_returned(&data, &cli.data, &mut keep, &from, |bytes, options| word::publish(&data, bytes, options, drop_my_comments)).unwrap_or_else(|stops| {
                eprintln!("No publish copy was written. Settle these points first:");
                stops.iter().for_each(|s| eprintln!("- {s}"));
                std::process::exit(1)
            });
            let to = from.out.unwrap_or_else(|| from.file.with_file_name(format!("{} - Publish copy.docx", own_name(&from.file).0)));
            write_new(&to, &made.file).unwrap_or_else(|e| fail(&e));
            print_state(&made.state);
            println!("Written to {}", to.display());
        }
        Cmd::Profile { cmd: ProfileCmd::SaveAnswers { file, from, answers } } => {
            let templates = Templates::load(&data, &cli.data).unwrap_or_else(|e| fail(&format!("Cannot load templates: {e}")));
            let mut profile = load_profile(&data, &file);
            let project = start(&data, &templates, &from, Some(&profile), None, false);
            let done: Vec<String> = answers.iter().map(|id| match profile.remember(&templates, &project, id) {
                Ok(true) => format!("{id}: saved in place of the old answer"),
                Ok(false) => format!("{id}: saved"),
                Err(e) => fail(&format!("{e}. Nothing was saved.")),
            }).collect();
            let errors = profile.usual_errors(&templates);
            if !errors.is_empty() {
                fail(&format!("{}\nNothing was saved.", errors.join("\n")));
            }
            profile.save(&data, &file).unwrap_or_else(|e| fail(&e));
            done.iter().for_each(|d| println!("{d}"));
        }
        Cmd::Profile { cmd: ProfileCmd::Check { file } } => {
            let profile = load_profile(&data, &file);
            if !profile.usual_answers.is_empty() {
                let templates = Templates::load(&data, &cli.data).unwrap_or_else(|e| fail(&format!("Cannot load templates: {e}")));
                let errors = profile.usual_errors(&templates);
                if !errors.is_empty() {
                    fail(&errors.join("\n"));
                }
            }
            let review = profile.review(&data);
            review.findings.iter().for_each(print_finding);
            review.missing.iter().for_each(|m| println!("[missing] {m}"));
            print_notes(&Some(review.notes));
            println!("No errors. {} warning(s), {} missing detail(s)", review.findings.len(), review.missing.len());
        }
    }
}
