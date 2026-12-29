//! Turns findings into comments: the words, the author, and the place in the document.
//! The fixed words are in `data/comments.json`.

use super::read::{Document, Paragraph};
use super::round::Status;
use crate::{Data, Finding, Kind};
use regex::Regex;
use serde::{Deserialize, Deserializer};
use std::collections::BTreeMap;
use std::ops::Range;

/// The name that Word gives to everyone when it takes the names out of a file.
const NO_NAME: &str = "Author";

/// Stands between the ids and the severity.
const TITLE: &str = " \u{b7} ";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    why: String,
    advice: String,
    #[serde(deserialize_with = "pattern")]
    place: Regex,
}

fn pattern<'de, D: Deserializer<'de>>(d: D) -> Result<Regex, D::Error> {
    Regex::new(&String::deserialize(d)?).map_err(serde::de::Error::custom)
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Severity {
    id: String,
    label: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Labels {
    why: String,
    advice: String,
    source: String,
}

/// The words around a legal comment, and the page for the legal cell.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Legal {
    why: String,
    advice: String,
    note: String,
    high: String,
    pub title: String,
    pub lines: Vec<String>,
    pub columns: [String; 5],
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Authors {
    rule: String,
    legal: String,
    suggestion: String,
    missing: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Help {
    pub title: String,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Summary {
    pub title: String,
    pub columns: [String; 6],
    pub none: String,
}

/// What a decision is called in the file copy and in the decision summary.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Statuses {
    pending: String,
    changed: String,
    kept: String,
    kept_no_reason: String,
    kept_comment_deleted: String,
    deleted: String,
    rule_changed: String,
}

/// Why a point is raised again.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Reasons {
    pub words: String,
    pub rule: String,
}

/// The words of the decision summary.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct DecisionWords {
    pub title: String,
    pub lines: Vec<String>,
    pub decided: String,
    pub changes: String,
    pub columns: [String; 6],
    pub change_columns: [String; 2],
    pub none: String,
    pub words: String,
    pub not_english: String,
    pub reason_not_english: String,
    pub added: String,
    pub deleted: String,
    pub moved: String,
    pub format: String,
    pub no_words: String,
}

/// The words of the comments and of the pages in the file copy.
#[derive(Debug, Clone, Deserialize)]
pub struct CommentTable {
    /// For one finding, with its id and source.
    pub max_chars: usize,
    pub(super) initials: String,
    authors: Authors,
    /// The most serious first.
    severities: Vec<Severity>,
    labels: Labels,
    pub(super) legal: Legal,
    no_rule: String,
    suggestion_advice: String,
    not_verified: String,
    pub(super) outside: String,
    /// The checks of a whole document that also make sense for a header or a footnote.
    pub(super) outside_checks: Vec<String>,
    topics: BTreeMap<String, Words>,
    /// Findings that rest on no row -> their topic.
    other: BTreeMap<String, String>,
    default: Words,
    pub(super) help: Help,
    pub(super) summary: Summary,
    statuses: Statuses,
    pub(super) again: Reasons,
    pub(super) decisions: DecisionWords,
}

impl CommentTable {
    pub(crate) fn parse(json: &str) -> Result<CommentTable, String> {
        let t: CommentTable = serde_json::from_str(json).map_err(|e| format!("comments.json: {e}"))?;
        match t.other.iter().find(|(_, topic)| !t.topics.contains_key(*topic)) {
            Some((id, topic)) => Err(format!("comments.json: {id} names the unknown topic '{topic}'")),
            None => Ok(t),
        }
    }

    pub(super) fn author(&self, kind: Kind) -> &str {
        match kind {
            Kind::Rule => &self.authors.rule,
            Kind::Legal => &self.authors.legal,
            Kind::Suggestion => &self.authors.suggestion,
            Kind::Missing => &self.authors.missing,
        }
    }

    /// Whether Nivid wrote this comment. Word can replace every author name with "Author" when
    /// it saves a file. Only then the form of the text counts, because an officer can paste a
    /// comment of Nivid into their own. Nivid never writes a reply.
    pub(super) fn is_own(&self, c: &super::Existing) -> bool {
        let known = |k: &Kind| self.author(*k) == c.author;
        let title = |l: &str| l.rsplit_once(TITLE).is_some_and(|(_, label)| self.severities.iter().any(|s| s.label == label.trim()));
        let source = self.labels.source.trim();
        [Kind::Rule, Kind::Legal, Kind::Suggestion, Kind::Missing].iter().any(known)
            || (c.author == NO_NAME && c.parent.is_none() && c.text.lines().next().is_some_and(title) && c.text.lines().any(|l| l.trim_start().starts_with(source)))
    }

    /// 0 is the most serious.
    pub(super) fn rank(&self, severity: &str) -> usize {
        self.severities.iter().position(|s| s.id == severity).unwrap_or(self.severities.len())
    }

    pub(super) fn severity<'a>(&'a self, id: &'a str) -> &'a str {
        self.severities.iter().find(|s| s.id == id).map_or(id, |s| &s.label)
    }

    pub(super) fn status(&self, s: Status) -> &str {
        let t = &self.statuses;
        match s {
            Status::Pending => &t.pending,
            Status::Changed => &t.changed,
            Status::Kept => &t.kept,
            Status::KeptNoReason => &t.kept_no_reason,
            Status::KeptCommentDeleted => &t.kept_comment_deleted,
            Status::Deleted => &t.deleted,
            Status::RuleChanged => &t.rule_changed,
        }
    }

    /// The rule and the severity, if a line of a comment is the title of one finding.
    pub(super) fn read_title<'a>(&'a self, line: &'a str) -> Option<(&'a str, &'a str)> {
        let (rule, label) = line.trim().split_once(TITLE)?;
        let known = self.severities.iter().find(|s| s.label == label)?;
        (!rule.contains([' ', ','])).then_some((rule, &known.id))
    }

    fn topic(&self, data: &Data, rule: &str) -> &Words {
        let row = data.terms.rows.iter().find(|r| r.id == rule);
        let name = row.and_then(|r| serde_json::to_value(r.topic).ok()?.as_str().map(str::to_string)).or_else(|| self.other.get(rule).cloned());
        name.and_then(|n| self.topics.get(&n)).unwrap_or(&self.default)
    }

    /// Why a row of the term table matters, and what to do about it.
    pub fn words(&self, data: &Data, rule: &str) -> (&str, &str) {
        let w = self.topic(data, rule);
        (&w.why, &w.advice)
    }

    /// Never a para or page unless the owner has verified the rule.
    pub(super) fn source(&self, f: &Finding) -> String {
        match (&f.label, f.verified) {
            (Some(label), _) => label.clone(),
            (None, Some(true)) => f.reference.clone().or_else(|| f.source.clone()).unwrap_or_else(|| self.no_rule.clone()),
            (None, Some(false)) => self.not_verified.clone(),
            (None, None) if f.level.is_some() => self.not_verified.clone(),
            (None, None) => self.no_rule.clone(),
        }
    }

    fn title(&self, ids: &str, severity: &str) -> String {
        format!("{ids}{TITLE}{}", self.severity(severity))
    }

    /// One finding, a paragraph for each part.
    fn section(&self, data: &Data, doc: &Document, f: &Finding, again: Option<&str>, own_words: bool) -> Vec<String> {
        let (why, mut advice) = self.words(data, &f.rule);
        let mut own_advice = f.advice.as_deref();
        let legal = f.kind == Kind::Legal;
        let (why_label, advice_label) = if legal { (&self.legal.why, &self.legal.advice) } else { (&self.labels.why, &self.labels.advice) };
        if f.kind == Kind::Suggestion {
            // A suggestion never tells the user to correct something.
            (advice, own_advice) = (&self.suggestion_advice, None);
        }
        let mut out = vec![
            self.title(&f.rule, &f.severity),
            f.message.clone(),
            format!("{}{}", why_label, f.why.as_deref().unwrap_or(why)),
            format!("{}{}", advice_label, own_advice.unwrap_or(advice)),
            format!("{}{}", self.labels.source, self.source(f)),
        ];
        if legal {
            let high = f.severity == "high";
            out.push(if high { format!("{} {}", self.legal.note, self.legal.high) } else { self.legal.note.clone() });
        }
        if !f.detail.is_empty() && !(own_words && shown_already(doc, f)) {
            let used: usize = out.iter().map(|s| s.chars().count() + 1).sum();
            out[1] = format!("{} {}", out[1], shorten(&f.detail, self.max_chars.saturating_sub(used)));
        }
        out.splice(1..1, again.map(str::to_string));
        out
    }
}

/// The detail only repeats the words that the comment is on.
fn shown_already(doc: &Document, f: &Finding) -> bool {
    const AROUND: usize = 600;
    let plain = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let Some(at) = &f.at else { return false };
    let text = doc.text();
    let edge = |mut i: usize| {
        while !text.is_char_boundary(i) {
            i -= 1;
        }
        i
    };
    let near = &text[edge(at.start.saturating_sub(AROUND))..edge((at.end + AROUND).min(text.len()))];
    plain(near).contains(&plain(&f.detail))
}

pub(super) fn shorten(s: &str, chars: usize) -> String {
    if s.chars().count() <= chars {
        return s.to_string();
    }
    let cut: String = s.chars().take(chars.saturating_sub(1)).collect();
    cut.trim_end().to_string() + "\u{2026}"
}

/// A comment that Nivid writes.
#[derive(Debug, Clone, PartialEq)]
pub struct Comment {
    pub author: String,
    pub paragraphs: Vec<String>,
    /// The words it is on, as bytes of the document's text. None: there are no words to put it on.
    pub at: Option<Range<usize>>,
    /// The findings it holds, the most serious first.
    pub findings: Vec<Finding>,
}

/// The findings of one comment, before its words are put together.
struct Group {
    at: Option<Range<usize>>,
    /// It is on the words of the finding, not on a heading.
    own_words: bool,
    /// Places in the list of findings.
    findings: Vec<usize>,
}

/// One comment for each finding. Findings on the same words share one.
pub fn comments_for(data: &Data, doc: &Document, findings: &[Finding]) -> Vec<Comment> {
    let list: Vec<(&Finding, Option<&str>)> = findings.iter().map(|f| (f, None)).collect();
    comments_with(data, doc, &list).into_iter().map(|(c, _)| c).collect()
}

/// The same, where a finding may come with the reason why it is raised again.
/// Each comment comes with the places of its findings in the list.
pub(super) fn comments_with(data: &Data, doc: &Document, list: &[(&Finding, Option<&str>)]) -> Vec<(Comment, Vec<usize>)> {
    let t = &data.comments;
    let mut groups: Vec<Group> = Vec::new();
    for (n, (f, _)) in list.iter().enumerate() {
        let (at, own_words) = doc.place_of(data, f);
        match groups.iter_mut().find(|g| own_words && g.own_words && g.at == at) {
            Some(g) => g.findings.push(n),
            None => groups.push(Group { at, own_words, findings: vec![n] }),
        }
    }
    groups.sort_by_key(|g| g.at.as_ref().map_or((usize::MAX, 0), |r| (r.start, r.end)));
    let build = |Group { at, own_words, findings: mut inside }: Group| {
        inside.sort_by_key(|n| t.rank(&list[*n].0.severity));
        let all: Vec<&Finding> = inside.iter().map(|n| list[*n].0).collect();
        let mut paragraphs = Vec::new();
        if all.len() > 1 {
            let mut ids: Vec<&str> = Vec::new();
            all.iter().for_each(|f| if !ids.contains(&f.rule.as_str()) { ids.push(&f.rule) });
            paragraphs.push(t.title(&ids.join(", "), &all[0].severity));
        }
        inside.iter().for_each(|n| paragraphs.extend(t.section(data, doc, list[*n].0, list[*n].1, own_words)));
        (Comment { author: t.author(all[0].kind).into(), paragraphs, at, findings: all.into_iter().cloned().collect() }, inside)
    };
    groups.into_iter().map(build).collect()
}

impl Document {
    /// Where the comment of a finding stands, and whether these are the words of the finding.
    pub(super) fn place_of(&self, data: &Data, f: &Finding) -> (Option<Range<usize>>, bool) {
        let words = f.at.as_ref().and_then(|at| self.on_words(at));
        let own = words.is_some();
        (words.or_else(|| self.heading_for(data.legal.place(&f.rule).unwrap_or_else(|| &data.comments.topic(data, &f.rule).place))), own)
    }

    /// The part of a range that is text of the file: without spaces, cell marks, automatic
    /// numbers, or the end of the sentence before.
    fn on_words(&self, at: &Range<usize>) -> Option<Range<usize>> {
        let text = self.text();
        let edge = |c: char| c.is_whitespace() || c == '|';
        let whole = text.get(at.clone())?;
        let mut words = whole.trim_start_matches(edge);
        // ". The buyer" or ":......", but not "......", which is a blank, or ".5".
        let mut letters = words.chars();
        let (mark, next) = (letters.next(), letters.next());
        if matches!(mark, Some('.' | ',' | ';' | ':')) && next.is_some_and(|n| mark != Some(n) && !n.is_ascii_digit()) {
            words = words[1..].trim_start_matches(edge);
        }
        let start = at.end - words.len();
        let end = start + words.trim_end_matches(edge).len();
        let first = self.walk.pieces.iter().find(|p| p.text.end > start)?;
        let last = self.walk.pieces.iter().rev().find(|p| p.text.start < end)?;
        let (start, end) = (start.max(first.text.start), end.min(last.text.end));
        (start < end).then_some(start..end)
    }

    /// The heading that a pattern names, or the first words of the document.
    fn heading_for(&self, pattern: &Regex) -> Option<Range<usize>> {
        const SHORT: usize = 80;
        let text = |p: &Paragraph| self.text()[p.text.clone()].trim();
        let named = |p: &&Paragraph| !p.contents && pattern.is_match(text(p));
        let short = |p: &&Paragraph| !p.in_table && text(p).chars().count() <= SHORT && !text(p).ends_with('.');
        let all = || self.walk.paragraphs.iter().filter(|p| !p.text.is_empty());
        let found = all().filter(named).find(|p| p.heading).or_else(|| all().filter(named).find(short)).or_else(|| all().next())?;
        self.on_words(&found.text)
    }

    /// The nearest heading or numbered clause at or before a place.
    pub(super) fn clause_at(&self, at: usize) -> String {
        const LONGEST: usize = 60;
        let numbered = |p: &Paragraph| p.number.chars().any(char::is_alphanumeric) || typed_number(&self.text()[p.text.clone()]);
        let before = self.walk.paragraphs.iter().rev().filter(|p| !p.text.is_empty() && p.text.start <= at && !p.contents);
        let Some(p) = before.into_iter().find(|p| p.heading || numbered(p)) else { return String::new() };
        let words = self.text()[p.text.clone()].split_whitespace().collect::<Vec<_>>().join(" ");
        shorten(format!("{} {words}", p.number).trim(), LONGEST)
    }
}

/// "3.2 Delivery", "Annexure 4".
fn typed_number(s: &str) -> bool {
    let first = s.split_whitespace().next().unwrap_or("");
    let digits = first.starts_with(|c: char| c.is_ascii_digit()) && first.contains('.') && first.chars().all(|c| c.is_ascii_digit() || c == '.');
    let named = ["annexure", "appendix", "schedule", "section", "chapter", "clause"].contains(&first.to_lowercase().as_str());
    digits || named
}
