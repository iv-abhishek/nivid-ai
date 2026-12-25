//! Makes a Word file from a draft. All looks are in the styles of the built-in template, and
//! the numbers of headings are Word's own. The words are those of the draft.

use super::write::{P, escape};
use super::xml::pack;
use crate::draft::{Draft, DraftSection, Reference, Templates};
use crate::{Data, Profile, marks_in};
use std::collections::BTreeMap;
use std::ops::Range;

const STYLES: &str = include_str!("template/styles.xml");
const NUMBERING: &str = include_str!("template/numbering.xml");
const SETTINGS: &str = include_str!("template/settings.xml");
const WATERMARK: &str = include_str!("template/watermark.xml");
/// The style of a mark that shows what is still open. The publish copy is made without it.
pub(super) const MARK_STYLE: &str = "NividMark";

/// In twentieths of a point: an A4 page with margins of 2 cm, and the width between them.
const PAGE: &str = "<w:pgSz w:w=\"11906\" w:h=\"16838\"/><w:pgMar w:top=\"1418\" w:right=\"1134\" w:bottom=\"1134\" w:left=\"1134\" w:header=\"567\" w:footer=\"567\" w:gutter=\"0\"/>";
const WIDTH: usize = 9638;

const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PIC: &str = "http://schemas.openxmlformats.org/drawingml/2006/picture";
const SPACES: [(&str, &str); 7] = [
    ("w", "http://schemas.openxmlformats.org/wordprocessingml/2006/main"),
    ("r", REL),
    ("wp", "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing"),
    ("a", "http://schemas.openxmlformats.org/drawingml/2006/main"),
    ("pic", PIC),
    ("v", "urn:schemas-microsoft-com:vml"),
    ("o", "urn:schemas-microsoft-com:office:office"),
];

/// The draft as a Word file, without comments. `logo` holds the picture that the profile names.
pub fn from_draft(data: &Data, t: &Templates, d: &Draft, who: Option<&Profile>, logo: Option<&[u8]>) -> Result<Vec<u8>, String> {
    if let Some(why) = &d.not_covered {
        return Err(why.clone());
    }
    let numbers = d.sections().map(|s| s.number.as_str()).filter(|n| !n.is_empty());
    let places = numbers.enumerate().map(|(i, n)| (n, i + 1)).collect();
    let mut w = Writer { data, places, body: String::new() };
    w.document(d, who);

    let mut parts = Parts::default();
    let mut ends = String::new();
    let logo = logo.map(Logo::read).transpose()?;
    if let Some(xml) = header(who, logo.as_ref()) {
        parts.add("header", "header1.xml", root("hdr", &xml));
        ends += "<w:headerReference w:type=\"default\" r:id=\"rIdheader1\"/>";
    }
    parts.add("footer", "footer1.xml", root("ftr", &footer(t, who)));
    ends += "<w:footerReference w:type=\"default\" r:id=\"rIdfooter1\"/>";
    parts.add("styles", "styles.xml", one_line(STYLES));
    parts.add("numbering", "numbering.xml", one_line(NUMBERING));
    parts.add("settings", "settings.xml", one_line(SETTINGS));
    let body = format!("<w:body>{}<w:sectPr>{ends}{PAGE}</w:sectPr></w:body>", w.body);
    parts.file(root("document", &body), logo.as_ref())
}

fn root(name: &str, inside: &str) -> String {
    let spaces: String = SPACES.iter().map(|(p, s)| format!(" xmlns:{p}=\"{s}\"")).collect();
    format!("<w:{name}{spaces}>{inside}</w:{name}>").replace(P, "w:")
}

fn paragraph(style: &str, inside: &str) -> String {
    format!("<w:p><w:pPr><w:pStyle w:val=\"{style}\"/></w:pPr>{inside}</w:p>")
}

/// Text with its line breaks.
fn run(text: &str) -> String {
    let lines: Vec<String> = text.replace("\r\n", "\n").replace('\r', "\n").lines().map(|l| super::write::run(l, false)).collect();
    lines.join("<w:r><w:br/></w:r>")
}

/// The text, unless there are no words in it.
fn filled(s: &Option<String>) -> Option<&str> {
    s.as_deref().map(str::trim).filter(|s| !s.is_empty())
}

// ---------- the text ----------

struct Writer<'a> {
    data: &'a Data,
    /// The number of a section -> its place among the headings, which names its bookmarks.
    places: BTreeMap<&'a str, usize>,
    body: String,
}

impl Writer<'_> {
    fn document(&mut self, d: &Draft, who: Option<&Profile>) {
        let mut signatures = who.map(Profile::signature_lines).unwrap_or_default();
        for p in &d.parts {
            // The document's title comes before the first part, as in the draft.
            let mut heading = (!p.number.is_empty()).then_some(&p.title);
            for s in &p.sections {
                if !s.number.is_empty()
                    && let Some(title) = heading.take()
                {
                    self.body += &paragraph("Heading1", &run(title));
                }
                // The purchaser signs before the schedules and the forms.
                if s.number.contains(' ') {
                    self.sign(std::mem::take(&mut signatures));
                }
                self.section(s, d);
            }
        }
        self.sign(signatures);
    }

    fn sign(&mut self, blocks: Vec<Vec<String>>) {
        for lines in blocks.iter().filter(|b| !b.is_empty()) {
            let runs: Vec<String> = lines.iter().map(|l| run(l)).collect();
            self.body += &paragraph("SignatureBlock", &runs.join("<w:r><w:br/></w:r>"));
        }
    }

    fn section(&mut self, s: &DraftSection, d: &Draft) {
        let title = self.words(&s.title, &[]);
        self.body += &match s.number.as_str() {
            "" => paragraph("Title", &title),
            n => {
                let style = match n.split_once(' ') {
                    Some(("Schedule", _)) => "ScheduleHeading",
                    Some(_) => "AnnexureHeading",
                    None if n.contains('.') => "Heading2",
                    None => "ShortHeading",
                };
                let place = self.places.get(n).copied().unwrap_or(0);
                paragraph(style, &bookmarked(place, &title))
            }
        };
        let text = s.body.len().saturating_sub(s.entries);
        for (n, line) in s.body[..text].iter().enumerate() {
            let links: Vec<&Reference> = s.links.iter().filter(|l| l.paragraph == n).collect();
            self.body += &if line.starts_with('|') { self.table(line) } else { paragraph("BodyText", &self.words(line, &links)) };
        }
        if s.entries > 0 {
            let to = d.sections().filter_map(|s| self.places.get(s.number.as_str()));
            self.body += &contents(&s.title, s.body[text..].iter().zip(to));
        }
    }

    /// Runs for some words, with links, and with the look of an open mark where one stands.
    fn words(&self, text: &str, links: &[&Reference]) -> String {
        let marks = marks_in(self.data, text).into_iter().map(|at| (at, None));
        let links = links.iter().map(|l| (l.at.clone(), self.places.get(l.to.as_str())));
        let mut special: Vec<(Range<usize>, Option<&usize>)> = links.chain(marks).collect();
        special.sort_by_key(|(at, _)| at.start);
        let mut out = String::new();
        let mut from = 0;
        for (at, to) in special {
            if at.start < from {
                continue;
            }
            if at.start > from {
                out += &run(&text[from..at.start]);
            }
            let words = &text[at.clone()];
            out += &match to {
                Some(n) => field(&format!("REF {} \\r \\h", reference(*n)), words),
                None => format!("<w:r><w:rPr><w:rStyle w:val=\"{MARK_STYLE}\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>", escape(words)),
            };
            from = at.end;
        }
        if from < text.len() {
            out += &run(&text[from..]);
        }
        out
    }

    /// A table from its lines in the draft, and the small paragraph that keeps two tables apart.
    fn table(&self, lines: &str) -> String {
        let cells = |l: &str| l.trim().trim_matches('|').split('|').map(|c| c.trim().to_string()).collect::<Vec<_>>();
        // The second line is only the frame of the table in plain text.
        let rows: Vec<Vec<String>> = lines.lines().enumerate().filter(|(n, _)| *n != 1).map(|(_, l)| cells(l)).collect();
        let columns = rows.first().map_or(0, Vec::len);
        // A short column, such as a number, takes less room.
        let longest = |c: usize| rows.iter().filter_map(|r| r.get(c)).map(|s| s.chars().count()).max().unwrap_or(0);
        let shares: Vec<usize> = (0..columns).map(|c| longest(c).clamp(6, 30)).collect();
        let whole: usize = shares.iter().sum::<usize>().max(1);
        let widths: Vec<usize> = shares.iter().map(|s| WIDTH * s / whole).collect();
        let grid: String = widths.iter().map(|w| format!("<w:gridCol w:w=\"{w}\"/>")).collect();
        let cell = |(w, words): (&usize, &String)| {
            let inside = if words.is_empty() { String::new() } else { self.words(words, &[]) };
            format!("<w:tc><w:tcPr><w:tcW w:w=\"{w}\" w:type=\"dxa\"/></w:tcPr>{}</w:tc>", paragraph("TableText", &inside))
        };
        let row = |(n, r): (usize, &Vec<String>)| {
            let head = if n == 0 { "<w:tblHeader/>" } else { "" };
            format!("<w:tr><w:trPr><w:cantSplit/>{head}</w:trPr>{}</w:tr>", widths.iter().zip(r).map(cell).collect::<String>())
        };
        let rows: String = rows.iter().enumerate().map(row).collect();
        let look = "<w:tblLook w:val=\"0020\" w:firstRow=\"1\" w:lastRow=\"0\" w:firstColumn=\"0\" w:lastColumn=\"0\" w:noHBand=\"1\" w:noVBand=\"1\"/>";
        let settings = format!("<w:tblStyle w:val=\"NividTable\"/><w:tblW w:w=\"{WIDTH}\" w:type=\"dxa\"/><w:tblLayout w:type=\"fixed\"/>{look}");
        format!("<w:tbl><w:tblPr>{settings}</w:tblPr><w:tblGrid>{grid}</w:tblGrid>{rows}</w:tbl>{}", paragraph("TableText", ""))
    }
}

/// A heading with two bookmarks. Word makes new ones for its contents list, and the references
/// must not lose theirs.
fn bookmarked(place: usize, inside: &str) -> String {
    let marks = [(2 * place, toc(place)), (2 * place + 1, reference(place))];
    let starts: String = marks.iter().map(|(id, name)| format!("<w:bookmarkStart w:id=\"{id}\" w:name=\"{name}\"/>")).collect();
    let ends: String = marks.iter().map(|(id, _)| format!("<w:bookmarkEnd w:id=\"{id}\"/>")).collect();
    starts + inside + &ends
}

/// Word itself uses names like these two, and hides them from the user.
fn toc(n: usize) -> String {
    format!("_Toc{}", 900_000_000 + n)
}

fn reference(n: usize) -> String {
    format!("_Ref{}", 900_000_000 + n)
}

/// A field with its result filled in.
fn field(code: &str, shown: &str) -> String {
    format!("<w:fldSimple w:instr=\" {code} \">{}</w:fldSimple>", run(shown))
}

/// The contents list, in the frame that gives it Word's own "Update Table" button.
fn contents<'a>(title: &str, entries: impl Iterator<Item = (&'a String, &'a usize)>) -> String {
    let sign = |kind: &str| format!("<w:r><w:fldChar w:fldCharType=\"{kind}\"/></w:r>");
    let code = "<w:r><w:instrText xml:space=\"preserve\"> TOC \\o \"2-2\" \\h \\z \\u </w:instrText></w:r>";
    let mut start = format!("{}{code}{}", sign("begin"), sign("separate"));
    let mut lines = String::new();
    for (words, to) in entries {
        let link = format!("<w:hyperlink w:anchor=\"{}\" w:history=\"1\">{}</w:hyperlink>", toc(*to), run(words));
        lines += &paragraph("TOC2", &(std::mem::take(&mut start) + &link));
    }
    let end = paragraph("BodyText", &sign("end"));
    format!("<w:sdt><w:sdtPr><w:alias w:val=\"{}\"/><w:docPartObj><w:docPartGallery w:val=\"Table of Contents\"/><w:docPartUnique/></w:docPartObj></w:sdtPr><w:sdtContent>{lines}{end}</w:sdtContent></w:sdt>", escape(title))
}

// ---------- header and footer ----------

/// None: the profile asks for nothing at the top of the page.
fn header(who: Option<&Profile>, logo: Option<&Logo>) -> Option<String> {
    let mut lines: Vec<String> = logo.map(Logo::drawing).into_iter().collect();
    lines.extend(who.and_then(|w| filled(&w.header)).map(run));
    if let Some(words) = who.and_then(|w| filled(&w.watermark)) {
        // It floats behind the page, so it takes no line of its own beside others.
        match lines.first_mut() {
            Some(first) => first.insert_str(0, &watermark(words)),
            None => lines.push(watermark(words)),
        }
    }
    (!lines.is_empty()).then(|| lines.iter().map(|l| paragraph("Header", l)).collect())
}

fn watermark(words: &str) -> String {
    // In points. A long text gets lower letters, so that it stays on the page.
    let letters = words.chars().count().max(1);
    let width = (letters * 60).clamp(120, 520);
    let height = (width * 5 / 3 / letters).clamp(24, 130);
    one_line(WATERMARK).replace("{width}", &width.to_string()).replace("{height}", &height.to_string()).replace("{text}", &escape(&words.replace(['\r', '\n'], " ")))
}

fn footer(t: &Templates, who: Option<&Profile>) -> String {
    let (before, between, after) = t.page_words().unwrap_or_default();
    let words = |s: &str| if s.is_empty() { String::new() } else { run(s) };
    let page = [words(before), field("PAGE", "1"), words(between), field("NUMPAGES", "1"), words(after)].concat();
    let own = who.and_then(|w| filled(&w.footer)).map(run);
    own.into_iter().chain([page]).map(|l| paragraph("Footer", &l)).collect()
}

struct Logo<'a> {
    raw: &'a [u8],
    name: &'static str,
    /// In pixels.
    wide: u32,
    high: u32,
}

impl Logo<'_> {
    fn read(raw: &[u8]) -> Result<Logo<'_>, String> {
        let (name, size) = if raw.starts_with(b"\x89PNG") { ("logo.png", png_size(raw)) } else { ("logo.jpeg", jpeg_size(raw)) };
        match size {
            Some((wide, high)) if wide > 0 && high > 0 => Ok(Logo { raw, name, wide, high }),
            _ => Err("The size of the logo cannot be read. Save it again as a PNG or JPEG file.".into()),
        }
    }

    /// The picture, as large as the space for it allows, in its own shape.
    fn drawing(&self) -> String {
        // In Word's unit: 360000 to a centimetre.
        const LARGEST: (f64, f64) = (2_520_000.0, 648_000.0);
        let (wide, high) = (f64::from(self.wide), f64::from(self.high));
        let scale = (LARGEST.0 / wide).min(LARGEST.1 / high);
        let (cx, cy) = (((wide * scale) as u64).max(1), ((high * scale) as u64).max(1));
        let shape = format!("<a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom>");
        let fill = "<a:blip r:embed=\"rIdlogo\"/><a:stretch><a:fillRect/></a:stretch>";
        let picture = format!("<pic:pic><pic:nvPicPr><pic:cNvPr id=\"1\" name=\"Logo\"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill>{fill}</pic:blipFill><pic:spPr>{shape}</pic:spPr></pic:pic>");
        let inside = format!("<wp:extent cx=\"{cx}\" cy=\"{cy}\"/><wp:docPr id=\"1\" name=\"Logo\" descr=\"Logo\"/><a:graphic><a:graphicData uri=\"{PIC}\">{picture}</a:graphicData></a:graphic>");
        format!("<w:r><w:drawing><wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\">{inside}</wp:inline></w:drawing></w:r>")
    }
}

fn png_size(raw: &[u8]) -> Option<(u32, u32)> {
    let number = |at: usize| Some(u32::from_be_bytes(raw.get(at..at + 4)?.try_into().ok()?));
    Some((number(16)?, number(20)?))
}

fn jpeg_size(raw: &[u8]) -> Option<(u32, u32)> {
    let number = |at: usize| Some(u32::from(u16::from_be_bytes(raw.get(at..at + 2)?.try_into().ok()?)));
    let mut at = 2;
    loop {
        match (raw.get(at)?, raw.get(at + 1)?) {
            // Some programs fill the space between two parts.
            (0xFF, 0xFF) => at += 1,
            // The start of a picture, in any of its forms, gives its height and width.
            (0xFF, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF) => return Some((number(at + 7)?, number(at + 5)?)),
            (0xFF, 0xDA) => return None,
            (0xFF, _) => at += 2 + number(at + 2)? as usize,
            _ => return None,
        }
    }
}

// ---------- the package ----------

/// The parts beside the main one: the kind of link, the name and the text.
#[derive(Default)]
struct Parts(Vec<(&'static str, &'static str, String)>);

impl Parts {
    fn add(&mut self, kind: &'static str, name: &'static str, xml: String) {
        self.0.push((kind, name, xml));
    }

    fn file(self, document: String, logo: Option<&Logo>) -> Result<Vec<u8>, String> {
        const TYPE: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml";
        const SITE: &str = "http://schemas.openxmlformats.org/package/2006";
        let link = |id: &str, kind: &str, target: &str| format!("<Relationship Id=\"{id}\" Type=\"{REL}/{kind}\" Target=\"{target}\"/>");
        let list = |links: &str| format!("<Relationships xmlns=\"{SITE}/relationships\">{links}</Relationships>");
        let by_ending = |ending: &str, kind: &str| format!("<Default Extension=\"{ending}\" ContentType=\"{kind}\"/>");
        let mut types = by_ending("rels", "application/vnd.openxmlformats-package.relationships+xml") + &by_ending("xml", "application/xml");
        types.extend(logo.map(|l| if l.name.ends_with("png") { by_ending("png", "image/png") } else { by_ending("jpeg", "image/jpeg") }));
        types += &format!("<Override PartName=\"/word/document.xml\" ContentType=\"{TYPE}.document.main+xml\"/>");
        types.extend(self.0.iter().map(|(kind, name, _)| format!("<Override PartName=\"/word/{name}\" ContentType=\"{TYPE}.{kind}+xml\"/>")));
        let links: String = self.0.iter().map(|(kind, name, _)| link(&format!("rId{}", name.trim_end_matches(".xml")), kind, name)).collect();

        let mut parts: Vec<(String, Vec<u8>)> = Vec::new();
        let mut put = |name: &str, xml: &str| parts.push((name.into(), format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n{xml}").into_bytes()));
        put("[Content_Types].xml", &format!("<Types xmlns=\"{SITE}/content-types\">{types}</Types>"));
        put("_rels/.rels", &list(&link("rId1", "officeDocument", "word/document.xml")));
        put("word/document.xml", &document);
        put("word/_rels/document.xml.rels", &list(&links));
        if let Some(l) = logo {
            put("word/_rels/header1.xml.rels", &list(&link("rIdlogo", "image", &format!("media/{}", l.name))));
        }
        self.0.iter().for_each(|(_, name, xml)| put(&format!("word/{name}"), xml));
        parts.extend(logo.map(|l| (format!("word/media/{}", l.name), l.raw.to_vec())));
        pack(parts.iter().map(|(n, x)| (n.as_str(), x.as_slice())))
    }
}

/// The template files have line breaks for the reader, and these differ between systems.
fn one_line(xml: &str) -> String {
    xml.lines().collect()
}
