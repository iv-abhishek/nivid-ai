//! Takes things out of a Word file: Nivid's own comments and pages for the next round and the
//! final draft, and all comments and personal or machine data for the publish copy.
//! The words of the document stay as they are.

use super::read::{Document, own_pages};
use super::round::{Change, ChangeKind};
use super::write::MARK;
use super::xml::{Do, UNUSUAL, Package, attribute, filter, full_name, links, links_of, local, pack};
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

/// A part without the comments that `gone` names, Nivid's marks and Nivid's pages.
fn without(xml: &str, prefix: &str, gone: &dyn Fn(&str) -> bool) -> Result<String, String> {
    let mut marks: HashSet<String> = HashSet::new();
    filter(xml, |e, tag, after| {
        let name = local(e.name().as_ref());
        let drop = match name.as_str() {
            "sdt" => own_pages(prefix, after).is_some(),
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
}

/// Looks for open tracked changes, hidden text, and fields that can show a name or a folder.
pub(super) fn scan(doc: &Document) -> Result<Seen, String> {
    static FIELD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)^\s*(?:AUTHOR|LASTSAVEDBY|USERNAME|USERINITIALS|USERADDRESS|FILENAME|TEMPLATE)\b|[A-Z]:\\|\\\\\\\\\w|file:"#).expect("valid pattern"));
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
                // The same text once more, for old versions of Word.
                "Fallback" if start => {
                    reader.read_to_end(e.name()).map_err(|e| e.to_string())?;
                }
                "r" if start => runs.push(false),
                "vanish" if !matches!(attribute(e, "val").as_deref(), Some("0" | "false" | "off")) => runs.iter_mut().last().into_iter().for_each(|r| *r = true),
                "fldSimple" => fields.extend(attribute(e, "instr").filter(|i| FIELD.is_match(i))),
                "instrText" if start => fields.extend(Some(super::xml::unescape(&reader.read_text(e.name()).map_err(|e| e.to_string())?)).filter(|i| FIELD.is_match(i))),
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
    seen.notes.extend(fields.iter().map(|f| format!("A field in the text can show a name or a folder of this computer. Please check it: {}", short(f))));
    Ok(seen)
}

// ---------- personal and machine data ----------

/// The last part of the link types that lead to personal or machine data, or that only serve editing.
const PERSONAL: [&str; 24] = [
    "core-properties", "extended-properties", "custom-properties", "thumbnail", "classificationlabels", "customXml", "customXmlProps", "people", "comments",
    "commentsExtended", "commentsIds", "commentsExtensible", "printerSettings", "attachedTemplate", "mailMergeSource", "mailMergeHeaderSource", "recipientData",
    "glossaryDocument", "keyMapCustomizations", "attachedToolbars", "webextensiontaskpanes", "webextension", "origin", "userXmlData",
];

/// Elements that hold such data, or that point to a part that goes.
const ELEMENTS: [&str; 16] = [
    "rsids", "rsid", "docVars", "docId", "attachedTemplate", "mailMerge", "dataBinding", "printerSettings", "permStart", "permEnd", "commentRangeStart", "commentRangeEnd",
    "commentReference", "attachedSchema", "documentTasks", "savePreviewPicture",
];

/// The folder of a computer or of a network.
static FOLDER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(?:file:|[a-z]:[\\/]|\\\\|/(?:users|home|volumes)/)").expect("valid pattern"));

fn is_personal(kind: &str) -> bool {
    kind.rsplit('/').next().is_some_and(|k| PERSONAL.contains(&k))
}

/// An embedded Office file, which has data of its own.
fn is_office(name: &str) -> bool {
    [".xlsx", ".docx", ".pptx", ".xlsm", ".docm", ".pptm", ".xlsb"].iter().any(|e| name.to_lowercase().ends_with(e))
}

fn is_picture(name: &str) -> bool {
    [".png", ".jpg", ".jpeg"].iter().any(|e| name.to_lowercase().ends_with(e))
}

/// A Word file with nothing about the people and the computers that made it, and notes on what
/// Nivid cannot clean.
pub(super) fn clean(file: &[u8]) -> Result<(Vec<u8>, Vec<String>), String> {
    let mut notes = Vec::new();
    let out = clean_package(&Package::open(file)?, 0, &mut notes)?;
    Ok((out, notes))
}

fn clean_package(package: &Package, deep: usize, notes: &mut Vec<String>) -> Result<Vec<u8>, String> {
    const DEEPEST: usize = 3;
    if deep > DEEPEST {
        return Err(UNUSUAL.into());
    }
    // Only parts that a link leads to are kept, because no one can see the others.
    let mut keep: BTreeSet<String> = BTreeSet::new();
    let mut next = vec![String::new()];
    while let Some(part) = next.pop() {
        for l in links(package, &part)?.into_iter().filter(|l| !is_personal(&l.kind)) {
            if keep.insert(l.target.clone()) {
                next.push(l.target);
            }
        }
    }
    let lists: BTreeMap<String, String> = keep.iter().cloned().chain([String::new()]).map(|p| (links_of(&p), p)).collect();
    let mut out: Vec<(String, Vec<u8>)> = Vec::new();
    for (name, raw) in package.all()? {
        let raw = if name == "[Content_Types].xml" {
            let known = |part: &str| keep.contains(part.trim_start_matches('/'));
            text(&name, raw, |x| filter(x, |e, _, _| if attribute(e, "PartName").is_some_and(|p| !known(&p)) { Do::Drop } else { Do::Keep }))?
        } else if let Some(part) = lists.get(&name) {
            text(&name, raw, |x| clean_links(x, part, notes))?
        } else if !keep.contains(&name) {
            continue;
        } else if is_office(&name) {
            notes.push(format!("The document holds another Office file ({name}). Readers can open it. Please check what is in it."));
            clean_package(&Package::open(&raw)?, deep + 1, notes)?
        } else if is_picture(&name) {
            clean_picture(&raw).unwrap_or(raw)
        } else if name.to_lowercase().ends_with(".xml") {
            text(&name, raw, clean_xml)?
        } else {
            if name.to_lowercase().ends_with(".bin") {
                notes.push(format!("The document holds an object that Nivid cannot look into ({name}). Please check it."));
            }
            raw
        };
        out.push((name, raw));
    }
    pack(out.iter().map(|(n, r)| (n.as_str(), r.as_slice())))
}

fn text(name: &str, raw: Vec<u8>, change: impl FnOnce(&str) -> Result<String, String>) -> Result<Vec<u8>, String> {
    let s = String::from_utf8(raw).map_err(|_| format!("{name} is not in UTF-8. Open the file in Word, save it again and try once more."))?;
    change(&s).map(String::into_bytes)
}

fn clean_links(xml: &str, part: &str, notes: &mut Vec<String>) -> Result<String, String> {
    static TARGET: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\bTarget\s*=\s*(?:"[^"]*"|'[^']*')"#).expect("valid pattern"));
    filter(xml, |e, tag, _| {
        if attribute(e, "Type").is_some_and(|k| is_personal(&k)) {
            return Do::Drop;
        }
        let outside = attribute(e, "TargetMode").as_deref() == Some("External");
        match attribute(e, "Target").filter(|t| outside && FOLDER.is_match(t)) {
            Some(t) => {
                notes.push(format!("A link led to a folder of this computer or network, and no longer does. Please check it: {t}"));
                Do::Tag(TARGET.replace(tag, "Target=\"about:blank\"").into_owned())
            }
            None => {
                debug_assert!(outside || attribute(e, "Target").is_none_or(|t| !full_name(part, &t).is_empty()));
                Do::Keep
            }
        }
    })
}

fn clean_xml(xml: &str) -> Result<String, String> {
    static IDS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\s(?:[\w.-]+:)?(?:rsid\w*|paraId|textId)\s*=\s*(?:"[^"]*"|'[^']*')"#).expect("valid pattern"));
    static NAMES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(\s(?:name|descr|title)\s*=\s*)(?:"([^"]*)"|'([^']*)')"#).expect("valid pattern"));
    filter(xml, |e, tag, _| {
        let name = local(e.name().as_ref());
        if ELEMENTS.contains(&name.as_str()) {
            return Do::Drop;
        }
        let mut new = std::borrow::Cow::Borrowed(tag);
        if tag.contains("rsid") || tag.contains("paraId") || tag.contains("textId") {
            new = IDS.replace_all(tag, "").into_owned().into();
        }
        // Word writes the folder of a picture as its name or description.
        if name == "docPr" || name == "cNvPr" {
            let is_folder = |c: &regex::Captures| FOLDER.is_match(c.get(2).or(c.get(3)).map_or("", |m| m.as_str()));
            new = NAMES.replace_all(&new, |c: &regex::Captures| if is_folder(c) { format!("{}\"\"", &c[1]) } else { c[0].to_string() }).into_owned().into();
        }
        if new == tag { Do::Keep } else { Do::Tag(new.into_owned()) }
    })
}

/// A picture without the text, time and camera data in it. None: it cannot be read.
fn clean_picture(raw: &[u8]) -> Option<Vec<u8>> {
    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
    if raw.starts_with(PNG) {
        let mut out = PNG.to_vec();
        let mut rest = &raw[PNG.len()..];
        while !rest.is_empty() {
            let size = u32::from_be_bytes(rest.get(..4)?.try_into().ok()?) as usize;
            // The size, the kind and the check sum take four bytes each.
            let chunk = rest.get(..size.checked_add(12)?)?;
            if ![b"tEXt", b"zTXt", b"iTXt", b"eXIf", b"tIME"].iter().any(|k| &chunk[4..8] == k.as_slice()) {
                out.extend_from_slice(chunk);
            }
            rest = &rest[chunk.len()..];
        }
        return Some(out);
    }
    let mut rest = raw.strip_prefix(&[0xFF, 0xD8])?;
    let mut out = vec![0xFF, 0xD8];
    loop {
        let [0xFF, mark, ..] = *rest else { return None };
        // The picture itself starts here.
        if mark == 0xDA {
            out.extend_from_slice(rest);
            return Some(out);
        }
        let size = usize::from(u16::from_be_bytes(rest.get(2..4)?.try_into().ok()?));
        let segment = rest.get(..size.checked_add(2)?)?;
        // Camera data, Photoshop data and remarks.
        if !matches!(mark, 0xE1 | 0xED | 0xFE) {
            out.extend_from_slice(segment);
        }
        rest = &rest[segment.len()..];
    }
}
