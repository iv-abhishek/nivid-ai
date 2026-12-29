//! Writes comments into a Word file. The file is not built again: marks are put between
//! the bytes that are there, so everything that Nivid does not know stays as it is.

use super::comments::{Comment, shorten};
use super::round::{Point, Status};
use super::read::{Document, Piece, decode};
use super::xml::{UNUSUAL, links_of, prefix};
use crate::Data;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::sync::LazyLock;

/// Stands for the prefix of Word's elements until the text is put in the file.
pub(super) const P: char = '\u{e000}';
/// The mark on the pages that Nivid adds, so that they can be found and removed.
pub(super) const PAGES: &str = "nivid-pages";
/// The start of the name of the marks that Nivid puts around words. Word hides such names.
pub(super) const MARK: &str = "_Nivid";
const CONTENT_TYPE: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml";

/// Text for an XML file. Characters that Word refuses are left out.
pub(super) fn escape(s: &str) -> String {
    let refused = |c: char| (c.is_control() && !matches!(c, '\t' | '\n')) || matches!(c, P | '\u{fffe}' | '\u{ffff}');
    s.chars().filter(|c| !refused(*c)).collect::<String>().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub(super) fn run(text: &str, bold: bool) -> String {
    let look = if bold { format!("<{P}rPr><{P}b/></{P}rPr>") } else { String::new() };
    format!("<{P}r>{look}<{P}t xml:space=\"preserve\">{}</{P}t></{P}r>", escape(text))
}

/// What goes in at one place of the file.
#[derive(Default)]
struct Mark<'a> {
    /// The text element that must be split here.
    split: Option<&'a Piece>,
    ends: String,
    starts: String,
}

/// A line of the findings summary.
pub(super) struct Row<'a> {
    pub point: &'a Point,
    /// The number of the mark that it points to.
    pub mark: Option<usize>,
}

impl Document {
    /// The byte of the file for a place in the text, and the piece to split if it is inside one.
    fn place(&self, at: usize, is_start: bool) -> Option<(usize, Option<&Piece>)> {
        let pieces = &self.walk.pieces;
        let p = if is_start { pieces.iter().find(|p| p.text.end > at)? } else { pieces.iter().rev().find(|p| p.text.start < at)? };
        let run = &self.walk.runs.get(p.run)?.all;
        if is_start && at <= p.text.start && p.first {
            return Some((run.start, None));
        }
        if !is_start && at >= p.text.end && p.last {
            return Some((run.end, None));
        }
        let mut left = at.saturating_sub(p.text.start);
        let mut raw = p.raw.start;
        for (c, bytes) in decode(&self.xml[p.raw.clone()]) {
            if left == 0 {
                break;
            }
            left = left.saturating_sub(c.len_utf8());
            raw += bytes;
        }
        Some((raw, Some(p)))
    }

    /// An older file copy can leave its bookmarks behind, and names must differ.
    pub(super) fn first_name(&self) -> usize {
        static NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"["']_Nivid(\d{1,9})["']"#).expect("valid pattern"));
        numbers(&NAME, &self.xml).max().map_or(1, |n| n + 1)
    }

    /// The document with a mark at each place, and the added pages. A place may have a comment.
    fn marked(&self, places: &[(Range<usize>, Option<usize>)], first_id: usize, pages: &str) -> Result<String, String> {
        static BOOKMARK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"bookmark(?:Start|End)\b[^>]*?\bid\s*=\s*["'](\d+)"#).expect("valid pattern"));
        let next_bookmark = free_ids(numbers(&BOOKMARK, &self.xml), places.len());
        let names = self.first_name();
        let mut marks: BTreeMap<usize, Mark> = BTreeMap::new();
        for (n, (at, comment)) in places.iter().enumerate() {
            let bookmark = next_bookmark + n;
            let only = |s: String| if comment.is_some() { s } else { String::new() };
            let id = first_id + comment.unwrap_or(0);
            let (Some((from, split_from)), Some((to, split_to))) = (self.place(at.start, true), self.place(at.end, false)) else {
                return Err("A comment has no place in the file.".into());
            };
            let start = marks.entry(from).or_default();
            start.split = start.split.or(split_from);
            start.starts += &format!("<{P}bookmarkStart {P}id=\"{bookmark}\" {P}name=\"{}\"/>", bookmark_name(names + n));
            start.starts += &only(format!("<{P}commentRangeStart {P}id=\"{id}\"/>"));
            let end = marks.entry(to).or_default();
            end.split = end.split.or(split_to);
            end.ends += &only(format!("<{P}commentRangeEnd {P}id=\"{id}\"/>"));
            end.ends += &format!("<{P}bookmarkEnd {P}id=\"{bookmark}\"/>");
            end.ends += &only(format!("<{P}r><{P}commentReference {P}id=\"{id}\"/></{P}r>"));
        }
        // Bytes to replace, and what comes in their place.
        let mut edits: Vec<(Range<usize>, String)> = Vec::new();
        let mut split: BTreeMap<usize, &Piece> = BTreeMap::new();
        for (at, m) in marks {
            let inside = m.ends + &m.starts;
            let new = match m.split {
                None => inside,
                Some(p) => {
                    split.insert(p.tag.start, p);
                    let r = &self.walk.runs[p.run];
                    format!("</{P}t></{P}r>{inside}{}{}<{P}t xml:space=\"preserve\">", &self.xml[r.tag.clone()], &self.xml[r.properties.clone()])
                }
            };
            edits.push((at..at, new));
        }
        for p in split.values() {
            // The spaces that Word hid must not show up now.
            edits.push((p.tag.start..p.raw.start, format!("<{P}t xml:space=\"preserve\">")));
            edits.push((p.raw.end..p.outer.end, String::new()));
        }
        let end = self.walk.end.ok_or(UNUSUAL)?;
        edits.push((end..end, pages.into()));
        edits.sort_by_key(|(r, _)| (r.start, r.end));
        let mut out = String::with_capacity(self.xml.len() + edits.iter().map(|(_, s)| s.len()).sum::<usize>());
        let mut from = 0;
        for (r, new) in edits {
            out += self.xml.get(from..r.start).ok_or("Two marks in the file overlap.")?;
            out += &new.replace(P, &self.prefix);
            from = r.end;
        }
        out += &self.xml[from..];
        Ok(out)
    }

    /// The file with these comments, the help page and the summary, with nothing decided yet.
    pub fn file_copy(&self, data: &Data, comments: &[Comment]) -> Result<Vec<u8>, String> {
        let first = self.first_name();
        let placed: Vec<(Range<usize>, Option<usize>)> = comments.iter().enumerate().filter_map(|(n, c)| Some((c.at.clone()?, Some(n)))).collect();
        let mark = |n: usize| placed.iter().position(|(_, c)| *c == Some(n)).map(|k| first + k);
        let point = |n: usize, f| (super::round::open_point(data, self, f, comments[n].at.as_ref()), mark(n));
        let points: Vec<(Point, Option<usize>)> = comments.iter().enumerate().flat_map(|(n, c)| c.findings.iter().map(move |f| (n, f))).map(|(n, f)| point(n, f)).collect();
        let rows: Vec<Row> = points.iter().map(|(p, mark)| Row { point: p, mark: *mark }).collect();
        self.write(data, comments, &placed, &rows, "")
    }

    /// `id` is written in the added pages, so that the record of this file can be told from others.
    pub(super) fn write(&self, data: &Data, comments: &[Comment], places: &[(Range<usize>, Option<usize>)], rows: &[Row], id: &str) -> Result<Vec<u8>, String> {
        static COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"comment(?:RangeStart|RangeEnd|Reference)\b[^>]*?\bid\s*=\s*["'](\d+)"#).expect("valid pattern"));
        let used = self.comments().iter().filter_map(|c| c.id.parse().ok()).chain(numbers(&COMMENT, &self.xml));
        let first_id = free_ids(used, comments.len());
        let mut changed = BTreeMap::new();
        changed.insert(self.main.clone(), self.marked(places, first_id, &pages(data, rows, id))?);
        // A comment without a place is only in the summary.
        let placed = comments.iter().enumerate().filter(|(_, c)| c.at.is_some());
        let new: String = placed.map(|(n, c)| comment(c, first_id + n, &data.comments.initials)).collect();
        if !new.is_empty() {
            self.put_comments(&new, &mut changed)?;
        }
        self.package.with(changed)
    }

    fn put_comments(&self, new: &str, changed: &mut BTreeMap<String, String>) -> Result<(), String> {
        if let Some(name) = &self.comments_part
            && let Some(xml) = self.package.part(name)?
        {
            prefix(&xml).ok_or(UNUSUAL)?;
            changed.insert(name.clone(), add_inside(&xml, "comments", |p| new.replace(P, p))?);
            return Ok(());
        }
        let dir = self.main.rsplit_once('/').map_or(String::new(), |(d, _)| format!("{d}/"));
        let free = |name: &String| matches!(self.package.part(name), Ok(None));
        let names = std::iter::once(format!("{dir}comments.xml")).chain((1..).map(|n| format!("{dir}comments{n}.xml")));
        let linked = self.comments_part.clone();
        let is_linked = linked.is_some();
        let name = linked.or_else(|| names.take(100).find(free)).ok_or(UNUSUAL)?;
        let body = new.replace(P, "w:");
        changed.insert(name.clone(), format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:comments xmlns:w=\"{}\">{body}</w:comments>", self.namespace));

        let types = self.package.part("[Content_Types].xml")?.unwrap_or_default();
        if !types.contains(&format!("\"/{name}\"")) {
            changed.insert("[Content_Types].xml".into(), add_inside(&types, "Types", |p| format!("<{p}Override PartName=\"/{name}\" ContentType=\"{CONTENT_TYPE}\"/>"))?);
        }
        if is_linked {
            return Ok(());
        }

        let list = links_of(&self.main);
        let links = self.package.part(&list)?.unwrap_or_else(|| "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"></Relationships>".into());
        let id = (1..).map(|n| format!("rIdComments{n}")).find(|id| !links.contains(&format!("\"{id}\""))).unwrap_or_default();
        let link = |p: &str| format!("<{p}Relationship Id=\"{id}\" Type=\"{}comments\" Target=\"/{name}\"/>", self.link_base);
        changed.insert(list, add_inside(&links, "Relationships", link)?);
        Ok(())
    }
}

/// The help page and the summary, in a frame that Nivid can find again.
pub(super) fn pages(data: &Data, rows: &[Row], id: &str) -> String {
    let t = &data.comments;
    let mut out = title(&t.help.title, true);
    t.help.lines.iter().for_each(|l| out += &line(l));
    out += &title(&t.summary.title, true);
    out += &if rows.is_empty() { line(&t.summary.none) } else { summary(data, rows) };
    out += &vetting(data, rows);
    let tag = if id.is_empty() { PAGES.to_string() } else { format!("{PAGES}-{id}") };
    // People type at the end of a document. Their words must not land inside the frame.
    format!("<{P}sdt><{P}sdtPr><{P}alias {P}val=\"Nivid\"/><{P}tag {P}val=\"{tag}\"/></{P}sdtPr><{P}sdtContent>{out}</{P}sdtContent></{P}sdt><{P}p/>")
}

pub(super) fn line(s: &str) -> String {
    format!("<{P}p><{P}pPr><{P}spacing {P}after=\"120\"/></{P}pPr>{}</{P}p>", run(s, false))
}

pub(super) fn title(s: &str, new_page: bool) -> String {
    let look = if new_page { format!("<{P}pPr><{P}pageBreakBefore/></{P}pPr>") } else { String::new() };
    format!("<{P}p>{look}{}</{P}p>", run(s, true))
}

/// A table with lines, and the paragraph that Word needs after it. The cells hold runs.
pub(super) fn table<const N: usize>(widths: [usize; N], head: &[String; N], rows: impl IntoIterator<Item = [String; N]>) -> String {
    let cell = |n: usize, inside: &str| format!("<{P}tc><{P}tcPr><{P}tcW {P}w=\"{}\" {P}type=\"dxa\"/></{P}tcPr><{P}p>{inside}</{P}p></{P}tc>", widths[n]);
    let head: String = head.iter().enumerate().map(|(i, s)| cell(i, &run(s, true))).collect();
    let side = |side: &str| format!("<{P}{side} {P}val=\"single\" {P}sz=\"4\" {P}space=\"0\" {P}color=\"auto\"/>");
    let sides: String = ["top", "left", "bottom", "right", "insideH", "insideV"].iter().map(|s| side(s)).collect();
    let grid: String = widths.iter().map(|w| format!("<{P}gridCol {P}w=\"{w}\"/>")).collect();
    let row = |cells: [String; N]| format!("<{P}tr>{}</{P}tr>", cells.iter().enumerate().map(|(i, s)| cell(i, s)).collect::<String>());
    let body: String = rows.into_iter().map(row).collect();
    format!(
        "<{P}tbl><{P}tblPr><{P}tblW {P}w=\"{}\" {P}type=\"dxa\"/><{P}tblBorders>{sides}</{P}tblBorders><{P}tblLayout {P}type=\"fixed\"/></{P}tblPr><{P}tblGrid>{grid}</{P}tblGrid><{P}tr><{P}trPr><{P}tblHeader/></{P}trPr>{head}</{P}tr>{body}</{P}tbl><{P}p/>",
        widths.iter().sum::<usize>()
    )
}

/// The page of a mark. Word fills in the number when the user updates the field. It must not be told to do
/// so when the file opens ("dirty"): with many comments on a long document it hangs.
/// The page marks that Word leaves in a file are not used: they can be pages out.
fn page(mark: Option<usize>) -> String {
    let unknown = run("\u{2013}", false);
    match mark {
        Some(n) => format!("<{P}fldSimple {P}instr=\" PAGEREF {} \\h \">{unknown}</{P}fldSimple>", bookmark_name(n)),
        None => unknown,
    }
}

fn summary(data: &Data, rows: &[Row]) -> String {
    const LONGEST: usize = 160;
    // In twentieths of a point; together the width of an A4 page with usual margins.
    const WIDTHS: [usize; 6] = [1100, 1100, 700, 2200, 2700, 1200];
    let t = &data.comments;
    let cells = |r: &&Row| {
        let p = r.point;
        let text = |s: &str| run(s, false);
        [text(&p.rule), text(t.severity(&p.severity)), page(r.mark), text(&p.clause), text(&shorten(&p.message, LONGEST)), text(t.status(p.status))]
    };
    let mut sorted: Vec<&Row> = rows.iter().collect();
    sorted.sort_by_key(|r| (t.rank(&r.point.severity), r.point.status != Status::Pending));
    table(WIDTHS, &t.summary.columns, sorted.iter().map(cells))
}

/// The page for the legal cell. It is there only if a legal point of high severity is not settled.
fn vetting(data: &Data, rows: &[Row]) -> String {
    const LONGEST: usize = 400;
    const WIDTHS: [usize; 5] = [1000, 2000, 700, 3000, 2300];
    let t = &data.comments;
    let settled = |s: Status| matches!(s, Status::Changed | Status::Deleted | Status::RuleChanged);
    let points: Vec<&Row> = rows.iter().filter(|r| data.legal.row(&r.point.rule).is_some() && r.point.severity == "high" && !settled(r.point.status)).collect();
    if points.is_empty() {
        return String::new();
    }
    let cells = |r: &&Row| {
        let text = |s: &str| run(s, false);
        let risk = data.legal.row(&r.point.rule).map_or("", |l| &l.risk);
        [text(&r.point.rule), text(&r.point.clause), page(r.mark), text(&shorten(&format!("{} {risk}", r.point.message), LONGEST)), text("")]
    };
    let lines: String = t.legal.lines.iter().map(|l| line(l)).collect();
    title(&t.legal.title, true) + &lines + &table(WIDTHS, &t.legal.columns, points.iter().map(cells))
}

fn bookmark_name(n: usize) -> String {
    format!("{MARK}{n}")
}

fn numbers<'a>(pattern: &'a Regex, xml: &'a str) -> impl Iterator<Item = usize> + 'a {
    pattern.captures_iter(xml).filter_map(|c| c[1].parse().ok())
}

/// The start of the first run of ids that are not used.
fn free_ids(used: impl Iterator<Item = usize>, count: usize) -> usize {
    let mut start = 0;
    for id in used.collect::<BTreeSet<_>>() {
        if id >= start + count {
            break;
        }
        start = id + 1;
    }
    start
}

fn comment(c: &Comment, id: usize, initials: &str) -> String {
    let body: String = c.paragraphs.iter().enumerate().map(|(n, s)| format!("<{P}p>{}</{P}p>", run(s, n == 0))).collect();
    format!("<{P}comment {P}id=\"{id}\" {P}author=\"{}\" {P}initials=\"{}\">{body}</{P}comment>", escape(&c.author), escape(initials))
}

/// Adds an element at the end of the root, whose name may have a prefix.
fn add_inside(xml: &str, root: &str, new: impl Fn(&str) -> String) -> Result<String, String> {
    let close = Regex::new(&format!(r"</((?:\w+:)?){root}\s*>\s*$")).map_err(|e| e.to_string())?;
    if let Some(c) = close.captures(xml) {
        let at = c.get(0).map_or(xml.len(), |m| m.start());
        return Ok(format!("{}{}{}", &xml[..at], new(&c[1]), &xml[at..]));
    }
    let empty = Regex::new(&format!(r"<((?:\w+:)?){root}\b([^>]*)/>\s*$")).map_err(|e| e.to_string())?;
    let c = empty.captures(xml).ok_or(UNUSUAL)?;
    let at = c.get(0).map_or(xml.len(), |m| m.start());
    Ok(format!("{}<{}{root}{}>{}</{}{root}>", &xml[..at], &c[1], &c[2], new(&c[1]), &c[1]))
}
