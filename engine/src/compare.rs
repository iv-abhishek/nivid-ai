//! Compares a finished RFP with a draft of Nivid: what both have, and what only one of them has.
//! It looks at the structure, not at the wording. The RFP can be private, so the report names its
//! parts only with words that are in the word list or in the template and item data.

use crate::word::{Document, Line};
use crate::{Data, Draft, Project, Templates, check_document};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

// ---------- the word list ----------

type Phrases = BTreeMap<String, Vec<String>>;

/// The words by which a part of an RFP is known. No name, place or figure of an RFP stands here.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WordList {
    #[serde(rename = "_about")]
    pub about: String,
    pub version: String,
    /// By section or form of the template.
    sections: Phrases,
    /// Titles that only stand above other sections.
    groups: Vec<String>,
    /// By item of the library.
    items: Phrases,
    /// By item and parameter.
    parameters: BTreeMap<String, Phrases>,
    /// A line of a specification that Nivid keeps in another place, with that place.
    elsewhere: BTreeMap<String, Vec<String>>,
    conditions: Vec<Condition>,
    /// Why a section is only in the RFP, or has no text yet.
    reasons: BTreeMap<String, String>,
    /// Other words that the report can show.
    words: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Condition {
    label: String,
    /// Any of these patterns shows that the text has it.
    any: Vec<String>,
}

// ---------- the result ----------

/// What both have, and what only one of them has.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Sides {
    pub both: Vec<String>,
    /// The study of the RFP found these in it, but no title shows them.
    pub without_title: Vec<String>,
    pub only_final: Vec<Named>,
    pub only_nivid: Vec<String>,
    /// Nivid cannot tell whether these are the same.
    pub by_hand: Vec<Named>,
}

/// A part of the RFP, with the reason why it has no match, if one is known.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Named {
    pub name: String,
    pub reason: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Comparison {
    pub label: String,
    pub sections: Sides,
    pub forms: Sides,
    pub items: Sides,
    /// By item that both have.
    pub parameters: BTreeMap<String, Sides>,
    /// Sections that have a table.
    pub tables: Sides,
    pub conditions: Sides,
    /// Titles in the RFP that only group other sections.
    pub groups: usize,
    pub questions: usize,
    /// Words of the body, and of the forms.
    pub words_final: [usize; 2],
    pub words_nivid: [usize; 2],
    /// Points that Nivid raises on the RFP itself, by check.
    pub findings: BTreeMap<String, usize>,
}

// ---------- words ----------

/// Small letters and single spaces, without signs and without the "s" of a plural.
fn plain(text: &str) -> String {
    let words = text.to_lowercase();
    let words = words.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty());
    words.map(|w| if w.len() > 3 && !w.ends_with("ss") { w.strip_suffix('s').unwrap_or(w) } else { w }).collect::<Vec<_>>().join(" ")
}

/// The place of a phrase in a text, both plain, as whole words.
fn place(text: &str, phrase: &str) -> Option<(usize, usize)> {
    let at = format!(" {text} ").find(&format!(" {phrase} "))?;
    (!phrase.is_empty()).then_some((at, at + phrase.len()))
}

/// Every id with a phrase in the text. A phrase inside a longer one does not count.
fn known<'a>(phrases: &'a [(String, String)], text: &str) -> Vec<&'a str> {
    let text = plain(text);
    let found: Vec<(&str, (usize, usize))> = phrases.iter().filter_map(|(id, p)| Some((id.as_str(), place(&text, p)?))).collect();
    let inside = |a: (usize, usize), b: (usize, usize)| b.0 <= a.0 && a.1 <= b.1 && b.1 - b.0 > a.1 - a.0;
    let mut out: Vec<&str> = Vec::new();
    for (id, at) in &found {
        if !out.contains(id) && !found.iter().any(|(_, other)| inside(*at, *other)) {
            out.push(id);
        }
    }
    out
}

/// The item that a title names first. "A for B" is on A.
fn first<'a>(phrases: &'a [(String, String)], text: &str) -> Option<&'a str> {
    let text = plain(text);
    let found = phrases.iter().filter_map(|(id, p)| Some((place(&text, p)?, id)));
    found.min_by_key(|((from, to), _)| (*from, std::cmp::Reverse(*to))).map(|(_, id)| id.as_str())
}

/// The most exact match only.
fn best<'a>(phrases: &'a [(String, String)], text: &str) -> Option<&'a str> {
    let text = plain(text);
    phrases.iter().filter(|(_, p)| place(&text, p).is_some()).max_by_key(|(_, p)| p.len()).map(|(id, _)| id.as_str())
}

fn list(from: &Phrases) -> Vec<(String, String)> {
    from.iter().flat_map(|(id, all)| all.iter().map(move |p| (id.clone(), plain(p)))).collect()
}

/// Words that say little about what a line is on.
const COMMON: [&str; 16] = ["with", "from", "that", "this", "other", "should", "shall", "must", "each", "type", "general", "number", "format", "term", "bidder", "for the"];

fn share_a_word(a: &str, b: &str) -> bool {
    let words = |t: &str| -> BTreeSet<String> { plain(t).split(' ').filter(|w| w.len() > 3 && !COMMON.contains(w)).map(str::to_string).collect() };
    !words(a).is_disjoint(&words(b))
}

/// Shows a text of the RFP with the known words only.
struct Mask {
    known: BTreeSet<String>,
    open: bool,
}

impl Mask {
    fn new(list: &WordList, data: &Templates, open: bool) -> Mask {
        let mut texts: Vec<&str> = list.words.iter().map(String::as_str).collect();
        for all in [&list.sections, &list.items, &list.elsewhere].into_iter().chain(list.parameters.values()) {
            texts.extend(all.values().flatten().map(String::as_str));
        }
        texts.extend(list.groups.iter().map(String::as_str));
        texts.extend(data.titles());
        for i in &data.library.items {
            texts.push(&i.name);
            texts.extend(i.parameters.iter().map(|p| p.label.as_str()));
        }
        let known = texts.iter().flat_map(|t| plain(t).split(' ').map(str::to_string).collect::<Vec<_>>()).collect();
        Mask { known, open }
    }

    /// At most twelve words. A figure is never shown.
    fn show(&self, text: &str) -> String {
        if self.open {
            return text.split_whitespace().collect::<Vec<_>>().join(" ");
        }
        let mut out: Vec<&str> = Vec::new();
        let words = text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty());
        for w in words {
            let shown = !w.contains(|c: char| c.is_numeric()) && self.known.contains(&plain(w));
            let w = if shown { w } else { "…" };
            if w != "…" || out.last() != Some(&"…") {
                out.push(w);
            }
        }
        if out.len() > 12 {
            out.truncate(12);
            out.push("…");
        }
        out.join(" ")
    }
}

// ---------- the finished RFP ----------

struct Table<'a> {
    /// The title above it.
    title: &'a str,
    rows: Vec<&'a [String]>,
}

fn tables(lines: &[Line]) -> Vec<Table<'_>> {
    let (mut out, mut title, mut inside): (Vec<Table>, _, _) = (Vec::new(), "", false);
    for l in lines {
        match l {
            Line::Row(cells) => {
                if !inside {
                    out.push(Table { title, rows: Vec::new() });
                }
                out.iter_mut().last().into_iter().for_each(|t| t.rows.push(cells));
            }
            Line::Title { text, .. } => title = text,
            Line::Text(_) => {}
        }
        inside = matches!(l, Line::Row(_));
    }
    out
}

/// The cells that say what a line of a specification is on: all but the number and the value.
/// A line of a list has one cell of text, and that is its name.
fn name_of(row: &[String]) -> Vec<&str> {
    let is_number = |c: &str| c.trim_matches(|x: char| x.is_ascii_digit() || " .()".contains(x)).is_empty();
    let cells: Vec<&str> = row.iter().map(|c| c.trim()).collect();
    let text: Vec<&str> = match cells.split_first() {
        Some((first, rest)) if !rest.is_empty() && is_number(first) => rest.to_vec(),
        _ => cells,
    };
    match text.split_last() {
        Some((_, names)) if !names.is_empty() => names.iter().copied().filter(|c| !c.is_empty()).collect(),
        _ => text.into_iter().filter(|c| !c.is_empty()).collect(),
    }
}

fn count(text: &str) -> usize {
    text.split_whitespace().filter(|w| w.contains(char::is_alphanumeric)).count()
}

// ---------- the comparison ----------

pub struct Request<'a> {
    pub label: &'a str,
    /// The sections that the study of the reference RFPs found in this one, by id.
    pub studied: Vec<String>,
    /// Shows the words of the RFP as they are. Only for use on this computer.
    pub open: bool,
}

pub fn compare(data: &Data, t: &Templates, list_: &WordList, file: &[u8], draft: &Draft, ask: &Request) -> Result<Comparison, String> {
    let project = &draft.project;
    let document = Document::read(file)?;
    let lines = document.lines();
    let mask = Mask::new(list_, t, ask.open);
    let phrases = list(&list_.sections);
    let titles: BTreeMap<&str, &str> = t.section_titles().collect();
    for id in list_.sections.keys().chain(list_.reasons.keys()) {
        if !titles.contains_key(id.as_str()) {
            return Err(format!("The word list names the section {id}, which is not in the template."));
        }
    }
    let title = |id: &str| titles.get(id).copied().unwrap_or(id).to_string();
    let is_form = |id: &str| id.starts_with("form_");
    let reason = |id: &str, other: &str| list_.reasons.get(id).cloned().unwrap_or_else(|| other.to_string());
    let mut out = Comparison { label: ask.label.to_string(), questions: draft.missing.len(), ..Comparison::default() };

    // Sections and forms.
    let written = |id: &str| draft.sections().any(|s| s.id == id) && !draft.not_written.iter().any(|n| n == id);
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut in_forms = false;
    let mut place_of: BTreeSet<String> = BTreeSet::new();
    let mut now: Vec<&str> = Vec::new();
    for l in &lines {
        match l {
            Line::Title { text, sure } => {
                let ids = known(&phrases, text);
                if plain(text).is_empty() {
                    continue;
                }
                let group = list_.groups.iter().any(|g| place(&plain(text), &plain(g)).is_some());
                in_forms |= ids.iter().any(|id| is_form(id));
                if !ids.is_empty() {
                    now = ids.clone();
                    seen.extend(ids);
                } else if group {
                    out.groups += 1;
                } else if seen.is_empty() {
                    // What stands before the first section is the cover.
                    now = vec!["cover"];
                } else if known(&list(&list_.items), text).is_empty() {
                    let near = titles.iter().find(|(id, n)| is_form(id) == in_forms && share_a_word(n, text)).map(|(_, n)| n);
                    let to = if in_forms { &mut out.forms } else { &mut out.sections };
                    let name = mask.show(text);
                    match near {
                        Some(n) => to.by_hand.push(Named { name, reason: format!("It may be the same as \"{n}\".") }),
                        _ if *sure => to.only_final.push(Named { name, reason: "Nivid has no section like this.".into() }),
                        _ => to.by_hand.push(Named { name, reason: "It may be a title, or only bold text.".into() }),
                    }
                }
            }
            Line::Row(_) => place_of.extend(now.iter().map(|s| s.to_string())),
            Line::Text(_) => {}
        }
        let words = match l {
            Line::Title { text, .. } | Line::Text(text) => count(text),
            Line::Row(cells) => cells.iter().map(|c| count(c)).sum(),
        };
        out.words_final[usize::from(in_forms)] += words;
    }
    if !seen.is_empty() {
        seen.insert("cover");
    }
    let studied: Vec<&str> = ask.studied.iter().map(String::as_str).filter(|id| !seen.contains(id) && titles.contains_key(id)).collect();
    for id in &studied {
        let to = if is_form(id) { &mut out.forms } else { &mut out.sections };
        match written(id) {
            true => to.without_title.push(title(id)),
            false => to.only_final.push(Named { name: title(id), reason: reason(id, "Found by the study. Nivid has no text for it in this draft.") }),
        }
    }
    for id in &seen {
        let to = if is_form(id) { &mut out.forms } else { &mut out.sections };
        if written(id) {
            to.both.push(title(id));
        } else if draft.sections().any(|s| s.id == *id) {
            to.only_final.push(Named { name: title(id), reason: reason(id, "Nivid has the title, but no text yet.") });
        } else {
            to.only_final.push(Named { name: title(id), reason: reason(id, "Nivid knows this section, but this draft does not need it.") });
        }
    }
    for s in draft.sections().filter(|s| !seen.contains(s.id.as_str()) && !studied.contains(&s.id.as_str()) && written(&s.id)) {
        let to = if is_form(&s.id) { &mut out.forms } else { &mut out.sections };
        to.only_nivid.push(title(&s.id));
    }
    out.words_nivid = [draft.words, draft.form_words];

    // Tables, by the section that they stand in.
    let ours: BTreeSet<String> = draft.sections().filter(|s| s.body.iter().any(|b| b.lines().any(|l| l.starts_with('|')))).map(|s| s.id.clone()).collect();
    out.tables.both = place_of.intersection(&ours).map(|id| title(id)).collect();
    out.tables.only_nivid = ours.difference(&place_of).map(|id| title(id)).collect();
    out.tables.only_final = place_of.difference(&ours).map(|id| Named { name: title(id), reason: if written(id) { "Nivid has text here." } else { "Nivid has no text for it in this draft." }.into() }).collect();

    items(&mut out, t, list_, &lines, project, &mask)?;

    // Kinds of condition.
    let (theirs, ours) = (document.text(), draft.text());
    for c in &list_.conditions {
        let has = |text: &str| -> Result<bool, String> {
            for p in &c.any {
                if Regex::new(&format!("(?i){p}")).map_err(|e| format!("The word list, {}: {e}", c.label))?.is_match(text) {
                    return Ok(true);
                }
            }
            Ok(false)
        };
        match (has(theirs)?, has(&ours)?) {
            (true, true) => out.conditions.both.push(c.label.clone()),
            (true, false) => out.conditions.only_final.push(Named { name: c.label.clone(), reason: String::new() }),
            (false, true) => out.conditions.only_nivid.push(c.label.clone()),
            _ => {}
        }
    }

    for f in check_document(data, Some(project), theirs)? {
        *out.findings.entry(f.rule).or_default() += 1;
    }
    Ok(out)
}

fn items(out: &mut Comparison, t: &Templates, list_: &WordList, lines: &[Line], project: &Project, mask: &Mask) -> Result<(), String> {
    let mut phrases = list(&list_.items);
    for id in list_.items.keys() {
        if !t.library.items.iter().any(|i| i.id == *id) {
            return Err(format!("The word list names the item {id}, which is not in the library."));
        }
    }
    for (id, lines) in &list_.parameters {
        let item = t.library.items.iter().find(|i| i.id == *id).ok_or_else(|| format!("The word list names the item {id}, which is not in the library."))?;
        if let Some(p) = lines.keys().find(|p| !item.parameters.iter().any(|x| x.id == **p)) {
            return Err(format!("The word list names the line {p} of {id}, which is not in the library."));
        }
    }
    phrases.extend(t.library.items.iter().map(|i| (i.id.clone(), plain(&i.name))));
    let elsewhere = list(&list_.elsewhere);
    let name = |id: &str| t.library.items.iter().find(|i| i.id == id).map_or(id, |i| i.name.as_str()).to_string();
    let ours: Vec<&str> = project.specifications.values().filter_map(|s| s.item.as_deref()).collect();

    // The specifications of the RFP: an item can have more than one.
    let mut theirs: BTreeMap<&str, Vec<Vec<String>>> = BTreeMap::new();
    let all = tables(lines);
    let is_schedule = |t: &&Table| place(&plain(t.title), "specification").is_some();
    for table in all.iter().filter(is_schedule) {
        let of_table = first(&phrases, table.title);
        let mut item = None;
        // The first row holds the names of the columns.
        for row in table.rows.iter().skip(1) {
            let cells = name_of(row);
            // One table can hold several items, each with its name in a cell.
            let starts = row.first().is_some_and(|c| c.contains(|x: char| x.is_ascii_digit()));
            let own = phrases.iter().filter(|_| starts).find(|(_, p)| cells.iter().any(|c| plain(c) == *p)).map(|(id, _)| id.as_str());
            let next = own.or(if starts || item.is_none() { of_table.or(item) } else { item });
            let Some(id) = next else { continue };
            let rows = theirs.entry(id).or_default();
            if rows.is_empty() || (item != next && own == next && of_table != next) || (of_table == next && item.is_none()) {
                rows.push(Vec::new());
            }
            item = next;
            let last = rows.len() - 1;
            if let Some(name) = cells.last() {
                rows[last].push(if cells.len() > 1 && best(&list(list_.parameters.get(id).unwrap_or(&Phrases::new())), name).is_some() { name.to_string() } else { cells.join(" ") });
            }
        }
        if item.is_none() {
            out.items.only_final.push(Named { name: mask.show(table.title), reason: "The library has no item like this.".into() });
        }
    }
    // An item can stand in the supply list only.
    let supply = list(&list_.sections).into_iter().filter(|(id, _)| id == "supply_list").collect::<Vec<_>>();
    for row in all.iter().filter(|t| !known(&supply, t.title).is_empty()).flat_map(|t| t.rows.iter().skip(1)) {
        if let Some(id) = first(&phrases, &name_of(row).join(" ")) {
            theirs.entry(id).or_default();
        }
    }
    for (id, tables) in &theirs {
        let ours = ours.iter().filter(|i| *i == id).count();
        let count = tables.len().max(1);
        out.items.both.extend((0..count.min(ours)).map(|_| name(id)));
        let reason = if ours == 0 { "The library has it, but the project does not." } else { "The project has this item fewer times." };
        out.items.only_final.extend((ours..count).map(|_| Named { name: name(id), reason: reason.into() }));
        out.items.only_nivid.extend((count..ours).map(|_| name(id)));
    }
    out.items.only_nivid.extend(ours.iter().filter(|id| !theirs.contains_key(*id)).map(|id| name(id)));

    for (id, n, rows) in theirs.iter().filter(|(id, _)| ours.contains(*id)).flat_map(|(id, all)| all.iter().enumerate().map(move |(n, rows)| (id, n, rows))) {
        let Some(item) = t.library.items.iter().find(|i| i.id == **id) else { continue };
        let left_out: Vec<&String> = project.specifications.values().filter(|s| s.item.as_deref() == Some(*id)).flat_map(|s| &s.leave_out).collect();
        let params: Vec<_> = item.parameters.iter().filter(|p| !left_out.contains(&&p.id)).collect();
        let mut words: Vec<(String, String)> = params.iter().map(|p| (p.id.clone(), plain(&p.label))).collect();
        let more = list_.parameters.get(*id).map(list).unwrap_or_default();
        words.extend(more.into_iter().filter(|(p, _)| params.iter().any(|x| x.id == *p)));
        let mut sides = Sides::default();
        let mut matched: BTreeSet<&str> = BTreeSet::new();
        let own = phrases.iter().filter(|(i, _)| i == id).map(|(_, p)| p.as_str()).collect::<Vec<_>>();
        for row in rows {
            let found = known(&words, row);
            if !found.is_empty() {
                matched.extend(found);
            } else if let Some(where_) = best(&elsewhere, row) {
                sides.by_hand.push(Named { name: mask.show(row), reason: where_.to_string() });
            } else if own.contains(&plain(row).as_str()) {
                // Only the name of the item.
            } else if let Some(p) = params.iter().find(|p| share_a_word(&p.label, row)) {
                sides.by_hand.push(Named { name: mask.show(row), reason: format!("It may be the same as \"{}\".", p.label) });
            } else {
                sides.only_final.push(Named { name: mask.show(row), reason: "The library does not ask for it.".into() });
            }
        }
        for p in params {
            match matched.contains(p.id.as_str()) {
                true => sides.both.push(p.label.clone()),
                false => sides.only_nivid.push(p.label.clone()),
            }
        }
        out.parameters.insert(if n == 0 { item.name.clone() } else { format!("{} ({})", item.name, n + 1) }, sides);
    }
    Ok(())
}

// ---------- the report ----------

impl Comparison {
    pub fn markdown(&self) -> String {
        let mut out = format!("# {}: the finished RFP and the draft of Nivid\n\nStructure only, not wording. \"…\" stands for words of the RFP that are not shown.\n\n", self.label);
        out += "| | Both | Only the RFP | Only Nivid | To be checked by hand |\n| --- | --- | --- | --- | --- |\n";
        let mut row = |name: &str, s: [usize; 4]| out += &format!("| {name} | {} | {} | {} | {} |\n", s[0], s[1], s[2], s[3]);
        let size = |s: &Sides| [s.both.len() + s.without_title.len(), s.only_final.len(), s.only_nivid.len(), s.by_hand.len()];
        row("Sections", size(&self.sections));
        row("Forms", size(&self.forms));
        row("Items", size(&self.items));
        let all = self.parameters.values().map(size).fold([0; 4], |a, b| std::array::from_fn(|i| a[i] + b[i]));
        row("Parameters of the items that both have", all);
        row("Sections with a table", size(&self.tables));
        row("Kinds of condition", size(&self.conditions));
        out += &format!("\n- Words, body and forms: {} and {} in the RFP, {} and {} in the draft.\n", self.words_final[0], self.words_final[1], self.words_nivid[0], self.words_nivid[1]);
        out += &format!("- Open questions in the draft: {}.\n- Titles in the RFP that only group others: {}.\n", self.questions, self.groups);
        let found: Vec<String> = self.findings.iter().map(|(id, n)| format!("{id}: {n}")).collect();
        out += &format!("- Points that Nivid raises on the RFP itself: {}.\n", if found.is_empty() { "none".into() } else { found.join(", ") });
        for (name, s) in [("Sections", &self.sections), ("Forms", &self.forms), ("Items", &self.items), ("Sections with a table", &self.tables), ("Kinds of condition", &self.conditions)] {
            out += &s.markdown(name);
        }
        for (item, s) in &self.parameters {
            out += &s.markdown(&format!("Parameters: {item}"));
        }
        out
    }
}

impl Sides {
    fn markdown(&self, name: &str) -> String {
        let mut out = format!("\n## {name}\n\n");
        for (what, all) in [("Both", &self.both), ("Both, but without a title in the RFP", &self.without_title), ("Only Nivid", &self.only_nivid)] {
            if !all.is_empty() {
                out += &format!("- **{what}:** {}\n", all.join("; "));
            }
        }
        for (what, all) in [("Only the RFP", &self.only_final), ("To be checked by hand", &self.by_hand)] {
            if !all.is_empty() {
                out += &format!("- **{what}:**\n");
                out.extend(all.iter().map(|n| format!("  - {}{}{}\n", n.name, if n.reason.is_empty() { "" } else { ": " }, n.reason)));
            }
        }
        out
    }
}
