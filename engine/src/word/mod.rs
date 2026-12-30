//! Reads a Word file, and writes what Nivid finds as normal Word comments on the exact words.
//! The text of the document is never changed.

mod build;
mod clean;
mod comments;
mod outputs;
mod read;
mod round;
mod write;
mod xml;

pub use build::from_draft;
pub use comments::{Comment, CommentTable, comments_for};
pub use outputs::{Made, decisions, final_draft, publish, summary};
pub use read::{Document, Existing, Line, file_id};
pub use round::{Change, ChangeKind, Decisions, Point, RECORD_VERSION, Record, Status};

use crate::document::check_outside;
use crate::{Data, Draft, Finding, LegalContext, Profile, Project, Templates, check_legal, check_clause_types_with, check_document, check_figures, check_marks, check_terms, check_text, compute, figures_map};

/// What is known about the bid, besides its document.
#[derive(Debug, Clone, Copy, Default)]
pub struct Options<'a> {
    /// The procurement type. Needed for the check on clauses that do not belong.
    pub kind: Option<&'a str>,
    pub project: Option<&'a Project>,
    /// What Nivid kept when it made the file copy. The type and the project of that review are
    /// used again if they are not given.
    pub record: Option<&'a Record>,
}

/// The file copy, and what went into it.
pub struct Reviewed {
    pub file: Vec<u8>,
    pub findings: Vec<Finding>,
    /// The comments that are new in this copy.
    pub comments: Vec<Comment>,
    pub record: Record,
}

/// The Word file of a draft, with a comment for each finding, and its record. `typed` is the project
/// as it was entered: the record keeps what the draft has filled in beyond it.
pub fn draft_copy(data: &Data, t: &Templates, d: &Draft, typed: &serde_json::Value, who: Option<&Profile>, logo: Option<&[u8]>, apart: Option<&str>) -> Result<Reviewed, String> {
    let file = from_draft(data, t, d, who, logo)?;
    let options = Options { kind: Some(&d.kind), project: Some(&d.project), record: None };
    let mut r = review_apart(data, &file, &options, apart)?;
    r.record.usual = crate::filled_in(typed, &d.project);
    Ok(r)
}

/// Checks a Word file, and makes the file copy with a comment for each finding. With the record,
/// it does the same for a file copy that came back from the officer.
pub fn review(data: &Data, file: &[u8], options: &Options) -> Result<Reviewed, String> {
    review_apart(data, file, options, None)
}

/// The same. `apart` keeps this file copy apart from another one with the same text, as a
/// value that is never used again. Needed where records are found by the id of the file copy.
pub fn review_apart(data: &Data, file: &[u8], options: &Options, apart: Option<&str>) -> Result<Reviewed, String> {
    let doc = Document::read(file)?;
    if options.record.is_none() && (doc.comments().iter().any(|c| data.comments.is_own(c)) || doc.xml.contains(&format!("\"{}", write::PAGES))) {
        return Err("This file already has Nivid comments. Give the record that Nivid saved with this copy, or review the file from before the comments were added.".into());
    }
    round::Round::new(data, &doc, options)?.file_copy(data, doc, options.record, apart)
}

fn findings(data: &Data, doc: &Document, options: &Options) -> Result<Vec<Finding>, String> {
    let text = doc.text();
    let mut out = check_text(data, text);
    out.extend(check_marks(data, text));
    out.extend(check_document(data, options.project, text)?);
    if let Some(kind) = options.kind {
        out.extend(check_clause_types_with(data, kind, options.project.and_then(Project::clause_modules).as_deref(), text)?);
    }
    if let Some(p) = options.project {
        out.extend(check_figures(data, p, &figures_map(&compute(data, p))));
    }
    if let Some(p) = options.project.filter(|p| p.terms.is_some()) {
        out.extend(check_terms(data, p)?);
    }
    let context = LegalContext { project: options.project, kind: options.kind, whole: true, findings: &out };
    let legal = check_legal(data, text, &context)?;
    out.extend(legal);
    // Comments cannot stand in these places in every version of Word.
    let mut seen = std::collections::HashSet::new();
    let whole = check_outside(data, &doc.outside)?.into_iter().chain(check_marks(data, &doc.outside)).filter(|f| data.comments.outside_checks.contains(&f.rule));
    // Word often keeps the same footer once for each section.
    let outside = check_text(data, &doc.outside).into_iter().chain(whole).filter(|f| seen.insert((f.rule.clone(), f.detail.clone())));
    out.extend(outside.map(|f| Finding { at: None, detail: format!("{}: {}", data.comments.outside, f.detail), ..f }));
    Ok(out)
}
