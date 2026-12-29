//! Legal risks: what can go wrong with a clause, safer wording, and the source. Every row is
//! data (`data/legal_risks.json`). A legal comment points to a risk. It never decides, never
//! changes the text and never blocks the publish copy.

use crate::document::{Filler, layout};
use crate::legal_place::LegalDefaults;
use crate::precedence::Government;
use crate::terms::{self, Channel, Choices, EPS, TermTable, is_date};
use crate::{Data, Finding, Kind, Project, SourceStatus, Strength, check_clause_types_with, place_in, snippet, strength};
use regex::Regex;
use serde::{Deserialize, Deserializer};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

/// A safeguard can stand in the lines next to the words that it belongs to.
const LINES_BEFORE: usize = 1;
const LINES_AFTER: usize = 2;
const SEVERITIES: [&str; 3] = ["high", "medium", "advisory"];

fn pattern<'de, D: Deserializer<'de>>(d: D) -> Result<Regex, D::Error> {
    Regex::new(&String::deserialize(d)?).map_err(serde::de::Error::custom)
}

fn some_pattern<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Regex>, D::Error> {
    pattern(d).map(Some)
}

fn patterns<'de, D: Deserializer<'de>>(d: D) -> Result<BTreeMap<String, Regex>, D::Error> {
    let texts = BTreeMap::<String, String>::deserialize(d)?;
    texts.into_iter().map(|(k, v)| Ok((k, Regex::new(&v).map_err(serde::de::Error::custom)?))).collect()
}

/// What brings a row up.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Trigger {
    /// The words are there, and nothing makes them safe.
    Text {
        #[serde(deserialize_with = "pattern")]
        pattern: Regex,
        /// Words in the same sentence that change its meaning, such as "shall not be".
        #[serde(default, deserialize_with = "some_pattern")]
        unless: Option<Regex>,
        /// A safeguard in the same line or the lines next to it. Not after "without".
        #[serde(default, deserialize_with = "some_pattern")]
        except: Option<Regex>,
    },
    /// The whole document has nothing about this.
    Missing {
        #[serde(deserialize_with = "pattern")]
        about: Regex,
    },
    /// One of these checks of `rules.json` found something.
    Finding { rules: Vec<String> },
    /// A figure of the project is above the limit of the row.
    Figure { figure: LegalFigure, above: f64 },
    /// The first pattern names a city, and the second one names only others. Without a second
    /// pattern, the other city is the buyer's main place of business.
    Cities {
        #[serde(deserialize_with = "pattern")]
        pattern: Regex,
        #[serde(default, deserialize_with = "some_pattern")]
        against: Option<Regex>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LegalFigure {
    PaymentDays,
}

impl LegalFigure {
    fn of(self, c: &Choices) -> Option<f64> {
        match self {
            LegalFigure::PaymentDays => c.payment_days.map(f64::from),
        }
    }

    fn label(self) -> &'static str {
        match self {
            LegalFigure::PaymentDays => "Days for payment",
        }
    }
}

/// Which bids a row is for. What is empty or left out does not limit it.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppliesTo {
    #[serde(default)]
    pub channel: Option<Channel>,
    #[serde(default)]
    pub government: Option<Government>,
    #[serde(default)]
    pub rule_sets: Vec<String>,
    /// In Rs. crore. `above_cr` is not included, `up_to_cr` is.
    #[serde(default)]
    pub above_cr: Option<f64>,
    #[serde(default)]
    pub up_to_cr: Option<f64>,
    /// One of the types or one of the modules is enough.
    #[serde(default)]
    pub types: Vec<String>,
    #[serde(default)]
    pub modules: Vec<String>,
}

/// Law is cited by section or para, so the para is written with its own word: "s. 74".
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LegalSource {
    pub document: String,
    pub date: String,
    pub para: String,
    pub page: u32,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LegalRow {
    pub id: String,
    /// The section of the master skeleton that it is about.
    pub clause_type: String,
    /// Rows on one point: a binding one hides guidance.
    pub point: String,
    pub triggers: Vec<Trigger>,
    /// A clause that settles the point, wherever it stands in the text.
    #[serde(default, deserialize_with = "some_pattern")]
    pub settled_by: Option<Regex>,
    pub category: String,
    pub severity: String,
    pub message: String,
    pub risk: String,
    pub safer_wording: String,
    pub source: LegalSource,
    pub level: u8,
    pub strength: Strength,
    pub source_status: SourceStatus,
    #[serde(default)]
    pub applies_to: AppliesTo,
    pub effective_from: String,
    pub effective_to: Option<String>,
    /// Set to true only by the owner.
    pub verified: bool,
    /// A lawyer has read the row. That alone does not make it verified.
    pub checked_by_lawyer: bool,
    /// What the owner or a lawyer still has to look at.
    #[serde(default)]
    pub to_check: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LegalTable {
    #[serde(rename = "_about")]
    _about: String,
    pub version: String,
    /// Category id -> how the comment says it.
    pub categories: BTreeMap<String, String>,
    /// Section of the master skeleton -> its heading. A comment about no words stands there.
    #[serde(deserialize_with = "patterns")]
    pub places: BTreeMap<String, Regex>,
    /// Words that deny what follows, up to the end of the part of the sentence: "without notice".
    #[serde(deserialize_with = "pattern")]
    pub denial: Regex,
    /// Shown with a row that does not bind this buyer.
    pub suggestion: String,
    /// Shown instead of it if the buyer is not known.
    pub unknown_buyer: String,
    /// Added to it until the owner has verified the row.
    pub not_verified: String,
    pub rows: Vec<LegalRow>,
}

impl LegalTable {
    /// `rules`, `types` and `modules` are the ids that the rows may name.
    pub(crate) fn parse(json: &str, terms: &TermTable, rules: &BTreeSet<&str>, types: &BTreeSet<&str>, modules: &BTreeSet<&str>) -> Result<LegalTable, String> {
        let t: LegalTable = serde_json::from_str(json).map_err(|e| format!("legal_risks.json: {e}"))?;
        let mut ids: BTreeSet<&str> = rules.iter().copied().chain(terms.rows.iter().map(|r| r.id.as_str())).collect();
        if !is_date(&t.version) {
            return Err("legal_risks.json: the version must be a date".into());
        }
        for r in &t.rows {
            let bad = |what: &str| Err(format!("legal_risks.json {}: {what}", r.id));
            if !ids.insert(&r.id) {
                return bad("the id is used twice");
            }
            let texts = [&r.clause_type, &r.point, &r.message, &r.risk, &r.safer_wording, &r.source.document, &r.source.para];
            if texts.iter().any(|s| s.trim().is_empty()) || r.source.page == 0 {
                return bad("a text or a part of the source is empty");
            }
            if !t.categories.contains_key(&r.category) {
                return bad("unknown category");
            }
            if !SEVERITIES.contains(&r.severity.as_str()) {
                return bad("unknown severity");
            }
            if ![Some(&r.effective_from), r.effective_to.as_ref(), Some(&r.source.date)].into_iter().flatten().all(|d| is_date(d)) {
                return bad("dates must be real dates, as YYYY-MM-DD");
            }
            if r.effective_to.as_ref().is_some_and(|to| *to < r.effective_from) {
                return bad("it ends before it starts");
            }
            let Some(level) = terms.level(r.level) else { return bad("unknown level") };
            if level.advisory != (r.strength == Strength::Advisory) {
                return bad("the strength does not fit the level");
            }
            if let Err(e) = strength::allowed(r.strength, r.source_status) {
                return bad(&e);
            }
            let a = &r.applies_to;
            if a.rule_sets.iter().any(|s| terms.rule_set(s).is_none()) {
                return bad("unknown rule set");
            }
            if level.state_rows && a.rule_sets.is_empty() {
                return bad("a row of this level must name its state");
            }
            if a.types.iter().any(|x| !types.contains(x.as_str())) || a.modules.iter().any(|x| !modules.contains(x.as_str())) {
                return bad("unknown type or module");
            }
            if r.triggers.is_empty() {
                return bad("it has no trigger");
            }
            for trigger in &r.triggers {
                match trigger {
                    Trigger::Finding { rules: named } if named.is_empty() || named.iter().any(|x| !rules.contains(x.as_str()) && !terms.rows.iter().any(|r| r.id == *x)) => {
                        return bad("a trigger names an unknown rule");
                    }
                    Trigger::Cities { pattern, against } if [Some(pattern), against.as_ref()].into_iter().flatten().any(|p| p.captures_len() < 2) => {
                        return bad("a pattern for a city needs a group with its name");
                    }
                    Trigger::Figure { above, .. } if !above.is_finite() || *above < 0.0 => return bad("the limit is not a number"),
                    _ => {}
                }
            }
        }
        Ok(t)
    }

    pub(crate) fn row(&self, id: &str) -> Option<&LegalRow> {
        self.rows.iter().find(|r| r.id == id)
    }

    /// The heading that a row belongs to.
    pub(crate) fn place(&self, id: &str) -> Option<&Regex> {
        self.places.get(&self.row(id)?.clause_type)
    }
}

/// What is known about the bid, besides the text.
#[derive(Debug, Clone, Copy)]
pub struct LegalContext<'a> {
    pub project: Option<&'a Project>,
    /// The procurement type. Without it, the type in the project is used.
    pub kind: Option<&'a str>,
    /// The text is the whole bid document, not a part of it.
    pub whole: bool,
    /// What the other checks found.
    pub findings: &'a [Finding],
}

impl LegalContext<'_> {
    fn choices(&self) -> Option<&Choices> {
        self.project.and_then(|p| p.terms.as_ref())
    }

    /// A limit of a row that cannot be checked is not met: nothing is assumed about the bid.
    fn fits(&self, data: &Data, r: &LegalRow) -> bool {
        let a = &r.applies_to;
        let c = self.choices();
        let government = || c.and_then(|c| data.terms.rule_set(&c.rule_set)).map(|s| s.government);
        let value = self.project.map(|p| p.value_cr);
        let kind = self.kind.or_else(|| self.project.and_then(|p| p.document.as_ref()).and_then(|d| d.kind.as_deref()));
        let modules = self.project.and_then(Project::clause_modules).unwrap_or_default();
        let in_force = match c {
            Some(c) => r.effective_from <= c.bid_date && r.effective_to.as_ref().is_none_or(|to| c.bid_date <= *to),
            // Without a bid date, the rows of the day of the table count.
            None => r.effective_from <= data.legal.version && r.effective_to.is_none(),
        };
        in_force
            && a.channel.is_none_or(|x| c.is_some_and(|c| c.channel == x))
            && a.government.is_none_or(|g| government() == Some(g))
            && (a.rule_sets.is_empty() || c.is_some_and(|c| a.rule_sets.contains(&c.rule_set)))
            && a.above_cr.is_none_or(|x| value.is_some_and(|v| v > x + EPS))
            && a.up_to_cr.is_none_or(|x| value.is_some_and(|v| v <= x + EPS))
            && ((a.types.is_empty() && a.modules.is_empty()) || kind.is_some_and(|k| a.types.iter().any(|t| t == k)) || a.modules.iter().any(|m| modules.contains(m)))
    }

    /// Whether the row binds this buyer. None: its level has nothing to say on this route.
    /// Without a known buyer, only the law binds.
    fn binds(&self, data: &Data, r: &LegalRow) -> Option<bool> {
        let level = data.terms.level(r.level)?;
        let Some(c) = self.choices() else { return (level.channel.is_none()).then_some(r.level == 0) };
        data.terms.rule_set(&c.rule_set)?.level_binds(&data.terms, c, r.level)
    }
}

/// The words a row was found on, and what to add to its message.
type Hit = (Option<Range<usize>>, String);

struct Lines<'a> {
    denial: &'a Regex,
    /// Lines of the buyer. The contents list and the forms for the bidder are left out. A
    /// sentence that goes on in the next line is one line here, as long as in the text.
    own: Vec<(Range<usize>, String)>,
}

impl<'a> Lines<'a> {
    fn new(data: &'a Data, text: &'a str) -> Lines<'a> {
        let lines: Vec<&str> = text.lines().collect();
        let places = layout(data, &lines);
        let mut own: Vec<(Range<usize>, String)> = Vec::new();
        let mut last = None;
        for (n, (line, _)) in lines.iter().zip(&places).enumerate().filter(|(_, (_, p))| !p.contents && p.filler != Filler::Bidder) {
            let at = place_in(text, line, 0..line.len());
            match own.last_mut().filter(|(_, before)| last.is_some_and(|l| l + 1 == n) && goes_on(before, line)) {
                Some((range, joined)) => {
                    range.end = at.end;
                    *joined = text[range.clone()].replace(['\n', '\r'], " ");
                }
                None => own.push((at, line.to_string())),
            }
            last = Some(n);
        }
        Lines { denial: &data.legal.denial, own }
    }

    fn any(&self, pattern: &Regex) -> bool {
        self.own.iter().any(|(_, l)| pattern.is_match(l))
    }

    /// Whether the clause stands somewhere. "Without notice" is not a clause on notice.
    fn has(&self, pattern: &Regex) -> bool {
        self.own.iter().any(|(_, l)| pattern.is_match(l) && pattern.is_match(&self.denial.replace_all(l, " ")))
    }

    /// The cities that a pattern names, with their places in the text.
    fn cities(&self, d: &LegalDefaults, pattern: &Regex) -> Vec<(Range<usize>, Vec<&str>)> {
        let all = self.own.iter().flat_map(|(range, line)| pattern.captures_iter(line).filter_map(|c| c.iter().skip(1).flatten().next()).map(|m| (range.start + m.start()..range.start + m.end(), d.cities_in(m.as_str()))));
        all.filter(|(_, cities)| !cities.is_empty()).collect()
    }

    fn find(&self, pattern: &Regex, unless: Option<&Regex>, except: Option<&Regex>) -> Option<Hit> {
        let near = |n: usize| {
            let lines: Vec<&str> = self.own[n.saturating_sub(LINES_BEFORE)..(n + LINES_AFTER + 1).min(self.own.len())].iter().map(|(_, l)| l.as_str()).collect();
            self.denial.replace_all(&lines.join("\n"), " ").into_owned()
        };
        let mut hits = Vec::new();
        for (n, (range, line)) in self.own.iter().enumerate().filter(|(_, (_, l))| pattern.is_match(l)) {
            let found = sentences(line).into_iter().filter(|s| !unless.is_some_and(|u| u.is_match(&line[s.clone()])));
            let mut found = found.filter_map(|s| pattern.find(&line[s.clone()]).map(|m| s.start + m.start()..s.start + m.end()));
            if let Some(at) = found.next().filter(|_| !except.is_some_and(|e| e.is_match(&near(n)))) {
                hits.push((range.start, line, at));
            }
        }
        let (start, line, at) = hits.first()?;
        let more = if hits.len() > 1 { format!(" It is there {} times.", hits.len()) } else { String::new() };
        let words = snippet(line, at.start);
        Some((Some(start + at.start..start + at.end), format!("\"{}\".{more}", words.trim_end_matches('.'))))
    }
}

/// Whether a sentence of a file with short lines goes on in the next line.
fn goes_on(line: &str, next: &str) -> bool {
    const LONGEST: usize = 2000;
    let (line, next) = (line.trim_end(), next.trim_start());
    let marker = next.find([')', '.']).is_some_and(|n| n <= 4 && !next[..n].contains(' '));
    let ended = line.is_empty() || line.ends_with(['.', ';', ':', '|', '!', '?']);
    // "within / 75 days", but not a heading with a figure under it.
    let number = next.starts_with(|c: char| c.is_ascii_digit()) && line.rsplit(' ').next().is_some_and(|w| w.chars().all(char::is_lowercase));
    line.len() < LONGEST && !ended && !marker && !next.contains('|') && (next.starts_with(char::is_lowercase) || number)
}

/// The sentences of a line. The full stop of "Rs. 5" or "No. 7" does not end one.
fn sentences(line: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut start = 0;
    for (at, c) in line.char_indices().filter(|(_, c)| matches!(c, '.' | ';')) {
        let rest = &line[at + 1..];
        let word = line[start..at].rsplit(|c: char| !c.is_alphanumeric()).next().unwrap_or("");
        let short = c == '.' && word.chars().count() <= 3 && word.starts_with(char::is_uppercase) && word.chars().skip(1).all(char::is_lowercase);
        if rest.starts_with(char::is_whitespace) && !short {
            out.push(start..at + 1);
            start = at + 1;
        }
    }
    out.push(start..line.len());
    out
}

fn hit(d: &LegalDefaults, t: &Trigger, lines: &Lines, on: &LegalContext) -> Option<Hit> {
    match t {
        Trigger::Cities { pattern, against } => {
            let named = lines.cities(d, pattern);
            let others = match against {
                Some(p) => lines.cities(d, p).into_iter().flat_map(|(_, cities)| cities).collect(),
                None => on.choices()?.main_place.as_deref().map(str::trim).filter(|m| !m.is_empty()).into_iter().collect::<Vec<_>>(),
            };
            if others.is_empty() || named.iter().flat_map(|(_, cities)| cities).any(|a| others.iter().any(|b| d.same_city(a, b))) {
                return None;
            }
            let (at, cities) = named.into_iter().next()?;
            Some((Some(at), format!("{} and {}.", cities.join(", "), others[0])))
        }
        Trigger::Text { pattern, unless, except } => lines.find(pattern, unless.as_ref(), except.as_ref()),
        Trigger::Missing { about } => (on.whole && !lines.any(about)).then(|| (None, String::new())),
        Trigger::Finding { rules } => {
            let found: Vec<&Finding> = on.findings.iter().filter(|f| rules.contains(&f.rule)).collect();
            let ids: BTreeSet<&str> = found.iter().map(|f| f.rule.as_str()).collect();
            let at = found.iter().find_map(|f| f.at.clone());
            (!ids.is_empty()).then(|| (at, format!("See {}.", ids.into_iter().collect::<Vec<_>>().join(", "))))
        }
        Trigger::Figure { figure, above } => {
            let v = figure.of(on.choices()?)?;
            (v > above + EPS).then(|| (None, format!("{}: {v}. Limit: {above}.", figure.label())))
        }
    }
}

/// The legal risks of a text, each row at most once. It fails only if the project cannot be used.
pub fn check_legal(data: &Data, text: &str, on: &LegalContext) -> Result<Vec<Finding>, String> {
    if let Some(p) = on.project.filter(|p| p.terms.is_some()) {
        terms::applicable(data, p)?;
    }
    if let Some(k) = on.kind {
        // An unknown type is an error, as in the other checks.
        check_clause_types_with(data, k, None, "")?;
    }
    let lines = Lines::new(data, text);
    let rows: Vec<(&LegalRow, bool)> = data.legal.rows.iter().filter(|r| on.fits(data, r)).filter_map(|r| Some((r, on.binds(data, r)?))).collect();
    let covered = |r: &LegalRow| rows.iter().any(|(b, binds)| *binds && b.point == r.point);
    let shown = rows.iter().filter(|(r, binds)| (*binds || !covered(r)) && !r.settled_by.as_ref().is_some_and(|s| lines.has(s)));
    let known = on.choices().is_some();
    Ok(shown.filter_map(|(r, binds)| Some(finding(data, r, *binds, known, r.triggers.iter().find_map(|t| hit(&data.legal_defaults, t, &lines, on))?))).collect())
}

fn finding(data: &Data, r: &LegalRow, binds: bool, known: bool, (at, detail): Hit) -> Finding {
    let t = &data.legal;
    let s = &r.source;
    let guidance = if known { &t.suggestion } else { &t.unknown_buyer };
    Finding {
        rule: r.id.clone(),
        severity: if binds { r.severity.clone() } else { strength::SUGGESTION.into() },
        message: format!("{}: {}", t.categories.get(&r.category).unwrap_or(&r.category), r.message),
        detail,
        // Nothing of the source is shown before the owner has verified the row.
        reference: r.verified.then(|| format!("{} ({}), {}, page {}", s.document, s.date, s.para, s.page)),
        blocks_publish: false,
        decision: false,
        verified: Some(r.verified),
        label: (!binds).then(|| if r.verified { guidance.clone() } else { format!("{guidance} {}", t.not_verified) }),
        level: Some(r.level),
        level_label: data.terms.level(r.level).filter(|_| r.verified).map(|l| l.label.clone()),
        source: r.verified.then(|| s.document.clone()),
        kind: Kind::Legal,
        why: Some(r.risk.clone()),
        advice: Some(r.safer_wording.clone()),
        row: None,
        at,
    }
}

/// The points for the legal cell: the legal comments of high severity.
pub fn legal_vetting(findings: &[Finding]) -> Vec<&Finding> {
    findings.iter().filter(|f| f.kind == Kind::Legal && f.severity == "high").collect()
}
