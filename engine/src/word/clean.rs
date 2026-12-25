//! Takes things out of a Word file: Nivid's own comments and pages for the next round and the
//! final draft, and all comments and personal or machine data for the publish copy.
//! The words of the document stay as they are.

use super::read::{Document, own_pages};
use super::round::{Change, ChangeKind};
use super::write::MARK;
use super::xml::{Do, Link, Package, UNUSUAL, attribute, filter, is_whole, links, links_of, local, pack};
use quick_xml::Reader;
use quick_xml::events::Event;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::LazyLock;

// ---------- comments, marks and pages ----------

/// The id in a run that holds nothing but the sign of a comment. `inside` starts after its tag.
fn only_reference<'a>(prefix: &str, inside: &'a str) -> Option<&'a str> {
    let mut rest = inside.trim_start();
    if let Some(r) = rest.strip_prefix(&format!("<{prefix}rPr>")) {
        let (look, after) = r.split_once(&format!("</{prefix}rPr>"))?;
        if look.contains("rPrChange") {
            return None;
        }
        rest = after.trim_start();
    }
    let (tag, after) = rest.strip_prefix(&format!("<{prefix}commentReference"))?.split_once("/>")?;
    after.trim_start().strip_prefix(&format!("</{prefix}r>"))?;
    let id = tag.split_once("id=")?.1;
    id.get(1..)?.split(['"', '\'']).next()
}

/// Whether a paragraph holds nothing but its look. `inside` starts after its tag.
fn is_empty_paragraph(prefix: &str, inside: &str) -> bool {
    // Word leaves a hidden bookmark where the cursor was.
    static CURSOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^(.*?)<\w+:bookmarkStart [^>]*\bw:name="_GoBack"[^>]*/>\s*<\w+:bookmarkEnd [^>]*/>$"#).expect("valid pattern"));
    let all = inside.split(&format!("</{prefix}p>")).next().unwrap_or("").trim();
    let all = CURSOR.captures(all).and_then(|c| c.get(1)).map_or(all, |m| m.as_str().trim());
    let look = all.strip_prefix(&format!("<{prefix}pPr>")).and_then(|r| r.split_once(&format!("</{prefix}pPr>")));
    all.is_empty() || look.is_some_and(|(look, rest)| rest.trim().is_empty() && !look.contains("sectPr"))
}

/// A part without the comments that `gone` names, Nivid's marks and Nivid's pages.
fn without(xml: &str, prefix: &str, gone: &dyn Fn(&str) -> bool) -> Result<String, String> {
    let mut marks: HashSet<String> = HashSet::new();
    let mut last_was_pages = false;
    filter(xml, |e, tag, after| {
        let name = local(e.name().as_ref());
        let after_pages = std::mem::take(&mut last_was_pages);
        let drop = match name.as_str() {
            "sdt" => {
                last_was_pages = own_pages(prefix, after).is_some();
                last_was_pages
            }
            // The empty paragraph that Nivid puts after its pages.
            "p" => after_pages && (tag.ends_with("/>") || is_empty_paragraph(prefix, after)),
            "commentRangeStart" | "commentRangeEnd" | "commentReference" => attribute(e, "id").is_some_and(|id| gone(&id)),
            "r" => !tag.ends_with("/>") && only_reference(prefix, after).is_some_and(gone),
            "bookmarkStart" => {
                let own = attribute(e, "name").and_then(|n| n.strip_prefix(MARK).map(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()))).unwrap_or(false);
                if own {
                    marks.extend(attribute(e, "id"));
                }
                own
            }
            "bookmarkEnd" => attribute(e, "id").is_some_and(|id| marks.remove(&id)),
            _ => false,
        };
        if drop { Do::Drop } else { Do::Keep }
    })
}

/// The file without these comments, and without Nivid's marks and pages.
pub(super) fn strip(doc: &Document, gone: &HashSet<String>) -> Result<Vec<u8>, String> {
    let mut changed: BTreeMap<String, String> = BTreeMap::new();
    for name in &doc.text_parts {
        let Some(xml) = doc.package.part(name)? else { continue };
        let prefix = if *name == doc.main { doc.prefix.clone() } else { super::xml::prefix(&xml).map_or(String::new(), |(p, _)| p) };
        changed.insert(name.clone(), without(&xml, &prefix, &|id| gone.contains(id))?);
    }
    let paragraphs: HashSet<String> = doc.comments().iter().filter(|c| gone.contains(&c.id)).filter_map(|c| c.paragraph.as_ref().map(|p| p.to_uppercase())).collect();
    let all = links(&doc.package, &doc.main)?;
    let mut edit = |kind: &str, look: &mut dyn FnMut(&quick_xml::events::BytesStart) -> bool| -> Result<(), String> {
        let Some(l) = all.iter().find(|l| l.kind.ends_with(kind)) else { return Ok(()) };
        let Some(xml) = doc.package.part(&l.target)? else { return Ok(()) };
        changed.insert(l.target.clone(), filter(&xml, |e, _, _| if look(e) { Do::Drop } else { Do::Keep })?);
        Ok(())
    };
    let is = |e: &quick_xml::events::BytesStart, name: &str| local(e.name().as_ref()) == name;
    let listed = |e: &quick_xml::events::BytesStart| attribute(e, "paraId").is_some_and(|p| paragraphs.contains(&p.to_uppercase()));
    edit("/comments", &mut |e| is(e, "comment") && attribute(e, "id").is_some_and(|id| gone.contains(&id)))?;
    edit("/commentsExtended", &mut |e| is(e, "commentEx") && listed(e))?;
    let mut lasting: HashSet<String> = HashSet::new();
    edit("/commentsIds", &mut |e| is(e, "commentId") && listed(e) && { lasting.extend(attribute(e, "durableId")); true })?;
    edit("/commentsExtensible", &mut |e| is(e, "commentExtensible") && attribute(e, "durableId").is_some_and(|d| lasting.contains(&d)))?;
    doc.package.with(changed)
}

// ---------- what the officer should know ----------

#[derive(Default)]
pub(super) struct Seen {
    pub changes: Vec<Change>,
    pub notes: Vec<String>,
    /// Fields that show a person or a folder. They cannot be published.
    pub fields: Vec<String>,
}

/// Looks for open tracked changes, hidden text, and fields that can show a name or a folder.
pub(super) fn scan(doc: &Document) -> Result<Seen, String> {
    static PERSON: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)^\s*(?:AUTHOR|LASTSAVEDBY|USERNAME|USERINITIALS|USERADDRESS)\b|^\s*FILENAME\b.*\\p\b|\b[A-Z]:\\|\\\\\\\\\w|file:"#).expect("valid pattern"));
    static OTHER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^\s*(?:FILENAME|TEMPLATE|DOCPROPERTY|DOCVARIABLE|TITLE|SUBJECT|KEYWORDS|COMMENTS|INFO)\b").expect("valid pattern"));
    let mut seen = Seen::default();
    let (mut hidden, mut fields): (Vec<String>, BTreeSet<String>) = (Vec::new(), BTreeSet::new());
    for name in &doc.text_parts {
        let Some(xml) = doc.package.part(name)? else { continue };
        // Drawings have elements with the same names, such as "moveTo".
        let prefix = super::xml::prefix(&xml).map_or(String::new(), |(p, _)| p);
        let mut reader = Reader::from_str(&xml);
        // The change that is open, and how deep it is nested in itself.
        let mut open: Option<(ChangeKind, String, usize)> = None;
        // The run that is open: whether it is hidden, and its hidden words.
        let mut runs: Vec<bool> = Vec::new();
        let mut last_hidden = false;
        // The codes of the fields that are open. Word can cut a code in pieces.
        let mut codes: Vec<Option<String>> = Vec::new();
        loop {
            let event = reader.read_event().map_err(|e| e.to_string())?;
            let (e, start) = match &event {
                Event::Eof => break,
                Event::Start(e) => (e, true),
                Event::Empty(e) => (e, false),
                Event::End(e) => {
                    match e.name().as_ref().strip_prefix(prefix.as_str()).unwrap_or("") {
                        "r" => drop(runs.pop()),
                        "p" => last_hidden = false,
                        "ins" | "del" | "moveFrom" | "moveTo" => {
                            if let Some((kind, words, deep)) = open.take() {
                                match deep {
                                    0 => seen.changes.push(Change { kind, words: words.trim().to_string() }),
                                    _ => open = Some((kind, words, deep - 1)),
                                }
                            }
                        }
                        _ => {}
                    }
                    continue;
                }
                _ => continue,
            };
            let name = e.name().into_inner().to_string();
            let tag = if name == "mc:Fallback" { "Fallback" } else { name.strip_prefix(prefix.as_str()).unwrap_or("") };
            let kind = match tag {
                "ins" => Some(ChangeKind::Added),
                "del" => Some(ChangeKind::Deleted),
                "moveFrom" | "moveTo" => Some(ChangeKind::Moved),
                "cellIns" | "cellDel" | "cellMerge" => Some(ChangeKind::Format),
                t if t.ends_with("Change") => Some(ChangeKind::Format),
                _ => None,
            };
            if let Some(kind) = kind {
                match (&mut open, start, kind) {
                    // It holds the look from before, which is not in the document.
                    (_, _, ChangeKind::Format) => {
                        if start {
                            reader.read_to_end(e.name()).map_err(|e| e.to_string())?;
                        }
                        seen.changes.push(Change { kind, words: String::new() });
                    }
                    (_, false, _) => seen.changes.push(Change { kind, words: String::new() }),
                    (Some((.., deep)), true, _) => *deep += 1,
                    (None, true, _) => open = Some((kind, String::new(), 0)),
                }
                continue;
            }
            match tag {
                // Nivid's own pages do not stay in the file.
                "sdt" if start && own_pages(&prefix, &xml[reader.buffer_position() as usize..]).is_some() => {
                    reader.read_to_end(e.name()).map_err(|e| e.to_string())?;
                }
                // The same text once more, for old versions of Word.
                "Fallback" if start => {
                    reader.read_to_end(e.name()).map_err(|e| e.to_string())?;
                }
                "r" if start => runs.push(false),
                "vanish" if !matches!(attribute(e, "val").as_deref(), Some("0" | "false" | "off")) => runs.iter_mut().last().into_iter().for_each(|r| *r = true),
                "fldSimple" => fields.extend(attribute(e, "instr")),
                "fldChar" => match attribute(e, "fldCharType").as_deref() {
                    Some("begin") => codes.push(Some(String::new())),
                    Some("separate") => fields.extend(codes.last_mut().and_then(Option::take)),
                    _ => fields.extend(codes.pop().flatten()),
                },
                "instrText" if start => {
                    let part = super::xml::unescape(&reader.read_text(e.name()).map_err(|e| e.to_string())?);
                    match codes.last_mut().and_then(Option::as_mut) {
                        Some(code) => *code += &part,
                        None => fields.extend([part]),
                    }
                }
                "t" | "delText" if start => {
                    let words = super::xml::unescape(&reader.read_text(e.name()).map_err(|e| e.to_string())?);
                    let is_hidden = runs.last() == Some(&true);
                    if is_hidden && !words.trim().is_empty() {
                        match hidden.last_mut().filter(|_| last_hidden) {
                            Some(h) => *h += &words,
                            None => hidden.push(words.clone()),
                        }
                    }
                    last_hidden = is_hidden;
                    if let Some((_, all, _)) = &mut open {
                        *all += &words;
                    }
                }
                _ => {}
            }
        }
    }
    let short = |s: &str| super::comments::shorten(s.trim(), 100);
    seen.notes.extend(hidden.iter().map(|h| format!("The file has hidden text that others can make visible: \"{}\"", short(h))));
    let (person, rest): (Vec<_>, Vec<_>) = fields.iter().partition(|f| PERSON.is_match(f));
    seen.notes.extend(rest.iter().filter(|f| OTHER.is_match(f)).map(|f| format!("A field in the text shows something about the file, and can change or fail in the publish copy. Please check it: {}", short(f))));
    seen.fields.extend(person.iter().map(|f| short(f)));
    Ok(seen)
}

// ---------- personal and machine data ----------

/// The last part of the link types that lead to personal or machine data, or that only serve
/// editing. In small letters and without hyphens, because the two forms of the format differ.
const PERSONAL: [&str; 32] = [
    "coreproperties", "extendedproperties", "customproperties", "thumbnail", "classificationlabels", "customxml", "customxmlprops", "people", "comments",
    "commentsextended", "commentsids", "commentsextensible", "printersettings", "attachedtemplate", "mailmergesource", "mailmergeheadersource", "recipientdata",
    "glossarydocument", "keymapcustomizations", "attachedtoolbars", "webextensiontaskpanes", "webextension", "origin", "userxmldata", "documenttasks",
    "person", "threadedcomment", "commentauthors", "authors", "revisionheaders", "revisionlog", "usernames",
];

/// Elements that hold such data, or that point to a part that goes.
const ELEMENTS: [&str; 18] = [
    "rsids", "rsid", "docVars", "docId", "attachedTemplate", "mailMerge", "dataBinding", "printerSettings", "permStart", "permEnd", "commentRangeStart", "commentRangeEnd",
    "commentReference", "attachedSchema", "documentTasks", "savePreviewPicture", "absPath", "fileSharing",
];

/// The folder of a computer or of a network, also inside other words.
static FOLDER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)(?:^|[\s"'(=:])(?:file:|[a-z]:[\\/]|\\\\|/(?:users|home|volumes)/)"#).expect("valid pattern"));

fn is_personal(kind: &str) -> bool {
    kind.rsplit('/').next().is_some_and(|k| PERSONAL.contains(&k.replace('-', "").to_lowercase().as_str()))
}

/// An embedded Office file, which has data of its own.
fn is_office(name: &str) -> bool {
    [".xlsx", ".docx", ".pptx", ".xlsm", ".docm", ".pptm", ".xlsb"].iter().any(|e| name.ends_with(e))
}

/// A Word file with nothing about the people and the computers that made it, and notes on what
/// Nivid cannot clean.
pub(super) fn clean(file: &[u8]) -> Result<(Vec<u8>, Vec<String>), String> {
    let (mut notes, mut unclear) = (Vec::new(), Vec::new());
    let out = clean_package(&Package::open(file)?, 0, &mut notes, &mut unclear)?;
    if !unclear.is_empty() {
        notes.push(format!("The document holds pictures or objects that Nivid cannot clean. They can hold a name or a folder. Please check them: {}", unclear.join(", ")));
    }
    Ok((out, notes))
}

/// The parts with this type, in small letters.
fn of_type(package: &Package, kind: &str) -> Result<BTreeSet<String>, String> {
    let types = package.part("[Content_Types].xml")?.unwrap_or_default();
    let mut out = BTreeSet::new();
    filter(&types, |e, _, _| {
        if attribute(e, "ContentType").is_some_and(|t| t == kind) {
            out.extend(attribute(e, "PartName").map(|p| p.trim_start_matches('/').to_lowercase()));
        }
        Do::Keep
    })?;
    Ok(out)
}

/// The id of the link to the pictures in the header and footer of a sheet.
fn header_pictures(xml: &str) -> Result<Option<String>, String> {
    let mut id = None;
    filter(xml, |e, _, _| {
        if local(e.name().as_ref()) == "legacyDrawingHF" {
            id = attribute(e, "id");
        }
        Do::Keep
    })?;
    Ok(id)
}

/// `unclear` gets the parts that Nivid cannot clean.
fn clean_package(package: &Package, deep: usize, notes: &mut Vec<String>, unclear: &mut Vec<String>) -> Result<Vec<u8>, String> {
    const DEEPEST: usize = 3;
    if deep > DEEPEST {
        return Err(UNUSUAL.into());
    }
    // Word links a drawing made by hand as if it were data.
    let ink = of_type(package, "application/inkml+xml")?;
    // Only parts that a link leads to are kept, because no one can see the others.
    // Names are compared in small letters, as Office does.
    let mut keep: BTreeSet<String> = BTreeSet::new();
    let mut gone: BTreeMap<String, Gone> = BTreeMap::new();
    let mut next = vec![String::new()];
    while let Some(part) = next.pop() {
        let all = links(package, &part)?;
        let has_comments = all.iter().any(|l| l.kind.ends_with("/comments"));
        let is_sheet = part.to_lowercase().contains("/worksheets/");
        // The boxes of the comments of a sheet.
        let header = if is_sheet && has_comments { header_pictures(&package.part(&part)?.unwrap_or_default())? } else { None };
        let is_box = |l: &Link| is_sheet && has_comments && l.kind.ends_with("/vmlDrawing") && header.as_ref() != Some(&l.id);
        let goes = |l: &Link| (is_personal(&l.kind) && !ink.contains(&l.target.to_lowercase())) || is_box(l);
        gone.insert(part.to_lowercase(), Gone(all.iter().filter(|l| goes(l)).map(|l| l.id.clone()).collect()));
        for l in all.into_iter().filter(|l| !goes(l)) {
            if keep.insert(l.target.to_lowercase()) {
                next.push(package.real_name(&l.target).unwrap_or(l.target));
            }
        }
    }
    let lists: BTreeMap<String, String> = keep.iter().cloned().chain([String::new()]).map(|p| (links_of(&p), p)).collect();
    let none = Gone::default();
    let mut out: Vec<(String, Vec<u8>)> = Vec::new();
    for (name, raw) in package.all()? {
        let small = name.to_lowercase();
        let raw = if name == "[Content_Types].xml" {
            let known = |part: &str| keep.contains(&part.trim_start_matches('/').to_lowercase());
            text(&name, raw, |x| filter(x, |e, _, _| if attribute(e, "PartName").is_some_and(|p| !known(&p)) { Do::Drop } else { Do::Keep }))?
        } else if let Some(part) = lists.get(&small) {
            text(&name, raw, |x| clean_links(x, gone.get(part).unwrap_or(&none), notes))?
        } else if !keep.contains(&small) {
            continue;
        } else if is_office(&small) {
            notes.push(format!("The document holds another Office file ({name}). Readers can open it. Please check what is in it."));
            match Package::open_any(&raw).and_then(|p| clean_package(&p, deep + 1, notes, unclear)) {
                Ok(clean) => clean,
                Err(_) => {
                    unclear.push(name.clone());
                    raw
                }
            }
        } else if small.ends_with(".xml") || small.ends_with(".vml") {
            text(&name, raw, |x| clean_xml(x, gone.get(&small).unwrap_or(&none)))?
        } else if let Some(clean) = clean_picture(&raw) {
            clean
        } else {
            // A font cannot name a person.
            if !small.ends_with(".odttf") {
                unclear.push(name.clone());
            }
            raw
        };
        out.push((name, raw));
    }
    pack(out.iter().map(|(n, r)| (n.as_str(), r.as_slice())))
}

/// The ids of the links of a part that go.
#[derive(Default)]
struct Gone(BTreeSet<String>);

fn text(name: &str, raw: Vec<u8>, change: impl FnOnce(&str) -> Result<String, String>) -> Result<Vec<u8>, String> {
    let s = String::from_utf8(raw).map_err(|_| format!("{name} is not in UTF-8. Open the file in Word, save it again and try once more."))?;
    // Some programs write a sign for the encoding before the first element.
    let new = change(s.strip_prefix('\u{feff}').unwrap_or(&s))?;
    if is_whole(&new) { Ok(new.into_bytes()) } else { Err(UNUSUAL.into()) }
}

fn clean_links(xml: &str, gone: &Gone, notes: &mut Vec<String>) -> Result<String, String> {
    static TARGET: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\bTarget\s*=\s*(?:"[^"]*"|'[^']*')"#).expect("valid pattern"));
    filter(xml, |e, tag, _| {
        let outside = attribute(e, "TargetMode").as_deref() == Some("External");
        if attribute(e, "Id").is_some_and(|id| gone.0.contains(&id)) || (outside && attribute(e, "Type").is_some_and(|k| is_personal(&k))) {
            return Do::Drop;
        }
        match attribute(e, "Target").filter(|t| outside && FOLDER.is_match(t)) {
            Some(t) => {
                notes.push(format!("A link led to a folder of this computer or network, and no longer does. Please check it: {t}"));
                Do::Tag(TARGET.replace(tag, "Target=\"about:blank\"").into_owned())
            }
            None => Do::Keep,
        }
    })
}

fn clean_xml(xml: &str, gone: &Gone) -> Result<String, String> {
    static IDS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\s(?:[\w.-]+:)?(?:rsid\w*|paraId|textId)\s*=\s*(?:"[^"]*"|'[^']*')"#).expect("valid pattern"));
    static NAMES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(\s(?:[\w.-]+:)?(?:name|descr|title|alt|href|src)\s*=\s*)(?:"([^"]*)"|'([^']*)')"#).expect("valid pattern"));
    static AUTHOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(\s[\w.-]+:(?:author|initials)\s*=\s*)(?:"[^"]*"|'[^']*')"#).expect("valid pattern"));
    static DATE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\s[\w.-]+:(?:date|dateUtc)\s*=\s*(?:"[^"]*"|'[^']*')"#).expect("valid pattern"));
    static SPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"xmlns:([\w.-]+)\s*=\s*["']http://(?:schemas\.openxmlformats\.org/officeDocument/2006|purl\.oclc\.org/ooxml/officeDocument)/relationships["']"#).expect("valid pattern"));
    // The prefix of the attributes that point to other parts. Office writes "r".
    let prefix: BTreeSet<&str> = SPACE.captures_iter(xml).filter_map(|c| c.get(1)).map(|m| m.as_str()).chain(["r"]).collect();
    let points = |a: &str| a.split_once(':').is_some_and(|(p, _)| prefix.contains(p));
    filter(xml, |e, tag, _| {
        let name = local(e.name().as_ref());
        // The look of an open mark stays when the officer types over it.
        if ELEMENTS.contains(&name.as_str()) || (name == "rStyle" && attribute(e, "val").as_deref() == Some(super::build::MARK_STYLE)) {
            return Do::Drop;
        }
        let mut new = std::borrow::Cow::Borrowed(tag);
        // It points to a part that is no longer there.
        if !gone.0.is_empty() && e.attributes().flatten().any(|a| points(a.key.as_ref()) && gone.0.contains(a.value.as_ref())) {
            if name != "pageSetup" {
                return Do::Drop;
            }
            static ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\s([\w.-]+:id)\s*=\s*(?:"[^"]*"|'[^']*')"#).expect("valid pattern"));
            new = ID.replace_all(tag, |c: &regex::Captures| if points(&c[1]) { String::new() } else { c[0].to_string() }).into_owned().into();
        }
        if tag.contains("rsid") || tag.contains("paraId") || tag.contains("textId") {
            new = IDS.replace_all(&new, "").into_owned().into();
        }
        // The person behind a tracked change. Word needs a name there.
        if tag.contains(":author") {
            new = DATE.replace_all(&AUTHOR.replace_all(&new, "$1\"Author\""), "").into_owned().into();
        }
        // Word writes the folder of a picture as its name or description.
        if FOLDER.is_match(tag) || tag.contains(":\\") {
            let is_folder = |c: &regex::Captures| FOLDER.is_match(&super::xml::unescape(c.get(2).or(c.get(3)).map_or("", |m| m.as_str())));
            new = NAMES.replace_all(&new, |c: &regex::Captures| if is_folder(c) { format!("{}\"\"", &c[1]) } else { c[0].to_string() }).into_owned().into();
        }
        if new == tag { Do::Keep } else { Do::Tag(new.into_owned()) }
    })
}

/// A PNG or JPEG picture without the text, time and camera data in it, and without anything
/// after its end. None: it is another kind, or it cannot be read.
fn clean_picture(raw: &[u8]) -> Option<Vec<u8>> {
    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
    if let Some(mut rest) = raw.strip_prefix(PNG) {
        let mut out = PNG.to_vec();
        loop {
            let size = u32::from_be_bytes(rest.get(..4)?.try_into().ok()?) as usize;
            // The size, the kind and the check sum take four bytes each.
            let chunk = rest.get(..size.checked_add(12)?)?;
            if ![b"tEXt", b"zTXt", b"iTXt", b"eXIf", b"tIME"].iter().any(|k| &chunk[4..8] == k.as_slice()) {
                out.extend_from_slice(chunk);
            }
            if &chunk[4..8] == b"IEND" {
                return Some(out);
            }
            rest = &rest[chunk.len()..];
        }
    }
    let mut rest = raw.strip_prefix(&[0xFF, 0xD8])?;
    let mut out = vec![0xFF, 0xD8];
    loop {
        let [0xFF, mark, ..] = *rest else { return None };
        match mark {
            // Some programs fill the space between two parts.
            0xFF => {
                rest = &rest[1..];
                continue;
            }
            0xD9 => {
                out.extend_from_slice(&[0xFF, 0xD9]);
                return Some(out);
            }
            _ => {}
        }
        let size = usize::from(u16::from_be_bytes(rest.get(2..4)?.try_into().ok()?));
        let mut end = size.checked_add(2)?;
        // The picture itself runs up to the next sign that is not part of it.
        if mark == 0xDA {
            let inside = |w: &[u8]| w[0] != 0xFF || matches!(w[1], 0x00 | 0xD0..=0xD7 | 0xFF);
            end += rest.get(end..)?.windows(2).position(|w| !inside(w))?;
        }
        let segment = rest.get(..end)?;
        // Camera data, Photoshop data, remarks, and the list of further pictures in the file.
        let is_list = mark == 0xE2 && segment[4..].starts_with(b"MPF");
        if !matches!(mark, 0xE1 | 0xED | 0xFE) && !is_list {
            out.extend_from_slice(segment);
        }
        rest = &rest[end..];
    }
}
