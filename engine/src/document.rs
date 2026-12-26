//! Checks that need the whole document: annexures, figures that must agree, time
//! limits, PBG against warranty, blanks and the rupee symbol (R016 to R021).
//! The words and patterns are in `data/document.json`.

use crate::{Data, Finding, Project, Rule, finding, finding_at, snippet, starts_form, terms};
use regex::Regex;
use serde::{Deserialize, Deserializer};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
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
    #[serde(default)]
    window: usize,
    /// Only linking words may stand between the label and the value.
    #[serde(default)]
    direct: bool,
    /// Words just before the label that make it another figure.
    #[serde(default, deserialize_with = "some_pattern")]
    not_after: Option<Regex>,
    #[serde(default)]
    before: usize,
    /// The only words that may stand between a value and a label that follows it.
    #[serde(default, deserialize_with = "some_pattern")]
    before_words: Option<Regex>,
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
    /// The row that gives the time after the obligations, when the buyer has none of its own.
    usual_row: String,
    om: Measure,
    contract: Measure,
    validity: Measure,
    #[serde(deserialize_with = "pattern")]
    obligations: Regex,
    #[serde(deserialize_with = "pattern")]
    beyond: Regex,
    #[serde(deserialize_with = "pattern")]
    plus: Regex,
    #[serde(deserialize_with = "pattern")]
    before: Regex,
    #[serde(deserialize_with = "pattern")]
    from_go_live: Regex,
    /// A PBG that is renewed does not end at the time first given.
    #[serde(deserialize_with = "pattern")]
    renewed: Regex,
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
    #[serde(deserialize_with = "pattern")]
    buyer_title: Regex,
    #[serde(deserialize_with = "pattern")]
    form_title: Regex,
    #[serde(deserialize_with = "pattern")]
    form_words: Regex,
    #[serde(deserialize_with = "pattern")]
    gap: Regex,
    anchors: Vec<Anchor>,
    #[serde(deserialize_with = "pattern")]
    limit: Regex,
    figures: Vec<Measure>,
    events: Vec<Measure>,
    #[serde(deserialize_with = "pattern")]
    place: Regex,
    item_warranty: Measure,
    pbg: Pbg,
    local_content: LocalWords,
    /// Words by which the bidder itself declares that it meets the condition on land borders.
    land_border_declaration: Declaration,
    replaced_orders: Vec<ReplacedOrder>,
    /// Words that show that a date belongs to an order, and not to an event.
    #[serde(deserialize_with = "pattern")]
    names_order: Regex,
    /// Words that carry a citation forward to the later versions of an order.
    #[serde(deserialize_with = "pattern")]
    kept_up_to_date: Regex,
}

/// How to find a condition on local content, and the proof that it asks for.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct LocalWords {
    #[serde(deserialize_with = "pattern")]
    clause: Regex,
    #[serde(deserialize_with = "pattern")]
    except: Regex,
    #[serde(deserialize_with = "pattern")]
    proof: Regex,
    /// Certificates about something else. They do not count as the proof.
    #[serde(deserialize_with = "pattern")]
    other_proof: Regex,
    /// Proof that counts also in the lines after the condition.
    #[serde(deserialize_with = "pattern")]
    self_proof: Regex,
    /// What such a proof can also be about.
    #[serde(deserialize_with = "pattern")]
    other_subject: Regex,
}

/// How to find what the bidder itself declares.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Declaration {
    #[serde(deserialize_with = "pattern")]
    about: Regex,
    #[serde(deserialize_with = "pattern")]
    declares: Regex,
    #[serde(deserialize_with = "pattern")]
    title: Regex,
    /// Words by which a sentence takes up the condition named before it.
    #[serde(deserialize_with = "pattern")]
    points_back: Regex,
    /// Words of the buyer, who asks for a declaration but does not give one.
    #[serde(deserialize_with = "pattern")]
    not_the_bidder: Regex,
    /// Numbers that look like the word "I".
    #[serde(deserialize_with = "pattern")]
    numbering: Regex,
    #[serde(deserialize_with = "pattern")]
    next_form: Regex,
    #[serde(deserialize_with = "pattern")]
    list_item: Regex,
}

impl Declaration {
    fn declared(&self, s: &str) -> bool {
        self.declares.find_iter(&self.numbering.replace_all(s, " ")).any(|m| !self.not_the_bidder.is_match(m.as_str()))
    }

    /// The bidder declares it in one sentence, in a list below it, or below a title that names it.
    fn is_in(&self, doc: &Document) -> bool {
        const LONGEST_TITLE: usize = 30;
        const LONGEST_FORM: usize = 12;
        let passages = doc.passages();
        let heading = |p: &str| p.split_whitespace().count() <= LONGEST_TITLE && !p.trim_end().ends_with('.') && !self.declared(p);
        let titled = |p: &str| heading(p) && self.about.is_match(p) && self.title.is_match(p);
        let ends = |p: &str| heading(p) && (self.title.is_match(p) || (self.next_form.is_match(p) && !p.trim_end().ends_with([';', ':', ','])));
        passages.iter().enumerate().any(|(n, p)| {
            let mut below = passages[n + 1..].iter().take(LONGEST_FORM);
            let last = sentences(p).last().copied().unwrap_or_default();
            let named = |s: &str| self.about.is_match(s) || (self.about.is_match(p) && self.points_back.is_match(s));
            sentences(p).iter().any(|s| named(s) && self.declared(s))
                || (last.trim_end().ends_with(':') && self.declared(last) && below.clone().take_while(|x| self.list_item.is_match(x)).any(|x| self.about.is_match(x)))
                || (titled(p) && below.by_ref().take_while(|x| !ends(x)).any(|x| self.declared(x)))
        })
    }
}

/// The end of a sentence. The dot of a short form, such as "Pvt. Ltd.", is none.
static ANY_END: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\w*)[.;?!]\s+[A-Z]").expect("valid pattern"));

fn sentences(passage: &str) -> Vec<&str> {
    let short = |w: &str| ["pvt", "ltd", "no", "rs", "mr", "mrs", "ms", "smt", "dr", "co"].contains(&w.to_lowercase().as_str()) || w.chars().count() == 1;
    let mut out = Vec::new();
    let mut from = 0;
    for c in ANY_END.captures_iter(passage).filter(|c| !short(&c[1])) {
        let end = c.get(0).map_or(from, |m| m.end() - 1);
        out.push(&passage[from..end]);
        from = end;
    }
    out.push(&passage[from..]);
    out
}

/// The dates of the orders that a later one has replaced.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReplacedOrder {
    /// The row that rests on the order in force.
    row: String,
    /// What the text must be about, so that a date alone is not taken for the order.
    #[serde(deserialize_with = "pattern")]
    about: Regex,
    in_force: String,
    date: String,
    replaced: Vec<String>,
}

const MONTHS: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
/// "2020-09-16", "16.09.2020", "16th September, 2020" and "September 16, 2020".
static DATE: LazyLock<Regex> = LazyLock::new(|| {
    let month = r"(jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[a-z]*\.?";
    Regex::new(&format!(r"(?i)\b(?:(\d{{4}})-(\d{{2}})-(\d{{2}})|(\d{{1,2}})\s*[./-]\s*(\d{{1,2}})\s*[./-]\s*(\d{{4}}|\d{{2}})|(\d{{1,2}})(?:st|nd|rd|th)?[\s.-]*(?:of\s+)?{month}[\s,.-]*(\d{{4}})|{month}\s*(\d{{1,2}})(?:st|nd|rd|th)?[\s,]+(\d{{4}}))\b")).expect("valid pattern")
});

/// Every date in a line as YYYY-MM-DD, with where it stands.
fn dates(line: &str) -> Vec<(String, Range<usize>)> {
    let month = |s: &str| MONTHS.iter().position(|m| s.to_lowercase() == *m).map_or(0, |i| i + 1);
    let one = |c: regex::Captures| {
        let get = |i: usize| c.get(i).map_or("", |m| m.as_str());
        let (d, m, y) = match (c.get(1), c.get(4), c.get(7)) {
            (Some(_), ..) => (get(3), get(2).parse().unwrap_or(0), get(1)),
            (_, Some(_), _) => (get(4), get(5).parse().unwrap_or(0), get(6)),
            (.., Some(_)) => (get(7), month(get(8)), get(9)),
            _ => (get(11), month(get(10)), get(12)),
        };
        let y = if y.len() == 2 { format!("20{y}") } else { y.to_string() };
        (format!("{y}-{m:02}-{d:0>2}"), c.get(0).map_or(0..0, |m| m.range()))
    };
    DATE.captures_iter(line).map(one).collect()
}

// ---------- layout ----------

/// A part by the position of its kind in the data, and its number: (0, "4") is Annexure 4.
type PartId = (usize, String);

/// Who fills the blanks of a part.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) enum Filler {
    #[default]
    Buyer,
    Bidder,
    Unclear,
}

/// What is known about one line of the text.
#[derive(Debug, Clone, Default)]
pub(crate) struct Place {
    pub in_form: bool,
    pub filler: Filler,
    /// A line of the contents list.
    pub contents: bool,
    title: bool,
    /// A row of a table that starts with the name of a part.
    row_title: Option<PartId>,
    part: Option<PartId>,
}

static PAGE_AT_END: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\S[\s.\u{2026}]+(?:\d{1,3}|[ivxl]{1,6})\s*$").expect("valid pattern"));
static CHAPTER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(?i:section|chapter)[\s-]+(?:[IVXLC]+|\d+)\b").expect("valid pattern"));
/// "Section 4 of the RFP applies" is not a heading. "Section 4: Scope" is.
static CHAPTER_TITLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(?i:section|chapter)[\s-]+(?:[IVXLC]+|\d+)\s*(?:$|[:.|\u{2013}\u{2014}-]|[A-Z(])").expect("valid pattern"));
/// "5. Scope of Work", or the same without a number.
static SMALL_HEADING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(?:\d+(?:\.\d+)*\.?\s+)?[A-Z][^|_:.]{2,60}$").expect("valid pattern"));
static NUMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:[\s:\u{2013}\u{2014}-]*|\.)(?:(?i:no)\b\.?\s*)?(\d{1,2}[A-Z]?|[IVX]{1,5}|[A-Z])\b").expect("valid pattern"));
static SEPARATOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(,\s*and\b|,|&|/|and\b|or\b|to\b|[\u{2013}-])\s*").expect("valid pattern"));
/// A part of a form, such as "Part B: Result".
static SUB_PART: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(?i:part)[\s:-]").expect("valid pattern"));
static BEFORE_TITLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[\s*#\u{2022}\u{201c}\x22|-]*(?:(?i:page)\s+\d+(?:\s+of\s+\d+)?\s+)?(?:(?i:part|section|chapter)\s+\w+\s*[:\u{2013}\u{2014}-]\s*|\d+(?:\.\d+)*\.?\s+)?$").expect("valid pattern")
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

/// What a range leaves out: "2" and "3" for 1 to 4, "B" for A to C.
fn in_between(a: &str, b: &str) -> Vec<String> {
    match (a.parse::<u32>(), b.parse::<u32>(), a.as_bytes(), b.as_bytes()) {
        (Ok(a), Ok(b), ..) => (a + 1..b).map(|n| n.to_string()).collect(),
        (_, _, [a @ b'A'..=b'Z'], [b @ b'A'..=b'Z']) => (a + 1..*b).map(|c| char::from(c).to_string()).collect(),
        _ => Vec::new(),
    }
}

struct Mention {
    ids: Vec<PartId>,
    /// How many of the ids are certain. "Annexure 4 and 5 copies" names one for certain.
    certain: usize,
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
            // "Annexure XX" is a number still to be filled in, not number 20.
            if c[1].len() > 1 && c[1].chars().all(|x| x == 'X') {
                continue;
            }
            let mut ids = vec![number(&c[1])];
            let mut end = m.end() + c[0].len();
            // "attached as an annexure A copy is needed" names no annexure.
            let sure = !(m.as_str().starts_with(char::is_lowercase) && c[1].starts_with(|c: char| c.is_ascii_uppercase()));
            let mut certain = usize::from(sure);
            let mut plural = m.as_str().to_lowercase().ends_with('s');
            while let Some(sep) = SEPARATOR.captures(&line[end..]) {
                let mut from = end + sep[0].len();
                if let Some(again) = kind.words.find(&line[from..]).filter(|w| w.start() == 0) {
                    from += again.end();
                    plural = true;
                }
                let Some(c) = NUMBER.captures(&line[from..]) else { break };
                let next = number(&c[1]);
                if sep[1].eq_ignore_ascii_case("to") || sep[1].starts_with(['-', '\u{2013}']) {
                    ids.extend(ids.last().map_or(Vec::new(), |last| in_between(last, &next)));
                }
                ids.push(next);
                certain = if plural { ids.len() } else { certain };
                end = from + c[0].len();
            }
            out.push(Mention { ids: ids.into_iter().map(|n| (k, n)).collect(), certain, start: m.start(), end });
        }
    }
    out
}

/// Unlike `SENTENCE_WORD`, this knows "May 2026" from "may".
static VERB: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(?:shall|should|must|will|may|is|are|gives?|has|have)\b").expect("valid pattern"));

/// A line that starts like a heading but reads on as a sentence. A page header that
/// runs into the text, with a wide gap, is not one.
fn is_sentence(line: &str) -> bool {
    VERB.is_match(line) && !line.trim().contains("  ")
}

/// "Scope of Work" is a heading. "Location of the main factory" is a line of a form.
fn in_title_case(line: &str) -> bool {
    const SHORT: usize = 3;
    line.split_whitespace().all(|w| w.len() <= SHORT || !w.starts_with(char::is_lowercase))
}

/// The part whose title this line looks like, such as "Annexure 4 - Bid Form", and
/// whether it is only a row of a table.
fn title(t: &DocumentTable, line: &str) -> Option<(PartId, bool)> {
    let m = mentions(t, line).into_iter().min_by_key(|m| m.start)?;
    let rest = line[m.end..].trim_start();
    let row = rest.starts_with('|');
    let named = rest.is_empty() || rest.starts_with(|c: char| c.is_uppercase() || ":-.(|*\"\u{201d}\u{2013}\u{2014}".contains(c));
    let short = line.chars().count() <= 200 && !VERB.is_match(line);
    (m.ids.len() == 1 && named && short && BEFORE_TITLE.is_match(&line[..m.start])).then(|| (m.ids[0].clone(), row))
}

/// Splits a text into the contents list, the parts and the forms for the bidder.
pub(crate) fn layout(data: &Data, lines: &[&str]) -> Vec<Place> {
    let t = &data.document;
    let mut out = vec![Place::default(); lines.len()];
    // A cover line or two may stand between the heading and the first entry.
    const COVER_LINES: usize = 3;
    let (mut contents, mut started, mut misses) = (false, false, 0);
    let lower: Vec<String> = lines.iter().map(|l| l.trim().to_lowercase()).collect();
    let mut last: std::collections::HashMap<&str, usize> = Default::default();
    lower.iter().enumerate().for_each(|(i, l)| {
        last.insert(l, i);
    });
    for (i, line) in lines.iter().enumerate() {
        if t.contents_heading.is_match(line) {
            (contents, started, misses) = (true, false, 0);
            out[i].contents = true;
        } else if contents && !line.trim().is_empty() {
            let numbered = PAGE_AT_END.is_match(line) && !line.contains("__") && !VERB.is_match(line);
            let entry = numbered || last[lower[i].as_str()] > i;
            started |= entry;
            misses = if entry { 0 } else { misses + 1 };
            contents = misses < if started { 2 } else { COVER_LINES + 1 };
            out[i].contents = entry;
        }
    }
    // One title for each part: the fullest one. "Annexure 4" alone in a cell is a mention.
    let mut titles: BTreeMap<PartId, usize> = BTreeMap::new();
    for (i, line) in lines.iter().enumerate() {
        if out[i].contents {
            continue;
        }
        match title(t, line) {
            Some((id, false)) => {
                let best = titles.entry(id).or_insert(i);
                if line.trim().len() > lines[*best].trim().len() {
                    *best = i;
                }
            }
            Some((id, true)) => out[i].row_title = Some(id),
            None => {}
        }
    }
    titles.values().for_each(|i| out[*i].title = true);
    let at: BTreeMap<usize, PartId> = titles.into_iter().map(|(id, i)| (i, id)).collect();
    let (mut part, mut in_form, mut filler) = (None, false, Filler::Buyer);
    for (i, line) in lines.iter().enumerate() {
        if !out[i].contents {
            let titled = at.get(&i);
            // A list of enclosures names an annexure, but does not start it.
            let named = titled.is_none() && title(t, line).is_some();
            let chapter = CHAPTER_TITLE.is_match(line);
            let goes_on = is_sentence(line) || named || (CHAPTER.is_match(line) && !chapter) || (part.is_some() && titled.is_none() && SUB_PART.is_match(line));
            let form = if goes_on { None } else { starts_form(lines, i) };
            in_form = form.unwrap_or(in_form);
            let buyers = |s: &str| t.buyer_title.is_match(s);
            let forms = |s: &str| t.form_words.is_match(s);
            if let Some(id) = titled {
                // The title may be on the next line.
                let next = lines[i + 1..].iter().find(|l| !l.trim().is_empty()).copied().unwrap_or("");
                let bare = mentions(t, line).first().is_some_and(|m| !line[m.end..].contains(char::is_alphabetic));
                let whole = if bare { format!("{line} {next}") } else { line.to_string() };
                filler = match (in_form || forms(&whole), buyers(&whole)) {
                    (true, false) => Filler::Bidder,
                    (true, true) if in_form => Filler::Bidder,
                    (false, true) => Filler::Buyer,
                    (false, false) if t.parts[id.0].body => Filler::Buyer,
                    _ => Filler::Unclear,
                };
                part = Some(id.clone());
            } else if !goes_on && t.form_title.is_match(line) {
                filler = Filler::Bidder;
            } else if let Some(form) = form {
                filler = if form { Filler::Bidder } else { Filler::Buyer };
                if chapter {
                    part = None;
                }
            } else if !goes_on && SMALL_HEADING.is_match(line) && buyers(line) && !forms(line) {
                if !line.chars().any(char::is_lowercase) {
                    // "5. SCOPE OF WORK" ends a form, though it names no part.
                    (part, in_form, filler) = (None, false, Filler::Buyer);
                } else if filler == Filler::Bidder && in_title_case(line) {
                    // It may also be a line of the form.
                    filler = Filler::Unclear;
                }
            }
        }
        out[i].in_form = in_form && !out[i].contents;
        out[i].filler = filler;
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

/// The average month, so that three years are 1095 days.
const DAYS_IN_MONTH: f64 = 365.0 / 12.0;

impl Value {
    fn same(&self, other: &Value) -> bool {
        let near = |a: f64, b: f64, share: f64| (a - b).abs() <= share * a.abs().max(b.abs()) + 1e-9;
        match (self, other) {
            (Value::Money(a), Value::Money(b)) => near(*a, *b, 0.005),
            (Value::Percent(a), Value::Percent(b)) | (Value::Months(a), Value::Months(b)) => near(*a, *b, 0.0),
            (Value::Days(a, x), Value::Days(b, y)) => x == y && near(*a, *b, 0.0),
            (Value::Days(d, false), Value::Months(m)) | (Value::Months(m), Value::Days(d, false)) => {
                (m * 30.0..=m * 31.0).contains(d)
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
    Regex::new(concat!(
        r"(?i)(?:\brs\b\.?|\binr\b|\u{20b9})\s*(\d[\d,]*(?:\.\d+)?)\s*(crores?\b|cr\b|lakhs?\b|lacs?\b|thousand\b|million\b)?",
        r"(?:\s*(?:and\s+)?(\d+(?:\.\d+)?)\s*(lakhs?|lacs?|thousand)\b)?",
    ))
    .expect("valid pattern")
});
static PERCENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(\d+(?:\.\d+)?)\s*(?:\([a-z -]+\)\s*)?(?:%|per ?cent)").expect("valid pattern"));

const WORDS: [(&str, f64); 29] = [
    ("one", 1.0), ("two", 2.0), ("three", 3.0), ("four", 4.0), ("five", 5.0), ("six", 6.0), ("seven", 7.0), ("eight", 8.0), ("nine", 9.0),
    ("ten", 10.0), ("eleven", 11.0), ("twelve", 12.0), ("thirteen", 13.0), ("fourteen", 14.0), ("fifteen", 15.0), ("sixteen", 16.0),
    ("seventeen", 17.0), ("eighteen", 18.0), ("nineteen", 19.0), ("twenty", 20.0), ("thirty", 30.0), ("forty", 40.0), ("fifty", 50.0),
    ("sixty", 60.0), ("seventy", 70.0), ("eighty", 80.0), ("ninety", 90.0), ("hundred", 100.0), ("and", 0.0),
];

static DURATION: LazyLock<Regex> = LazyLock::new(|| {
    let word = WORDS.iter().filter(|(w, _)| *w != "and").map(|(w, _)| *w).collect::<Vec<_>>().join("|");
    let words = format!(r"\b(?:{word})\b(?:[\s-]+(?:and\s+)?(?:{word})\b)*");
    let unit = r"[\s-]*(working\s|business\s|calendar\s)?\s*(day|week|month|year|yr)s?\b(?:\s*(?:and\s+|,\s*)?(\d{1,2})\s*months?\b)?";
    Regex::new(&format!(r"(?i)(?:(?:{words}\s*)?\(\s*(\d{{1,4}})\s*\)|\b(\d{{1,4}}(?:\.\d+)?)(?:\s*\([a-z][a-z -]*\))?|({words})){unit}")).expect("valid pattern")
});

/// "one hundred and eighty" is 180.
fn in_words(s: &str) -> f64 {
    let value = |w: &str| WORDS.iter().find(|(x, _)| x.eq_ignore_ascii_case(w)).map_or(0.0, |(_, n)| *n);
    s.split(|c: char| !c.is_alphabetic()).map(value).fold(0.0, |sum, n| if n == 100.0 { f64::max(sum, 1.0) * n } else { sum + n })
}

/// One end of a range, such as "3% to 5%" or "5-7 years", is not the value.
static RANGE_BEFORE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\d\s*(?:%|days|weeks|months|years)?\s*(?:-|\u{2013}|\bto\b|\bor\b)\s*$").expect("valid pattern"));
static RANGE_AFTER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^\s*(?:-|\u{2013}|to\b|or\b)\s*\d").expect("valid pattern"));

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
        if RANGE_BEFORE.is_match(&s[..m.start()]) || RANGE_AFTER.is_match(&s[m.end()..]) {
            return None;
        }
        let digits = |i: usize| c.get(i).and_then(|x| x.as_str().replace(',', "").parse::<f64>().ok());
        let v = match kind {
            Kind::Money => {
                let in_crore = |i: usize| match c.get(i).map_or(String::new(), |u| u.as_str().to_lowercase()) {
                    u if u.starts_with("cr") => 1.0,
                    u if u.starts_with('l') => 0.01,
                    u if u.starts_with('t') => 1e-4,
                    u if u.starts_with('m') => 0.1,
                    _ => 1e-7,
                };
                Value::Money(digits(1)? * in_crore(2) + digits(3).map_or(0.0, |n| n * in_crore(4)))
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
                    _ => Value::Months(n * 12.0 + digits(6).unwrap_or(0.0)),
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

fn tail(s: &str, chars: usize) -> &str {
    s.char_indices().rev().nth(chars.saturating_sub(1)).map_or(s, |(i, _)| &s[i..])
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
    /// Where the value stands: in the line at first, then in the whole text. None: the project file.
    at: Option<Range<usize>>,
}

fn read(t: &DocumentTable, m: &Measure, line: &str) -> Vec<Reading> {
    // How far a value itself may reach, and the text kept after it. Long lines stay fast this way.
    const VALUE: usize = 80;
    const AFTER: usize = 80;
    // Linking words between a label and its value are few.
    const DIRECT: usize = 90;
    let window = if m.direct { DIRECT } else { m.window };
    let mut out: Vec<Reading> = Vec::new();
    let mut seen = BTreeSet::new();
    for label in m.label.find_iter(line) {
        let lead = tail(&line[..label.start()], VALUE);
        if m.not_after.as_ref().is_some_and(|n| n.is_match(lead)) {
            continue;
        }
        let shift = label.start() - lead.len();
        let close = |(_, _, end): &(Value, usize, usize)| {
            let gap = &lead[*end..];
            gap.chars().count() <= m.before && m.before_words.as_ref().is_none_or(|w| w.is_match(gap))
        };
        let earlier = if m.before > 0 { values(t, m.kind, lead).pop().filter(close) } else { None };
        let earlier = earlier.map(|(v, a, b)| (v, shift + a, shift + b));
        let later = || {
            let rest = cut(&line[label.end()..], window + VALUE);
            let (v, a, b) = values(t, m.kind, rest).into_iter().next()?;
            let gap = &rest[..a];
            let ends = SENTENCE_END.is_match(&rest[..rest[a..].chars().next().map_or(a, |c| a + c.len_utf8())]);
            let blocked = (m.direct && !t.gap.is_match(gap)) || m.stop.as_ref().is_some_and(|s| s.is_match(gap));
            ((m.direct || !ends) && !blocked && gap.chars().count() <= window).then_some((v, label.end() + a, label.end() + b))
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
            let written = line[start..end].trim();
            let shown = format!("{written} (\"{}\")", snippet(line, label.start().min(start)));
            let anchor = anchor.filter(|_| m.anchored).map(|(_, id)| id);
            out.push(Reading { value, anchor, shown, between: between.into(), after: after.into(), at: Some(start..end) });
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
    text: &'a str,
    lines: Vec<&'a str>,
    places: Vec<Place>,
}

impl Document<'_> {
    fn readings(&self, m: &Measure) -> Vec<Reading> {
        let used = |p: &Place| !p.contents && !(m.body_only && self.holds_items(p));
        self.lines.iter().zip(&self.places).filter(|(_, p)| used(p)).flat_map(|(l, _)| self.read(m, l)).collect()
    }

    fn read(&self, m: &Measure, line: &str) -> Vec<Reading> {
        let mut found = read(self.table, m, line);
        found.iter_mut().for_each(|x| x.at = x.at.take().map(|at| crate::place_in(self.text, line, at)));
        found
    }

    /// The lines without the contents list. A line that goes on in the next one is joined to it.
    fn passages(&self) -> Vec<&str> {
        let mut out: Vec<Range<usize>> = Vec::new();
        let mut last: Option<&str> = None;
        for (line, place) in self.lines.iter().zip(&self.places) {
            if line.trim().is_empty() || place.contents {
                last = None;
                continue;
            }
            let at = crate::place_in(self.text, line, 0..line.len());
            let goes_on = last.is_some_and(|l| {
                let table = l.trim_start().starts_with('|') || line.trim_start().starts_with('|');
                let open = l.chars().count() >= 50 && !l.trim_end().ends_with(['.', ':', ';', '!', '?', '|']);
                let own = line.trim_start().starts_with("We ") || line.trim_start().starts_with("I ");
                !table && !own && (open || line.trim_start().starts_with(char::is_lowercase))
            });
            match out.last_mut() {
                Some(r) if goes_on => r.end = at.end,
                _ => out.push(at),
            }
            last = Some(line);
        }
        out.into_iter().map(|r| &self.text[r]).collect()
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
    check(data, project, text, lines, places)
}

/// The same for text of headers, footers, notes and text boxes. It does not show whether such
/// a line belongs to a form, so the user is asked who fills its blanks. Each line stands alone.
pub(crate) fn check_outside(data: &Data, text: &str) -> Result<Vec<Finding>, String> {
    let mut out = Vec::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        out.extend(check(data, None, line, vec![line], vec![Place { filler: Filler::Unclear, ..Place::default() }])?);
    }
    Ok(out)
}

fn check<'a>(data: &'a Data, project: Option<&Project>, text: &'a str, lines: Vec<&'a str>, places: Vec<Place>) -> Result<Vec<Finding>, String> {
    let doc = Document { table: &data.document, text, lines, places };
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
                // For a part that may be a form, the user is asked once.
                let mut unclear: BTreeMap<&Option<PartId>, (usize, String, Range<usize>)> = BTreeMap::new();
                for (line, place) in doc.lines.iter().zip(&doc.places).filter(|(_, p)| p.filler != Filler::Bidder && !p.contents) {
                    let Some(at) = r.regex.as_ref().and_then(|re| crate::first_hit(line, re, r.except_regex.as_ref())) else { continue };
                    if place.filler == Filler::Unclear {
                        unclear.entry(&place.part).or_insert_with(|| (0, snippet(line, at.start), crate::place_in(text, line, at))).0 += 1;
                    } else {
                        out.push(finding_at(r, snippet(line, at.start), text, line, at));
                    }
                }
                for (part, (n, first, at)) in unclear {
                    let detail = match part {
                        None if n == 1 => first,
                        _ => format!("{}: {n} line(s). First: \"{first}\"", part.as_ref().map_or("A part".into(), |id| doc.name(id))),
                    };
                    out.push(Finding { blocks_publish: false, at: Some(at), ..minor(r, detail) });
                }
            }
            "replaced_order" => {
                let bid_date = project.and_then(|p| p.terms.as_ref()).map(|c| c.bid_date.as_str());
                for o in data.document.replaced_orders.iter().filter(|o| bid_date.is_none_or(|d| d >= o.date.as_str())) {
                    let mut seen = BTreeSet::new();
                    let table = &data.document;
                    for line in doc.passages().into_iter().flat_map(sentences).filter(|l| o.about.is_match(l) && table.names_order.is_match(l) && !table.kept_up_to_date.is_match(l)) {
                        let named = dates(line);
                        // With the order in force beside it, the older one is only its history.
                        if named.iter().any(|(d, _)| *d == o.date) {
                            continue;
                        }
                        let Some((old, at)) = named.into_iter().find(|(d, _)| o.replaced.contains(d)) else { continue };
                        if seen.insert(old) {
                            let row = data.terms.rows.iter().find(|r| r.id == o.row);
                            let detail = format!("\"{}\". In force: {}.", snippet(line, at.start), o.in_force);
                            out.push(Finding { row: Some(o.row.clone()), verified: row.map(|r| r.verified), ..finding_at(r, detail, text, line, at) });
                        }
                    }
                }
            }
            "local_content_proof" => {
                let words = &data.document.local_content;
                let passages = doc.passages();
                let is_clause = |l: &str| words.clause.is_match(l) && !words.except.is_match(l);
                // The proof counts only where the text speaks of local content. A self-certificate may also follow.
                let proof = |s: &&str| words.clause.is_match(s) && words.proof.is_match(&words.other_proof.replace_all(s, ""));
                let follows = |n: usize| is_clause(passages[n]) && passages[n..].iter().take(4).any(|l| words.self_proof.is_match(l) && !words.other_subject.is_match(l));
                let proven = passages.iter().enumerate().any(|(n, l)| sentences(l).iter().any(proof) || follows(n));
                if !proven
                    && let Some(line) = passages.iter().find(|l| is_clause(l))
                    && let Some(m) = words.clause.find(line)
                {
                    let end = m.as_str().find('\n').map_or(m.end(), |i| m.start() + i);
                    out.push(finding_at(r, snippet(line, m.start()), text, line, m.start()..end));
                }
            }
            "in_specification" => {
                // The bidder's form repeats the requirements, so it is left out.
                let mut seen: Vec<(String, &str, Range<usize>, usize)> = Vec::new();
                for (line, _) in doc.lines.iter().zip(&doc.places).filter(|(_, p)| !p.in_form && p.filler != Filler::Bidder && !p.contents) {
                    if r.except_regex.as_ref().is_some_and(|e| e.is_match(line)) {
                        continue;
                    }
                    // One finding for a line, and one for a name with or without its model.
                    let mut found = false;
                    for m in r.regex.iter().flat_map(|re| re.find_iter(line)) {
                        let words = m.as_str().trim_matches(['|', ' ']).to_lowercase();
                        match seen.iter_mut().find(|(w, ..)| w.starts_with(&words) || words.starts_with(w.as_str())) {
                            Some((.., n)) => *n += 1,
                            None if found => {}
                            None => {
                                seen.push((words, line, m.range(), 1));
                                found = true;
                            }
                        }
                    }
                }
                for (_, line, at, n) in seen {
                    let more = if n > 1 { format!(" It is there {n} times.") } else { String::new() };
                    out.push(finding_at(r, snippet(line, at.start) + &more, text, line, at));
                }
            }
            "symbol" => {
                let Some(re) = &r.regex else { continue };
                let hits: Vec<(&str, Range<usize>)> = doc.lines.iter().flat_map(|l| re.find_iter(l).map(|m| (*l, m.range()))).collect();
                if let Some((line, at)) = hits.first() {
                    out.push(finding_at(r, format!("Found {} time(s). First: \"{}\"", hits.len(), snippet(line, at.start)), text, line, at.clone()));
                }
            }
            _ => {}
        }
    }
    if let Some(p) = project.filter(|p| p.terms.is_some())
        && !data.document.land_border_declaration.is_in(&doc)
    {
        out.extend(crate::local::no_declaration(data, p)?);
    }
    Ok(out)
}

/// The row on how long the PBG lasts after the obligations. Some buyers have a binding row of their own.
fn usual_pbg_row(data: &Data) -> Option<terms::PbgValidity> {
    data.terms.rows.iter().find(|r| r.id == data.document.pbg.usual_row).and_then(terms::PbgValidity::of)
}

/// What the PBG must cover, from the award on. Each period has its name.
struct Obligations {
    /// One after the other.
    periods: Vec<(Value, &'static str)>,
}

impl Obligations {
    /// The longer of warranty and O&M, or both if one follows the other, after the delivery.
    /// The contract period counts only where there is neither.
    fn new(delivery: Option<Value>, warranty: Option<Value>, om: Option<Value>, om_follows: bool, contract: Option<Value>) -> Option<Obligations> {
        let both: Vec<_> = [(warranty, "warranty"), (om, "O&M")].into_iter().filter_map(|(v, name)| Some((v?, name))).collect();
        if both.is_empty() {
            return contract.map(|c| Obligations { periods: vec![(c, "contract period")] });
        }
        // Of two equal periods, the first is named.
        let longest = |all: Vec<(Value, &'static str)>| all.into_iter().reduce(|a, b| if b.0.days() > a.0.days() + terms::EPS { b } else { a });
        let last = if om_follows { both } else { longest(both).into_iter().collect() };
        Some(Obligations { periods: delivery.map(|d| (d, "delivery")).into_iter().chain(last).collect() })
    }

    fn days(&self) -> f64 {
        self.periods.iter().map(|(v, _)| v.days()).sum()
    }

    /// The whole months that the PBG needs, and how they are made up.
    fn needed(&self, beyond: f64) -> (u32, String) {
        // Up to three days of rounding do not make a month more.
        let months = |days: f64| (days / DAYS_IN_MONTH - 0.1).ceil();
        let mut shown: Vec<String> = self.periods.iter().map(|(v, name)| match v {
            Value::Days(d, _) if months(*d) < 1.0 || (d / DAYS_IN_MONTH - months(*d)).abs() > 0.1 => format!("{d}-day {name}"),
            _ => format!("{}-month {name}", months(v.days())),
        }).collect();
        if beyond > 0.0 {
            shown.push(format!("{} months", months(beyond)));
        }
        (months(self.days() + beyond) as u32, shown.join(" + "))
    }
}

/// The longest warranty, of the project or of an item.
fn longest_warranty(p: &Project) -> Option<Value> {
    p.warranty_months.into_iter().chain(p.item_warranty_months.values().copied()).max().map(|m| Value::Months(m.into()))
}

/// Whether no warranty is entered, for the project or for an item.
pub(crate) fn warranty_open(p: &Project) -> bool {
    longest_warranty(p).is_none()
}

/// The months from the award for which the PBG must be valid, from the periods of the project.
/// None: a period, or whether O&M follows the warranty, is not entered yet.
pub(crate) fn pbg_months(data: &Data, p: &Project) -> Result<Option<u32>, String> {
    let warranty = longest_warranty(p);
    let om_open = needs_om(p) && (p.om_months.is_none() || p.om_after_warranty.is_none());
    let Some(delivery) = p.delivery_days.map(|d| Value::Days(d.into(), false)).filter(|_| !om_open && warranty.is_some()) else { return Ok(None) };
    let om = p.om_months.filter(|m| *m > 0).map(|m| Value::Months(m.into()));
    let all = Obligations::new(Some(delivery), warranty, om, p.om_after_warranty == Some(true), None);
    let row = terms::pbg_beyond_obligations(data, p)?.or_else(|| usual_pbg_row(data));
    Ok(all.map(|a| a.needed(row.map_or(0.0, |r| r.days)).0))
}

/// The row that gives the time of the PBG after the last obligation.
pub(crate) struct PbgRow {
    pub id: String,
    pub verified: bool,
    /// False: no row in force sets the time for this buyer, so the usual time counts.
    pub binding: bool,
}

pub(crate) fn pbg_row(data: &Data, p: &Project) -> Result<Option<PbgRow>, String> {
    let own = terms::pbg_beyond_obligations(data, p)?;
    let binding = own.is_some();
    Ok(own.or_else(|| usual_pbg_row(data)).map(|r| PbgRow { id: r.id, verified: r.verified, binding }))
}

/// Whether the contract has O&M. An answer about its period or its start says so too, but zero months means none.
pub(crate) fn needs_om(p: &Project) -> bool {
    p.om_months != Some(0) && has_om(p)
}

fn has_om(p: &Project) -> bool {
    p.om_months.is_some() || p.om_after_warranty.is_some() || p.modules.iter().flatten().any(|m| m == "om")
}

/// The second, milder finding of a rule that has two.
pub(crate) fn minor(r: &Rule, detail: String) -> Finding {
    let f = finding(r, detail);
    match &r.minor {
        Some(m) => Finding {
            severity: m.severity.clone(),
            message: m.message.clone(),
            kind: m.kind,
            why: m.why.clone().or(f.why),
            advice: m.advice.clone().or(f.advice),
            blocks_publish: false,
            ..f
        },
        None => f,
    }
}

fn parts_mentioned(r: &Rule, doc: &Document, out: &mut Vec<Finding>) {
    let titles: BTreeMap<&PartId, &str> = doc.lines.iter().zip(&doc.places).filter(|(_, p)| p.title).filter_map(|(l, p)| Some((p.part.as_ref()?, *l))).collect();
    let rows: BTreeSet<&PartId> = doc.places.iter().filter_map(|p| p.row_title.as_ref()).collect();
    let mut named: BTreeSet<PartId> = BTreeSet::new();
    let mut missing: BTreeMap<PartId, (&str, Range<usize>)> = BTreeMap::new();
    for (line, place) in doc.lines.iter().zip(&doc.places).filter(|(_, p)| !p.contents && !p.title) {
        for m in mentions(doc.table, line) {
            let other = doc.table.other_document.is_match(&line[m.end..]);
            for (n, id) in m.ids.into_iter().enumerate() {
                let body = place.part.as_ref().is_none_or(|part| *part != id && doc.table.parts[part.0].body);
                if !titles.contains_key(&id) {
                    if other || n >= m.certain || rows.contains(&id) {
                        continue;
                    }
                    missing.entry(id).or_insert((line, m.start..m.end));
                } else if body {
                    named.insert(id);
                }
            }
        }
    }
    out.extend(missing.into_iter().map(|(id, (line, at))| {
        finding_at(r, format!("{}: \"{}\"", doc.name(&id), snippet(line, at.start)), doc.text, line, at)
    }));
    let unnamed = titles.into_iter().filter(|(id, _)| !named.contains(*id));
    out.extend(unnamed.map(|(id, line)| Finding { at: Some(crate::place_in(doc.text, line, 0..line.len())), ..minor(r, doc.name(id)) }));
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
            Value::Money(x) => crate::money(*x),
            Value::Percent(x) => format!("{x}%"),
            Value::Days(d, _) => format!("{d} days"),
            Value::Months(m) => format!("{m} months"),
            Value::Place(p) => p.clone(),
        };
        Reading { value, anchor: None, shown: format!("{text} (project file)"), between: String::new(), after: String::new(), at: None }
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
    let at = kept.iter().find_map(|k| k.at.clone());
    (kept.len() > 1).then(|| Finding { at, ..finding(r, format!("{}: {}", m.name, shown.join("; "))) })
}

fn pbg_and_warranty(r: &Rule, data: &Data, project: Option<&Project>, doc: &Document, out: &mut Vec<Finding>) -> Result<(), String> {
    let t = &data.document;
    let entered = project.and_then(|p| p.warranty_months).map(|m| Value::Months(m.into()));
    let in_text = t.figures.iter().filter(|m| matches!(m.project, Some(Field::Warranty))).flat_map(|m| doc.readings(m)).map(|x| x.value);
    let warranty = entered.or_else(|| in_text.max_by(|a, b| a.days().total_cmp(&b.days())));

    let longest_of = |m: &Measure| doc.readings(m).into_iter().map(|x| x.value).max_by(|a, b| a.days().total_cmp(&b.days()));
    let om = project.and_then(|p| p.om_months).filter(|m| *m > 0).map(|m| Value::Months(m.into())).or_else(|| longest_of(&t.pbg.om));
    let contract = longest_of(&t.pbg.contract).or_else(|| project.and_then(|p| p.delivery_days).map(|d| Value::Days(d.into(), false)));
    let delivery = project.and_then(|p| p.delivery_days).map(|d| Value::Days(d.into(), false));
    let follows = project.is_some_and(|p| p.om_after_warranty == Some(true));
    let covered = project.and_then(longest_warranty).or_else(|| warranty.clone());
    let from_award = Obligations::new(delivery, covered.clone(), om.clone(), follows, contract.clone());
    let from_go_live = Obligations::new(None, covered, om, follows, contract);

    let row = match project.filter(|p| p.terms.is_some()) {
        Some(p) => terms::pbg_beyond_obligations(data, p)?,
        None => usual_pbg_row(data),
    };
    // Where no binding row fits this buyer, the usual time still counts, but not as its rule.
    let usual = usual_pbg_row(data);
    let time_of = row.as_ref().or(usual.as_ref());
    let needed = time_of.map_or(0.0, |x| x.days);
    for x in doc.readings(&t.pbg.validity) {
        let time = x.value.days();
        let relative = t.pbg.obligations.is_match(&x.after);
        if t.pbg.renewed.is_match(&x.after) {
            continue;
        }
        let after_go_live = t.pbg.from_go_live.is_match(&x.between);
        let all = if after_go_live { &from_go_live } else { &from_award };
        let beyond = if t.pbg.before.is_match(&x.after) && relative {
            -time
        } else if (t.pbg.beyond.is_match(&x.after) && relative) || (t.pbg.plus.is_match(&x.between) && t.pbg.obligations.is_match(&x.between)) {
            time
        } else if let Some(a) = all.as_ref().filter(|_| after_go_live || t.gap.is_match(&x.between)) {
            time - a.days()
        } else {
            continue;
        };
        // The same rounding between days and months is no fault.
        if beyond >= needed - terms::EPS || all.as_ref().is_some_and(|a| !relative && f64::from(a.needed(needed).0) * DAYS_IN_MONTH <= time + terms::EPS) {
            continue;
        }
        let detail = match (all, time_of) {
            (Some(a), _) => {
                let (months, sum) = a.needed(needed);
                format!("The PBG must be valid for at least {months} months ({sum}). Found: {}", x.shown)
            }
            (None, Some(row)) => format!("The PBG must last {}. Found: {}", row.text, x.shown),
            (None, None) => format!("The PBG ends before the obligations. Found: {}", x.shown),
        };
        let f = Finding { at: x.at, ..finding(r, detail) };
        out.push(match &row {
            Some(row) => Finding { row: Some(row.id.clone()), verified: Some(row.verified), reference: row.reference.clone(), source: Some(row.document.clone()), level: Some(row.level), level_label: data.terms.level(row.level).map(|l| l.label.clone()), ..f },
            None => f,
        });
    }

    let Some(warranty) = warranty else { return Ok(()) };
    let mut items: Vec<(String, Value, String, Option<Range<usize>>)> = Vec::new();
    for (name, m) in project.iter().flat_map(|p| &p.item_warranty_months) {
        items.push((name.clone(), Value::Months((*m).into()), format!("{m} months (project file)"), None));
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
        if let Some(x) = doc.read(&t.item_warranty, line).into_iter().next() {
            let name = if heading.is_empty() { "An item" } else { heading };
            items.push((name.into(), x.value, x.shown, x.at));
        }
    }
    let mut seen = BTreeSet::new();
    for (name, value, shown, at) in items {
        if !value.same(&warranty) && seen.insert((name.clone(), shown.clone())) {
            out.push(Finding { at, ..minor(r, format!("{name}: {shown}")) });
        }
    }
    Ok(())
}
