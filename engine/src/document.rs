//! Checks that need the whole document: annexures, figures that must agree, time
//! limits, PBG against warranty, blanks and the rupee symbol (R016 to R021).
//! The words and patterns are in `data/document.json`.

use crate::{Data, Finding, Project, Rule, finding, snippet, starts_form, terms};
use regex::Regex;
use serde::{Deserialize, Deserializer};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

// ---------- data ----------

fn pattern<'de, D: Deserializer<'de>>(d: D) -> Result<Regex, D::Error> {
    Regex::new(&String::deserialize(d)?).map_err(serde::de::Error::custom)
}

fn some_pattern<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Regex>, D::Error> {
    pattern(d).map(Some)
}

/// A part with a number, such as an annexure or a schedule.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct PartKind {
    name: String,
    #[serde(deserialize_with = "pattern")]
    words: Regex,
    /// Whether a mention inside such a part counts as one in the body.
    body: bool,
    /// Whether it holds the specifications of the items.
    items: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Anchor {
    id: String,
    #[serde(deserialize_with = "pattern")]
    pattern: Regex,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Money,
    Percent,
    Duration,
    Place,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Field {
    EmdAmount,
    EmdPct,
    PbgPct,
    BidValidity,
    Warranty,
    Delivery,
}

/// How to find one figure or time limit in a line.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Measure {
    name: String,
    #[serde(deserialize_with = "pattern")]
    label: Regex,
    kind: Kind,
    window: usize,
    #[serde(default)]
    before: usize,
    #[serde(default, deserialize_with = "some_pattern")]
    stop: Option<Regex>,
    /// Whether the start of the time limit is compared too.
    #[serde(default)]
    anchored: bool,
    /// Read only what is a time limit, not how long something lasts.
    #[serde(default)]
    limit_only: bool,
    /// Skip the parts that hold the specifications of the items.
    #[serde(default)]
    body_only: bool,
    #[serde(default)]
    project: Option<Field>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pbg {
    validity: Measure,
    #[serde(deserialize_with = "pattern")]
    obligations: Regex,
    #[serde(deserialize_with = "pattern")]
    beyond: Regex,
    #[serde(deserialize_with = "pattern")]
    plus: Regex,
    #[serde(deserialize_with = "pattern")]
    before: Regex,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DocumentTable {
    #[serde(rename = "_about")]
    _about: String,
    #[serde(deserialize_with = "pattern")]
    contents_heading: Regex,
    parts: Vec<PartKind>,
    #[serde(deserialize_with = "pattern")]
    other_document: Regex,
    anchors: Vec<Anchor>,
    #[serde(deserialize_with = "pattern")]
    limit: Regex,
    figures: Vec<Measure>,
    events: Vec<Measure>,
    #[serde(deserialize_with = "pattern")]
    place: Regex,
    item_warranty: Measure,
    pbg: Pbg,
}

// ---------- layout ----------

/// A part by the position of its kind in the data, and its number: (0, "4") is Annexure 4.
type PartId = (usize, String);

/// What is known about one line of the text.
#[derive(Debug, Clone, Default)]
pub(crate) struct Place {
    pub in_form: bool,
    /// A line of the contents list.
    pub contents: bool,
    title: bool,
    part: Option<PartId>,
}

static PAGE_AT_END: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\S[\s.\u{2026}]+\d{1,4}\s*$").expect("valid pattern"));
static CHAPTER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(?i:section|chapter)[\s-]+(?:[IVXLC]+|\d+)\b").expect("valid pattern"));
static NUMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[\s:.\u{2013}\u{2014}-]*(?:(?i:no)\b\.?\s*)?(\d{1,2}[A-Z]?|[IVX]{1,5}|[A-Z])\b").expect("valid pattern"));
static NEXT_NUMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(,\s*and\b|,|&|/|and\b|or\b|to\b|[\u{2013}-])\s*(\d{1,2}[A-Z]?|[IVX]{1,5}|[A-Z])\b").expect("valid pattern"));
/// A part of a form, such as "Part B: Result".
static SUB_PART: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(?i:part)[\s:-]").expect("valid pattern"));
static BEFORE_TITLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:(?i:part|section|chapter)\s+\w+\s*[:\u{2013}\u{2014}-]\s*|\d+(?:\.\d+)*\.?\s+)?$").expect("valid pattern")
});

/// "IV" and "4" are the same number. Single letters other than I, V and X stay letters.
fn number(s: &str) -> String {
    let value = |c| match c {
        'I' => 1,
        'V' => 5,
        _ => 10,
    };
    if !s.chars().all(|c| "IVX".contains(c)) {
        return s.into();
    }
    let v: Vec<i32> = s.chars().map(value).collect();
    let total: i32 = v.iter().enumerate().map(|(i, x)| if v.get(i + 1).is_some_and(|n| n > x) { -x } else { *x }).sum();
    total.to_string()
}

struct Mention {
    ids: Vec<PartId>,
    start: usize,
    end: usize,
}

/// Every annexure or schedule named in a line: "Annexures 1 to 3 and 5" names four.
fn mentions(t: &DocumentTable, line: &str) -> Vec<Mention> {
    let mut out = Vec::new();
    for (k, kind) in t.parts.iter().enumerate() {
        for m in kind.words.find_iter(line) {
            let whole = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
            if !whole(line[..m.start()].chars().next_back()) || !whole(line[m.end()..].chars().next()) {
                continue;
            }
            let Some(c) = NUMBER.captures(&line[m.end()..]) else { continue };
            let mut ids = vec![number(&c[1])];
            let mut end = m.end() + c[0].len();
            let plural = m.as_str().to_lowercase().ends_with('s');
            while plural && let Some(c) = NEXT_NUMBER.captures(&line[end..]) {
                let next = number(&c[2]);
                let range = c[1].eq_ignore_ascii_case("to") || c[1].starts_with(['-', '\u{2013}']);
                if range && let (Some(Ok(a)), Ok(b)) = (ids.last().map(|x| x.parse::<u32>()), next.parse::<u32>()) {
                    ids.extend((a + 1..b).map(|n| n.to_string()));
                }
                ids.push(next);
                end += c[0].len();
            }
            out.push(Mention { ids: ids.into_iter().map(|n| (k, n)).collect(), start: m.start(), end });
        }
    }
    out
}

/// The part whose title this line looks like, such as "Annexure 4 - Bid Form".
fn title(t: &DocumentTable, line: &str) -> Option<PartId> {
    let m = mentions(t, line).into_iter().min_by_key(|m| m.start)?;
    let rest = line[m.end..].trim_start();
    let named = rest.is_empty() || rest.starts_with(|c: char| c.is_uppercase() || ":-.(\u{2013}\u{2014}".contains(c));
    let short = line.chars().count() <= 200 && !crate::SENTENCE_WORD.is_match(line);
    (m.ids.len() == 1 && named && short && BEFORE_TITLE.is_match(&line[..m.start])).then(|| m.ids[0].clone())
}

/// Splits a text into the contents list, the parts and the forms for the bidder.
pub(crate) fn layout(data: &Data, lines: &[&str]) -> Vec<Place> {
    let t = &data.document;
    let mut out = vec![Place::default(); lines.len()];
    let (mut contents, mut misses) = (false, 0);
    for (i, line) in lines.iter().enumerate() {
        if t.contents_heading.is_match(line) {
            (contents, misses) = (true, 0);
            out[i].contents = true;
        } else if contents && !line.trim().is_empty() {
            let again = || lines[i + 1..].iter().any(|l| l.trim() == line.trim());
            let entry = PAGE_AT_END.is_match(line) || again();
            misses = if entry { 0 } else { misses + 1 };
            contents = misses < 2;
            out[i].contents = entry;
        }
    }
    // One title for each part: the fullest one. "Annexure 4" alone in a cell is a mention.
    let mut titles: BTreeMap<PartId, usize> = BTreeMap::new();
    for (i, line) in lines.iter().enumerate().filter(|(i, _)| !out[*i].contents) {
        if let Some(id) = title(t, line) {
            let best = titles.entry(id).or_insert(i);
            if line.trim().len() > lines[*best].trim().len() {
                *best = i;
            }
        }
    }
    titles.values().for_each(|i| out[*i].title = true);
    let at: BTreeMap<usize, PartId> = titles.into_iter().map(|(id, i)| (i, id)).collect();
    let (mut part, mut in_form) = (None, false);
    for (i, line) in lines.iter().enumerate() {
        if !out[i].contents {
            let goes_on = part.is_some() && !at.contains_key(&i) && SUB_PART.is_match(line);
            if !goes_on {
                in_form = starts_form(lines, i).unwrap_or(in_form);
            }
            if let Some(id) = at.get(&i) {
                part = Some(id.clone());
            } else if CHAPTER.is_match(line) {
                part = None;
            }
        }
        out[i].in_form = in_form && !out[i].contents;
        out[i].part = part.clone();
    }
    out
}

// ---------- values ----------

#[derive(Debug, Clone, PartialEq)]
enum Value {
    /// In Rs. crore.
    Money(f64),
    Percent(f64),
    /// Working days are not the same as days.
    Days(f64, bool),
    Months(f64),
    Place(String),
}

/// A month counts as 30 days where a time in months meets one in days.
const DAYS_IN_MONTH: f64 = 30.0;

impl Value {
    fn same(&self, other: &Value) -> bool {
        let near = |a: f64, b: f64, share: f64| (a - b).abs() <= share * a.abs().max(b.abs()) + 1e-9;
        match (self, other) {
            (Value::Money(a), Value::Money(b)) => near(*a, *b, 0.005),
            (Value::Percent(a), Value::Percent(b)) | (Value::Months(a), Value::Months(b)) => near(*a, *b, 0.0),
            (Value::Days(a, x), Value::Days(b, y)) => x == y && near(*a, *b, 0.0),
            (Value::Days(d, false), Value::Months(m)) | (Value::Months(m), Value::Days(d, false)) => {
                (m * DAYS_IN_MONTH..=m * 31.0).contains(d)
            }
            _ => self == other,
        }
    }

    fn days(&self) -> f64 {
        match self {
            Value::Days(d, _) => *d,
            Value::Months(m) => m * DAYS_IN_MONTH,
            _ => 0.0,
        }
    }
}

static MONEY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:\brs\b\.?|\binr\b|\u{20b9})\s*(\d[\d,]*(?:\.\d+)?)\s*(crores?|cr\b|lakhs?|lacs?)?").expect("valid pattern")
});
static PERCENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(\d+(?:\.\d+)?)\s*(?:%|per ?cent)").expect("valid pattern"));
static DURATION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)(?:\(\s*(\d{1,4})\s*\)|\b(\d{1,4})(?:\s*\([a-z][a-z -]*\))?",
        r"|\b(one|two|three|four|five|six|seven|eight|nine|ten|twelve|fifteen|thirty|sixty|ninety))",
        r"[\s-]*(working\s|business\s|calendar\s)?\s*(day|week|month|year)s?\b",
    ))
    .expect("valid pattern")
});

fn in_words(s: &str) -> f64 {
    const WORDS: [(&str, f64); 15] = [
        ("one", 1.0), ("two", 2.0), ("three", 3.0), ("four", 4.0), ("five", 5.0), ("six", 6.0), ("seven", 7.0), ("eight", 8.0),
        ("nine", 9.0), ("ten", 10.0), ("twelve", 12.0), ("fifteen", 15.0), ("thirty", 30.0), ("sixty", 60.0), ("ninety", 90.0),
    ];
    WORDS.iter().find(|(w, _)| w.eq_ignore_ascii_case(s)).map_or(0.0, |(_, n)| *n)
}

/// All values of a kind in a text, with where they are.
fn values(t: &DocumentTable, kind: Kind, s: &str) -> Vec<(Value, usize, usize)> {
    let re = match kind {
        Kind::Money => &*MONEY,
        Kind::Percent => &*PERCENT,
        Kind::Duration => &*DURATION,
        Kind::Place => &t.place,
    };
    let read = |c: regex::Captures| {
        let m = c.get(0)?;
        // The "5" of "2.5 years" is not a number of its own.
        if s[..m.start()].ends_with(['.', ',']) && s[..m.start() - 1].ends_with(|c: char| c.is_ascii_digit()) {
            return None;
        }
        let digits = |i: usize| c.get(i).and_then(|x| x.as_str().replace(',', "").parse::<f64>().ok());
        let v = match kind {
            Kind::Money => {
                let unit = c.get(2).map_or(String::new(), |u| u.as_str().to_lowercase());
                let in_crore = if unit.starts_with("cr") { 1.0 } else if unit.starts_with('l') { 0.01 } else { 1e-7 };
                Value::Money(digits(1)? * in_crore)
            }
            Kind::Percent => Value::Percent(digits(1)?),
            Kind::Place => Value::Place(c.get(1)?.as_str().to_lowercase()),
            Kind::Duration => {
                let n = digits(1).or_else(|| digits(2)).or_else(|| c.get(3).map(|w| in_words(w.as_str())))?;
                let working = c.get(4).is_some_and(|w| !w.as_str().to_lowercase().starts_with("cal"));
                match c[5].to_lowercase().as_str() {
                    "day" => Value::Days(n, working),
                    "week" => Value::Days(n * 7.0, false),
                    "month" => Value::Months(n),
                    _ => Value::Months(n * 12.0),
                }
            }
        };
        Some((v, m.start(), m.end()))
    };
    re.captures_iter(s).filter_map(read).collect()
}

static SENTENCE_END: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[a-z0-9)%]\.\s+[A-Z]").expect("valid pattern"));

fn cut(s: &str, chars: usize) -> &str {
    s.char_indices().nth(chars).map_or(s, |(i, _)| &s[..i])
}

/// One value found in the text.
#[derive(Debug, Clone)]
struct Reading {
    value: Value,
    anchor: Option<String>,
    /// As written, with the words around it.
    shown: String,
    /// The text between the label and the value, and the text after the value.
    between: String,
    after: String,
}

fn read(t: &DocumentTable, m: &Measure, line: &str) -> Vec<Reading> {
    const AFTER: usize = 80;
    let mut out: Vec<Reading> = Vec::new();
    let mut seen = BTreeSet::new();
    for label in m.label.find_iter(line) {
        let close = |(_, _, end): &(Value, usize, usize)| {
            let gap = &line[*end..label.start()];
            gap.chars().count() <= m.before && !gap.contains('|')
        };
        let earlier = if m.before > 0 { values(t, m.kind, &line[..label.start()]).pop().filter(close) } else { None };
        let later = || {
            let rest = &line[label.end()..];
            let (v, a, b) = values(t, m.kind, rest).into_iter().next()?;
            let gap = &rest[..a];
            let ends = SENTENCE_END.is_match(&rest[..rest[a..].chars().next().map_or(a, |c| a + c.len_utf8())]);
            let stopped = ends || gap.chars().count() > m.window || m.stop.as_ref().is_some_and(|s| s.is_match(gap));
            (!stopped).then_some((v, label.end() + a, label.end() + b))
        };
        let Some((value, start, end)) = earlier.or_else(later) else { continue };
        let after = cut(&line[end..], AFTER).split('|').next().unwrap_or("");
        let after = SENTENCE_END.find(after).map_or(after, |s| &after[..s.start() + 1]);
        let between = line.get(label.end()..start).unwrap_or("");
        let anchor = t.anchors.iter().filter_map(|a| Some((a.pattern.find(after)?.start(), a.id.clone()))).min();
        if m.limit_only && m.kind == Kind::Duration && anchor.is_none() && !t.limit.is_match(between) {
            continue;
        }
        if seen.insert(start) {
            // "One (1) year" is shown as "1 year".
            let written = line[start..end].trim();
            let written = if written.starts_with('(') { written.replace(['(', ')'], "") } else { written.into() };
            let shown = format!("{written} (\"{}\")", snippet(line, label.start().min(start)));
            let anchor = anchor.filter(|_| m.anchored).map(|(_, id)| id);
            out.push(Reading { value, anchor, shown, between: between.into(), after: after.into() });
        }
    }
    out
}

impl Reading {
    fn agrees(&self, other: &Reading) -> bool {
        let start = matches!((&self.anchor, &other.anchor), (Some(a), Some(b)) if a != b);
        !start && self.value.same(&other.value)
    }
}

// ---------- checks ----------

struct Document<'a> {
    table: &'a DocumentTable,
    lines: Vec<&'a str>,
    places: Vec<Place>,
}

impl Document<'_> {
    fn readings(&self, m: &Measure) -> Vec<Reading> {
        let used = |p: &Place| !p.contents && !(m.body_only && self.holds_items(p));
        self.lines.iter().zip(&self.places).filter(|(_, p)| used(p)).flat_map(|(l, _)| read(self.table, m, l)).collect()
    }

    fn holds_items(&self, p: &Place) -> bool {
        p.part.as_ref().is_some_and(|(k, _)| self.table.parts[*k].items)
    }

    fn name(&self, (kind, n): &PartId) -> String {
        format!("{} {n}", self.table.parts[*kind].name)
    }
}

/// Checks a whole document. `project` is used where a figure of the project file
/// must agree with the text, and for the rules that apply to the buyer.
pub fn check_document(data: &Data, project: Option<&Project>, text: &str) -> Result<Vec<Finding>, String> {
    let lines: Vec<&str> = text.lines().collect();
    let places = layout(data, &lines);
    let doc = Document { table: &data.document, lines, places };
    let mut out = Vec::new();
    for r in &data.rules {
        match r.check.as_str() {
            "parts_mentioned" => parts_mentioned(r, &doc, &mut out),
            "figures_agree" => {
                for m in &data.document.figures {
                    let own = project.and_then(|p| Some(Reading::of_project(project_value(p, m.project?)?)));
                    out.extend(disagreement(r, m, own, doc.readings(m)));
                }
            }
            "pbg_and_warranty" => pbg_and_warranty(r, data, project, &doc, &mut out)?,
            "time_limits_agree" => out.extend(data.document.events.iter().filter_map(|m| disagreement(r, m, None, doc.readings(m)))),
            "blank_or_note_outside_form" => {
                for (line, _) in doc.lines.iter().zip(&doc.places).filter(|(_, p)| !p.in_form && !p.contents) {
                    let hit = r.regex.as_ref().and_then(|re| crate::first_hit(line, re, r.except_regex.as_ref()));
                    out.extend(hit.map(|at| finding(r, snippet(line, at))));
                }
            }
            "symbol" => {
                let Some(re) = &r.regex else { continue };
                let hits: Vec<(&str, usize)> = doc.lines.iter().flat_map(|l| re.find_iter(l).map(|m| (*l, m.start()))).collect();
                if let Some((line, at)) = hits.first() {
                    out.push(finding(r, format!("Found {} time(s). First: \"{}\"", hits.len(), snippet(line, *at))));
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

/// The second, milder finding of a rule that has two.
fn minor(r: &Rule, detail: String) -> Finding {
    let f = finding(r, detail);
    match &r.minor {
        Some(m) => Finding { severity: m.severity.clone(), message: m.message.clone(), ..f },
        None => f,
    }
}

fn parts_mentioned(r: &Rule, doc: &Document, out: &mut Vec<Finding>) {
    let titles: BTreeSet<&PartId> = doc.places.iter().filter(|p| p.title).filter_map(|p| p.part.as_ref()).collect();
    let mut named: BTreeSet<PartId> = BTreeSet::new();
    let mut missing: BTreeMap<PartId, String> = BTreeMap::new();
    for (line, place) in doc.lines.iter().zip(&doc.places).filter(|(_, p)| !p.contents && !p.title) {
        for m in mentions(doc.table, line) {
            let other = doc.table.other_document.is_match(&line[m.end..]);
            for id in m.ids {
                let body = place.part.as_ref().is_none_or(|part| *part != id && doc.table.parts[part.0].body);
                if !titles.contains(&id) && !other {
                    missing.entry(id).or_insert_with(|| snippet(line, m.start));
                } else if body {
                    named.insert(id);
                }
            }
        }
    }
    out.extend(missing.iter().map(|(id, at)| finding(r, format!("{}: \"{at}\"", doc.name(id)))));
    out.extend(titles.into_iter().filter(|id| !named.contains(*id)).map(|id| minor(r, doc.name(id))));
}

fn project_value(p: &Project, field: Field) -> Option<Value> {
    let c = p.terms.as_ref();
    match field {
        Field::EmdAmount => c?.emd_pct.map(|x| Value::Money(p.value_cr * x / 100.0)),
        Field::EmdPct => c?.emd_pct.map(Value::Percent),
        Field::PbgPct => c?.pbg_pct.map(Value::Percent),
        Field::BidValidity => c?.bid_validity_days.map(|d| Value::Days(d.into(), false)),
        Field::Warranty => p.warranty_months.map(|m| Value::Months(m.into())),
        Field::Delivery => p.delivery_days.map(|d| Value::Days(d.into(), false)),
    }
}

impl Reading {
    fn of_project(value: Value) -> Reading {
        let text = match &value {
            Value::Money(x) => format!("Rs. {} crore", (x * 1e4).round() / 1e4),
            Value::Percent(x) => format!("{x}%"),
            Value::Days(d, _) => format!("{d} days"),
            Value::Months(m) => format!("{m} months"),
            Value::Place(p) => p.clone(),
        };
        Reading { value, anchor: None, shown: format!("{text} (project file)"), between: String::new(), after: String::new() }
    }
}

/// One finding that lists every different value, or none if all agree.
fn disagreement(r: &Rule, m: &Measure, own: Option<Reading>, found: Vec<Reading>) -> Option<Finding> {
    let mut kept: Vec<Reading> = Vec::new();
    for x in own.into_iter().chain(found) {
        if !kept.iter().any(|k| k.agrees(&x)) {
            kept.push(x);
        }
    }
    let shown: Vec<&str> = kept.iter().map(|k| k.shown.as_str()).collect();
    (kept.len() > 1).then(|| finding(r, format!("{}: {}", m.name, shown.join("; "))))
}

fn pbg_and_warranty(r: &Rule, data: &Data, project: Option<&Project>, doc: &Document, out: &mut Vec<Finding>) -> Result<(), String> {
    let t = &data.document;
    let entered = project.and_then(|p| p.warranty_months).map(|m| Value::Months(m.into()));
    let in_text = t.figures.iter().filter(|m| matches!(m.project, Some(Field::Warranty))).flat_map(|m| doc.readings(m)).map(|x| x.value);
    let warranty = entered.or_else(|| in_text.max_by(|a, b| a.days().total_cmp(&b.days())));

    let row = match project.filter(|p| p.terms.is_some()) {
        Some(p) => terms::pbg_beyond_obligations(data, p)?,
        None => None,
    };
    let needed = row.as_ref().map_or(0.0, |x| x.days);
    for x in doc.readings(&t.pbg.validity) {
        let time = x.value.days();
        let relative = t.pbg.obligations.is_match(&x.after);
        let beyond = if t.pbg.before.is_match(&x.after) && relative {
            -time
        } else if (t.pbg.beyond.is_match(&x.after) && relative) || (t.pbg.plus.is_match(&x.between) && t.pbg.obligations.is_match(&x.between)) {
            time
        } else if let Some(w) = &warranty {
            time - w.days()
        } else {
            continue;
        };
        if beyond < 0.0 {
            out.push(finding(r, format!("The PBG ends before the warranty: {}", x.shown)));
        } else if let Some(row) = row.as_ref().filter(|_| beyond < needed) {
            let f = finding(r, format!("The PBG must last {}: {}", row.text, x.shown));
            out.push(Finding { verified: Some(row.verified), reference: row.reference.clone(), source: Some(row.document.clone()), level: Some(row.level), level_label: data.terms.level(row.level).map(|l| l.label.clone()), ..f });
        }
    }

    let Some(warranty) = warranty else { return Ok(()) };
    let mut items: Vec<(String, Value, String)> = Vec::new();
    for (name, m) in project.iter().flat_map(|p| &p.item_warranty_months) {
        items.push((name.clone(), Value::Months((*m).into()), format!("{m} months (project file)")));
    }
    let (mut heading, mut in_row) = ("", false);
    for (line, place) in doc.lines.iter().zip(&doc.places).filter(|(_, p)| doc.holds_items(p) && !p.contents) {
        let continued = in_row;
        let ends = line.trim_end().ends_with('|');
        in_row = !ends && (in_row || line.trim_start().starts_with('|'));
        if place.title {
            (heading, in_row) = ("", false);
        } else if !continued && !line.trim().is_empty() && !line.contains('|') && line.chars().count() <= 100 && !crate::SENTENCE_WORD.is_match(line) {
            heading = line.trim();
        }
        if let Some(x) = read(t, &t.item_warranty, line).into_iter().next() {
            let name = if heading.is_empty() { "An item" } else { heading };
            items.push((name.into(), x.value, x.shown));
        }
    }
    let mut seen = BTreeSet::new();
    for (name, value, shown) in items {
        if !value.same(&warranty) && seen.insert((name.clone(), shown.clone())) {
            out.push(minor(r, format!("{name}: {shown}")));
        }
    }
    Ok(())
}
