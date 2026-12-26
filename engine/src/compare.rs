//! Compares a finished RFP with a draft of Nivid: what both have, and what only one of them has.
//! It looks at the structure, not at the wording. The RFP can be private, so the report says only
//! where a part stands in it, and never what it says.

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
    /// Titles that only stand above other sections. Each is a pattern for the whole title.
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
    /// Words that tell little about a line.
    common: Vec<String>,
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
    /// Titles in the RFP that are no section: on the cover, above other sections, or on an item.
    pub aside: Vec<Named>,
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
    let one = |w: &str| match w {
        _ if w.len() <= 3 || w.ends_with("ss") => w.to_string(),
        _ if w.len() > 4 && w.ends_with("ies") => format!("{}y", &w[..w.len() - 3]),
        _ if w.ends_with("sses") => w[..w.len() - 2].to_string(),
        _ => w.strip_suffix('s').unwrap_or(w).to_string(),
    };
    words.map(one).collect::<Vec<_>>().join(" ")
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

fn share_a_word(list: &WordList, a: &str, b: &str) -> bool {
    let words = |t: &str| -> BTreeSet<String> { plain(t).split(' ').filter(|w| w.len() > 3 && !list.common.iter().any(|c| plain(c) == *w)).map(str::to_string).collect() };
    !words(a).is_disjoint(&words(b))
}

/// A part of the RFP: where it stands, and with `open` also what it says.
fn show(open: bool, at: String, text: &str) -> String {
    if open { format!("{at}: {}", text.split_whitespace().collect::<Vec<_>>().join(" ")) } else { at }
}

// ---------- the finished RFP ----------

struct Table<'a> {
    number: usize,
    /// The title above it. A title inside a specification or a supply list is added to that one.
    title: String,
    rows: Vec<&'a [String]>,
}

fn tables<'a>(lines: &'a [Line], sections: &[(String, String)], items: &[(String, String)]) -> Vec<Table<'a>> {
    let is_list = |t: &str| place(&plain(t), "specification").is_some() || known(sections, t).contains(&"supply_list");
    let (mut out, mut title, mut inside): (Vec<Table>, String, _) = (Vec::new(), String::new(), false);
    let mut above = "";
    for l in lines {
        match l {
            Line::Row(cells) => {
                if !inside {
                    out.push(Table { number: out.len() + 1, title: title.clone(), rows: Vec::new() });
                }
                out.iter_mut().last().into_iter().for_each(|t| t.rows.push(cells));
            }
            Line::Title { text, sure } => {
                let within = is_list(above) && !is_list(text) && known(sections, text).is_empty() && (!sure || first(items, text).is_some());
                if within {
                    title = format!("{above} {text}");
                } else {
                    above = text;
                    title = text.clone();
                }
            }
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
        // A line without a name is known by its value.
        Some((_, names)) if names.iter().any(|c| !c.is_empty()) => names.iter().copied().filter(|c| !c.is_empty()).collect(),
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
    let whole = |pattern: &String| pattern_of(&format!("^(?:{pattern})$"));
    let groups = list_.groups.iter().map(whole).collect::<Result<Vec<_>, _>>()?;
    let mut item_words = list(&list_.items);
    item_words.extend(t.library.items.iter().map(|i| (i.id.clone(), plain(&i.name))));
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut in_forms = false;
    let mut place_of: BTreeSet<String> = BTreeSet::new();
    let mut now: Vec<&str> = vec!["cover"];
    // The text of the RFP without its forms, and without titles that have nothing under them.
    let mut body = String::new();
    let mut number = 0;
    for (i, l) in lines.iter().enumerate() {
        match l {
            Line::Title { text, sure } if !plain(text).is_empty() => {
                number += 1;
                let name = show(ask.open, format!("Title {number}"), text);
                let mut aside = |reason: String| out.aside.push(Named { name: name.clone(), reason });
                let ids = known(&phrases, text);
                let is_annexure = plain(text).starts_with("annexure ");
                if *sure && is_annexure {
                    in_forms = true;
                } else if *sure && !ids.is_empty() {
                    in_forms = ids.iter().all(|id| is_form(id));
                }
                if !in_forms && matches!(lines.get(i + 1), Some(Line::Text(_) | Line::Row(_))) {
                    body += &format!("{text}\n");
                }
                if !ids.is_empty() {
                    now = ids.clone();
                    seen.extend(ids);
                } else if groups.iter().any(|g| g.is_match(&plain(text))) {
                    aside("It only stands above other sections.".into());
                } else if seen.is_empty() && !*sure {
                    aside("It stands on the cover.".into());
                } else {
                    now = Vec::new();
                    let near = titles.iter().find(|(id, n)| is_form(id) == in_forms && share_a_word(list_, n, text)).map(|(_, n)| n);
                    let to = if in_forms { &mut out.forms } else { &mut out.sections };
                    match (near, first(&item_words, text)) {
                        (Some(n), _) => to.by_hand.push(Named { name, reason: format!("It may be the same as \"{n}\".") }),
                        (_, Some(_)) => to.by_hand.push(Named { name, reason: "It names an item of the library.".into() }),
                        _ if *sure => to.only_final.push(Named { name, reason: "Nivid has no section like this.".into() }),
                        _ => to.by_hand.push(Named { name, reason: "It may be a title, or only bold text.".into() }),
                    }
                }
            }
            Line::Title { .. } => {}
            Line::Row(cells) => {
                place_of.extend(now.iter().map(|s| s.to_string()));
                if !in_forms {
                    body += &(cells.join(" | ") + "\n");
                }
            }
            Line::Text(text) => {
                if !in_forms {
                    body += &format!("{text}\n");
                }
            }
        }
        let words = match l {
            Line::Title { text, .. } | Line::Text(text) => count(text),
            Line::Row(cells) => cells.iter().map(|c| count(c)).sum(),
        };
        out.words_final[usize::from(in_forms)] += words;
    }
    seen.insert("cover");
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

    items(&mut out, t, list_, &lines, project, &item_words, ask.open)?;

    // Kinds of condition. A title counts only if there is text under it.
    let ours = draft.sections().filter(|s| !is_form(&s.id) && s.id != "contents" && written(&s.id)).flat_map(|s| std::iter::once(&s.title).chain(&s.body)).cloned().collect::<Vec<_>>().join("\n");
    for c in &list_.conditions {
        let any = c.any.iter().map(|p| pattern_of(p)).collect::<Result<Vec<_>, _>>()?;
        let has = |text: &str| any.iter().any(|p| p.is_match(text));
        match (has(&body), has(&ours)) {
            (true, true) => out.conditions.both.push(c.label.clone()),
            (true, false) => out.conditions.only_final.push(Named { name: c.label.clone(), reason: String::new() }),
            (false, true) => out.conditions.only_nivid.push(c.label.clone()),
            _ => {}
        }
    }

    for f in check_document(data, Some(project), document.text())? {
        *out.findings.entry(f.rule).or_default() += 1;
    }
    Ok(out)
}

fn pattern_of(pattern: &str) -> Result<Regex, String> {
    Regex::new(&format!("(?i){pattern}")).map_err(|e| format!("The word list, {pattern}: {e}"))
}

/// A line of a specification in the RFP.
struct Asked {
    at: String,
    cells: Vec<String>,
}

fn items(out: &mut Comparison, t: &Templates, list_: &WordList, lines: &[Line], project: &Project, phrases: &[(String, String)], open: bool) -> Result<(), String> {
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
    let elsewhere = list(&list_.elsewhere);
    let name = |id: &str| t.library.items.iter().find(|i| i.id == id).map_or(id, |i| i.name.as_str()).to_string();
    let ours: Vec<&str> = project.specifications.values().filter_map(|s| s.item.as_deref()).collect();

    // The specifications of the RFP: an item can have more than one.
    let mut theirs: BTreeMap<&str, Vec<Vec<Asked>>> = BTreeMap::new();
    let sections = list(&list_.sections);
    let all = tables(lines, &sections, phrases);
    let numbered = |row: &[String]| row.first().is_some_and(|c| c.contains(|x: char| x.is_ascii_digit()));
    let is_schedule = |t: &&Table| place(&plain(&t.title), "specification").is_some();
    let no_item = |at: String, text: &str| Named { name: show(open, at, text), reason: "It names no item of the library.".into() };
    for table in all.iter().filter(is_schedule) {
        let of_table = first(phrases, &table.title);
        let mut item = of_table;
        let mut lines: BTreeMap<&str, Vec<Asked>> = of_table.into_iter().map(|id| (id, Vec::new())).collect();
        // The first row holds the names of the columns, unless it has a number.
        for (n, row) in table.rows.iter().enumerate().filter(|(n, row)| *n > 0 || numbered(row)) {
            let mut cells = name_of(row);
            if !numbered(row) && row.len() > 1 && row[..row.len() - 1].iter().all(|c| c.trim().is_empty()) {
                // The value of the line before goes on.
                cells.clear();
            }
            let at = format!("Table {}, line {}", table.number, n + 1);
            if numbered(row) {
                // One table can hold several items, each with its name in a cell.
                let own = phrases.iter().find(|(_, p)| cells.iter().any(|c| plain(c) == *p)).map(|(id, _)| id.as_str());
                let next = own.or(of_table);
                // A line on certificates, for example, belongs to the item before it.
                if next.is_some() || best(&elsewhere, &cells.join(" ")).is_none() {
                    item = next;
                }
            }
            match item {
                Some(id) if !cells.is_empty() => lines.entry(id).or_default().push(Asked { at, cells: cells.iter().map(|c| c.to_string()).collect() }),
                None => out.items.by_hand.push(no_item(at, &cells.join(" "))),
                _ => {}
            }
        }
        for (id, lines) in lines {
            theirs.entry(id).or_default().push(lines);
        }
    }
    // An item can stand in the supply list only.
    let supply = sections.iter().filter(|(id, _)| id == "supply_list").cloned().collect::<Vec<_>>();
    for table in all.iter().filter(|t| !known(&supply, &t.title).is_empty()) {
        for (n, row) in table.rows.iter().enumerate().filter(|(n, row)| *n > 0 || numbered(row)) {
            let text = name_of(row).join(" ");
            match first(phrases, &text) {
                Some(id) => drop(theirs.entry(id).or_default()),
                None => out.items.by_hand.push(no_item(format!("Table {}, line {}", table.number, n + 1), &text)),
            }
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
        for Asked { at, cells } in rows {
            let text = cells.join(" ");
            let last = cells.last().map_or("", String::as_str);
            let found = known(&words, last);
            let mut by_hand = |reason: String| sides.by_hand.push(Named { name: show(open, at.clone(), &text), reason });
            let like = |p: &&&crate::Parameter| known(&words, &text).contains(&p.id.as_str()) || share_a_word(list_, &p.label, &text);
            if cells.iter().any(|c| own.contains(&plain(c).as_str())) && cells.len() == 1 {
                by_hand("It has the name of the item. Its value may hold several lines.".into());
            } else if !found.is_empty() {
                matched.extend(found);
            } else if let Some(where_) = best(&elsewhere, &text) {
                by_hand(where_.to_string());
            } else if let Some(p) = params.iter().find(like) {
                by_hand(format!("It may be the same as \"{}\".", p.label));
            } else {
                sides.only_final.push(Named { name: show(open, at.clone(), &text), reason: "The library does not ask for it.".into() });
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
        let mut out = format!("# {}: the finished RFP and the draft of Nivid\n\nStructure only, not wording. Titles, tables and lines of the RFP are counted from its start.\n\n", self.label);
        out += "| | Both | Found by the study only | Only the RFP | Only Nivid | To be checked by hand |\n| --- | --- | --- | --- | --- | --- |\n";
        let mut row = |name: &str, s: [usize; 5]| out += &format!("| {name} | {} | {} | {} | {} | {} |\n", s[0], s[1], s[2], s[3], s[4]);
        let size = |s: &Sides| [s.both.len(), s.without_title.len(), s.only_final.len(), s.only_nivid.len(), s.by_hand.len()];
        row("Sections", size(&self.sections));
        row("Forms", size(&self.forms));
        row("Items", size(&self.items));
        let all = self.parameters.values().map(size).fold([0; 5], |a, b| std::array::from_fn(|i| a[i] + b[i]));
        row("Parameters of the items that both have", all);
        row("Sections with a table", size(&self.tables));
        row("Kinds of condition", size(&self.conditions));
        out += &format!("\n- Words, body and forms: {} and {} in the RFP, {} and {} in the draft.\n", self.words_final[0], self.words_final[1], self.words_nivid[0], self.words_nivid[1]);
        out += &format!("- Open questions in the draft: {}.\n- Titles in the RFP that are no section: {}.\n", self.questions, self.aside.len());
        let found: Vec<String> = self.findings.iter().map(|(id, n)| format!("{id}: {n}")).collect();
        out += &format!("- Points that Nivid raises on the RFP itself: {}.\n", if found.is_empty() { "none".into() } else { found.join(", ") });
        for (name, s) in [("Sections", &self.sections), ("Forms", &self.forms), ("Items", &self.items), ("Sections with a table", &self.tables), ("Kinds of condition", &self.conditions)] {
            out += &s.markdown(name);
        }
        out += "\n## Titles in the RFP that are no section\n\n";
        out.extend(self.aside.iter().map(|n| format!("- {}: {}\n", n.name, n.reason)));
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A phrase that is there twice hides that another one was lost. A pattern in the plural never matches.
    #[test]
    fn the_word_list_has_no_double_and_no_dead_entry() {
        let list: WordList = serde_json::from_str(include_str!("../benchmark/words.json")).unwrap();
        let all = [&list.sections, &list.items, &list.elsewhere].into_iter().chain(list.parameters.values());
        for (id, phrases) in all.flatten() {
            let once: BTreeSet<String> = phrases.iter().map(|p| plain(p)).collect();
            assert!(once.len() == phrases.len() && !once.contains(""), "{id}: {phrases:?}");
        }
        for pattern in &list.groups {
            for word in pattern.split(|c: char| !c.is_alphabetic()).filter(|w| w.len() > 3) {
                assert_eq!(plain(word), word, "{pattern}");
            }
        }
    }

    #[test]
    fn plural_words_are_the_same_as_the_single_word() {
        assert_eq!(plain("Batteries, Classes & Types"), "battery class type");
        assert_eq!(plain("Process LMS ties"), "process lms tie");
    }
}
