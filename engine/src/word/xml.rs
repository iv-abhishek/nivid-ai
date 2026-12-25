//! The few XML and package helpers that the Word reader and writer share.

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use std::collections::BTreeMap;
use std::io::{Cursor, Read, Write};
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

/// What to do with an element while a part is copied.
pub(super) enum Do {
    Keep,
    /// With everything in it.
    Drop,
    /// Write this in place of the opening tag.
    Tag(String),
}

/// Copies a part, with some elements left out. Everything else stays byte for byte.
/// `look` gets each element, its opening tag, and what follows it.
pub(super) fn filter<'a>(xml: &'a str, mut look: impl FnMut(&BytesStart, &'a str, &'a str) -> Do) -> Result<String, String> {
    let bad = |e: quick_xml::Error| e.to_string();
    let mut reader = Reader::from_str(xml);
    let (mut out, mut from) = (String::with_capacity(xml.len()), 0);
    loop {
        let at = reader.buffer_position() as usize;
        let event = reader.read_event().map_err(bad)?;
        let after = reader.buffer_position() as usize;
        let (e, open) = match &event {
            Event::Start(e) => (e, true),
            Event::Empty(e) => (e, false),
            Event::Eof => break,
            _ => continue,
        };
        let new = match look(e, &xml[at..after], &xml[after..]) {
            Do::Keep => continue,
            Do::Tag(t) => t,
            Do::Drop => {
                if open {
                    reader.read_to_end(e.name()).map_err(bad)?;
                }
                String::new()
            }
        };
        out += &xml[from..at];
        out += &new;
        from = if new.is_empty() { reader.buffer_position() as usize } else { after };
    }
    out += &xml[from..];
    Ok(out)
}

const NAMESPACES: [&str; 2] =
    ["http://schemas.openxmlformats.org/wordprocessingml/2006/main", "http://purl.oclc.org/ooxml/wordprocessingml/main"];

/// An element with its attributes and children. Only for small parts, not for the document itself.
#[derive(Debug, Default)]
pub struct Node {
    /// Without the prefix.
    pub name: String,
    attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
    text: String,
}

impl Node {
    pub fn parse(xml: &str) -> Result<Node, String> {
        let mut reader = Reader::from_str(xml);
        let mut open = vec![Node::default()];
        // No real part is nested like this. It stops a file made to fill the memory.
        const DEEPEST: usize = 500;
        loop {
            if open.len() > DEEPEST {
                return Err(UNUSUAL.into());
            }
            match reader.read_event().map_err(|e| e.to_string())? {
                Event::Start(e) => open.push(Node::of(&e)),
                Event::Empty(e) => {
                    let n = Node::of(&e);
                    open.last_mut().ok_or("no root")?.children.push(n);
                }
                Event::End(_) => {
                    let done = open.pop().ok_or("no root")?;
                    open.last_mut().ok_or("no root")?.children.push(done);
                }
                Event::Text(t) => open.last_mut().ok_or("no root")?.text += &t,
                Event::GeneralRef(r) => {
                    let raw = format!("&{};", &*r);
                    open.last_mut().ok_or("no root")?.text += &unescape(&raw);
                }
                Event::Eof => break,
                _ => {}
            }
        }
        if open.len() != 1 {
            return Err("an element is not closed".into());
        }
        open.pop().ok_or_else(|| "no root".into())
    }

    fn of(e: &BytesStart) -> Node {
        let attrs = e.attributes().flatten().map(|a| (local(a.key.as_ref()), unescape(&a.value))).collect();
        Node { name: local(e.name().as_ref()), attrs, ..Node::default() }
    }

    pub fn child(&self, name: &str) -> Option<&Node> {
        self.children.iter().find(|n| n.name == name)
    }

    pub fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Node> {
        self.children.iter().filter(move |n| n.name == name)
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }

    /// The words without the page numbers that Word fills in. `open`: whether each field that
    /// is open at this place is such a number.
    pub fn words_without_pages(&self, open: &mut Vec<bool>, out: &mut String) {
        let is_page = |code: &str| code.contains("PAGEREF");
        match (self.name.as_str(), self.attr("fldCharType")) {
            ("fldSimple", _) if self.attr("instr").is_some_and(is_page) => {}
            ("instrText", _) => {
                if let Some(last) = open.last_mut() {
                    *last |= is_page(&self.text);
                }
            }
            ("fldChar", Some("begin")) => open.push(false),
            ("fldChar", Some("end")) => drop(open.pop()),
            ("t" | "tab" | "br", _) if !open.contains(&true) => self.words(out),
            _ => self.children.iter().for_each(|c| c.words_without_pages(open, out)),
        }
    }

    /// The `val` of a child, which is how Word stores most settings.
    pub fn val(&self, child: &str) -> Option<&str> {
        self.child(child)?.attr("val")
    }

    /// The words of a comment, one line for each paragraph.
    pub fn words(&self, out: &mut String) {
        match self.name.as_str() {
            "t" => *out += &self.text,
            "tab" => out.push('\t'),
            "br" => out.push('\n'),
            "delText" | "instrText" => {}
            _ => self.children.iter().for_each(|c| c.words(out)),
        }
        if self.name == "p" {
            out.push('\n');
        }
    }
}

pub(super) fn local(name: &str) -> String {
    name.rsplit(':').next().unwrap_or("").to_string()
}

/// Whether every element of a part is closed.
pub(super) fn is_whole(xml: &str) -> bool {
    let mut reader = Reader::from_str(xml);
    let mut open = 0usize;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) if e.attributes().all(|a| a.is_ok()) => open += 1,
            Ok(Event::Empty(e)) if e.attributes().all(|a| a.is_ok()) => {}
            Ok(Event::Start(_) | Event::Empty(_)) | Err(_) => return false,
            Ok(Event::End(_)) => open = open.saturating_sub(1),
            Ok(Event::Eof) => return open == 0,
            Ok(_) => {}
        }
    }
}

/// The value of an attribute, whatever its prefix.
pub(super) fn attribute(e: &BytesStart, name: &str) -> Option<String> {
    e.attributes().flatten().find(|a| local(a.key.as_ref()) == name).map(|a| unescape(&a.value))
}

/// Word's own form for a file: every part packed anew, with no times and no other traces.
pub(super) fn pack<'a>(parts: impl IntoIterator<Item = (&'a str, &'a [u8])>) -> Result<Vec<u8>, String> {
    let mut to = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, raw) in parts {
        to.start_file(name, SimpleFileOptions::default()).map_err(|e| e.to_string())?;
        to.write_all(raw).map_err(|e| e.to_string())?;
    }
    Ok(to.finish().map_err(|e| e.to_string())?.into_inner())
}

pub fn unescape(s: &str) -> String {
    quick_xml::escape::unescape(s).map_or_else(|_| s.to_string(), |c| c.into_owned())
}

pub const UNUSUAL: &str = "The file has an unusual form that Nivid cannot read safely. Open it in Word, save it again as .docx and try once more.";

/// The prefix that a part uses for Word's own elements, such as "w:", and their namespace.
/// None: there is no element, or it has no prefix. Its attributes could not be written then.
pub fn prefix(xml: &str) -> Option<(String, &'static str)> {
    let mut reader = Reader::from_str(xml);
    loop {
        let e = match reader.read_event().ok()? {
            Event::Start(e) | Event::Empty(e) => e,
            Event::Eof => return None,
            _ => continue,
        };
        let own = e.name().into_inner().split_once(':')?.0.to_string();
        return e.attributes().flatten().find_map(|a| {
            let space = NAMESPACES.into_iter().find(|n| *n == a.value.as_ref())?;
            let name = a.key.as_ref().strip_prefix("xmlns")?.trim_start_matches(':').to_string();
            (name == own).then_some((name + ":", space))
        });
    }
}

/// The parts of a Word file. Parts that are not changed are copied as they are, still packed.
pub struct Package {
    bytes: Vec<u8>,
}

/// No text part of a real bid document comes near this. It stops a file made to fill the memory.
const LARGEST_PART: u64 = 200 * 1024 * 1024;

impl Package {
    /// The document itself. It must not be a template, and must not be able to hold macros.
    pub fn open(bytes: &[u8]) -> Result<Package, String> {
        let p = Package::open_any(bytes)?;
        let types = p.part("[Content_Types].xml")?.unwrap_or_default();
        if ["macroEnabled.main+xml", "macroEnabledTemplate.main+xml", "wordprocessingml.template.main+xml"].iter().any(|t| types.contains(t)) {
            return Err("This file is a template or can hold macros. Open it in Word and save it as .docx first.".into());
        }
        Ok(p)
    }

    /// Any Office file, such as a sheet in the document.
    pub(super) fn open_any(bytes: &[u8]) -> Result<Package, String> {
        let bad = || "This is not a .docx file that Nivid can read. Open it in Word and save it as .docx, without a password.".to_string();
        ZipArchive::new(Cursor::new(bytes)).map_err(|_| bad())?;
        let p = Package { bytes: bytes.to_vec() };
        if p.part("[Content_Types].xml")?.is_none() { Err(bad()) } else { Ok(p) }
    }

    /// The name of a part as it is in the file, where only small and large letters differ.
    pub(super) fn real_name(&self, name: &str) -> Option<String> {
        let zip = ZipArchive::new(Cursor::new(&self.bytes)).ok()?;
        zip.file_names().filter_map(|n| Some(n.ok()?.into_owned())).find(|n| n.eq_ignore_ascii_case(name))
    }

    /// Every part with its name, unpacked.
    pub(super) fn all(&self) -> Result<Vec<(String, Vec<u8>)>, String> {
        let mut zip = ZipArchive::new(Cursor::new(&self.bytes)).map_err(|e| e.to_string())?;
        let names: Vec<String> = (0..zip.len()).filter_map(|i| Some(zip.by_index_raw(i).ok()?.name().ok()?.into_owned())).filter(|n| !n.ends_with('/')).collect();
        names.into_iter().map(|n| Ok((n.clone(), self.raw(&n)?.ok_or(UNUSUAL)?))).collect()
    }

    fn raw(&self, name: &str) -> Result<Option<Vec<u8>>, String> {
        let mut zip = ZipArchive::new(Cursor::new(&self.bytes)).map_err(|e| e.to_string())?;
        let Ok(file) = zip.by_name(name) else { return Ok(None) };
        let mut raw = Vec::new();
        file.take(LARGEST_PART + 1).read_to_end(&mut raw).map_err(|e| format!("{name}: {e}"))?;
        if raw.len() as u64 > LARGEST_PART {
            return Err(format!("{name} is too large to read."));
        }
        Ok(Some(raw))
    }

    pub fn part(&self, name: &str) -> Result<Option<String>, String> {
        let Some(raw) = self.raw(name)? else { return Ok(None) };
        let text = String::from_utf8(raw).map_err(|_| format!("{name} is not in UTF-8. Open the file in Word, save it again and try once more."))?;
        Ok(Some(text.strip_prefix('\u{feff}').map(str::to_string).unwrap_or(text)))
    }

    /// The file with some parts changed or added.
    pub fn with(&self, mut changed: BTreeMap<String, String>) -> Result<Vec<u8>, String> {
        let bad = |e: zip::result::ZipError| format!("The Word file could not be written: {e}");
        let mut from = ZipArchive::new(Cursor::new(&self.bytes)).map_err(bad)?;
        let mut to = ZipWriter::new(Cursor::new(Vec::new()));
        let put = |to: &mut ZipWriter<Cursor<Vec<u8>>>, name: &str, text: &str| {
            to.start_file(name, SimpleFileOptions::default()).map_err(bad)?;
            to.write_all(text.as_bytes()).map_err(|e| e.to_string())
        };
        for i in 0..from.len() {
            let file = from.by_index_raw(i).map_err(bad)?;
            let name = file.name().map_err(bad)?.into_owned();
            match changed.remove(&name) {
                Some(text) => put(&mut to, &name, &text)?,
                None => to.raw_copy_file(file).map_err(bad)?,
            }
        }
        for (name, text) in &changed {
            put(&mut to, name, text)?;
        }
        Ok(to.finish().map_err(bad)?.into_inner())
    }
}

/// One link from a part to another.
pub struct Link {
    pub id: String,
    pub kind: String,
    pub target: String,
}

/// The file that lists the links of a part.
pub fn links_of(part: &str) -> String {
    let (dir, name) = part.rsplit_once('/').unwrap_or(("", part));
    if dir.is_empty() { format!("_rels/{name}.rels") } else { format!("{dir}/_rels/{name}.rels") }
}

/// The links of a part, with full part names. Links to the web are left out.
pub fn links(package: &Package, part: &str) -> Result<Vec<Link>, String> {
    let Some(xml) = package.part(&links_of(part))? else { return Ok(Vec::new()) };
    let root = Node::parse(&xml)?;
    let read = |n: &Node| {
        let inside = n.attr("TargetMode") != Some("External");
        inside.then_some(())?;
        Some(Link { id: n.attr("Id").unwrap_or("").to_string(), kind: n.attr("Type")?.to_string(), target: full_name(part, n.attr("Target")?) })
    };
    Ok(root.children.iter().flat_map(|r| &r.children).filter_map(read).collect())
}

/// The full name of a part that `part` links to.
fn full_name(part: &str, target: &str) -> String {
    let dir = part.rsplit_once('/').map_or("", |(d, _)| d);
    let mut path: Vec<&str> = if target.starts_with('/') { Vec::new() } else { dir.split('/').filter(|s| !s.is_empty()).collect() };
    for step in target.split('/').filter(|s| !s.is_empty() && *s != ".") {
        if step == ".." {
            path.pop();
        } else {
            path.push(step);
        }
    }
    path.join("/")
}

#[cfg(test)]
mod tests {
    use super::is_whole;

    #[test]
    fn a_part_that_is_cut_or_mixed_up_is_not_whole() {
        assert!(is_whole(r#"<?xml version="1.0"?><a><b c="1"/>words</a>"#));
        for bad in ["<a><b></a>", "<a>", "<a><b", r#"<a><b c="1" c="2"/></a>"#] {
            assert!(!is_whole(bad), "{bad}");
        }
    }
}
