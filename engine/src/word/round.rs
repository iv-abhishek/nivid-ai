//! The file copy comes back from the officer. This works out what was decided on each point,
//! by comparing the file with the record that Nivid kept on the same machine.

use super::comments::{Comment, CommentTable, comments_with};
use super::read::{Document, Existing};
use super::write::{P, PAGES, Row, pages};
use super::xml::Node;
use super::{Options, Reviewed, clean};
use crate::{Data, Finding, Project, fingerprint, is_foreign};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::ops::Range;

/// The form of the record. A record of another form is refused.
pub const RECORD_VERSION: u32 = 1;

/// What the officer decided on a point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Pending,
    /// The words were changed, and the point is gone.
    Changed,
    /// The words stand, and a reply gives the reason.
    Kept,
    KeptNoReason,
    KeptCommentDeleted,
    /// The whole clause is gone.
    Deleted,
    /// The words stand, but the rule no longer raises the point.
    RuleChanged,
}

impl Status {
    fn is_kept(self) -> bool {
        matches!(self, Status::Kept | Status::KeptNoReason | Status::KeptCommentDeleted)
    }

    /// The point is no longer in the document.
    fn is_settled(self) -> bool {
        matches!(self, Status::Changed | Status::Deleted | Status::RuleChanged)
    }
}

/// One finding, and what became of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub rule: String,
    pub severity: String,
    pub message: String,
    pub detail: String,
    pub source: String,
    pub clause: String,
    pub status: Status,
    /// The officer's own words.
    pub reason: Option<String>,
    /// The words that it is about. Empty: it is about the document as a whole.
    pub words: String,
    /// The paragraph that they stand in.
    around: String,
    /// The number of the mark around the words, and the comment on them.
    mark: Option<usize>,
    comment: Option<String>,
    /// The row that gave the check its limit, and what the rule said.
    row: Option<String>,
    print: Option<u64>,
}

/// What Nivid keeps on the machine about a file copy. It holds words of the document.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Record {
    version: u32,
    /// The id that is also in the file copy.
    file: String,
    kind: Option<String>,
    project: Option<serde_json::Value>,
    /// What the draft took from the department profile. A project file that is given later does not
    /// have it, so it is filled in again.
    #[serde(default, skip_serializing_if = "serde_json::Value::is_null")]
    pub usual: serde_json::Value,
    pub points: Vec<Point>,
    /// The words that Nivid wrote on its own pages, to find what others typed there.
    #[serde(default)]
    pages: Vec<String>,
    /// The words of the document, as a number, to see whether anyone changed them.
    #[serde(default)]
    text: Option<u64>,
}

impl Record {
    pub fn parse(json: &str) -> Result<Record, String> {
        // The parser's own message can quote the document.
        let bad = |e: serde_json::Error| match e.line() {
            0 => "The record cannot be read. It is not in the right form.".to_string(),
            line => format!("The record cannot be read. It is not in the right form, at line {line}, column {}.", e.column()),
        };
        let v: serde_json::Value = serde_json::from_str(json).map_err(bad)?;
        if v["version"] != RECORD_VERSION {
            return Err("The record was made by another version of Nivid.".into());
        }
        serde_json::from_value(v).map_err(bad)
    }

    /// Whether this can be the file that was reviewed, with changes. Another document has other
    /// paragraphs, and must not get the points of this one.
    pub fn fits(&self, file: &[u8]) -> Result<bool, String> {
        let doc = Document::read(file)?;
        let text = plain(doc.text());
        let about: HashSet<String> = self.points.iter().filter(|p| !p.status.is_settled()).map(|p| plain(&p.around)).filter(|a| !a.is_empty()).collect();
        let there = about.iter().filter(|a| text.contains(a.as_str())).count();
        Ok(there * 2 >= about.len())
    }

    /// The title of the project that the review knew.
    pub(crate) fn project(&self) -> Option<&serde_json::Value> {
        self.project.as_ref()
    }
}

/// A tracked change that nobody has accepted or rejected.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub kind: ChangeKind,
    /// Empty: a paragraph mark, a row, or only the look of the text.
    pub words: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Added,
    Deleted,
    Moved,
    Format,
}

/// Where a file stands.
#[derive(Debug, Clone)]
pub struct Decisions {
    pub points: Vec<Point>,
    /// The officer's own comments that are not resolved.
    pub open_comments: Vec<Existing>,
    pub changes: Vec<Change>,
    /// Fields that show a person or a folder.
    pub fields: Vec<String>,
    /// What the officer should know or look at.
    pub notes: Vec<String>,
}

/// Why a point is raised again.
#[derive(Clone, Copy, PartialEq)]
enum Again {
    WordsChanged,
    RuleChanged,
}

struct Item {
    point: Point,
    /// The finding in the file as it is now.
    now: Option<usize>,
    /// Nivid's comment in the file, as a place in the list of comments.
    comment: Option<usize>,
    again: Option<Again>,
}

struct Found {
    finding: Finding,
    at: Option<Range<usize>>,
    /// Empty if the finding has no words of its own.
    words: String,
    around: String,
}

/// A file that was compared with its record.
pub(super) struct Round {
    items: Vec<Item>,
    found: Vec<Found>,
    kind: Option<String>,
    project: Option<serde_json::Value>,
    usual: serde_json::Value,
    notes: Vec<String>,
    /// What people wrote on Nivid's own pages, where it would be lost.
    on_pages: OnPages,
}

/// Text without differences that nobody sees.
fn plain(s: &str) -> String {
    s.split(|c: char| c.is_whitespace() || c.is_control()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

fn overlap(a: &Range<usize>, b: &Range<usize>) -> bool {
    a.start < b.end && b.start < a.end
}

/// Whether most words of a paragraph are still in another one.
fn similar(a: &str, b: &str) -> bool {
    let words = |s: &str| s.split_whitespace().map(str::to_lowercase).collect::<HashSet<_>>();
    let (a, b) = (words(a), words(b));
    let both = a.intersection(&b).count();
    both > 0 && both * 2 >= a.union(&b).count()
}

fn print(data: &Data, rule: &str, row: Option<&str>) -> u64 {
    let of = |id: &str| data.prints.get(id).copied().unwrap_or(0);
    fingerprint(&format!("{} {}", of(rule), row.map_or(0, of)))
}

impl Document {
    fn paragraph_at(&self, at: usize) -> &str {
        let p = self.walk.paragraphs.iter().find(|p| p.text.start <= at && at < p.text.end);
        p.map_or("", |p| &self.text()[p.text.clone()])
    }

    /// The words as a number.
    pub(super) fn print(&self) -> u64 {
        fingerprint(&format!("{} {}", plain(self.text()), plain(&self.outside)))
    }

    /// Whether a comment is a reply to another, or a reply to a reply.
    fn is_under(&self, c: &Existing, top: &str) -> bool {
        const DEEPEST: usize = 50;
        let above = |id: &&String| self.above.get(*id);
        std::iter::successors(c.parent.as_ref(), above).take(DEEPEST).any(|id| id == top)
    }

    /// What people wrote under a comment.
    fn replies(&self, t: &CommentTable, top: &str) -> Option<String> {
        let all = self.comments().iter().filter(|c| self.is_under(c, top) && !t.is_own(c)).map(|c| plain(&c.text));
        Some(all.filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")).filter(|s| !s.is_empty())
    }

    /// Nivid's comments with all that was written under them.
    pub(super) fn own_threads(&self, t: &CommentTable) -> HashSet<String> {
        const DEEPEST: usize = 50;
        let tops: HashSet<&String> = self.comments().iter().filter(|c| t.is_own(c)).map(|c| &c.id).collect();
        let all = self.comments().iter().filter(|c| std::iter::successors(Some(&c.id), |id| self.above.get(*id)).take(DEEPEST).any(|id| tops.contains(id)));
        all.map(|c| c.id.clone()).collect()
    }

    fn has_own(&self, t: &CommentTable) -> bool {
        self.comments().iter().any(|c| t.is_own(c)) || !self.walk.marks.is_empty() || self.xml.contains(&format!("\"{PAGES}"))
    }

    /// What people wrote on the pages that Nivid added.
    fn on_pages(&self, t: &CommentTable, record: Option<&Record>) -> OnPages {
        // Without the record, nothing is known about the words in the summary.
        let written = record.map(|r| &r.pages).filter(|p| !p.is_empty());
        let texts = || [&t.help.title, &t.summary.title, &t.summary.none, &t.legal.title].into_iter().chain(&t.help.lines).chain(&t.legal.lines).map(|s| plain(s));
        // Whole paragraphs count, each as often as Nivid wrote it. A heading that an officer
        // types can be the same as a part of Nivid's own words.
        let mut known: HashMap<String, usize> = HashMap::new();
        written.map_or_else(|| texts().collect(), Clone::clone).into_iter().for_each(|s| *known.entry(s).or_default() += 1);
        let is_number = |s: &str| s.chars().all(|c| c.is_ascii_digit() || c == '\u{2013}');
        let mut words = Vec::new();
        for (s, in_table) in &self.walk.page_words {
            let s = plain(s);
            match known.get_mut(&s).filter(|n| **n > 0) {
                Some(n) => *n -= 1,
                None if is_number(&s) || (written.is_none() && *in_table) => {}
                None => words.push(s),
            }
        }
        let own = self.own_threads(t);
        let comments = self.comments().iter().filter(|c| self.walk.page_comments.contains(&c.id) && !own.contains(&c.id)).map(|c| plain(&c.text)).collect();
        OnPages { words, comments }
    }
}

/// What people left on Nivid's pages.
struct OnPages {
    words: Vec<String>,
    comments: Vec<String>,
}

/// The points that can be read from Nivid's comments alone.
fn points_of_comments(data: &Data, doc: &Document) -> Vec<(Point, usize)> {
    let t = &data.comments;
    let mut out = Vec::new();
    for (n, c) in doc.comments().iter().enumerate().filter(|(_, c)| t.is_own(c)) {
        let lines: Vec<&str> = c.text.lines().collect();
        for (i, (rule, severity)) in lines.iter().enumerate().filter_map(|(i, l)| Some((i, t.read_title(l)?))) {
            let point = Point {
                rule: rule.into(),
                severity: severity.into(),
                message: lines.get(i + 1).unwrap_or(&"").to_string(),
                detail: String::new(),
                source: String::new(),
                clause: c.at.as_ref().map_or(String::new(), |r| doc.clause_at(r.start)),
                status: Status::Pending,
                reason: None,
                words: plain(&c.quoted),
                around: c.at.as_ref().map_or(String::new(), |r| plain(doc.paragraph_at(r.start))),
                mark: None,
                comment: Some(c.text.clone()),
                row: None,
                print: None,
            };
            out.push((point, n));
        }
    }
    out
}

/// Finds the comment of each point: by its place first, then by its words, and last by its
/// first lines, because people also type inside a comment.
fn match_comments(doc: &Document, t: &CommentTable, points: &[Point]) -> Vec<Option<usize>> {
    let head = |s: &str| s.lines().take(2).map(plain).collect::<Vec<_>>();
    let mut used: HashSet<usize> = HashSet::new();
    let mut out = vec![None; points.len()];
    let at_mark = |p: &Point, c: &Existing| {
        let place = p.mark.and_then(|m| doc.walk.marks.get(&m));
        place.zip(c.at.as_ref()).is_some_and(|(a, b)| overlap(a, b))
    };
    let own: Vec<(usize, &Existing, String, Vec<String>)> = doc.comments().iter().enumerate().filter(|(_, c)| t.is_own(c)).map(|(n, c)| (n, c, plain(&c.text), head(&c.text))).collect();
    let texts: Vec<Option<(String, Vec<String>)>> = points.iter().map(|p| p.comment.as_deref().map(|c| (plain(c), head(c)))).collect();
    // Findings on the same words share one comment.
    let mut firsts: HashMap<(Option<usize>, Option<&str>), usize> = HashMap::new();
    let first: Vec<usize> = points.iter().enumerate().map(|(n, p)| *firsts.entry((p.mark, p.comment.as_deref())).or_insert(n)).collect();
    for pass in 0..3 {
        for (n, p) in points.iter().enumerate() {
            let Some((text, top)) = texts[n].as_ref().filter(|_| out[n].is_none()) else { continue };
            let fits = |c: &Existing, all: &String, start: &Vec<String>| match pass {
                0 => all == text && at_mark(p, c),
                1 => all == text,
                _ => start == top && at_mark(p, c),
            };
            let free = || own.iter().find(|(k, c, all, start)| !used.contains(k) && fits(c, all, start)).map(|(k, ..)| *k);
            out[n] = if first[n] < n { out[first[n]] } else { free() };
            used.extend(out[n]);
        }
    }
    out
}

impl Round {
    pub(super) fn new(data: &Data, doc: &Document, options: &Options) -> Result<Round, String> {
        let t = &data.comments;
        let record = options.record;
        if let (Some(r), Some(id)) = (record, &doc.walk.file_id)
            && r.file != *id
        {
            return Err("This record belongs to another file copy.".into());
        }
        let kind = options.kind.map(str::to_string).or_else(|| record.and_then(|r| r.kind.clone()));
        let kept: Option<Project> = match record.and_then(|r| r.project.clone()) {
            Some(v) => Some(serde_json::from_value(v).map_err(|_| "The project in the record cannot be read. It is not in the right form.")?),
            None => None,
        };
        let usual = record.map_or(serde_json::Value::Null, |r| r.usual.clone());
        let completed = options.project.map(|p| crate::answers::complete(p, &usual)).transpose()?;
        let project = completed.as_ref().or(kept.as_ref());
        let check = |kind: Option<&str>, project: Option<&Project>| -> Result<Vec<Found>, String> {
            let findings = super::findings(data, doc, &Options { kind, project, record })?;
            Ok(findings.into_iter().map(|f| {
                let (at, own) = doc.place_of(data, &f);
                let words = at.clone().filter(|_| own);
                Found {
                    around: words.as_ref().map_or(String::new(), |r| plain(doc.paragraph_at(r.start))),
                    words: words.map_or(String::new(), |r| plain(&doc.text()[r])),
                    at,
                    finding: f,
                }
            }).collect())
        };
        let found = check(kind.as_deref(), project)?;

        let mut notes = Vec::new();
        let (points, comments): (Vec<Point>, Vec<Option<usize>>) = match record {
            Some(r) => (r.points.clone(), match_comments(doc, t, &r.points)),
            None => {
                if doc.has_own(t) {
                    notes.push("The record of the review is missing. Without it, Nivid cannot tell a comment that was deleted from a point that was never raised.".into());
                }
                points_of_comments(data, doc).into_iter().map(|(p, n)| (p, Some(n))).unzip()
            }
        };
        let mut items: Vec<Item> = points.into_iter().zip(comments).map(|(point, comment)| Item { point, now: None, comment, again: None }).collect();
        match_findings(doc, &mut items, &found);
        let as_kept = match project {
            Some(p) => Some(serde_json::to_value(p).map_err(|e| e.to_string())?),
            None => None,
        };
        let file = State {
            marked: doc.has_own(t),
            untouched: record.is_some_and(|r| r.text == Some(doc.print())),
            before: match record.filter(|r| r.kind != kind || r.project != as_kept) {
                Some(r) => check(r.kind.as_deref(), kept.as_ref())?,
                None => Vec::new(),
            },
        };
        for i in &mut items {
            settle(data, doc, i, &found, &file);
        }
        let matched: HashSet<usize> = items.iter().filter_map(|i| i.now).collect();
        for n in (0..found.len()).filter(|n| !matched.contains(n)) {
            let mut point = blank_point();
            fill(data, doc, &mut point, &found[n]);
            items.push(Item { point, now: Some(n), comment: None, again: None });
        }
        for p in items.iter().map(|i| &i.point) {
            if p.reason.as_deref().is_some_and(|r| r.contains(is_foreign)) {
                notes.push(format!("{}: the reason is not in English. Please write it in English in your reply. Nivid does not translate it.", p.rule));
            }
        }
        Ok(Round { items, found, kind, project: as_kept, usual, notes, on_pages: doc.on_pages(t, record) })
    }

    fn record(&self, doc: &Document, file: String, points: Vec<Point>, pages: Vec<String>) -> Record {
        Record { version: RECORD_VERSION, file, kind: self.kind.clone(), project: self.project.clone(), usual: self.usual.clone(), points, pages, text: Some(doc.print()) }
    }

    /// The record for a file that has no comments of Nivid any more.
    pub(super) fn record_without_comments(&self, doc: &Document) -> Record {
        let points = self.items.iter().map(|i| Point { mark: None, comment: None, ..i.point.clone() }).collect();
        self.record(doc, String::new(), points, Vec::new())
    }

    pub(super) fn decisions(&self, data: &Data, doc: &Document) -> Result<Decisions, String> {
        let t = &data.comments;
        let own = doc.own_threads(t);
        let open = doc.comments().iter().filter(|c| !own.contains(&c.id) && c.parent.is_none() && !c.resolved);
        let seen = clean::scan(doc)?;
        let mut notes = self.notes.clone();
        notes.extend(seen.notes);
        notes.extend(self.lost_with_pages(true));
        notes.extend(seen.fields.iter().map(|f| field(f)));
        Ok(Decisions { points: self.items.iter().map(|i| i.point.clone()).collect(), open_comments: open.cloned().collect(), changes: seen.changes, fields: seen.fields, notes })
    }

    /// What stops the publish copy: each blocking point that has no reason, and each one that
    /// blocks whatever the reason.
    pub(super) fn blocking(&self, data: &Data) -> Vec<String> {
        let always = |id: &str| data.rules.iter().any(|r| r.id == id && r.always_blocks);
        let stops = |i: &&Item| {
            let blocks = i.now.is_some_and(|n| self.found[n].finding.blocks_publish);
            blocks && (always(&i.point.rule) || i.point.status != Status::Kept)
        };
        let show = |i: &Item| {
            let what = if i.point.words.is_empty() { &i.point.detail } else { &i.point.words };
            format!("{}: {} \"{}\"", i.point.rule, i.point.message, super::comments::shorten(what, 80))
        };
        self.items.iter().filter(stops).map(show).collect()
    }

    /// Nothing that people wrote may go with Nivid's pages.
    pub(super) fn nothing_on_pages(&self) -> Result<(), String> {
        self.lost_with_pages(true).into_iter().next().map_or(Ok(()), Err)
    }

    /// `comments`: the officer's comments there count too.
    pub(super) fn lost_with_pages(&self, comments: bool) -> Vec<String> {
        self.on_pages.words.iter().chain(self.on_pages.comments.iter().filter(|_| comments)).map(|s| lost(s)).collect()
    }

    /// The next file copy: decided comments stay, open ones are written anew.
    pub(super) fn file_copy(mut self, data: &Data, doc: Document, old: Option<&Record>, apart: Option<&str>) -> Result<Reviewed, String> {
        let t = &data.comments;
        self.nothing_on_pages()?;
        // A comment that nobody touched can be written again. All others stay.
        let known: HashSet<String> = old.iter().flat_map(|r| &r.points).filter_map(|p| p.comment.as_deref().map(plain)).collect();
        let answered: HashSet<&String> = doc.above.values().collect();
        let is_free = |c: &Existing| !c.resolved && !answered.contains(&c.id) && known.contains(&plain(&c.text)) && t.is_own(c);
        let gone: HashSet<String> = doc.comments().iter().filter(|c| is_free(c)).map(|c| c.id.clone()).collect();
        let left: Vec<bool> = self.items.iter().map(|i| i.comment.is_some_and(|n| !gone.contains(&doc.comments()[n].id))).collect();
        let doc = if old.is_some() {
            let new = Document::read(&clean::strip(&doc, &gone)?)?;
            if new.text() != doc.text() {
                return Err(super::xml::UNUSUAL.into());
            }
            new
        } else {
            doc
        };

        let raised: Vec<usize> = (0..self.items.len()).filter(|n| self.items[*n].point.status == Status::Pending && (self.items[*n].again.is_some() || !left[*n])).collect();
        let list: Vec<(&Finding, Option<&str>)> = raised.iter().filter_map(|n| {
            let i = &self.items[*n];
            Some((&self.found[i.now?].finding, i.again.map(|a| if a == Again::RuleChanged { t.again.rule.as_str() } else { t.again.words.as_str() })))
        }).collect();
        let (comments, members): (Vec<Comment>, Vec<Vec<usize>>) = comments_with(data, &doc, &list).into_iter().unzip();

        // A mark for each comment, and for each other point that has a place.
        let first = doc.first_name();
        let mut places: Vec<(Range<usize>, Option<usize>)> = Vec::new();
        self.items.iter_mut().zip(&left).for_each(|(i, left)| {
            i.point.mark = None;
            if !left {
                i.point.comment = None;
            }
        });
        for (n, (c, inside)) in comments.iter().zip(&members).enumerate() {
            let mark = c.at.clone().map(|at| {
                places.push((at, Some(n)));
                first + places.len() - 1
            });
            for k in inside {
                let p = &mut self.items[raised[*k]].point;
                p.mark = mark;
                p.comment = mark.map(|_| c.paragraphs.join("\n"));
            }
        }
        for (_, i) in self.items.iter_mut().enumerate().filter(|(n, _)| !raised.contains(n)) {
            if let Some(at) = i.now.and_then(|n| self.found[n].at.clone()) {
                places.push((at, None));
                i.point.mark = Some(first + places.len() - 1);
            }
        }
        self.items.sort_by_key(|i| i.now.and_then(|n| self.found[n].at.as_ref()).map_or((usize::MAX, 0), |r| (r.start, r.end)));
        let rows: Vec<Row> = self.items.iter().map(|i| Row { point: &i.point, mark: i.point.mark }).collect();
        let words: String = comments.iter().flat_map(|c| &c.paragraphs).map(String::as_str).collect();
        // The same work gives the same file. `apart` keeps two files with the same text apart.
        let apart = apart.map(|a| format!(" {a}")).unwrap_or_default();
        let id = format!("{:016x}", fingerprint(&format!("{} {} {words}{apart}", old.map_or("", |r| &r.file), doc.xml)));
        let file = doc.write(data, &comments, &places, &rows, &id)?;
        let mut walk = super::read::Walk::default();
        super::read::page_words(&Node::parse(&pages(data, &rows, &id).replace(P, "w:"))?, false, &mut walk);
        let words: Vec<String> = walk.page_words.iter().map(|(s, _)| plain(s)).collect();
        let record = self.record(&doc, id, self.items.iter().map(|i| i.point.clone()).collect(), words);
        Ok(Reviewed { file, findings: self.found.into_iter().map(|f| f.finding).collect(), comments, record })
    }
}

/// What is known about the file as a whole.
struct State {
    /// It still has something of Nivid in it, so a comment that is missing was deleted by the
    /// officer.
    marked: bool,
    /// Nobody changed a word since the last review.
    untouched: bool,
    /// What the checks still find with the type and the project of the last review. Empty if
    /// these are the same as now.
    before: Vec<Found>,
}

pub(super) fn field(code: &str) -> String {
    format!("A field in the text shows a person or a folder of this computer. Click on it and press Ctrl+Shift+F9, so that only its words stay, and check them: {code}")
}

fn lost(words: &str) -> String {
    format!("This stands on the pages that Nivid added at the end, and would be lost with them. Move it into the document, or delete it: \"{}\"", super::comments::shorten(words, 100))
}

fn blank_point() -> Point {
    let s = String::new;
    Point { rule: s(), severity: s(), message: s(), detail: s(), source: s(), clause: s(), status: Status::Pending, reason: None, words: s(), around: s(), mark: None, comment: None, row: None, print: None }
}

/// Puts what the finding says now into its point.
fn fill(data: &Data, doc: &Document, p: &mut Point, now: &Found) {
    let f = &now.finding;
    p.rule = f.rule.clone();
    p.severity = f.severity.clone();
    p.message = f.message.clone();
    p.detail = f.detail.clone();
    p.source = data.comments.source(f);
    p.clause = now.at.as_ref().map_or(String::new(), |r| doc.clause_at(r.start));
    p.words = now.words.clone();
    p.around = now.around.clone();
    p.row = f.row.clone();
    p.print = Some(print(data, &f.rule, f.row.as_deref()));
}

/// Where the words of a point are now. None: they are gone, or the marks are.
fn place(doc: &Document, i: &Item) -> Option<Range<usize>> {
    let mark = i.point.mark.and_then(|m| doc.walk.marks.get(&m)).filter(|r| !r.is_empty());
    mark.cloned().or_else(|| doc.comments()[i.comment?].at.clone().filter(|r| !r.is_empty()))
}

/// Finds the finding of today for each point: by its place first, and then by its words.
fn match_findings(doc: &Document, items: &mut [Item], found: &[Found]) {
    let mut used: HashSet<usize> = HashSet::new();
    for pass in 0..5 {
        for i in items.iter_mut().filter(|i| i.now.is_none()) {
            let at = place(doc, i);
            let p = &i.point;
            let fits = |f: &Found| {
                let whole = f.words.is_empty() && p.words.is_empty();
                let on_place = || at.as_ref().zip(f.at.as_ref()).is_some_and(|(a, b)| overlap(a, b)) && !f.words.is_empty();
                let same_words = f.words == p.words && !p.words.is_empty();
                match pass {
                    0 => on_place() && same_words,
                    1 => on_place() || (whole && f.finding.detail == p.detail),
                    2 => at.is_none() && same_words && f.around == p.around,
                    3 => at.is_none() && same_words && !p.status.is_settled(),
                    _ => whole && !p.status.is_settled(),
                }
            };
            i.now = (0..found.len()).find(|n| !used.contains(n) && found[*n].finding.rule == p.rule && fits(&found[*n]));
            used.extend(i.now);
        }
    }
}

/// What was decided on a point.
fn settle(data: &Data, doc: &Document, i: &mut Item, found: &[Found], file: &State) {
    let t = &data.comments;
    let (before, old_reason) = (i.point.status, i.point.reason.clone());
    let (decided, reason) = match (i.comment, &i.point.comment) {
        (Some(n), text) => {
            let c = &doc.comments()[n];
            // Some people type their reason inside the comment.
            let inside = plain(&c.text).strip_prefix(&plain(text.as_deref().unwrap_or(""))).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
            let reason = [inside, doc.replies(t, &c.id)].into_iter().flatten().collect::<Vec<_>>().join(" ");
            match (reason.is_empty(), c.resolved) {
                (false, _) => (Status::Kept, Some(reason)),
                (true, true) => (Status::KeptNoReason, None),
                (true, false) => (Status::Pending, old_reason.filter(|_| before == Status::Pending)),
            }
        }
        (None, Some(_)) if file.marked => (Status::KeptCommentDeleted, None),
        _ => (before, old_reason),
    };
    let today = i.point.print.map(|p| p == print(data, &i.point.rule, i.point.row.as_deref()));
    i.point.reason = reason;
    if let Some(now) = i.now.map(|n| &found[n]) {
        // The figures of a limit are only in the detail.
        let figures = now.finding.row.is_some() || now.finding.verified.is_some() || now.words.is_empty();
        let same_words = now.words == i.point.words;
        let same = same_words && (!figures || i.point.print.is_none() || now.finding.detail == i.point.detail);
        let new_rule = i.point.print.is_some() && (today == Some(false) || now.finding.row != i.point.row);
        i.again = match () {
            () if before.is_settled() && i.comment.is_none() => None,
            () if same_words && new_rule && decided.is_kept() => Some(Again::RuleChanged),
            // Another rule gives other figures. That is not the officer's change.
            () if !same && !(same_words && new_rule) => Some(Again::WordsChanged),
            () => None,
        };
        i.point.status = if i.again.is_some() || decided.is_settled() { Status::Pending } else { decided };
        fill(data, doc, &mut i.point, now);
        return;
    }
    if before.is_settled() {
        i.point.status = before;
        return;
    }
    let at = place(doc, i);
    let p = &mut i.point;
    let same_words = at.as_ref().is_some_and(|r| plain(&doc.text()[r.clone()]) == p.words);
    let paragraphs = || doc.walk.paragraphs.iter().map(|x| &doc.text()[x.text.clone()]);
    p.status = match () {
        // The rule, the project or the type is another one now.
        () if file.untouched => Status::RuleChanged,
        () if file.before.iter().any(|f| f.finding.rule == p.rule && f.words == p.words && (!p.words.is_empty() || f.finding.detail == p.detail)) => Status::RuleChanged,
        () if today == Some(false) && (p.words.is_empty() || same_words || paragraphs().any(|x| plain(x) == p.around)) => Status::RuleChanged,
        () if p.words.is_empty() || at.is_some() || paragraphs().any(|x| similar(x, &p.around)) => Status::Changed,
        () => Status::Deleted,
    };
}

/// A point on which nothing is decided yet.
pub(super) fn open_point(data: &Data, doc: &Document, f: &Finding, at: Option<&Range<usize>>) -> Point {
    let mut p = blank_point();
    fill(data, doc, &mut p, &Found { finding: f.clone(), at: at.cloned(), words: String::new(), around: String::new() });
    p
}
