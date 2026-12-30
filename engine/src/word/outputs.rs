//! What comes after the review: the final draft, the decision summary and the publish copy.

use super::comments::shorten;
use super::read::Document;
use super::round::{ChangeKind, Decisions, Point, Record, Round, Status};
use super::write::{P, line, run, table, title};
use super::xml::pack;
use super::{Options, clean};
use crate::{Data, is_foreign};
use std::collections::HashSet;

/// A new file, where the review stands, and the record that goes with the new file.
pub struct Made {
    pub file: Vec<u8>,
    pub state: Decisions,
    pub record: Record,
}

/// What was decided so far on each point. Nothing is written.
pub fn decisions(data: &Data, file: &[u8], options: &Options) -> Result<Decisions, String> {
    let doc = Document::read(file)?;
    Round::new(data, &doc, options)?.decisions(data, &doc)
}

/// The document without Nivid's comments and pages. The officer's own comments stay.
pub fn final_draft(data: &Data, file: &[u8], options: &Options) -> Result<Made, String> {
    let doc = Document::read(file)?;
    let round = Round::new(data, &doc, options)?;
    round.nothing_on_pages()?;
    let out = clean::strip(&doc, &doc.own_threads(&data.comments))?;
    same_words(&doc, &out)?;
    Ok(Made { file: out, state: round.decisions(data, &doc)?, record: round.record_without_comments(&doc) })
}

/// Nivid never changes the words of a document. This makes sure of it.
fn same_words(doc: &Document, file: &[u8]) -> Result<Document, String> {
    let new = Document::read(file)?;
    if new.text() != doc.text() || new.outside != doc.outside {
        return Err("The words of the document would change. Nothing was written. Open the file in Word, save it again and try once more.".into());
    }
    Ok(new)
}

/// The copy for the public: no comments, no pages of Nivid, no personal or machine data.
/// `without_comments`: the officer agrees that the open comments are left out.
/// The error lists each thing that must be settled first.
pub fn publish(data: &Data, file: &[u8], options: &Options, without_comments: bool) -> Result<Made, Vec<String>> {
    const SHOWN: usize = 10;
    let one = |e: String| vec![e];
    let doc = Document::read(file).map_err(one)?;
    let round = Round::new(data, &doc, options).map_err(one)?;
    let mut state = round.decisions(data, &doc).map_err(one)?;
    let mut stops = round.blocking(data);
    // Comments leave this copy in any case. The open ones are listed below.
    stops.extend(round.lost_with_pages(false));
    let t = &data.comments.decisions;
    let with_words: Vec<_> = state.changes.iter().filter(|c| !c.words.is_empty()).collect();
    stops.extend(with_words.iter().take(SHOWN).map(|c| format!("Open tracked change ({}): \"{}\"", t.kind(c.kind), shorten(&c.words, 80))));
    let more = state.changes.len() - with_words.len().min(SHOWN);
    if more > 0 {
        stops.push(format!("{more} more open tracked change(s). Accept or reject all changes in Word."));
    }
    stops.extend(state.fields.iter().map(|f| super::round::field(f)));
    if !without_comments {
        stops.extend(state.open_comments.iter().map(|c| format!("Your comment is still open: \"{}\"", shorten(&c.text.replace('\n', " "), 80))));
    }
    if !stops.is_empty() {
        return Err(stops);
    }
    let all: HashSet<String> = doc.comments().iter().map(|c| c.id.clone()).collect();
    let (out, notes) = clean::strip(&doc, &all).and_then(|f| clean::clean(&f)).map_err(one)?;
    let new = same_words(&doc, &out).map_err(one)?;
    if !new.comments().is_empty() || new.xml.contains(super::write::PAGES) {
        return Err(vec![super::xml::UNUSUAL.into()]);
    }
    // The officer agreed to leave these comments out.
    let left_out = round.lost_with_pages(true);
    state.notes.retain(|n| !left_out.contains(n));
    state.notes.extend(notes);
    Ok(Made { file: out, state, record: round.record_without_comments(&doc) })
}

/// The note for the competent authority: each High and Medium point once, the open ones first.
pub fn summary(data: &Data, file: &[u8], options: &Options) -> Result<Made, String> {
    let doc = Document::read(file)?;
    let round = Round::new(data, &doc, options)?;
    let state = round.decisions(data, &doc)?;
    Ok(Made { file: sheet(data, &state)?, record: round.record_without_comments(&doc), state })
}

impl super::comments::CommentTable {
    /// The name of a kind of tracked change.
    pub(crate) fn change(&self, k: ChangeKind) -> &str {
        self.decisions.kind(k)
    }
}

impl super::comments::DecisionWords {
    fn kind(&self, k: ChangeKind) -> &str {
        match k {
            ChangeKind::Added => &self.added,
            ChangeKind::Deleted => &self.deleted,
            ChangeKind::Moved => &self.moved,
            ChangeKind::Format => &self.format,
        }
    }

    /// Words of the document or of the officer, or a remark if they are not in English.
    fn english(&self, s: &str, or: &str) -> String {
        if s.contains(is_foreign) { or.to_string() } else { rupees(s) }
    }
}

/// "Rs." in place of the rupee sign.
fn rupees(s: &str) -> String {
    let mut parts = s.split('\u{20b9}');
    let first = parts.next().unwrap_or("").to_string();
    parts.fold(first, |all, p| format!("{all}Rs. {}", p.trim_start()))
}

fn sheet(data: &Data, state: &Decisions) -> Result<Vec<u8>, String> {
    // In twentieths of a point; together the width of an A4 page on its side.
    const WIDTHS: [usize; 6] = [2300, 1000, 4600, 1900, 3000, 1770];
    const CHANGES: [usize; 2] = [2000, 12570];
    const LONGEST: usize = 160;
    let t = &data.comments;
    let w = &t.decisions;
    let row = |p: &&Point| {
        let what = if p.words.is_empty() { &p.detail } else { &p.words };
        let mut flagged = rupees(&p.message);
        if !what.is_empty() && !p.message.contains(what.as_str()) {
            flagged += &format!(" {}{}", w.words, w.english(&shorten(what, LONGEST), &w.not_english));
        }
        let reason = p.reason.as_deref().map_or("\u{2013}".to_string(), |r| w.english(r, &w.reason_not_english));
        [w.english(&p.clause, &w.not_english), t.severity(&p.severity).to_string(), flagged, t.status(p.status).to_string(), reason, rupees(&p.source)].map(|s| run(&s, false))
    };
    let mut points: Vec<&Point> = state.points.iter().filter(|p| ["high", "medium"].contains(&p.severity.as_str())).collect();
    points.sort_by_key(|p| t.rank(&p.severity));
    let (open, decided): (Vec<&Point>, Vec<&Point>) = points.into_iter().partition(|p| p.status == Status::Pending);
    let list = |points: &[&Point]| if points.is_empty() { line(&w.none) } else { table(WIDTHS, &w.columns, points.iter().map(row)) };
    let mut body = title(&w.title, false);
    w.lines.iter().for_each(|l| body += &line(l));
    body += &(title(t.status(Status::Pending), false) + &list(&open));
    body += &(title(&w.decided, false) + &list(&decided));
    if !state.changes.is_empty() {
        let (with_words, others): (Vec<_>, Vec<_>) = state.changes.iter().partition(|c| !c.words.is_empty());
        let mut rows: Vec<[String; 2]> = with_words.iter().map(|c| [w.kind(c.kind).to_string(), w.english(&shorten(&c.words, LONGEST), &w.not_english)]).collect();
        for kind in [ChangeKind::Added, ChangeKind::Deleted, ChangeKind::Moved, ChangeKind::Format] {
            let count = others.iter().filter(|c| c.kind == kind).count();
            if count > 0 {
                rows.push([format!("{} ({count})", w.kind(kind)), w.no_words.clone()]);
            }
        }
        body += &(title(&w.changes, false) + &table(CHANGES, &w.change_columns, rows.into_iter().map(|r| r.map(|s| run(&s, false)))));
    }
    new_file(&body.replace(P, "w:"))
}

/// A Word file with this body, on an A4 page on its side.
fn new_file(body: &str) -> Result<Vec<u8>, String> {
    const HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
    const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
    const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    const PACKAGE: &str = "http://schemas.openxmlformats.org/package/2006";
    const TYPE: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml";
    let page = "<w:sectPr><w:pgSz w:w=\"16838\" w:h=\"11906\" w:orient=\"landscape\"/><w:pgMar w:top=\"1134\" w:right=\"1134\" w:bottom=\"1134\" w:left=\"1134\" w:header=\"567\" w:footer=\"567\" w:gutter=\"0\"/></w:sectPr>";
    let parts = [
        ("[Content_Types].xml", format!("<Types xmlns=\"{PACKAGE}/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"{TYPE}.document.main+xml\"/><Override PartName=\"/word/styles.xml\" ContentType=\"{TYPE}.styles+xml\"/></Types>")),
        ("_rels/.rels", format!("<Relationships xmlns=\"{PACKAGE}/relationships\"><Relationship Id=\"rId1\" Type=\"{R}/officeDocument\" Target=\"word/document.xml\"/></Relationships>")),
        ("word/document.xml", format!("<w:document xmlns:w=\"{W}\"><w:body>{body}{page}</w:body></w:document>")),
        ("word/_rels/document.xml.rels", format!("<Relationships xmlns=\"{PACKAGE}/relationships\"><Relationship Id=\"rId1\" Type=\"{R}/styles\" Target=\"styles.xml\"/></Relationships>")),
        ("word/styles.xml", format!("<w:styles xmlns:w=\"{W}\"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii=\"Arial\" w:hAnsi=\"Arial\" w:cs=\"Arial\"/><w:sz w:val=\"19\"/><w:lang w:val=\"en-IN\"/></w:rPr></w:rPrDefault></w:docDefaults><w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style></w:styles>")),
    ];
    let whole: Vec<(&str, String)> = parts.into_iter().map(|(n, x)| (n, format!("{HEAD}{x}"))).collect();
    pack(whole.iter().map(|(n, x)| (*n, x.as_bytes())))
}
