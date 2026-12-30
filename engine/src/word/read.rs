//! Reads the text of a Word file, and remembers where each piece of it stands in the file.

use super::write::{MARK, PAGES};
use super::xml::{Node, UNUSUAL, Package, links, prefix, unescape};
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;

/// The text of one `w:t` element.
#[derive(Debug)]
pub(super) struct Piece {
    /// Bytes of the text that the checks read.
    pub text: Range<usize>,
    /// Bytes of the part, without the spaces that Word does not show.
    pub raw: Range<usize>,
    /// The same with those spaces.
    pub outer: Range<usize>,
    /// The opening tag.
    pub tag: Range<usize>,
    pub run: usize,
    /// Nothing else stands before it, or after it, in its run.
    pub first: bool,
    pub last: bool,
}

#[derive(Debug, Default)]
pub(super) struct Run {
    pub all: Range<usize>,
    pub tag: Range<usize>,
    pub properties: Range<usize>,
}

#[derive(Debug, Default)]
pub(super) struct Paragraph {
    /// Without the automatic number.
    pub text: Range<usize>,
    pub number: String,
    /// It has a heading style.
    pub heading: bool,
    /// It is a line of the automatic contents list.
    pub contents: bool,
    pub in_table: bool,
}

/// What a walk through a part finds.
#[derive(Debug, Default)]
pub(super) struct Walk {
    pub text: String,
    pub pieces: Vec<Piece>,
    pub runs: Vec<Run>,
    pub paragraphs: Vec<Paragraph>,
    /// The rows of the tables, each with the text of its cells. A table in a cell is part of the cell.
    pub rows: Vec<Vec<Range<usize>>>,
    /// Text of text boxes. No comment can stand there in every version of Word.
    pub outside: String,
    /// Comment id -> the words it is on.
    pub ranges: BTreeMap<String, Range<usize>>,
    /// Number of a mark that Nivid put around some words -> the words that are there now.
    pub marks: BTreeMap<usize, Range<usize>>,
    /// The pages that Nivid added, as bytes of the part, and the id of the file copy in them.
    pub own_pages: Vec<Range<usize>>,
    /// The words on these pages, a paragraph each, and whether it stands in a table. The page
    /// numbers are left out.
    pub page_words: Vec<(String, bool)>,
    /// The comments that people put on these pages.
    pub page_comments: Vec<String>,
    pub file_id: Option<String>,
    /// Where pages can be added: before the last section settings of the body.
    pub end: Option<usize>,
}

// ---------- numbers and styles ----------

#[derive(Debug, Default)]
struct ListLevel {
    start: u32,
    format: String,
    text: String,
    style: Option<String>,
    /// All its numbers are written as 1, 2, 3.
    legal: bool,
    /// The level, counted from 1, after which it starts again. 0: never. None: after any higher one.
    restart: Option<usize>,
}

impl ListLevel {
    fn read(l: &Node) -> Option<(usize, ListLevel)> {
        let of = |name: &str| l.val(name).unwrap_or("").to_string();
        let on = |n: &Node| !matches!(n.attr("val"), Some("0" | "false" | "off"));
        let level = ListLevel {
            start: of("start").parse().unwrap_or(0),
            format: of("numFmt"),
            text: of("lvlText"),
            style: l.val("pStyle").map(str::to_string),
            legal: l.child("isLgl").is_some_and(on),
            restart: l.val("lvlRestart").and_then(|v| v.parse().ok()),
        };
        Some((l.attr("ilvl")?.parse().ok()?, level))
    }
}

/// A list as a paragraph names it.
#[derive(Debug, Default)]
struct Numbering {
    /// Its definition.
    list: String,
    /// The levels that start again, and the levels that it defines itself.
    again: BTreeMap<usize, u32>,
    own: BTreeMap<usize, ListLevel>,
}

#[derive(Debug, Default)]
struct Style {
    name: String,
    based_on: Option<String>,
    list: Option<(Option<usize>, Option<String>)>,
    outline: bool,
}

/// The list and style settings, and how far each list has counted.
#[derive(Debug, Default)]
pub(super) struct Settings {
    lists: HashMap<String, BTreeMap<usize, ListLevel>>,
    numbers: HashMap<String, Numbering>,
    styles: HashMap<String, Style>,
    default_style: Option<String>,
    counted: HashMap<String, BTreeMap<usize, u32>>,
    started: Vec<String>,
}

const LEVELS: usize = 9;

fn list_of(properties: &Node) -> Option<(Option<usize>, Option<String>)> {
    let n = properties.child("numPr")?;
    Some((n.val("ilvl").and_then(|v| v.parse().ok()), n.val("numId").map(str::to_string)))
}

impl Settings {
    pub fn read(numbering: Option<String>, styles: Option<String>) -> Result<Settings, String> {
        let mut s = Settings::default();
        let styles = styles.map(|x| Node::parse(&x)).transpose()?.unwrap_or_default();
        for n in styles.children.iter().flat_map(|r| r.all("style")).filter(|n| n.attr("type") == Some("paragraph")) {
            let Some(id) = n.attr("styleId") else { continue };
            let p = n.child("pPr");
            if matches!(n.attr("default"), Some("1" | "true" | "on")) {
                s.default_style = Some(id.into());
            }
            let style = Style {
                name: n.val("name").unwrap_or("").to_lowercase(),
                based_on: n.val("basedOn").map(str::to_string),
                list: p.and_then(list_of),
                outline: p.and_then(|p| p.val("outlineLvl")).is_some_and(|v| v != "9"),
            };
            s.styles.insert(id.into(), style);
        }
        let numbering = numbering.map(|x| Node::parse(&x)).transpose()?.unwrap_or_default();
        let root = || numbering.children.iter();
        let mut linked = Vec::new();
        for n in root().flat_map(|r| r.all("abstractNum")) {
            let Some(id) = n.attr("abstractNumId") else { continue };
            s.lists.insert(id.into(), n.all("lvl").filter_map(ListLevel::read).collect());
            if let Some(style) = n.val("numStyleLink") {
                linked.push((id.to_string(), style.to_string()));
            }
        }
        for n in root().flat_map(|r| r.all("num")) {
            let (Some(id), Some(list)) = (n.attr("numId"), n.val("abstractNumId")) else { continue };
            let again = n.all("lvlOverride").filter_map(|o| Some((o.attr("ilvl")?.parse().ok()?, o.val("startOverride")?.parse().ok()?)));
            let own = n.all("lvlOverride").filter_map(|o| ListLevel::read(o.child("lvl")?));
            s.numbers.insert(id.into(), Numbering { list: list.into(), again: again.collect(), own: own.collect() });
        }
        // A list may only point to a style that holds the real list.
        for (id, style) in linked {
            let real = s.styles_or(&style).and_then(|(_, num)| s.numbers.get(&num?)).map(|n| n.list.clone());
            let real = real.or_else(|| numbering_style(&styles, &style).and_then(|num| s.numbers.get(&num)).map(|n| n.list.clone()));
            if let Some(real) = real.filter(|r| *r != id) {
                s.numbers.values_mut().filter(|n| n.list == id).for_each(|n| n.list = real.clone());
            }
        }
        Ok(s)
    }

    /// The first list setting of a style or of the styles it is based on.
    fn styles_or(&self, id: &str) -> Option<(Option<usize>, Option<String>)> {
        self.chain(id).find_map(|s| s.list.clone())
    }

    fn chain<'a>(&'a self, id: &str) -> impl Iterator<Item = &'a Style> {
        // A style that is based on itself must not hold the program up.
        const DEEPEST: usize = 20;
        std::iter::successors(self.styles.get(id), |s| self.styles.get(s.based_on.as_ref()?)).take(DEEPEST)
    }

    /// Counts a paragraph, and gives its automatic number, such as "2.a)".
    fn number(&mut self, own: Option<(Option<usize>, Option<String>)>, style: Option<&str>) -> Option<String> {
        let from_style = style.and_then(|s| self.styles_or(s));
        let (own_level, own_num) = own.unwrap_or_default();
        let (style_level, style_num) = from_style.unwrap_or_default();
        let by_style = own_num.is_none();
        let num = own_num.or(style_num).filter(|n| n != "0")?;
        let Numbering { list, again, own } = self.numbers.get(&num)?;
        let shared = self.lists.get(list)?;
        let levels: BTreeMap<usize, &ListLevel> = shared.iter().chain(own).map(|(n, l)| (*n, l)).collect();
        // A list level can name the style that uses it.
        let tied = || style.and_then(|s| self.chain_ids(s).find_map(|id| levels.iter().find(|(_, l)| l.style.as_deref() == Some(id)).map(|(n, _)| *n)));
        let level = own_level.or_else(|| if by_style { tied() } else { None }).or(style_level).unwrap_or(0).min(LEVELS - 1);
        let counts = self.counted.entry(list.clone()).or_default();
        if !again.is_empty() && !self.started.contains(&num) {
            self.started.push(num);
            for (l, start) in again {
                counts.retain(|k, _| k < l);
                if let Some(before) = start.checked_sub(1) {
                    counts.insert(*l, before);
                }
            }
        }
        let start = |l: usize| levels.get(&l).map_or(1, |x| x.start);
        let next = counts.get(&level).map_or(start(level), |n| n + 1);
        counts.insert(level, next);
        let stays = |k: usize| levels.get(&k).and_then(|l| l.restart).is_some_and(|after| level + 1 > after);
        counts.retain(|k, _| *k <= level || stays(*k));
        let this = levels.get(&level)?;
        if this.format == "bullet" {
            return Some("\u{2022}".into());
        }
        let mut label = this.text.clone();
        for l in 0..LEVELS {
            let mark = format!("%{}", l + 1);
            if label.contains(&mark) {
                let n = *counts.entry(l).or_insert(start(l));
                label = label.replace(&mark, &written(n, levels.get(&l).filter(|_| !this.legal).map_or("decimal", |x| x.format.as_str())));
            }
        }
        Some(label.trim().to_string()).filter(|l| !l.is_empty())
    }

    fn chain_ids<'a>(&'a self, id: &'a str) -> impl Iterator<Item = &'a str> {
        std::iter::once(id).chain(self.chain(id).filter_map(|s| s.based_on.as_deref()))
    }
}

/// The list number of a numbering style.
fn numbering_style(styles: &Node, id: &str) -> Option<String> {
    let mut all = styles.children.iter().flat_map(|r| r.all("style"));
    all.find(|n| n.attr("styleId") == Some(id))?.child("pPr")?.child("numPr")?.val("numId").map(str::to_string)
}

fn written(n: u32, format: &str) -> String {
    let letters = |first: u8| match n {
        0 => String::new(),
        n => char::from(first + ((n - 1) % 26) as u8).to_string().repeat(((n - 1) / 26 + 1).min(LEVELS as u32) as usize),
    };
    let roman = || {
        const SIGNS: [(u32, &str); 13] =
            [(1000, "m"), (900, "cm"), (500, "d"), (400, "cd"), (100, "c"), (90, "xc"), (50, "l"), (40, "xl"), (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")];
        let (mut left, mut out) = (n.min(3999), String::new());
        for (value, sign) in SIGNS {
            while left >= value {
                out += sign;
                left -= value;
            }
        }
        out
    };
    match format {
        "lowerLetter" => letters(b'a'),
        "upperLetter" => letters(b'A'),
        "lowerRoman" => roman(),
        "upperRoman" => roman().to_uppercase(),
        "decimalZero" => format!("{n:02}"),
        "none" => String::new(),
        _ => n.to_string(),
    }
}

// ---------- the walk ----------

/// The id in the help page and summary that Nivid added, which may be empty.
/// None: these are not its pages. `inside` starts after the opening tag of the frame.
pub(super) fn own_pages(prefix: &str, inside: &str) -> Option<String> {
    let settings = inside.trim_start().strip_prefix(&format!("<{prefix}sdtPr>"))?;
    let tag = settings.split_once("sdtPr>")?.0.split_once(&format!("\"{PAGES}"))?.1.split_once('"')?.0;
    Some(tag.trim_start_matches('-').to_string())
}

/// Collects the words and the comments on the pages that Nivid added.
pub(super) fn page_words(n: &Node, in_table: bool, out: &mut Walk) {
    fn has(n: &Node, test: &dyn Fn(&Node) -> bool) -> bool {
        test(n) || n.children.iter().any(|c| has(c, test))
    }
    match n.name.as_str() {
        "sdtPr" => {}
        "commentRangeStart" | "commentReference" => out.page_comments.extend(n.attr("id").map(str::to_string).filter(|id| !out.page_comments.contains(id))),
        "p" => {
            let mut words = String::new();
            n.words_without_pages(&mut Vec::new(), &mut words);
            if has(n, &|n| matches!(n.name.as_str(), "drawing" | "pict" | "object")) {
                words += " (a picture)";
            }
            out.page_words.push((words.trim().to_string(), in_table));
            n.children.iter().for_each(|c| page_words(c, in_table, out));
        }
        name => n.children.iter().for_each(|c| page_words(c, in_table || name == "tbl", out)),
    }
}

struct Walker<'a> {
    xml: &'a str,
    prefix: &'a str,
    settings: &'a mut Settings,
    out: Walk,
    /// What goes before the next text: the end of the paragraph before, and the number.
    before: String,
    /// Comments that start at the next text.
    opening: Vec<String>,
    /// The same for the marks of Nivid, and the marks that are open: id in the file -> number.
    opening_marks: Vec<usize>,
    open_marks: HashMap<String, usize>,
    tables: usize,
    paragraph: Option<Paragraph>,
    /// The runs that are open, and how many things each holds so far.
    open_runs: Vec<(usize, usize)>,
    /// The fields that are open. True: still in its code, which is not shown.
    fields: Vec<bool>,
    /// How many text boxes this one is inside.
    boxes: usize,
}

impl Walker<'_> {
    /// Adds text that stands in the file. Gives its place.
    fn push(&mut self, s: &str) -> Range<usize> {
        if !s.is_empty() {
            self.out.text += &std::mem::take(&mut self.before);
        }
        let start = self.out.text.len();
        self.out.text += s;
        if !s.is_empty() {
            for id in self.opening.drain(..) {
                self.out.ranges.insert(id, start..start);
            }
            for n in self.opening_marks.drain(..) {
                self.out.marks.insert(n, start..start);
            }
            if let Some(p) = &mut self.paragraph {
                if p.text.is_empty() {
                    p.text.start = start;
                }
                p.text.end = self.out.text.len();
            }
        }
        start..self.out.text.len()
    }

    /// Something other than text in a run, such as a tab.
    fn mark(&mut self, s: &str) {
        self.push(s);
        self.held();
    }

    fn held(&mut self) {
        if let Some((run, n)) = self.open_runs.last_mut() {
            *n += 1;
            // A run inside this one has a higher number.
            let run = *run;
            self.out.pieces.iter_mut().rev().take_while(|p| p.run >= run).filter(|p| p.run == run).for_each(|p| p.last = false);
        }
    }

    fn name<'e>(&self, e: &'e BytesStart) -> Option<&'e str> {
        e.name().into_inner().strip_prefix(self.prefix)
    }

    fn attr(&self, e: &BytesStart, name: &str) -> Option<String> {
        let key = format!("{}{name}", self.prefix);
        e.attributes().flatten().find(|a| a.key.as_ref() == key).map(|a| unescape(&a.value))
    }

    fn properties(&mut self, xml: &str) -> Result<(), String> {
        let node = Node::parse(xml)?;
        let Some(p) = node.children.first() else { return Ok(()) };
        self.start_with(p.val("pStyle"), list_of(p), p.val("outlineLvl").is_some_and(|v| v != "9"));
        Ok(())
    }

    fn start_with(&mut self, style: Option<&str>, list: Option<(Option<usize>, Option<String>)>, outline: bool) {
        let style = style.map(str::to_string).or_else(|| self.settings.default_style.clone());
        let number = self.settings.number(list, style.as_deref()).unwrap_or_default();
        let names = |test: &dyn Fn(&Style) -> bool| style.as_ref().is_some_and(|s| self.settings.chain(s).any(test));
        let heading = outline || names(&|s| s.outline || s.name.starts_with("heading") || s.name == "title");
        let contents = names(&|s| s.name.starts_with("toc "));
        if !number.is_empty() {
            self.before += &number;
            self.before.push(' ');
        }
        if let Some(p) = &mut self.paragraph {
            (p.number, p.heading, p.contents) = (number, heading, contents);
        }
    }

    fn end_paragraph(&mut self) {
        let Some(p) = self.paragraph.take() else { return };
        // A damaged field must not hide the rest of the document.
        self.fields.iter_mut().for_each(|code| *code = false);
        if p.text.is_empty() {
            // A number without words is not shown to the checks.
            if !p.number.is_empty() {
                let keep = self.before.len() - p.number.len() - 1;
                self.before.truncate(keep);
            }
        } else {
            self.before = if self.tables > 0 { "\n".into() } else { "\n\n".into() };
        }
        self.out.paragraphs.push(p);
    }

    /// The edge of a cell, a row or a table.
    fn edge(&mut self, s: &str, keep: bool) {
        let before = std::mem::take(&mut self.before);
        if keep {
            self.out.text += &before;
        }
        self.out.text += s;
    }

    fn walk(mut self) -> Result<Walk, String> {
        let xml = self.xml;
        let mut reader = Reader::from_str(xml);
        let mut depth = 0usize;
        let mut body = None;
        loop {
            let from = reader.buffer_position() as usize;
            let event = reader.read_event().map_err(|e| format!("The text of the file cannot be read: {e}"))?;
            let at = reader.buffer_position() as usize;
            match event {
                Event::Eof => break,
                Event::Start(e) => {
                    let own = self.name(&e);
                    let mut skip = || reader.read_to_end(e.name()).map(|s| s.start as usize..s.end as usize).map_err(|x| x.to_string());
                    match own {
                        Some("body") => body = Some(depth),
                        Some("p") => {
                            self.paragraph = Some(Paragraph { in_table: self.tables > 0, ..Paragraph::default() });
                            // Settings, if there are any, come first.
                            let settings = format!("<{}pPr", self.prefix);
                            if !xml[at..].trim_start().starts_with(&settings) {
                                self.start_with(None, None, false);
                            }
                        }
                        Some("pPr") => {
                            skip()?;
                            self.properties(&xml[from..reader.buffer_position() as usize])?;
                            continue;
                        }
                        Some("r") => {
                            self.open_runs.push((self.out.runs.len(), 0));
                            self.out.runs.push(Run { all: from..from, tag: from..at, properties: at..at });
                        }
                        Some("rPr") => {
                            skip()?;
                            if let Some((r, _)) = self.open_runs.last() {
                                self.out.runs[*r].properties = from..reader.buffer_position() as usize;
                            }
                            continue;
                        }
                        Some("t") => {
                            let outer = skip()?;
                            self.piece(&e, from..at, outer)?;
                            continue;
                        }
                        Some("del" | "moveFrom" | "rt" | "instrText" | "delText" | "tblPr" | "trPr" | "tcPr" | "tblGrid" | "sdtPr" | "sectPr") => {
                            skip()?;
                            if own == Some("sectPr") && body.is_some_and(|b| depth == b + 1) {
                                self.out.end = Some(from);
                            }
                            continue;
                        }
                        // Usually written without an end tag, but a form field has its settings inside.
                        Some("fldChar" | "tab" | "ptab" | "br" | "cr" | "noBreakHyphen") => {
                            skip()?;
                            self.sign(&e);
                            continue;
                        }
                        Some("txbxContent") => {
                            const DEEPEST: usize = 10;
                            let inner = skip()?;
                            if self.boxes == DEEPEST {
                                return Err(UNUSUAL.into());
                            }
                            let mut inside = Walker::new(&xml[inner], self.prefix, self.settings);
                            inside.boxes = self.boxes + 1;
                            let box_ = inside.walk()?;
                            self.out.outside += &format!("{}\n{}\n", box_.text.trim_end(), box_.outside.trim_end());
                            continue;
                        }
                        Some("sdt") if own_pages(self.prefix, &xml[at..]).is_some() => {
                            self.out.file_id = own_pages(self.prefix, &xml[at..]).filter(|id| !id.is_empty());
                            let inner = skip()?;
                            page_words(&Node::parse(&xml[inner])?, false, &mut self.out);
                            self.out.own_pages.push(from..reader.buffer_position() as usize);
                            continue;
                        }
                        Some("tbl") => {
                            if self.tables == 0 && self.paragraph.is_none() {
                                self.edge("", true);
                            }
                            self.tables += 1;
                        }
                        Some("tr") if self.tables == 1 => {
                            self.edge("|", false);
                            self.out.rows.push(Vec::new());
                        }
                        Some("tc") if self.tables == 1 => {
                            self.edge(" ", false);
                            let start = self.out.text.len();
                            self.out.rows.iter_mut().last().into_iter().for_each(|r| r.push(start..start));
                        }
                        _ if e.name().as_ref() == "mc:Fallback" => {
                            skip()?;
                            continue;
                        }
                        _ => {}
                    }
                    depth += 1;
                }
                Event::Empty(e) => match self.name(&e) {
                    Some("p") => {
                        self.paragraph = Some(Paragraph { in_table: self.tables > 0, ..Paragraph::default() });
                        self.end_paragraph();
                    }
                    Some("pPr") => self.start_with(None, None, false),
                    Some("sectPr") if body.is_some_and(|b| depth == b + 1) => self.out.end = Some(from),
                    Some("fldChar" | "tab" | "ptab" | "br" | "cr" | "noBreakHyphen") => self.sign(&e),
                    Some("rPr" | "proofErr" | "lastRenderedPageBreak") => {}
                    Some("commentRangeStart") => self.opening.extend(self.attr(&e, "id")),
                    Some("commentRangeEnd") => {
                        let end = self.out.text.len();
                        if let Some(r) = self.attr(&e, "id").and_then(|id| self.out.ranges.get_mut(&id)) {
                            r.end = end;
                        }
                    }
                    Some("bookmarkStart") => {
                        let number = self.attr(&e, "name").and_then(|n| n.strip_prefix(MARK)?.parse().ok());
                        if let (Some(id), Some(n)) = (self.attr(&e, "id"), number) {
                            self.open_marks.insert(id, n);
                            self.opening_marks.push(n);
                        }
                    }
                    Some("bookmarkEnd") => {
                        let end = self.out.text.len();
                        if let Some(n) = self.attr(&e, "id").and_then(|id| self.open_marks.remove(&id)) {
                            // Its words are gone, or it is still waiting for the first of them.
                            self.opening_marks.retain(|x| *x != n);
                            self.out.marks.entry(n).or_insert(end..end).end = end;
                        }
                    }
                    Some(_) => self.held(),
                    None => {}
                },
                Event::End(e) => {
                    depth = depth.saturating_sub(1);
                    match e.name().into_inner().strip_prefix(self.prefix) {
                        Some("p") => self.end_paragraph(),
                        Some("r") => {
                            if let Some((r, _)) = self.open_runs.pop() {
                                self.out.runs[r].all.end = at;
                            }
                        }
                        Some("tc") if self.tables == 1 => {
                            let end = self.out.text.len();
                            self.out.rows.iter_mut().last().and_then(|r| r.last_mut()).into_iter().for_each(|c| c.end = end);
                            self.edge(" |", false);
                        }
                        Some("tr") if self.tables == 1 => self.edge("\n", false),
                        Some("tbl") => {
                            self.tables = self.tables.saturating_sub(1);
                            if self.tables == 0 {
                                self.edge("\n", false);
                            }
                        }
                        Some("body") if self.out.end.is_none() => self.out.end = Some(from),
                        Some("drawing" | "object" | "pict") => self.held(),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        if self.tables == 0 {
            self.edge("", true);
        }
        Ok(self.out)
    }

    /// A sign that stands in a run beside the text.
    fn sign(&mut self, e: &BytesStart) {
        let shown = match self.name(e) {
            Some("fldChar") => {
                self.held();
                match self.attr(e, "fldCharType").as_deref() {
                    Some("begin") => self.fields.push(true),
                    Some("separate") => self.fields.iter_mut().last().into_iter().for_each(|code| *code = false),
                    _ => drop(self.fields.pop()),
                }
                return;
            }
            Some("tab" | "ptab") => "\t",
            Some("br" | "cr") => "\n",
            _ => "-",
        };
        if self.in_code() || self.open_runs.is_empty() {
            self.held();
        } else {
            self.mark(shown);
        }
    }

    fn in_code(&self) -> bool {
        self.fields.contains(&true)
    }

    fn piece(&mut self, e: &BytesStart, tag: Range<usize>, outer: Range<usize>) -> Result<(), String> {
        let keeps = e.attributes().flatten().any(|a| a.key.as_ref() == "xml:space" && a.value.as_ref() == "preserve");
        let inside = &self.xml[outer.clone()];
        // A comment or a CDATA block. Marks cannot be put in it safely.
        if inside.contains('<') {
            return Err(UNUSUAL.into());
        }
        // Only these are hidden. Others, such as a no-break space, are shown.
        const HIDDEN: [char; 4] = [' ', '\t', '\r', '\n'];
        let raw = if keeps {
            outer.clone()
        } else {
            let start = outer.start + (inside.len() - inside.trim_start_matches(HIDDEN).len());
            start..start + inside.trim_matches(HIDDEN).len()
        };
        if self.in_code() {
            self.held();
            return Ok(());
        }
        // Word shows a line break inside the text as a space.
        let shown = |c: char| if HIDDEN.contains(&c) { ' ' } else { c };
        let text = self.push(&decode(&self.xml[raw.clone()]).map(|(c, _)| shown(c)).collect::<String>());
        let Some((run, held)) = self.open_runs.last().copied() else { return Ok(()) };
        let first = held == 0;
        self.held();
        if !text.is_empty() {
            self.out.pieces.push(Piece { text, raw, outer, tag, run, first, last: true });
        }
        Ok(())
    }

    fn new<'b>(xml: &'b str, prefix: &'b str, settings: &'b mut Settings) -> Walker<'b> {
        Walker { xml, prefix, settings, out: Walk::default(), before: String::new(), opening: Vec::new(), opening_marks: Vec::new(), open_marks: HashMap::new(), tables: 0, paragraph: None, open_runs: Vec::new(), fields: Vec::new(), boxes: 0 }
    }
}

/// The characters of some XML text, each with the bytes it takes in the file.
pub(super) fn decode(raw: &str) -> impl Iterator<Item = (char, usize)> {
    let mut at = 0;
    std::iter::from_fn(move || {
        let rest = &raw[at..];
        let c = rest.chars().next()?;
        let mut found = (c, c.len_utf8());
        if c == '&'
            && let Some(end) = rest.find(';')
        {
            let mut chars = unescape(&rest[..=end]).chars().collect::<Vec<_>>().into_iter();
            if let (Some(one), None) = (chars.next(), chars.next()) {
                found = (one, end + 1);
            }
        }
        at += found.1;
        Some(found)
    })
}

// ---------- the document ----------

/// A comment that is already in the file.
#[derive(Debug, Clone, PartialEq)]
pub struct Existing {
    pub id: String,
    pub author: String,
    pub text: String,
    /// The words it is on.
    pub quoted: String,
    pub at: Option<Range<usize>>,
    /// The comment that it replies to.
    pub parent: Option<String>,
    pub resolved: bool,
    /// Word's id for its last paragraph. Replies and "resolved" hang on it.
    pub(super) paragraph: Option<String>,
}

/// A line of the main text.
#[derive(Debug, Clone, PartialEq)]
pub enum Line {
    /// `sure`: it has a heading style. If not, it is a short line in bold.
    Title { text: String, sure: bool },
    Text(String),
    /// The cells of a row of a table.
    Row(Vec<String>),
}

/// A Word file that has been read.
pub struct Document {
    pub(super) package: Package,
    /// The name of the main part, and the start of the link types that the file uses.
    pub(super) main: String,
    pub(super) link_base: String,
    pub(super) comments_part: Option<String>,
    /// The main part, and then the headers, footers and notes.
    pub(super) text_parts: Vec<String>,
    pub(super) xml: String,
    pub(super) prefix: String,
    pub(super) namespace: &'static str,
    pub(super) walk: Walk,
    /// Text in headers, footers, footnotes and text boxes.
    pub(super) outside: String,
    comments: Vec<Existing>,
    /// The id of a reply -> the id of the comment that it is under.
    pub(super) above: HashMap<String, String>,
}

/// What tells one Word file from others: the id that Nivid put into a file copy, which its record
/// also has, and the words of the document as a number.
pub fn marks_of(file: &[u8]) -> Result<(Option<String>, u64), String> {
    let doc = Document::read(file)?;
    let print = doc.print();
    Ok((doc.walk.file_id, print))
}

impl Document {
    pub fn read(file: &[u8]) -> Result<Document, String> {
        let package = Package::open(file)?;
        let no_text = || UNUSUAL.to_string();
        let top = links(&package, "")?.into_iter().find(|l| l.kind.ends_with("/officeDocument")).ok_or_else(no_text)?;
        let link_base = top.kind.trim_end_matches("officeDocument").to_string();
        let main = top.target;
        let xml = package.part(&main)?.ok_or_else(no_text)?;
        let (prefix_, namespace) = prefix(&xml).ok_or_else(no_text)?;
        let all = links(&package, &main)?;
        let find = |kind: &str| all.iter().find(|l| l.kind.ends_with(kind)).map(|l| l.target.clone());
        let read = |kind: &str| find(kind).map_or(Ok(None), |name| package.part(&name));
        let (numbering, styles) = (read("/numbering")?, read("/styles")?);
        let mut settings = Settings::read(numbering, styles)?;
        let mut walk = Walker::new(&xml, &prefix_, &mut settings).walk()?;
        let mut outside = std::mem::take(&mut walk.outside);
        let mut seen = vec![main.clone()];
        for l in all.iter().filter(|l| ["/header", "/footer", "/footnotes", "/endnotes"].iter().any(|k| l.kind.ends_with(k))) {
            if seen.contains(&l.target) {
                continue;
            }
            seen.push(l.target.clone());
            let Some(x) = package.part(&l.target)? else { continue };
            let Some((p, _)) = prefix(&x) else {
                // An empty part has nothing to read. Anything else is not left out in silence.
                if x.contains("xmlns") {
                    return Err(UNUSUAL.into());
                }
                continue;
            };
            let part = Walker::new(&x, &p, &mut settings).walk()?;
            outside += &format!("{}\n{}\n", part.text.trim_end(), part.outside.trim_end());
        }
        let comments_part = find("/comments");
        let comments = match comments_part.as_deref().map(|n| package.part(n)).transpose()?.flatten() {
            Some(x) => existing(&Node::parse(&x)?, read("/commentsExtended")?.as_deref().map(Node::parse).transpose()?, &walk),
            None => Vec::new(),
        };
        let above = comments.iter().filter_map(|c| Some((c.id.clone(), c.parent.clone()?))).collect();
        Ok(Document { above, package, main, link_base, comments_part, text_parts: seen, prefix: prefix_, namespace, walk, outside, comments, xml })
    }

    /// The text as the checks read it: with list numbers, and a table row as "| a | b |".
    pub fn text(&self) -> &str {
        &self.walk.text
    }

    /// The text line by line, with the titles and the tables told apart. The contents list is left out.
    pub fn lines(&self) -> Vec<Line> {
        let w = &self.walk;
        let mut out = Vec::new();
        let mut at = 0;
        let mut rows = w.rows.iter().filter(|r| !r.is_empty()).peekable();
        let mut row_end = 0;
        for line in w.text.split_inclusive('\n') {
            let all = at..at + line.len();
            at = all.end;
            if let Some(cells) = rows.next_if(|r| r[0].start < all.end) {
                let words = |c: &Range<usize>| w.text[c.clone()].split_whitespace().collect::<Vec<_>>().join(" ");
                out.push(Line::Row(cells.iter().map(words).collect()));
                row_end = cells[cells.len() - 1].end;
            }
            // A line break in a cell does not end the row.
            if all.start < row_end {
                continue;
            }
            // An empty paragraph can stand at the same place.
            let own = w.paragraphs.iter().find(|p| !p.text.is_empty() && all.contains(&p.text.start));
            if own.is_some_and(|p| p.contents || p.in_table) {
                continue;
            }
            let Some(p) = own else { continue };
            let pieces: Vec<&Piece> = w.pieces.iter().filter(|x| p.text.start <= x.text.start && x.text.end <= p.text.end && !w.text[x.text.clone()].trim().is_empty()).collect();
            let bold = |x: &&Piece| self.is_bold(&self.xml[w.runs[x.run].properties.clone()]);
            const LONGEST_TITLE: usize = 12;
            let words = w.text[p.text.clone()].trim().to_string();
            let is_short = words.split_whitespace().count() <= LONGEST_TITLE;
            if p.heading || (is_short && !pieces.is_empty() && pieces.iter().all(bold)) {
                out.push(Line::Title { text: words, sure: p.heading });
            } else {
                out.push(Line::Text(words));
            }
        }
        out
    }

    fn is_bold(&self, properties: &str) -> bool {
        let tag = format!("<{}b", self.prefix);
        properties.match_indices(&tag).any(|(at, _)| {
            let rest = &properties[at + tag.len()..];
            let end = &rest[..rest.find('>').unwrap_or(rest.len())];
            rest.starts_with([' ', '/', '>']) && !["\"0\"", "\"false\"", "\"off\""].iter().any(|no| end.contains(no))
        })
    }

    pub fn comments(&self) -> &[Existing] {
        &self.comments
    }
}

/// `more` is the part where Word keeps which comments are replies, and which are resolved.
fn existing(root: &Node, more: Option<Node>, walk: &Walk) -> Vec<Existing> {
    let more: Vec<&Node> = more.iter().flat_map(|n| &n.children).flat_map(|r| r.all("commentEx")).collect();
    let of = |paragraph: &str| more.iter().find(|n| n.attr("paraId").is_some_and(|p| p.eq_ignore_ascii_case(paragraph)));
    let read = |n: &Node| {
        let id = n.attr("id")?.to_string();
        let mut text = String::new();
        n.words(&mut text);
        let at = walk.ranges.get(&id).cloned();
        let quoted = at.clone().map_or("", |r| walk.text[r].trim()).to_string();
        let paragraph = n.all("p").last().and_then(|p| p.attr("paraId")).map(str::to_string);
        let resolved = paragraph.as_deref().and_then(of).and_then(|m| m.attr("done")).is_some_and(|d| d == "1" || d == "true");
        Some(Existing { id, author: n.attr("author").unwrap_or("").into(), text: text.trim_end().into(), quoted, at, parent: None, resolved, paragraph })
    };
    let mut all: Vec<Existing> = root.children.iter().flat_map(|r| r.all("comment")).filter_map(read).collect();
    let ids: HashMap<String, String> = all.iter().filter_map(|c| Some((c.paragraph.as_ref()?.to_uppercase(), c.id.clone()))).collect();
    for c in &mut all {
        let above = c.paragraph.as_deref().and_then(of).and_then(|m| m.attr("paraIdParent"));
        c.parent = above.and_then(|p| ids.get(&p.to_uppercase())).filter(|id| **id != c.id).cloned();
    }
    all
}
