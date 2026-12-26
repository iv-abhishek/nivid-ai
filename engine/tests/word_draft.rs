//! From the draft to a Word file (TASK-015a). Numbers follow the task's test table.
//! Every department, person and figure here is made up.

use nivid_engine::word::{self, Document, Options, Reviewed};
use nivid_engine::*;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

const TIERS: [f64; 5] = [0.7, 2.0, 4.0, 8.0, 40.0];
const OFFICER: &str = "Zorawar Quillfeather";
/// A one-pixel PNG.
const PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01,
    0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
    0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

struct Kit {
    data: Data,
    templates: Templates,
}

impl Kit {
    fn new() -> Kit {
        let data = Data::load(&dir()).unwrap();
        let templates = Templates::load(&data, &dir()).unwrap();
        Kit { data, templates }
    }

    fn draft(&self, p: &Value, who: Option<&Profile>) -> Draft {
        draft(&self.data, &self.templates, &serde_json::from_value(p.clone()).unwrap(), who).unwrap()
    }

    fn file(&self, d: &Draft) -> Vec<u8> {
        word::from_draft(&self.data, &self.templates, d, None, None).unwrap()
    }

    fn review(&self, p: &Value, file: &[u8]) -> Reviewed {
        let kind = p["document"]["type"].as_str();
        let project: Project = serde_json::from_value(p.clone()).unwrap();
        word::review(&self.data, file, &Options { kind, project: Some(&project), record: None }).unwrap()
    }
}

fn all_modules() -> Vec<String> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(dir().join("modules.json")).unwrap()).unwrap();
    v["modules"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap().to_string()).collect()
}

fn project(kind: &str, value: f64, channel: &str, modules: &[String]) -> Value {
    json!({"value_cr": value, "quantity": 120, "items": {"Item A": 120}, "warranty_months": 24, "delivery_days": 45, "modules": modules,
        "terms": {"rule_set": "central", "channel": channel, "method": "bid", "bid_date": "2026-12-23", "bid_validity_days": 60,
                  "emd_pct": 2, "pbg_pct": 4, "payment_days": 9, "ra": false, "main_place": "Town A"},
        "document": {"type": kind, "values": {"bid_title": "Supply of Item A & more"}}})
}

fn small(kind: &str, channel: &str) -> Value {
    let mut p = project(kind, 0.004, channel, &[]);
    p["small_purchase"] = json!(true);
    p["terms"]["method"] = json!("l1");
    p
}

/// Every tier, both types, on GeM and outside, with no module and with all.
fn all_projects() -> Vec<Value> {
    let mut out = Vec::new();
    for kind in ["goods", "turnkey"] {
        for channel in ["gem", "outside_gem"] {
            out.push(small(kind, channel));
            for value in TIERS {
                out.push(project(kind, value, channel, &[]));
                out.push(project(kind, value, channel, &all_modules()));
            }
        }
    }
    out
}

fn unzip(file: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let mut zip = ZipArchive::new(Cursor::new(file)).unwrap();
    (0..zip.len())
        .map(|i| {
            let mut f = zip.by_index(i).unwrap();
            let mut raw = Vec::new();
            f.read_to_end(&mut raw).unwrap();
            (f.name().unwrap().into_owned(), raw)
        })
        .collect()
}

fn part(file: &[u8], name: &str) -> String {
    String::from_utf8(unzip(file).remove(name).unwrap_or_else(|| panic!("no part {name}"))).unwrap()
}

fn main_part(file: &[u8]) -> String {
    part(file, "word/document.xml")
}

/// All text parts together, headers and footers too.
fn all_xml(file: &[u8]) -> String {
    unzip(file).into_iter().filter(|(n, _)| n.ends_with(".xml") || n.ends_with(".rels")).map(|(_, x)| String::from_utf8(x).unwrap()).collect()
}

fn edit(file: &[u8], change: impl Fn(&str) -> String) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, raw) in unzip(file) {
        zip.start_file(name.as_str(), SimpleFileOptions::default()).unwrap();
        let raw = if name == "word/document.xml" { change(&String::from_utf8(raw).unwrap()).into_bytes() } else { raw };
        zip.write_all(&raw).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn found(pattern: &str, xml: &str) -> Vec<String> {
    Regex::new(pattern).unwrap().captures_iter(xml).map(|c| c[1].to_string()).collect()
}

/// The lines with words. The line under a table's head is only there in plain text.
fn lines(text: &str) -> Vec<String> {
    text.lines().map(|l| l.trim_end().to_string()).filter(|l| !l.is_empty() && !l.starts_with("| ---")).collect()
}

// ---------- 1: the file is sound ----------

#[test]
fn t1_every_tier_type_and_channel_gives_a_sound_file() {
    let k = Kit::new();
    let mut tiers = BTreeSet::new();
    let by_hand = Regex::new(r"<w:(?:b|i|u|sz|color|jc|rFonts|highlight|shd|spacing|ind|numPr)[ />]").unwrap();
    for p in all_projects() {
        let d = k.draft(&p, None);
        tiers.insert(d.tier.clone());
        let file = k.file(&d);
        let parts = unzip(&file);
        let (xml, styles) = (main_part(&file), part(&file, "word/styles.xml"));
        // Every part has a type and a link, and every link has a part.
        let types = part(&file, "[Content_Types].xml");
        for name in parts.keys().filter(|n| n.starts_with("word/") && n.ends_with(".xml")) {
            assert!(types.contains(&format!("\"/{name}\"")), "{name} has no type");
        }
        for target in found(r#"Target="([^"]+)""#, &part(&file, "word/_rels/document.xml.rels")) {
            assert!(parts.contains_key(&format!("word/{target}")), "{target}");
        }
        let defined: BTreeSet<String> = found(r#"w:styleId="([^"]+)""#, &styles).into_iter().collect();
        for s in found(r#"<w:(?:pStyle|rStyle|tblStyle) w:val="([^"]+)""#, &xml) {
            assert!(defined.contains(&s), "style {s} is not defined");
        }
        let ids = found(r#"<w:bookmarkStart w:id="(\d+)""#, &xml);
        assert_eq!(ids.len(), ids.iter().collect::<BTreeSet<_>>().len());
        assert_eq!(ids, found(r#"<w:bookmarkEnd w:id="(\d+)""#, &xml));
        let names: BTreeSet<String> = found(r#"<w:bookmarkStart w:id="\d+" w:name="([^"]+)""#, &xml).into_iter().collect();
        assert_eq!(names.len(), ids.len());
        for a in found(r#"w:anchor="([^"]+)""#, &xml).into_iter().chain(found(r"REF (_Ref\d+)", &xml)) {
            assert!(names.contains(&a), "{a} leads nowhere");
        }
        // No look is set by hand: only the styles do that.
        assert!(!by_hand.is_match(&xml));
    }
    assert_eq!(tiers.into_iter().collect::<Vec<_>>(), ["T0", "T1", "T2", "T3", "T4", "T5"]);
}

#[test]
fn a_type_without_a_template_gives_no_file() {
    let k = Kit::new();
    let d = k.draft(&project("services", 2.0, "gem", &[]), None);
    let e = word::from_draft(&k.data, &k.templates, &d, None, None).unwrap_err();
    assert_eq!(Some(e), d.not_covered);
}

// ---------- 2 and 3: the same words and numbers, and references that lead to the right place ----------

#[test]
fn t2_our_reader_finds_the_words_headings_and_numbers_of_the_draft() {
    let k = Kit::new();
    for p in all_projects() {
        let d = k.draft(&p, None);
        let doc = Document::read(&k.file(&d)).unwrap();
        let (is, want) = (lines(doc.text()), lines(&d.text()));
        if let Some(n) = (0..want.len()).find(|n| is.get(*n) != Some(&want[*n])) {
            panic!("{} {} line {n}: {:?} is not {:?}", d.tier, d.kind, is.get(n), want[n]);
        }
        assert_eq!(is.len(), want.len());
    }
}

#[test]
fn t3_references_lead_to_the_section_they_name() {
    let k = Kit::new();
    let mut seen = 0;
    let links = Regex::new(r#"" REF (_Ref\d+) [^"]*">.*?<w:t[^>]*>([^<]*)</w:t>"#).unwrap();
    for p in all_projects() {
        let d = k.draft(&p, None);
        let xml = main_part(&k.file(&d));
        // The headings come in the order of the sections, each with its mark.
        let marks = found(r#"w:name="(_Ref\d+)""#, &xml);
        let numbers: Vec<&String> = d.sections().map(|s| &s.number).filter(|n| !n.is_empty()).collect();
        assert_eq!(marks.len(), numbers.len());
        let number_of: BTreeMap<&String, &String> = marks.iter().zip(numbers).collect();
        let shown: Vec<(String, String)> = links.captures_iter(&xml).map(|c| (c[1].to_string(), c[2].to_string())).collect();
        for (to, words) in &shown {
            assert_eq!(number_of[to], words, "{} {}", d.tier, d.kind);
        }
        let named: usize = d.sections().map(|s| s.refers_to.len()).sum();
        assert!(shown.len() >= named, "{} of {named} references are links", shown.len());
        seen += shown.len();
        // The contents lead to the same headings.
        let entries = found(r#"w:anchor="(_Toc\d+)""#, &xml);
        let heads = found(r#"w:name="(_Toc\d+)""#, &xml);
        assert!(entries.is_empty() || entries == heads);
    }
    assert!(seen > 50);
}

#[test]
fn numbers_come_from_word_and_not_from_the_text() {
    let k = Kit::new();
    let xml = main_part(&k.file(&k.draft(&project("turnkey", 40.0, "gem", &[]), None)));
    let headings = found(r#"<w:pStyle w:val="(?:Heading1|Heading2|ScheduleHeading|AnnexureHeading)"/></w:pPr>(.*?)</w:p>"#, &xml);
    assert!(headings.len() > 40);
    for h in headings {
        let words = found(r"<w:t[^>]*>([^<]*)</w:t>", &h).concat();
        assert!(!words.starts_with(|c: char| c.is_ascii_digit()) && !words.starts_with("Annexure") && !words.starts_with("Schedule "), "{words}");
    }
}

#[test]
fn tables_repeat_their_head_and_forms_start_on_a_new_page() {
    let k = Kit::new();
    let file = k.file(&k.draft(&project("goods", 8.0, "gem", &[]), None));
    let xml = main_part(&file);
    let tables = found(r"(<w:tbl>.*?</w:tbl>)", &xml);
    assert!(!tables.is_empty());
    for t in tables {
        assert_eq!(t.matches("<w:tblHeader/>").count(), 1);
        assert_eq!(t.matches("<w:cantSplit/>").count(), t.matches("<w:tr>").count());
    }
    let styles = part(&file, "word/styles.xml");
    let annexure = found(r#"(<w:style [^>]*w:styleId="AnnexureHeading">.*?</w:style>)"#, &styles.replace('\n', "")).concat();
    assert!(annexure.contains("<w:pageBreakBefore/>"));
}

// ---------- 4 and 8: the profile ----------

fn profile() -> Profile {
    Profile {
        name: "Department of Lamps".into(),
        rule_set: "central".into(),
        header: Some("Lamps & Lights".into()),
        footer: Some("Town A office".into()),
        watermark: Some("DRAFT \"A\"".into()),
        officers: vec![Officer { id: "one".into(), name: Some(OFFICER.into()), designation: "Director (Stores)".into(), office: Some("Block 7".into()) }],
        signature_blocks: vec![SignatureBlock { officer: "one".into() }],
        ..Profile::default()
    }
}

fn with(k: &Kit, who: &Profile, logo: Option<&[u8]>) -> Vec<u8> {
    let d = k.draft(&project("goods", 2.0, "gem", &[]), Some(who));
    word::from_draft(&k.data, &k.templates, &d, Some(who), logo).unwrap()
}

#[test]
fn t4_the_profile_gives_logo_header_footer_and_watermark_or_leaves_no_trace() {
    let k = Kit::new();
    let full = with(&k, &profile(), Some(PNG));
    let head = part(&full, "word/header1.xml");
    assert!(head.contains("Lamps &amp; Lights") && head.contains("<w:drawing>") && head.contains("string=\"DRAFT &quot;A&quot;\""));
    assert_eq!(unzip(&full)["word/media/logo.png"], PNG);
    let foot = part(&full, "word/footer1.xml");
    assert!(foot.contains("Town A office") && foot.contains(" PAGE "));

    let none = with(&k, &Profile { header: None, footer: Some(" ".into()), watermark: None, ..profile() }, None);
    assert!(!unzip(&none).keys().any(|n| n.contains("header") || n.contains("media")));
    assert!(!main_part(&none).contains("headerReference"));
    let foot = part(&none, "word/footer1.xml");
    assert!(foot.contains(" PAGE ") && foot.matches("<w:p>").count() == 1, "only the page number is left");

    let only = |who: Profile, logo: Option<&[u8]>| part(&with(&k, &who, logo), "word/header1.xml");
    let bare = Profile { header: None, watermark: None, ..profile() };
    let logo = only(bare.clone(), Some(PNG));
    assert!(logo.contains("<w:drawing>") && !logo.contains("<w:pict>") && logo.matches("<w:p>").count() == 1);
    let mark = only(Profile { watermark: Some("DRAFT".into()), ..bare }, None);
    assert!(!mark.contains("<w:drawing>") && mark.contains("<w:pict>"));
}

#[test]
fn a_logo_keeps_its_shape_and_a_damaged_one_is_refused() {
    let k = Kit::new();
    let mut wide = PNG.to_vec();
    wide[16..24].copy_from_slice(&[0, 0, 4, 0, 0, 0, 1, 0]); // 1024 by 256
    let jpeg = [&[0xFF, 0xD8, 0xFF, 0xE0, 0, 4, 0, 0, 0xFF, 0xC2, 0, 11, 8][..], &[1, 0, 4, 0], &[1, 1, 0x11, 0], &[0xFF, 0xD9]].concat();
    for logo in [wide.as_slice(), &jpeg] {
        let head = part(&with(&k, &profile(), Some(logo)), "word/header1.xml");
        let size = |a: &str| found(&format!(r#"<wp:extent [^>]*{a}="(\d+)""#), &head)[0].parse::<f64>().unwrap();
        assert!((size("cx") / size("cy") - 4.0).abs() < 0.01, "{} by {}", size("cx"), size("cy"));
    }
    let who = profile();
    let d = k.draft(&project("goods", 2.0, "gem", &[]), Some(&who));
    for bad in [&PNG[..12], &jpeg[..6], b"GIF89a"] {
        assert!(word::from_draft(&k.data, &k.templates, &d, Some(&who), Some(bad)).unwrap_err().contains("logo"));
    }
}

#[test]
fn t8_officer_names_are_in_the_file_only_if_the_profile_allows_it() {
    let k = Kit::new();
    let off = with(&k, &profile(), None);
    let all = all_xml(&off);
    assert!(!all.contains(OFFICER) && !all.contains("Zorawar") && all.contains("Director (Stores)") && all.contains("Block 7"));
    assert!(!unzip(&off).keys().any(|n| n.starts_with("docProps")), "no properties that could name a person");
    let on = with(&k, &Profile { show_officer_names: true, ..profile() }, None);
    let text = Document::read(&on).unwrap().text().to_string();
    let at = |s: &str| text.find(s).unwrap_or_else(|| panic!("{s}"));
    assert!(at(OFFICER) < at("Director (Stores)"));
    assert!(at("Director (Stores)") < at("Schedule A. "), "the purchaser signs before the schedules and forms");
    // Nor in the comments, and nor in the record that is kept beside the file.
    let r = k.review(&small("goods", "gem"), &off);
    assert!(!all_xml(&r.file).contains("Zorawar") && !serde_json::to_string(&r.record).unwrap().contains("Zorawar"));
    assert!(!with_no_signature(&k).contains("Signature Block"));
}

fn with_no_signature(k: &Kit) -> String {
    main_part(&with(k, &Profile { signature_blocks: Vec::new(), ..profile() }, None)).replace("SignatureBlock", "Signature Block")
}

// ---------- 5, 6 and 7: missing values, the review and the publish copy ----------

/// The marks that the draft leaves, by the id of the rule that finds them.
const MARKS: [&str; 3] = ["R022", "R023", "R024"];

#[test]
fn t5_a_missing_value_is_highlighted_and_has_one_comment_with_its_question() {
    let k = Kit::new();
    let p = project("turnkey", 8.0, "gem", &all_modules());
    let d = k.draft(&p, None);
    let file = k.file(&d);
    let (xml, text) = (main_part(&file), d.text());
    let looks = Regex::new(r#"<w:r><w:rPr><w:rStyle w:val="NividMark"/></w:rPr><w:t[^>]*>([^<]*)</w:t></w:r>"#).unwrap();
    let marked: Vec<String> = looks.captures_iter(&xml).map(|c| c[1].replace("&amp;", "&")).collect();
    let r = k.review(&p, &file);
    let comments: Vec<(String, String)> = Document::read(&r.file).unwrap().comments().iter().map(|c| (c.quoted.clone(), c.text.clone())).collect();
    let mut checked = 0;
    for m in &d.missing {
        let mark = format!("[Missing: {}]", m.label);
        let times = text.matches(&mark).count();
        assert_eq!(marked.iter().filter(|x| **x == mark).count(), times, "{mark}");
        assert!(times > 0, "{mark} has no place in the document");
        let own: Vec<_> = comments.iter().filter(|(_, c)| c.contains(&m.question)).collect();
        assert_eq!(own.len(), 1, "{}: {own:?}", m.question);
        assert_eq!(own[0].0, mark);
        assert!(times == 1 || own[0].1.contains(&format!("{times} places")), "{}", own[0].1);
        checked += 1;
    }
    assert!(checked > 30);
    let one_each: BTreeSet<&String> = marked.iter().collect();
    assert!(one_each.iter().all(|m| m.starts_with('[') && m.ends_with(']')));
}

#[test]
fn t6_the_review_finds_the_same_as_on_the_draft_on_the_same_words() {
    let k = Kit::new();
    let mut seen = 0;
    for kind in ["goods", "turnkey"] {
        for channel in ["gem", "outside_gem"] {
            let mut p = project(kind, 40.0, channel, &all_modules());
            // Points to find: a note, the rupee sign, a double word, a high EMD and a high ratio.
            p["document"]["values"]["need_statement"] = json!("The the lamps cost \u{20b9} 5 each TBD");
            p["terms"]["emd_pct"] = json!(9);
            p["ratio_overrides"] = json!({"bidder_turnover": 3.0});
            let d = k.draft(&p, None);
            let text = d.text();
            let r = k.review(&p, &k.file(&d));
            let read = Document::read(&k.file(&d)).unwrap();
            let of = |list: &[Finding], text: &str| {
                let words = |f: &Finding| f.at.clone().map_or(String::new(), |at| text[at].trim().to_string());
                let mut out: Vec<_> = list.iter().filter(|f| !MARKS.contains(&f.rule.as_str())).map(|f| (f.rule.clone(), f.severity.clone(), f.detail.clone(), words(f))).collect();
                out.sort();
                out
            };
            let (want, is) = (of(&d.findings, &text), of(&r.findings, read.text()));
            assert_eq!(is, want, "{kind} {channel}");
            for rule in ["R001", "R009", "R010", "R021"] {
                assert!(is.iter().any(|f| f.0 == rule), "{rule} is not found: {is:?}");
            }
            seen += is.len();
        }
    }
    assert!(seen > 16);
}

#[test]
fn t7_the_publish_copy_is_refused_until_every_mark_is_settled() {
    let k = Kit::new();
    let p = project("turnkey", 40.0, "gem", &all_modules());
    let mut d = k.draft(&p, None);
    // Every section has a text now, so one is taken away again.
    let s = d.parts.iter_mut().flat_map(|p| &mut p.sections).find(|s| s.id == "split_award").unwrap();
    s.body = vec!["[Text not written yet]".into()];
    d.not_written.push("split_award".into());
    assert!(!d.missing.is_empty() && !d.not_written.is_empty());
    let project: Project = serde_json::from_value(p.clone()).unwrap();
    let options = Options { kind: Some("turnkey"), project: Some(&project), record: None };
    let file = k.file(&d);
    let stops = word::publish(&k.data, &file, &options, false).err().unwrap();
    for (rule, words) in [("R022", "[Missing: "), ("R023", "[Text not written yet]"), ("R024", "[Not verified: ")] {
        assert!(stops.iter().any(|s| s.starts_with(rule) && s.contains(words)), "{rule}: {stops:?}");
    }
    let not_written = stops.iter().filter(|s| s.starts_with("R023")).count();
    assert_eq!(not_written, d.not_written.len());

    // The officer types over the marks. Their look stays behind, but not in the publish copy.
    let mark = Regex::new(r"\[(?:Missing|Text not written|Not verified|Check)[^\]<]*\]").unwrap();
    let settled = edit(&file, |x| mark.replace_all(x, "as agreed").into_owned());
    let left: Vec<String> = match word::publish(&k.data, &settled, &options, false) {
        Err(stops) => stops,
        Ok(made) => {
            assert!(!main_part(&made.file).contains("NividMark"));
            Vec::new()
        }
    };
    assert!(!left.iter().any(|s| MARKS.iter().any(|m| s.starts_with(m))), "{left:?}");
}

#[test]
fn the_look_of_a_mark_does_not_reach_the_publish_copy() {
    let k = Kit::new();
    let d = k.draft(&small("goods", "gem"), None);
    let mark = Regex::new(r"\[(?:Missing|Text not written|Not verified|Check)[^\]<]*\]").unwrap();
    let settled = edit(&k.file(&d), |x| mark.replace_all(x, "as agreed").into_owned());
    assert!(main_part(&settled).contains("NividMark"));
    let made = word::publish(&k.data, &settled, &Options::default(), false).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(!main_part(&made.file).contains("NividMark"));
    assert_eq!(Document::read(&made.file).unwrap().text(), Document::read(&settled).unwrap().text());
}

#[test]
fn a_half_edited_mark_and_one_in_a_header_stop_the_publish_copy() {
    let k = Kit::new();
    let d = k.draft(&small("goods", "gem"), None);
    let mark = Regex::new(r"\[((?:Missing|Text not written|Not verified|Check)[^\]<]*)\]").unwrap();
    let half = edit(&k.file(&d), |x| mark.replace_all(x, "$1").into_owned());
    let stops = word::publish(&k.data, &half, &Options::default(), false).err().expect("refused");
    assert!(stops.iter().any(|s| s.starts_with("R022")), "{stops:?}");
    let settled = |file: &[u8]| edit(file, |x| mark.replace_all(x, "as agreed").into_owned());
    let who = |header: &str| Profile { header: Some(header.into()), ..profile() };
    assert!(word::publish(&k.data, &settled(&with(&k, &who("Lamps"), None)), &Options::default(), false).is_ok());
    for (rule, header) in [("R022", "[Missing: Name]"), ("R023", "[Text not written yet]"), ("R024", "[Not verified: CL-01]")] {
        let file = settled(&with(&k, &who(header), None));
        let stops = word::publish(&k.data, &file, &Options::default(), false).err().expect("refused");
        assert!(stops.iter().any(|s| s.starts_with(rule)), "{stops:?}");
    }
}

/// Word works these out again when the user updates the fields. They must ask for the right thing.
#[test]
fn the_fields_ask_word_for_the_right_things() {
    let k = Kit::new();
    let file = k.file(&k.draft(&project("turnkey", 8.0, "gem", &all_modules()), None));
    let xml = main_part(&file);
    let all = found(r#"w:instr="( REF [^"]*)""#, &xml);
    let number = Regex::new(r"^ REF _Ref\d+ \\r \\h $").unwrap();
    assert!(!all.is_empty() && all.iter().all(|f| number.is_match(f)), "{all:?}");
    // Sections, schedules and annexures are at the second level.
    assert!(xml.contains(r#" TOC \o "2-2" \h \z \u </w:instrText>"#));
    assert_eq!(found(r#"w:instr=" (\w+) ""#, &part(&file, "word/footer1.xml")), ["PAGE", "NUMPAGES"]);
}

#[test]
fn a_small_document_with_om_shows_its_period_and_its_start() {
    let k = Kit::new();
    for (value, months) in [(0.7, None), (0.7, Some(60)), (2.0, None), (2.0, Some(60))] {
        let mut p = project("goods", value, "gem", &["om".to_string()]);
        p["om_months"] = json!(months);
        let d = k.draft(&p, None);
        let text = d.text();
        assert!(text.contains(if months.is_some() { "Period of operation and maintenance: 60 months" } else { "[Missing: Period of operation and maintenance]" }), "{text}");
        assert!(text.contains("[Missing: Start of operation and maintenance]"));
        for m in &d.missing {
            assert!(text.contains(&format!("[Missing: {}]", m.label)), "{} has no place in the document", m.label);
        }
    }
}

#[test]
fn lines_in_the_profile_stay_apart() {
    let k = Kit::new();
    let mut who = Profile { header: Some("Dept of Lamps\r\nTown A".into()), footer: Some("Line one\rLine two".into()), watermark: Some("DRAFT\r\nCOPY".into()), ..profile() };
    who.officers[0].designation = "Director\n(Stores)".into();
    let file = with(&k, &who, None);
    let words = |name: &str| part(&file, name);
    let split = |a: &str, b: &str| format!("{a}</w:t></w:r><w:r><w:br/></w:r><w:r><w:t xml:space=\"preserve\">{b}");
    assert!(words("word/header1.xml").contains(&split("Dept of Lamps", "Town A")));
    assert!(words("word/header1.xml").contains("string=\"DRAFT  COPY\""));
    assert!(words("word/footer1.xml").contains(&split("Line one", "Line two")));
    let body = main_part(&file);
    assert!(body.contains(&split("Director", "(Stores)")) || body.contains("Director (Stores)"));
}

/// A reason does not settle a mark, and the marks of the data and of the checks are the same.
#[test]
fn the_checks_know_every_mark_that_the_templates_can_leave() {
    let k = Kit::new();
    let v: Value = serde_json::from_str(&std::fs::read_to_string(dir().join("templates/sections.json")).unwrap()).unwrap();
    for (name, rule) in [("missing", "R022"), ("not_written", "R023"), ("not_verified", "R024"), ("not_confirmed", "R024")] {
        let mark = v["texts"][name].as_str().unwrap().replace("{labels}", "Any (label)");
        let f = check_marks(&k.data, &format!("Before {mark} after"));
        assert_eq!(f.iter().map(|f| f.rule.as_str()).collect::<Vec<_>>(), [rule], "{mark}");
        assert_eq!(f[0].at, Some(7..7 + mark.len()));
        assert!(f[0].blocks_publish);
        assert!(k.data.rules.iter().any(|r| r.id == rule && r.always_blocks));
    }
    for prose in ["The missing part [see note] is not verified.", "These are missing: a seal and a date.", "The list of (missing) items", "Missing: damaged or short goods are replaced within 7 days.", "Damaged or Missing: replaced free of cost",
        "The bidder replaces [missing or damaged] parts.", "[missing pages lead to rejection]", "Status of each item (missing: yes or no)", "Verified / Not verified: ________",
        "Result (not verified: reason to be given)", "Item | Received | Missing: | Remarks", "Missing: Needles"] {
        assert!(check_marks(&k.data, prose).is_empty(), "{prose}");
    }
    // A mark that was changed only in part is still a mark.
    for (rule, parts) in [
        ("R022", vec!["Missing: Need", "[Missing: Need", "Missing: Need]", "[missing: Need]", "[Missing:Need]", "[Missing:\u{a0}Need]", "(Missing: Need)", "[Missing: ]", "[Missing Need]", "[ MISSING : Need ]", "[Missing: Any other]", "MISSING: Need"]),
        ("R023", vec!["Text not written yet", "[text not written yet", "( Text not written yet )"]),
        ("R024", vec!["Not verified: CL-01", "[not verified: CL-01", "(Not verified: CL-01)", "[Not verified CL-01]", "not verified: CL-01, FM-02", "Check: GTC cover not confirmed: Warranty"]),
    ] {
        for mark in parts {
            let f = check_marks(&k.data, &format!("Need: {mark}"));
            assert_eq!(f.iter().map(|f| f.rule.as_str()).collect::<Vec<_>>(), [rule], "{mark}");
        }
    }
    // Without its closing bracket, a mark does not take in the words after it.
    let text = "[Missing: Need The contractor packs the goods. [Missing: Standards]";
    let found: Vec<&str> = check_marks(&k.data, text).into_iter().map(|f| &text[f.at.unwrap()]).collect();
    assert_eq!(found, ["[Missing: Need", "[Missing: Standards]"]);
    let f = check_marks(&k.data, "Need: Missing:\u{a0}Need");
    assert!(f[0].message.contains("Why is the purchase needed?"), "the question is still found: {}", f[0].message);
}

// ---------- 10, and the command ----------

#[test]
fn t10_the_same_project_gives_the_same_file() {
    let k = Kit::new();
    let p = project("turnkey", 8.0, "gem", &all_modules());
    let who = profile();
    let make = |k: &Kit| {
        let file = word::from_draft(&k.data, &k.templates, &k.draft(&p, Some(&who)), Some(&who), Some(PNG)).unwrap();
        let copy = k.review(&p, &file).file;
        (file, copy)
    };
    assert!(make(&k) == make(&Kit::new()));
}

#[test]
fn the_command_writes_the_file_with_its_comments_and_never_over_another() {
    let to = std::env::temp_dir().join(format!("nivid-word-draft-{}", std::process::id()));
    std::fs::create_dir_all(&to).unwrap();
    let path = |n: &str| to.join(n);
    std::fs::write(path("p.json"), project("goods", 2.0, "gem", &[]).to_string()).unwrap();
    std::fs::write(path("logo.png"), PNG).unwrap();
    std::fs::write(path("who.json"), serde_json::to_string(&Profile { logo: Some("logo.png".into()), ..profile() }).unwrap()).unwrap();
    let run = || {
        let out = Command::new(env!("CARGO_BIN_EXE_nivid-engine")).arg("--data").arg(dir()).arg("draft").arg(path("p.json")).arg("--profile").arg(path("who.json")).arg("--word").arg(path("Bid.docx")).output().unwrap();
        (out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr))
    };
    let (code, said) = run();
    assert_eq!(code, Some(0), "{said}");
    assert!(said.contains("Bid.docx") && said.contains("value") && !said.contains(OFFICER));
    assert!(!said.contains("F9"), "a small document has no contents list: {said}");
    let file = std::fs::read(path("Bid.docx")).unwrap();
    assert!(!Document::read(&file).unwrap().comments().is_empty() && unzip(&file).contains_key("word/media/logo.png"));
    assert!(path("Bid.nivid.json").exists());
    let (code, said) = run();
    assert!(code == Some(2) && said.contains("already there"), "{said}");
    assert_eq!(std::fs::read(path("Bid.docx")).unwrap(), file);
    std::fs::remove_dir_all(&to).unwrap();
}
