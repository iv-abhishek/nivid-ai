//! Reads a Word file, and writes what Nivid finds as normal Word comments on the exact words.
//! The text of the document is never changed.

mod comments;
mod read;
mod write;
mod xml;

pub use comments::{Comment, CommentTable, comments_for};
pub use read::{Document, Existing};

use crate::{Data, Finding, Project, check_clause_types_with, check_document, check_terms, check_text};

/// What is known about the bid, besides its document.
#[derive(Debug, Clone, Copy, Default)]
pub struct Options<'a> {
    /// The procurement type. Needed for the check on clauses that do not belong.
    pub kind: Option<&'a str>,
    pub project: Option<&'a Project>,
}

/// The file copy, and what went into it.
pub struct Reviewed {
    pub file: Vec<u8>,
    pub findings: Vec<Finding>,
    pub comments: Vec<Comment>,
}

/// Checks a Word file, and makes the file copy with a comment for each finding.
pub fn review(data: &Data, file: &[u8], options: &Options) -> Result<Reviewed, String> {
    let doc = Document::read(file)?;
    if doc.comments().iter().any(|c| data.comments.is_own(&c.author)) || doc.xml.contains(&format!("\"{}\"", write::PAGES)) {
        return Err("This file already has Nivid comments. Review the file from before the comments were added.".into());
    }
    let findings = findings(data, &doc, options)?;
    let comments = comments_for(data, &doc, &findings);
    Ok(Reviewed { file: doc.file_copy(data, &comments)?, findings, comments })
}

fn findings(data: &Data, doc: &Document, options: &Options) -> Result<Vec<Finding>, String> {
    let text = doc.text();
    let mut out = check_text(data, text);
    out.extend(check_document(data, options.project, text)?);
    if let Some(kind) = options.kind {
        out.extend(check_clause_types_with(data, kind, options.project.and_then(|p| p.modules.as_deref()), text)?);
    }
    if let Some(p) = options.project.filter(|p| p.terms.is_some()) {
        out.extend(check_terms(data, p)?);
    }
    // Comments cannot stand in these places in every version of Word.
    let outside_checks = |f: &Finding| data.comments.outside_checks.contains(&f.rule);
    let outside = check_text(data, &doc.outside).into_iter().chain(check_document(data, None, &doc.outside)?.into_iter().filter(outside_checks));
    out.extend(outside.map(|f| Finding { at: None, detail: format!("{}: \"{}\"", data.comments.outside, f.detail), ..f }));
    Ok(out)
}
