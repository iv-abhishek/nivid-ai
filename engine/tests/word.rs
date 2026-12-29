//! Word comments, first half (TASK-W1, steps 1 to 4). All text here is made up.

use nivid_engine::word::{self, Document, Options, Reviewed};
use nivid_engine::*;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn data() -> Data {
    Data::load(&dir()).expect("seed data loads")
}

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// A small Word file. `rels` and `types` add to the lists that name the parts.
fn docx_with(body: &str, parts: &[(&str, &str)], rels: &str, types: &str) -> Vec<u8> {
    let document = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="{W}" xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" xmlns:wps="http://schemas.microsoft.com/office/word/2010/wordprocessingShape"><w:body>{body}<w:sectPr><w:pgSz w:w="11906" w:h="16838"/></w:sectPr></w:body></w:document>"#
    );
    let content = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>{types}</Types>"#
    );
    let package = format!(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{REL}/officeDocument" Target="word/document.xml"/></Relationships>"#);
    let links = format!(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rels}</Relationships>"#);
    let mut all = vec![("[Content_Types].xml", content.as_str()), ("_rels/.rels", &package), ("word/document.xml", &document), ("word/_rels/document.xml.rels", &links)];
    all.extend_from_slice(parts);
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, text) in all {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn docx(body: &str) -> Vec<u8> {
    docx_with(body, &[], "", "")
}

fn p(text: &str) -> String {
    format!(r#"<w:p><w:r><w:t xml:space="preserve">{text}</w:t></w:r></w:p>"#)
}

fn cell(inner: &str) -> String {
    format!("<w:tc><w:tcPr/>{inner}</w:tc>")
}

fn part(file: &[u8], name: &str) -> String {
    let mut zip = ZipArchive::new(Cursor::new(file)).unwrap();
    let mut s = String::new();
    zip.by_name(name).unwrap_or_else(|_| panic!("no part {name}")).read_to_string(&mut s).unwrap();
    s
}

fn text(file: &[u8]) -> String {
    Document::read(file).unwrap().text().to_string()
}

fn review(file: &[u8]) -> Reviewed {
    word::review(&data(), file, &Options::default()).unwrap()
}

/// Author, words and text of each comment in a file.
fn comments(file: &[u8]) -> Vec<(String, String, String)> {
    Document::read(file).unwrap().comments().iter().map(|c| (c.author.clone(), c.quoted.clone(), c.text.clone())).collect()
}

/// The comment that holds this rule id.
fn comment(file: &[u8], rule: &str) -> (String, String, String) {
    let all = comments(file);
    let mine: Vec<_> = all.iter().filter(|c| c.2.contains(rule)).cloned().collect();
    assert_eq!(mine.len(), 1, "one comment for {rule}: {all:?}");
    mine[0].clone()
}

fn central(value: f64) -> Project {
    let c = Choices::new("central", Channel::Gem, Method::Bid, "2026-12-01");
    Project { value_cr: value, quantity: 100.0, terms: Some(c), ..Project::default() }
}

// ---------- the reader ----------

#[test]
fn reads_paragraphs_breaks_and_entities() {
    let t = text(&docx(r#"<w:p><w:r><w:t>Pipes &amp; valves</w:t><w:tab/><w:t>&#8211; new</w:t><w:br/><w:t>Second line</w:t></w:r></w:p>"#));
    assert_eq!(t.trim_end(), "Pipes & valves\t\u{2013} new\nSecond line");
}

#[test]
fn a_table_row_is_one_block_with_whole_cells() {
    let row = format!("<w:tbl><w:tr>{}{}</w:tr></w:tbl>", cell(&format!("{}{}", p("a) quantity"), p("b) value"))), cell(&p("Yes")));
    let t = text(&docx(&(p("Before") + &row + &p("After"))));
    assert_eq!(t, "Before\n\n| a) quantity\nb) value | Yes |\n\nAfter\n\n");
}

#[test]
fn a_cell_that_continues_a_merged_one_keeps_its_column() {
    let merged = r#"<w:tc><w:tcPr><w:vMerge/></w:tcPr><w:p/></w:tc>"#;
    let t = text(&docx(&format!("<w:tbl><w:tr>{}{}</w:tr><w:tr>{merged}{}</w:tr></w:tbl>", cell(&p("Desk")), cell(&p("Wood")), cell(&p("Steel")))));
    assert_eq!(t.trim_end(), "| Desk | Wood |\n|  | Steel |");
}

const NUMBERS: &str = r#"<w:numbering xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:abstractNum w:abstractNumId="7"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="%1."/></w:lvl><w:lvl w:ilvl="1"><w:start w:val="1"/><w:numFmt w:val="lowerLetter"/><w:lvlText w:val="%1.%2)"/></w:lvl></w:abstractNum><w:abstractNum w:abstractNumId="8"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:pStyle w:val="Ann"/><w:lvlText w:val="Annexure %1"/></w:lvl></w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="7"/></w:num><w:num w:numId="2"><w:abstractNumId w:val="8"/></w:num><w:num w:numId="3"><w:abstractNumId w:val="7"/><w:lvlOverride w:ilvl="0"><w:startOverride w:val="1"/></w:lvlOverride></w:num></w:numbering>"#;
const STYLES: &str = r#"<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:style w:type="paragraph" w:styleId="Ann"><w:name w:val="Annexure"/><w:pPr><w:numPr><w:numId w:val="2"/></w:numPr></w:pPr></w:style><w:style w:type="paragraph" w:styleId="Sub"><w:name w:val="Sub"/><w:basedOn w:val="Ann"/></w:style><w:style w:type="paragraph" w:styleId="H1"><w:name w:val="heading 1"/></w:style></w:styles>"#;

fn listed(num: u8, level: u8, text: &str) -> String {
    format!(r#"<w:p><w:pPr><w:numPr><w:ilvl w:val="{level}"/><w:numId w:val="{num}"/></w:numPr></w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>"#)
}

fn styled(style: &str, text: &str) -> String {
    format!(r#"<w:p><w:pPr><w:pStyle w:val="{style}"/></w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>"#)
}

fn docx_numbered(body: &str) -> Vec<u8> {
    let rels = format!(r#"<Relationship Id="rId1" Type="{REL}/numbering" Target="numbering.xml"/><Relationship Id="rId2" Type="{REL}/styles" Target="/word/styles.xml"/>"#);
    docx_with(body, &[("word/numbering.xml", NUMBERS), ("word/styles.xml", STYLES)], &rels, "")
}

#[test]
fn automatic_list_numbers_are_read() {
    let body = listed(1, 0, "Scope") + &listed(1, 1, "Supply") + &listed(1, 1, "Fitting") + &listed(1, 0, "Time") + &listed(1, 1, "Start") + &listed(3, 0, "New list");
    let t = text(&docx_numbered(&body));
    let lines: Vec<&str> = t.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(lines, ["1. Scope", "1.a) Supply", "1.b) Fitting", "2. Time", "2.a) Start", "1. New list"]);
}

#[test]
fn a_number_that_comes_from_the_style_is_read() {
    let t = text(&docx_numbered(&(styled("Ann", "Bid form") + &styled("Sub", "Price form"))));
    assert_eq!(t.trim_end(), "Annexure 1 Bid form\n\nAnnexure 2 Price form");
}

#[test]
fn an_annexure_with_an_automatic_number_is_found_by_the_checks() {
    let body = p("Fill in Annexure 1.") + &styled("Ann", "Bid form") + &p("Name of the bidder");
    let r = review(&docx_numbered(&body));
    assert!(!r.findings.iter().any(|f| f.rule == "R016"), "{:?}", r.findings);
}

#[test]
fn deleted_text_is_left_out_and_inserted_text_is_read() {
    let body = r#"<w:p><w:r><w:t xml:space="preserve">Pay in </w:t></w:r><w:del w:id="1" w:author="x"><w:r><w:delText>30</w:delText></w:r></w:del><w:ins w:id="2" w:author="x"><w:r><w:t>10</w:t></w:r></w:ins><w:r><w:t xml:space="preserve"> days</w:t></w:r></w:p>"#;
    assert_eq!(text(&docx(body)).trim_end(), "Pay in 10 days");
}

#[test]
fn field_codes_are_left_out_and_their_results_are_read() {
    let body = r#"<w:p><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText> REF x </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>Clause 4</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#;
    assert_eq!(text(&docx(body)).trim_end(), "Clause 4");
}

#[test]
fn a_file_that_is_not_a_word_file_gives_a_plain_error() {
    let old = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1, 0, 0];
    for bytes in [b"just text".as_slice(), &old, &[]] {
        let e = Document::read(bytes).err().expect("an error");
        assert!(e.contains(".docx"), "{e}");
    }
}

// ---------- where a comment stands ----------

#[test]
fn a_comment_covers_exactly_the_words_of_the_finding() {
    let f = review(&docx(&p("The bidder shall submit the the form."))).file;
    let (author, words, _) = comment(&f, "R010");
    assert_eq!((author.as_str(), words.as_str()), ("Nivid \u{2013} Rule", "the the"));
}

#[test]
fn words_that_word_split_into_pieces_are_covered_exactly() {
    let body = r#"<w:p><w:r><w:rPr><w:b/></w:rPr><w:t xml:space="preserve">Fill in [ins</w:t></w:r><w:proofErr w:type="spellStart"/><w:r><w:rPr><w:i/></w:rPr><w:t xml:space="preserve">ert the date] here</w:t></w:r></w:p>"#;
    let before = docx(body);
    let f = review(&before).file;
    let (author, words, _) = comment(&f, "R015");
    assert_eq!((author.as_str(), words.as_str()), ("Nivid \u{2013} Missing", "[insert"));
    let xml = part(&f, "word/document.xml");
    assert!(xml.contains(r#"<w:r><w:rPr><w:i/></w:rPr><w:t xml:space="preserve">ert</w:t></w:r>"#), "{xml}");
}

#[test]
fn a_finding_inside_a_table_cell_is_covered_exactly() {
    let body = format!("<w:tbl><w:tr>{}{}</w:tr></w:tbl>", cell(&p("Delivery")), cell(&(p("Within") + &p("[insert days] of the order"))));
    let f = review(&docx(&(body + &p("End")))).file;
    assert_eq!(comment(&f, "R015").1, "[insert");
}

#[test]
fn entities_before_the_words_do_not_shift_the_comment() {
    let f = review(&docx(&p("Pipes &amp; valves &lt;new&gt; \u{2013} the the end"))).file;
    assert_eq!(comment(&f, "R010").1, "the the");
}

#[test]
fn a_comment_does_not_start_with_the_full_stop_before_it() {
    let f = review(&docx(&p("The hall has 4 doors. Buyer to confirm the size."))).file;
    assert!(comment(&f, "R020").1.starts_with("Buyer to confirm"), "{:?}", comments(&f));
}

#[test]
fn words_joined_by_and_in_a_cell_are_covered() {
    let body = format!("<w:tbl><w:tr>{}</w:tr></w:tbl>", cell(&(p("a) Orders for the quantity of 100 units and") + &p("b) Orders of the value of Rs. 2 crore"))));
    let f = review(&docx(&body)).file;
    assert_eq!(comment(&f, "R013").1, "and");
}

#[test]
fn figures_that_differ_get_a_comment_on_a_figure() {
    let row = format!("<w:tbl><w:tr>{}{}</w:tr></w:tbl>", cell(&p("Bid validity")), cell(&p("90 days")));
    let body = row + &p("The bid validity shall be 120 days.");
    let f = review(&docx(&body)).file;
    let (_, words, text) = comment(&f, "R017");
    assert!(words == "90 days" || words == "120 days", "{words}");
    assert!(text.contains("90 days") && text.contains("120 days"), "{text}");
}

#[test]
fn two_findings_on_the_same_words_make_one_comment() {
    let body = p("Use Annexures 5 and 6 for the price. The end.");
    let r = review(&docx(&body));
    let all = comments(&r.file);
    assert_eq!(r.findings.iter().filter(|f| f.rule == "R016").count(), 2);
    let on_words: Vec<_> = all.iter().filter(|c| c.2.contains("R016")).collect();
    assert_eq!(on_words.len(), 1, "{all:?}");
    assert!(on_words[0].2.starts_with("R016, R016 \u{b7} High") || on_words[0].2.starts_with("R016 \u{b7} High"), "{}", on_words[0].2);
    assert!(on_words[0].2.contains("Annexure 5") && on_words[0].2.contains("Annexure 6"));
}

#[test]
fn a_merged_comment_takes_the_most_serious_kind_and_lists_every_id() {
    // Both rules fire on the same blank.
    let f = |rule: &str, severity: &str, kind: Kind| {
        let mut x = check_text(&data(), "Fill [insert date] here").remove(0);
        (x.rule, x.severity, x.kind) = (rule.into(), severity.into(), kind);
        x
    };
    let doc = Document::read(&docx(&p("Fill [insert date] here"))).unwrap();
    let c = word::comments_for(&data(), &doc, &[f("R010", "advisory", Kind::Rule), f("R015", "high", Kind::Missing)]);
    assert_eq!(c.len(), 1);
    assert_eq!(c[0].author, "Nivid \u{2013} Missing");
    assert!(c[0].paragraphs[0].starts_with("R015, R010 \u{b7} High"), "{:?}", c[0].paragraphs);
}

#[test]
fn a_finding_without_words_stands_at_the_heading_it_belongs_to() {
    let mut project = central(20.0);
    project.terms.as_mut().unwrap().emd_pct = Some(9.0);
    let doc = docx_numbered(&(p("Bid for desks") + &styled("H1", "Payment") + &p("As the contract says.") + &styled("H1", "Earnest Money Deposit") + &p("As the bid says.")));
    let r = word::review(&data(), &doc, &Options { project: Some(&project), ..Options::default() }).unwrap();
    let emd = r.findings.iter().find(|f| f.rule.starts_with("EMD")).expect("an EMD finding").rule.clone();
    assert_eq!(comment(&r.file, &format!("{emd} \u{b7}")).1, "Earnest Money Deposit");
}

#[test]
fn a_finding_with_no_place_at_all_stands_at_the_start() {
    let mut project = central(20.0);
    project.terms.as_mut().unwrap().emd_pct = Some(9.0);
    let r = word::review(&data(), &docx(&(p("Bid for desks") + &p("Some text."))), &Options { project: Some(&project), ..Options::default() }).unwrap();
    let emd = r.findings.iter().find(|f| f.rule.starts_with("EMD")).expect("an EMD finding").rule.clone();
    assert_eq!(comment(&r.file, &format!("{emd} \u{b7}")).1, "Bid for desks");
}

#[test]
fn headers_footnotes_and_text_boxes_are_checked_too() {
    let hindi = "\u{928}\u{93f}\u{935}\u{93f}\u{926}\u{93e}";
    let header = format!(r#"<w:hdr xmlns:w="{W}">{}</w:hdr>"#, p(hindi));
    let rels = format!(r#"<Relationship Id="rId5" Type="{REL}/header" Target="header1.xml"/>"#);
    let r = review(&docx_with(&p("Bid for desks"), &[("word/header1.xml", &header)], &rels, ""));
    assert_eq!(comment(&r.file, "R012").1, "Bid for desks");
    let shape = format!(r#"<w:p><w:r><w:t>Plan</w:t></w:r><w:r><mc:AlternateContent><mc:Choice Requires="wps"><w:drawing><wps:txbx><w:txbxContent>{0}</w:txbxContent></wps:txbx></w:drawing></mc:Choice><mc:Fallback><w:pict><w:txbxContent>{0}</w:txbxContent></w:pict></mc:Fallback></mc:AlternateContent></w:r></w:p>"#, p(hindi));
    let r = review(&docx(&shape));
    assert_eq!(r.findings.iter().filter(|f| f.rule == "R012").count(), 1);
    assert_eq!(text(&docx(&shape)).trim_end(), "Plan");
}

// ---------- what a comment says ----------

#[test]
fn each_kind_has_its_own_author() {
    let doc = Document::read(&docx(&(p("One") + &p("Two") + &p("Three") + &p("Four")))).unwrap();
    let base = check_text(&data(), "the the").remove(0);
    let kinds = [(Kind::Rule, "Rule"), (Kind::Legal, "Legal"), (Kind::Suggestion, "Suggestion"), (Kind::Missing, "Missing")];
    let findings: Vec<Finding> = kinds.iter().zip([0..3, 5..8, 10..15, 17..21]).map(|((kind, _), at)| Finding { kind: *kind, at: Some(at), ..base.clone() }).collect();
    let c = word::comments_for(&data(), &doc, &findings);
    let authors: Vec<_> = c.iter().map(|c| c.author.as_str()).collect();
    assert_eq!(authors, kinds.map(|(_, name)| format!("Nivid \u{2013} {name}")));
}

#[test]
fn a_comment_says_what_why_and_what_to_do() {
    let f = review(&docx(&p("The the end"))).file;
    let text = comment(&f, "R010").2;
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "R010 \u{b7} Advisory");
    assert_eq!(lines[1], "Repeated word.");
    assert!(lines[2].starts_with("Why it matters: "), "{text}");
    assert!(lines[3].starts_with("What you can do: "), "{text}");
    assert_eq!(lines[4], "Source: Advisory \u{2013} no specific rule");
}

#[test]
fn an_unverified_rule_shows_no_document_para_or_page() {
    let base = check_text(&data(), "the the").remove(0);
    let doc = Document::read(&docx(&p("the the"))).unwrap();
    let f = Finding { verified: Some(false), source: Some("Order of the Moon".into()), reference: Some("Order of the Moon, para 9, page 8".into()), ..base.clone() };
    let text = word::comments_for(&data(), &doc, std::slice::from_ref(&f))[0].paragraphs.join("\n");
    assert!(text.contains("Source: Not verified yet"), "{text}");
    assert!(!text.contains("Moon") && !text.contains("para 9"), "{text}");
    let text = word::comments_for(&data(), &doc, &[Finding { verified: Some(true), ..f }])[0].paragraphs.join("\n");
    assert!(text.contains("Source: Order of the Moon, para 9, page 8"), "{text}");
}

#[test]
fn a_suggestion_shows_its_label() {
    let base = check_text(&data(), "the the").remove(0);
    let doc = Document::read(&docx(&p("the the"))).unwrap();
    let f = Finding { kind: Kind::Suggestion, severity: "suggestion".into(), label: Some("Based on old guidance. Not a binding rule.".into()), verified: Some(false), ..base };
    let c = &word::comments_for(&data(), &doc, &[f])[0];
    assert_eq!(c.author, "Nivid \u{2013} Suggestion");
    assert!(c.paragraphs.join("\n").contains("Source: Based on old guidance. Not a binding rule."));
}

#[test]
fn every_rule_says_why_and_what_to_do_and_stays_short() {
    let d = data();
    for r in &d.rules {
        assert!(!r.why.trim().is_empty() && !r.advice.trim().is_empty(), "{}", r.id);
    }
    let doc = Document::read(&docx(&p("the the"))).unwrap();
    let long = Finding { detail: "word ".repeat(900), ..check_text(&d, "the the").remove(0) };
    let text = word::comments_for(&d, &doc, &[long])[0].paragraphs.join("\n");
    assert!(text.chars().count() <= d.comments.max_chars, "{}", text.chars().count());
    assert!(text.contains('\u{2026}') && text.contains("What you can do: ") && text.contains("Source: "));
}

#[test]
fn every_topic_of_the_term_table_has_its_words() {
    let d = data();
    for r in &d.terms.rows {
        let (why, advice) = d.comments.words(&d, &r.id);
        assert!(!why.is_empty() && !advice.is_empty(), "{}", r.id);
    }
}

// ---------- the file copy ----------

#[test]
fn the_text_of_the_document_stays_the_same() {
    let body = p("Fill in [insert date], the the end &amp; more") + &format!("<w:tbl><w:tr>{}</w:tr></w:tbl>", cell(&p("See Annexure 9 TBD")));
    let before = docx(&body);
    let r = review(&before);
    assert!(r.comments.len() >= 4);
    assert_eq!(text(&r.file), text(&before));
}

#[test]
fn spaces_that_word_does_not_show_stay_hidden() {
    let before = docx("<w:p><w:r><w:t> the the end </w:t></w:r></w:p>");
    assert_eq!(text(&before).trim_end_matches('\n'), "the the end");
    assert_eq!(text(&review(&before).file), text(&before));
}

#[test]
fn unknown_parts_are_left_as_they_are() {
    let odd = "<x:thing xmlns:x=\"urn:x\"  a='1' ><!-- kept --></x:thing>";
    let body = format!(r#"<w:p w:rsidR="00AB"><w:pPr><x:odd xmlns:x="urn:x"/></w:pPr><w:r w:rsidR="7"><w:t>the the</w:t></w:r></w:p>{}"#, p("End"));
    let f = review(&docx_with(&body, &[("customXml/item9.xml", odd)], "", "")).file;
    assert_eq!(part(&f, "customXml/item9.xml"), odd);
    let xml = part(&f, "word/document.xml");
    assert!(xml.contains(r#"<w:p w:rsidR="00AB"><w:pPr><x:odd xmlns:x="urn:x"/></w:pPr>"#));
}

#[test]
fn the_file_copy_has_the_help_page_and_the_summary_but_no_vetting_list() {
    let r = review(&docx(&(p("the the end") + &p("Fill in [insert date]"))));
    let xml = part(&r.file, "word/document.xml");
    assert!(xml.contains("How to read Nivid comments") && xml.contains("Findings summary"));
    assert!(!xml.contains("Legal vetting"));
    // One row for each finding, also where a comment holds more than one.
    assert_eq!(r.comments.iter().map(|c| c.findings.len()).sum::<usize>(), r.findings.len());
    assert_eq!(xml.matches("PAGEREF ").count(), r.findings.len());
    assert_eq!(xml.matches("Pending decision").count(), r.findings.len());
    let last = xml.rfind("<w:sectPr>").unwrap();
    assert!(xml.find("Findings summary").unwrap() < last && xml[last..].ends_with("</w:sectPr></w:body></w:document>"));
}

/// With this flag, Word for Mac hangs when it opens a document of 100 pages with 20 comments.
#[test]
fn word_is_not_told_to_fill_in_the_pages_when_it_opens_the_file() {
    assert!(!part(&review(&docx(&p("the the"))).file, "word/document.xml").contains("w:dirty"));
}

#[test]
fn high_findings_come_first_in_the_summary() {
    let r = review(&docx(&(p("the the end") + &p("Fill in [insert date]"))));
    let xml = part(&r.file, "word/document.xml");
    let table = &xml[xml.find("Findings summary").unwrap()..];
    assert!(table.find("R015").unwrap() < table.find("R010").unwrap());
}

#[test]
fn a_document_with_no_findings_says_so() {
    let r = review(&docx(&p("Bid for desks")));
    assert!(r.findings.is_empty(), "{:?}", r.findings);
    assert!(part(&r.file, "word/document.xml").contains("No points were found"));
}

const OWN: &str = r#"<w:comments xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:comment w:id="4" w:author="Section Officer"><w:p><w:r><w:t>Please check.</w:t></w:r></w:p></w:comment></w:comments>"#;

#[test]
fn comments_of_the_user_are_not_touched() {
    let rels = format!(r#"<Relationship Id="rId8" Type="{REL}/comments" Target="comments.xml"/>"#);
    let types = r#"<Override PartName="/word/comments.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml"/>"#;
    let body = r#"<w:p><w:commentRangeStart w:id="4"/><w:r><w:t>Bid for the the desks</w:t></w:r><w:commentRangeEnd w:id="4"/><w:r><w:commentReference w:id="4"/></w:r></w:p>"#;
    let f = review(&docx_with(body, &[("word/comments.xml", OWN)], &rels, types)).file;
    let all = comments(&f);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0], ("Section Officer".into(), "Bid for the the desks".into(), "Please check.".into()));
    assert_eq!(all[1].1, "the the");
    assert_eq!(part(&f, "word/_rels/document.xml.rels").matches("/comments\"").count(), 1);
    assert_eq!(part(&f, "[Content_Types].xml").matches("comments+xml").count(), 1);
}

#[test]
fn ids_are_unique_and_every_comment_is_complete() {
    let body = p("the the end") + &p("Fill in [insert date] TBD") + &p("See Annexure 9") + r#"<w:p><w:bookmarkStart w:id="0" w:name="a"/><w:r><w:t>to to</w:t></w:r><w:bookmarkEnd w:id="0"/></w:p>"#;
    let r = review(&docx(&body));
    let xml = part(&r.file, "word/document.xml");
    let ids = |tag: &str| {
        let mut v: Vec<&str> = xml.split(&format!("<w:{tag} w:id=\"")).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        v.sort();
        let n = v.len();
        v.dedup();
        assert_eq!(v.len(), n, "{tag}");
        v
    };
    assert_eq!(ids("commentRangeStart"), ids("commentRangeEnd"));
    assert_eq!(ids("commentRangeStart"), ids("commentReference"));
    assert_eq!(ids("bookmarkStart"), ids("bookmarkEnd"));
    assert_eq!(ids("commentReference").len(), r.comments.len());
    assert!(part(&r.file, "[Content_Types].xml").contains(r#"PartName="/word/comments.xml""#));
}

#[test]
fn a_file_copy_is_not_reviewed_twice() {
    let first = review(&docx(&p("the the end"))).file;
    let e = word::review(&data(), &first, &Options::default()).err().expect("an error");
    assert!(e.contains("already has Nivid comments"), "{e}");
}

#[test]
fn a_comment_holds_no_date_and_no_name_of_a_person_or_machine() {
    let f = review(&docx(&p("the the end"))).file;
    let xml = part(&f, "word/comments.xml");
    assert!(!xml.contains("w:date"));
    assert!(xml.contains("w:author=\"Nivid \u{2013} Rule\""));
}

#[test]
fn hidden_control_characters_do_not_break_the_file() {
    let doc = Document::read(&docx(&p("the the"))).unwrap();
    let f = Finding { detail: "bad\u{1} <tag> & \"quote\"".into(), ..check_text(&data(), "the the").remove(0) };
    let c = word::comments_for(&data(), &doc, &[f]);
    let file = doc.file_copy(&data(), &c).unwrap();
    assert!(comments(&file)[0].2.contains("bad <tag> & \"quote\""), "{:?}", comments(&file));
}

// ---------- the program ----------

#[test]
fn review_writes_a_copy_and_never_over_a_file() {
    let folder = std::env::temp_dir().join(format!("nivid-review-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let from = folder.join("Bid.docx");
    let before = docx(&p("the the end"));
    std::fs::write(&from, &before).unwrap();
    let run = |more: &[&str]| std::process::Command::new(env!("CARGO_BIN_EXE_nivid-engine")).arg("--data").arg(dir()).arg("review").arg(&from).args(more).output().unwrap();
    let out = run(&[]);
    assert!(out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("1 finding(s) in 1 comment(s)."));
    assert_eq!(comments(&std::fs::read(folder.join("Bid - Nivid file copy.docx")).unwrap()).len(), 1);
    let again = run(&[]);
    assert_eq!(again.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&again.stderr).contains("already there"));
    assert_eq!(run(&["--out", from.to_str().unwrap()]).status.code(), Some(2));
    assert_eq!(std::fs::read(&from).unwrap(), before);
    std::fs::remove_dir_all(&folder).unwrap();
}

// ---------- faults found in the review ----------

/// One paragraph whose text is written in the file just as it is given.
fn raw(inside: &str) -> String {
    format!("<w:p>{inside}</w:p>")
}

fn try_review(file: &[u8]) -> Result<Reviewed, String> {
    word::review(&data(), file, &Options::default())
}

#[test]
fn a_blank_made_of_dots_is_covered() {
    let f = review(&docx(&(p("Notice for desks") + &p("Name of work: ............ in the hall")))).file;
    assert!(comment(&f, "R020").1.starts_with(&".".repeat(12)), "{:?}", comments(&f));
}

#[test]
fn spaces_that_word_shows_are_kept() {
    let f = review(&docx(&raw("<w:r><w:t> \u{a0}\u{2003}the the end\u{a0} </w:t></w:r>"))).file;
    assert_eq!(text(&f).trim_end_matches('\n'), "\u{a0}\u{2003}the the end\u{a0}");
}

#[test]
fn a_line_break_inside_the_text_is_a_space() {
    assert_eq!(comment(&review(&docx(&raw("<w:r><w:t>the\nthe end</w:t></w:r>"))).file, "R010").1, "the the");
}

#[test]
fn files_that_cannot_be_marked_safely_are_refused() {
    let header = |x: &str| docx_with(&p("One"), &[("word/header1.xml", x)], &format!(r#"<Relationship Id="rId5" Type="{REL}/header" Target="header1.xml"/>"#), "");
    assert!(try_review(&header("")).is_ok());
    let boxes = "<w:txbxContent><w:p><w:r>".repeat(400) + &"</w:r></w:p></w:txbxContent>".repeat(400);
    for body in ["<w:r><w:t><![CDATA[the the]]></w:t></w:r>", "<w:r><w:t>a<!-- the the --></w:t></w:r>", &format!("<w:r>{boxes}</w:r>")] {
        assert!(try_review(&docx(&raw(body))).err().expect("an error").contains("unusual form"));
    }
    let change = |from: &str, to: &str| {
        let xml = part(&docx(&p("the the")), "word/document.xml");
        assert!(xml.contains(from));
        with_part(&docx(&p("the the")), "word/document.xml", &xml.replace(from, to))
    };
    for file in [with_part(&docx(""), "word/document.xml", ""), with_part(&docx(""), "word/document.xml", "<?xml version=\"1.0\"?>"), change("w:document xmlns:w", "document xmlns")] {
        assert!(try_review(&file).err().expect("an error").contains("unusual form"));
    }
    let types = part(&docx(""), "[Content_Types].xml").replace("vnd.openxmlformats-officedocument.wordprocessingml.document.main", "vnd.ms-word.document.macroEnabled.main");
    assert!(try_review(&with_part(&docx(""), "[Content_Types].xml", &types)).err().unwrap().contains("macros"));
}

/// The file with one part changed.
fn with_part(file: &[u8], name: &str, text: &str) -> Vec<u8> {
    let mut from = ZipArchive::new(Cursor::new(file)).unwrap();
    let names: Vec<String> = (0..from.len()).map(|i| from.by_index(i).unwrap().name().unwrap().into_owned()).collect();
    let mut to = ZipWriter::new(Cursor::new(Vec::new()));
    for n in names {
        let old = part(file, &n);
        to.start_file(n.as_str(), SimpleFileOptions::default()).unwrap();
        to.write_all(if n == name { text } else { &old }.as_bytes()).unwrap();
    }
    to.finish().unwrap().into_inner()
}

#[test]
fn a_suggestion_does_not_tell_the_user_to_correct_anything() {
    let base = check_text(&data(), "the the").remove(0);
    let doc = Document::read(&docx(&p("the the"))).unwrap();
    let f = Finding { rule: data().terms.rows[0].id.clone(), kind: Kind::Suggestion, severity: "suggestion".into(), ..base };
    let said = word::comments_for(&data(), &doc, &[f])[0].paragraphs.join("\n");
    assert!(said.contains("Otherwise leave your text as it is.") && !said.contains("Delete one") && !said.contains("Correct"), "{said}");
}

#[test]
fn list_settings_that_change_the_number_are_followed() {
    let level = |n: u8, format: &str, text: &str, more: &str| format!(r#"<w:lvl w:ilvl="{n}"><w:start w:val="1"/><w:numFmt w:val="{format}"/>{more}<w:lvlText w:val="{text}"/></w:lvl>"#);
    let numbering = format!(
        r#"<w:numbering xmlns:w="{W}"><w:abstractNum w:abstractNumId="1">{}{}{}</w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="1"/></w:num><w:num w:numId="2"><w:abstractNumId w:val="1"/><w:lvlOverride w:ilvl="0">{}</w:lvlOverride></w:num></w:numbering>"#,
        level(0, "upperRoman", "%1", ""),
        level(1, "decimal", "%1.%2", "<w:isLgl/>"),
        level(2, "lowerLetter", "(%3)", r#"<w:lvlRestart w:val="0"/>"#),
        level(0, "decimal", "Annexure %1", ""),
    );
    let rels = format!(r#"<Relationship Id="rId1" Type="{REL}/numbering" Target="numbering.xml"/>"#);
    let body = listed(1, 0, "A") + &listed(1, 1, "B") + &listed(1, 2, "C") + &listed(1, 1, "D") + &listed(1, 2, "E") + &listed(2, 0, "F");
    let t = text(&docx_with(&body, &[("word/numbering.xml", &numbering)], &rels, ""));
    assert_eq!(t.lines().filter(|l| !l.is_empty()).collect::<Vec<_>>(), ["I A", "1.1 B", "(a) C", "1.2 D", "(b) E", "Annexure 2 F"]);
}

#[test]
fn roman_numbers_and_letters_after_z() {
    let numbering = |format: &str, start: u32| format!(r#"<w:numbering xmlns:w="{W}"><w:abstractNum w:abstractNumId="1"><w:lvl w:ilvl="0"><w:start w:val="{start}"/><w:numFmt w:val="{format}"/><w:lvlText w:val="%1"/></w:lvl></w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="1"/></w:num></w:numbering>"#);
    let rels = format!(r#"<Relationship Id="rId1" Type="{REL}/numbering" Target="numbering.xml"/>"#);
    for (format, start, shown) in [("lowerRoman", 14, "xiv"), ("upperRoman", 49, "XLIX"), ("lowerLetter", 26, "z"), ("lowerLetter", 27, "aa"), ("upperLetter", 28, "BB"), ("decimalZero", 7, "07"), ("none", 3, "")] {
        let t = text(&docx_with(&listed(1, 0, "x"), &[("word/numbering.xml", &numbering(format, start))], &rels, ""));
        assert_eq!(t.trim_end(), format!("{shown} x").trim_start(), "{format}");
    }
}

#[test]
fn a_level_can_be_tied_to_a_style() {
    let numbering = NUMBERS.replace(r#"<w:lvl w:ilvl="1"><w:start w:val="1"/><w:numFmt w:val="lowerLetter"/>"#, r#"<w:lvl w:ilvl="1"><w:start w:val="1"/><w:numFmt w:val="lowerLetter"/><w:pStyle w:val="Deep"/>"#);
    assert_ne!(numbering, NUMBERS);
    let styles = STYLES.replace("</w:styles>", r#"<w:style w:type="paragraph" w:styleId="Deep"><w:name w:val="Deep"/><w:pPr><w:numPr><w:numId w:val="1"/></w:numPr></w:pPr></w:style></w:styles>"#);
    let rels = format!(r#"<Relationship Id="rId1" Type="{REL}/numbering" Target="numbering.xml"/><Relationship Id="rId2" Type="{REL}/styles" Target="styles.xml"/>"#);
    let t = text(&docx_with(&(listed(1, 0, "Scope") + &styled("Deep", "Supply")), &[("word/numbering.xml", &numbering), ("word/styles.xml", &styles)], &rels, ""));
    assert_eq!(t.trim_end(), "1. Scope\n\n1.a) Supply");
}

#[test]
fn bookmarks_left_by_an_older_copy_do_not_clash() {
    let old = r#"<w:p><w:bookmarkStart w:id='0' w:name='_Nivid1'/><w:r><w:t>to to</w:t></w:r><w:bookmarkEnd w:id='0'/></w:p>"#;
    let xml = part(&review(&docx(&(p("the the") + old))).file, "word/document.xml");
    for (name, n) in [("w:name=\"_Nivid1\"", 0), ("w:name=\"_Nivid2\"", 1), ("w:name=\"_Nivid3\"", 1), ("PAGEREF _Nivid2 ", 1), ("PAGEREF _Nivid3 ", 1), ("bookmarkStart w:id=\"0\"", 0)] {
        assert_eq!(xml.matches(name).count(), n, "{name}");
    }
}

#[test]
fn blanks_and_the_rupee_symbol_are_found_in_headers_footers_and_notes() {
    for (kind, root) in [("header", "hdr"), ("footer", "ftr"), ("footnotes", "footnotes"), ("endnotes", "endnotes")] {
        let inside = p("Cost \u{20b9} 500 and ______ to pay");
        let inside = if root.ends_with("notes") { let one = root.trim_end_matches('s'); format!("<w:{one} w:id=\"1\">{inside}</w:{one}>") } else { inside };
        let x = format!(r#"<w:{root} xmlns:w="{W}">{inside}</w:{root}>"#);
        let rels = format!(r#"<Relationship Id="rId5" Type="{REL}/{kind}" Target="x.xml"/>"#);
        let r = review(&docx_with(&p("Bid for desks"), &[("word/x.xml", &x)], &rels, ""));
        for rule in ["R020", "R021"] {
            assert!(comment(&r.file, rule).2.contains("In a header, footer, footnote or text box"), "{kind} {rule}");
        }
    }
}

#[test]
fn very_large_ids_do_not_stop_the_review() {
    let big = r#"<w:p><w:bookmarkStart w:id="18446744073709551615" w:name="a"/><w:bookmarkEnd w:id="18446744073709551615"/><w:bookmarkStart w:id="2147483647" w:name="b"/><w:bookmarkEnd w:id="2147483647"/><w:r><w:t>the the</w:t></w:r></w:p>"#;
    assert!(part(&review(&docx(big)).file, "word/document.xml").contains(r#"<w:bookmarkStart w:id="0" w:name="_Nivid1"/>"#));
}

#[test]
fn a_gap_between_ids_must_hold_all_the_new_ones() {
    let body = raw(r#"<w:bookmarkStart w:id="1" w:name="a"/><w:bookmarkEnd w:id="1"/><w:r><w:t>the the</w:t></w:r>"#) + &p("to to");
    let xml = part(&review(&docx(&body)).file, "word/document.xml");
    for id in 1..=3 {
        assert_eq!(xml.matches(&format!("bookmarkStart w:id=\"{id}\"")).count(), 1, "{id}");
    }
}

#[test]
fn every_form_of_the_comments_part_can_take_more() {
    let rels = format!(r#"<Relationship Id="rId8" Type="{REL}/comments" Target="comments.xml"/>"#);
    let types = r#"<Override PartName="/word/comments.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml"/>"#;
    let with = |x: &str| docx_with(&p("the the"), &[("word/comments.xml", x)], &rels, types);
    let missing = docx_with(&p("the the"), &[], &rels, types);
    for file in [with(&OWN.replace("</w:comments>", "</w:comments >\n")), with(&format!(r#"<w:comments xmlns:w="{W}"/>"#)), with(&format!(r#"<x:comments xmlns:x="{W}"></x:comments>"#)), missing] {
        let f = review(&file).file;
        assert_eq!(comment(&f, "R010").1, "the the");
        assert_eq!(part(&f, "word/_rels/document.xml.rels").matches("/comments\"").count(), 1);
        assert_eq!(part(&f, "[Content_Types].xml").matches("comments+xml").count(), 1);
    }
}

#[test]
fn a_document_without_text_still_gets_its_summary() {
    let header = format!(r#"<w:hdr xmlns:w="{W}">{}</w:hdr>"#, p("the the"));
    let rels = format!(r#"<Relationship Id="rId5" Type="{REL}/header" Target="header1.xml"/>"#);
    let r = review(&docx_with("<w:p/>", &[("word/header1.xml", &header)], &rels, ""));
    assert_eq!(r.findings.len(), 1);
    assert!(part(&r.file, "word/document.xml").contains("R010"));
    assert!(ZipArchive::new(Cursor::new(&r.file)).unwrap().by_name("word/comments.xml").is_err());
}

fn mark(kind: &str) -> String {
    format!(r#"<w:r><w:fldChar w:fldCharType="{kind}"/></w:r>"#)
}

#[test]
fn a_field_inside_the_code_of_another_is_not_read() {
    let run = |s: &str| format!("<w:r><w:t>{s}</w:t></w:r>");
    let body = raw(&(mark("begin") + &mark("begin") + &mark("separate") + &run("the the") + &mark("end") + &mark("separate") + &run("Shown") + &mark("end")));
    assert_eq!(text(&docx(&body)).trim_end(), "Shown");
    // A field that never ends does not hide the next paragraph.
    assert_eq!(text(&docx(&(raw(&mark("begin")) + &p("Next")))).trim_end(), "Next");
}

#[test]
fn words_with_a_reading_aid_above_them_do_not_move_the_comment() {
    let body = raw("<w:r><w:t>the the end </w:t><w:ruby><w:rubyPr/><w:rt><w:r><w:t>aid</w:t></w:r></w:rt><w:rubyBase><w:r><w:t>base</w:t></w:r></w:rubyBase></w:ruby></w:r>");
    assert_eq!(comment(&review(&docx(&body)).file, "R010").1, "the the");
}

// ---------- mistakes that the first tests did not catch ----------

#[test]
fn every_piece_of_a_split_run_keeps_its_look() {
    let look = "<w:rPr><w:b/><w:sz w:val=\"30\"/></w:rPr>";
    let body = raw(&format!("<w:r>{look}<w:t>Before the the after</w:t></w:r>"));
    let xml = part(&review(&docx(&body)).file, "word/document.xml");
    for words in ["Before ", "the the", " after"] {
        assert!(xml.contains(&format!(r#"<w:r>{look}<w:t xml:space="preserve">{words}</w:t></w:r>"#)), "{words}: {xml}");
    }
}

#[test]
fn a_run_with_more_than_one_text_is_marked_in_the_right_place() {
    let body = raw("<w:r><w:t>One</w:t><w:tab/><w:t>the the</w:t><w:tab/><w:t>two</w:t></w:r>");
    let before = docx(&body);
    let f = review(&before).file;
    assert_eq!(comment(&f, "R010").1, "the the");
    assert_eq!(text(&f), text(&before));
}

#[test]
fn other_prefixes_and_strict_files_work() {
    let strict = "http://purl.oclc.org/ooxml/wordprocessingml/main";
    let mut file = docx(&p("the the"));
    for name in ["word/document.xml", "_rels/.rels"] {
        let x = part(&file, name).replace(W, strict).replace(REL, "http://purl.oclc.org/ooxml/officeDocument/relationships");
        let x = x.replace("<w:", "<q:").replace("</w:", "</q:").replace(" w:", " q:").replace("xmlns:w=", "xmlns:q=");
        file = with_part(&file, name, &x);
    }
    let f = review(&file).file;
    assert_eq!(comment(&f, "R010").1, "the the");
    assert!(part(&f, "word/document.xml").contains("<q:commentRangeStart q:id="));
    assert!(part(&f, "word/comments.xml").contains(strict));
    assert!(part(&f, "word/_rels/document.xml.rels").contains("http://purl.oclc.org/ooxml/officeDocument/relationships/comments"));
}

/// The cells of the summary, row by row.
fn summary(file: &[u8]) -> Vec<Vec<String>> {
    let xml = part(file, "word/document.xml");
    let table = &xml[xml.find("Findings summary").unwrap()..];
    let row = |r: &str| r.split("<w:tc>").skip(1).map(|c| c.split("PAGEREF ").nth(1).map_or_else(|| c.split("preserve\">").nth(1).unwrap().split('<').next().unwrap(), |f| f.split(' ').next().unwrap()).to_string()).collect();
    table.split("<w:tr>").skip(2).map(row).collect()
}

#[test]
fn a_row_of_the_summary_shows_its_own_clause_and_page() {
    let r = review(&docx_numbered(&(p("Intro to to all") + &styled("Ann", "Bid form") + &styled("H1", "Payment") + &p("As the the contract says"))));
    let rows = summary(&r.file);
    let shown: Vec<_> = rows.iter().map(|r| (r[0].as_str(), r[1].as_str(), r[3].as_str())).collect();
    assert!(shown.contains(&("R016", "Medium", "Annexure 1 Bid form")), "{shown:?}");
    assert!(shown.contains(&("R010", "Advisory", "")) && shown.contains(&("R010", "Advisory", "Payment")), "{shown:?}");
    let xml = part(&r.file, "word/document.xml");
    for row in &rows {
        // The bookmark that the page field names is on the words of a comment with this id.
        let id = xml.split(&format!("w:name=\"{}\"/><w:commentRangeStart w:id=\"", row[2])).nth(1).unwrap().split('"').next().unwrap().to_string();
        assert!(Document::read(&r.file).unwrap().comments().iter().any(|c| c.id == id && c.text.starts_with(&row[0])), "{row:?}");
    }
}

#[test]
fn text_that_was_moved_away_is_not_read_and_a_table_in_a_cell_stays_in_it() {
    let moved = raw(r#"<w:moveFrom w:id="1" w:author="x"><w:r><w:t>Old</w:t></w:r></w:moveFrom><w:moveTo w:id="2" w:author="x"><w:r><w:t>New</w:t></w:r></w:moveTo>"#);
    assert_eq!(text(&docx(&moved)).trim_end(), "New");
    let inner = format!("<w:tbl><w:tr>{}{}</w:tr></w:tbl><w:p/>", cell(&p("a")), cell(&p("b")));
    assert_eq!(text(&docx(&format!("<w:tbl><w:tr>{}{}</w:tr></w:tbl>", cell(&inner), cell(&p("c"))))).trim_end(), "| a\nb | c |");
}

#[test]
fn a_line_of_the_contents_list_is_not_the_heading() {
    let styles = STYLES.replace("</w:styles>", r#"<w:style w:type="paragraph" w:styleId="T1"><w:name w:val="toc 1"/></w:style></w:styles>"#);
    let rels = format!(r#"<Relationship Id="rId2" Type="{REL}/styles" Target="styles.xml"/>"#);
    let body = p("Bid for desks") + &styled("T1", "Earnest Money Deposit 4") + &p("Text.") + &p("Earnest Money Deposit");
    let mut project = central(20.0);
    project.terms.as_mut().unwrap().emd_pct = Some(9.0);
    let r = word::review(&data(), &docx_with(&body, &[("word/styles.xml", &styles)], &rels, ""), &Options { project: Some(&project), ..Options::default() }).unwrap();
    let emd = r.findings.iter().find(|f| f.rule.starts_with("EMD")).unwrap().rule.clone();
    assert_eq!(comment(&r.file, &format!("{emd} \u{b7}")).1, "Earnest Money Deposit");
}

#[test]
fn each_check_puts_its_comment_on_its_own_words() {
    let warranty = "The warranty shall be 36 months from the date of installation.";
    let body = p("Opening words") + &p(warranty) + &p("The PBG shall be valid for 24 months.") + &p("The cost is \u{20b9} 500.") + &p("The agency shall deposit EPF for its staff.");
    let r = word::review(&data(), &docx(&body), &Options { kind: Some("goods"), ..Options::default() }).unwrap();
    assert_eq!(comment(&r.file, "R018").1, "24 months");
    assert_eq!(comment(&r.file, "R021").1, "\u{20b9}");
    assert!(comment(&r.file, "R014").1.contains("EPF"));
}

#[test]
fn an_annexure_that_is_never_mentioned_has_its_own_reason() {
    let f = review(&docx(&(p("Bid for desks") + &p("Annexure 7") + &p("Name of the bidder")))).file;
    let (_, words, said) = comment(&f, "R016");
    assert_eq!(words, "Annexure 7");
    assert!(said.contains("Bidders may not know when to use it.") && !said.contains("cannot find"), "{said}");
}

#[test]
fn a_rule_that_rests_on_a_document_is_not_verified_until_it_is() {
    let doc = Document::read(&docx(&p("the the"))).unwrap();
    let f = Finding { verified: None, level: Some(2), source: Some("Order of the Moon".into()), ..check_text(&data(), "the the").remove(0) };
    let said = word::comments_for(&data(), &doc, &[f])[0].paragraphs.join("\n");
    assert!(said.contains("Source: Not verified yet") && !said.contains("Moon"), "{said}");
}

#[test]
fn review_uses_the_type_and_the_project() {
    let folder = std::env::temp_dir().join(format!("nivid-review-more-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let (from, project) = (folder.join("Bid.docx"), folder.join("project.json"));
    std::fs::write(&from, docx(&p("The agency shall deposit EPF for its staff."))).unwrap();
    std::fs::write(&project, r#"{"value_cr": 20, "quantity": 100, "terms": {"rule_set": "central", "channel": "gem", "method": "bid", "bid_date": "2026-12-01", "emd_pct": 9}}"#).unwrap();
    let run = |name: &str, more: &[&str]| {
        let to = folder.join(name);
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_nivid-engine")).arg("--data").arg(dir()).arg("review").arg(&from).arg("--out").arg(&to).args(more).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        comments(&std::fs::read(to).unwrap()).into_iter().map(|c| c.2).collect::<String>()
    };
    assert_eq!(run("a.docx", &[]), "");
    assert!(run("b.docx", &["--type", "goods"]).contains("R014"));
    assert!(run("c.docx", &["--project", project.to_str().unwrap()]).contains("EMD-"));
    std::fs::remove_dir_all(&folder).unwrap();
}

/// Not the full Word schema: every part must be well formed, with its elements closed in order.
#[test]
fn every_part_that_is_written_is_well_formed() {
    let body = p("the the end &amp; more") + &format!("<w:tbl><w:tr>{}</w:tr></w:tbl>", cell(&p("[insert x] TBD")));
    let f = review(&docx(&body)).file;
    for name in ["word/document.xml", "word/comments.xml", "[Content_Types].xml", "word/_rels/document.xml.rels"] {
        let xml = part(&f, name);
        let mut reader = quick_xml::Reader::from_str(&xml);
        loop {
            match reader.read_event().unwrap_or_else(|e| panic!("{name}: {e}")) {
                quick_xml::events::Event::Eof => break,
                quick_xml::events::Event::Start(e) | quick_xml::events::Event::Empty(e) => e.attributes().for_each(|a| drop(a.unwrap())),
                _ => {}
            }
        }
        assert!(!xml.contains('\u{e000}'), "{name}");
    }
}

// ---------- faults found in the second review ----------

fn with_footers(body: &str, footers: &[String]) -> Vec<u8> {
    let names: Vec<String> = (0..footers.len()).map(|n| format!("word/footer{n}.xml")).collect();
    let parts: Vec<(&str, &str)> = names.iter().zip(footers).map(|(n, x)| (n.as_str(), x.as_str())).collect();
    let rels: String = (0..footers.len()).map(|n| format!(r#"<Relationship Id="rId5{n}" Type="{REL}/footer" Target="footer{n}.xml"/>"#)).collect();
    docx_with(body, &parts, &rels, "")
}

fn footer(inside: &str) -> String {
    format!(r#"<w:ftr xmlns:w="{W}">{}</w:ftr>"#, p(inside))
}

#[test]
fn a_footer_that_cannot_be_read_is_never_skipped_in_silence() {
    let x = format!(r#"<ftr xmlns="{W}"><p><r><t>TBD</t></r></p></ftr>"#);
    assert!(try_review(&with_footers(&p("Bid for desks"), &[x])).err().expect("an error").contains("unusual form"));
}

#[test]
fn each_different_blank_in_a_footer_or_text_box_is_asked_about_once_and_does_not_block() {
    let one = footer("Signature: __________");
    let r = review(&with_footers(&p("Bid for desks"), &[footer("Page ___ of ___"), one.clone(), one.clone(), one, footer("Buyer to confirm the date")]));
    let found: Vec<&Finding> = r.findings.iter().filter(|f| f.rule == "R020").collect();
    assert_eq!(found.iter().map(|f| (f.severity.as_str(), f.blocks_publish)).collect::<Vec<_>>(), [("medium", false); 3]);
    // A note to the buyer is not hidden behind a blank, and each is quoted without more words.
    let place = "In a header, footer, footnote or text box: ";
    assert_eq!(found.iter().map(|f| f.detail.strip_prefix(place).unwrap()).collect::<Vec<_>>(), ["Page ___ of ___", "Signature: __________", "Buyer to confirm the date"]);
    let photo = format!("<w:r><w:pict><w:txbxContent>{}</w:txbxContent></w:pict></w:r>", p("Photo ________"));
    let r = review(&docx(&(p("Annexure 1 - Form to be filled in by the bidder") + &raw(&photo))));
    assert!(r.findings.iter().all(|f| f.severity != "high"), "{:?}", r.findings);
}

#[test]
fn the_same_words_in_many_footers_give_one_finding() {
    let r = review(&with_footers(&p("Bid for desks"), &[footer("Pay the the fee"), footer("Pay the the fee")]));
    assert_eq!(r.findings.iter().filter(|f| f.rule == "R010").count(), 1);
}

#[test]
fn a_finding_from_a_footer_does_not_land_on_other_words() {
    let body = p("Bid for desks") + &p("The desks shall be new and of good make.") + &p("They shall be delivered to the school.");
    let r = review(&with_footers(&body, &[footer("Some words that come first in this footer, then the the end")]));
    assert_eq!(comment(&r.file, "R010").1, "Bid for desks");
}

#[test]
fn checks_that_compare_parts_leave_out_the_footers() {
    let r = review(&with_footers(&p("Bid for desks"), &[footer("See Annexure 9 for the list")]));
    assert!(r.findings.is_empty(), "{:?}", r.findings);
}

#[test]
fn a_mark_before_the_words_is_not_part_of_the_comment() {
    let f = review(&docx(&(p("Date:............ in the hall") + &p("It ends.Buyer to confirm")))).file;
    let words: Vec<String> = comments(&f).into_iter().filter(|c| c.2.contains("R020")).map(|c| c.1).collect();
    assert_eq!(words.len(), 2, "{words:?}");
    assert!(words[0].starts_with("...") && words[1].starts_with("Buyer"), "{words:?}");
}

#[test]
fn an_embedded_file_with_macros_does_not_make_the_document_one() {
    let macro_sheet = r#"<Default Extension="xlsm" ContentType="application/vnd.ms-excel.sheet.macroEnabled.12"/>"#;
    assert!(try_review(&docx_with(&p("the the"), &[], "", macro_sheet)).is_ok());
    let types = part(&docx(""), "[Content_Types].xml").replace("wordprocessingml.document.main", "wordprocessingml.template.main");
    assert!(try_review(&with_part(&docx(""), "[Content_Types].xml", &types)).err().expect("an error").contains("template"));
    let types = types.replace("vnd.openxmlformats-officedocument.wordprocessingml.template.main", "vnd.ms-word.template.macroEnabledTemplate.main");
    assert!(try_review(&with_part(&docx(""), "[Content_Types].xml", &types)).err().expect("an error").contains("template"));
}

#[test]
fn a_form_field_inside_the_code_of_another_field_is_followed() {
    let run = |s: &str| format!("<w:r><w:t>{s}</w:t></w:r>");
    let form = r#"<w:r><w:fldChar w:fldCharType="begin"><w:ffData><w:name w:val="x"/></w:ffData></w:fldChar></w:r>"#;
    let body = raw(&(mark("begin") + form + &mark("separate") + &run("the the") + &mark("end") + &run("the the") + &mark("separate") + &run("Shown") + &mark("end")));
    assert_eq!(text(&docx(&body)).trim_end(), "Shown");
}

#[test]
fn a_level_can_start_again_after_a_chosen_higher_level() {
    let level = |n: u8, more: &str| format!(r#"<w:lvl w:ilvl="{n}"><w:start w:val="1"/><w:numFmt w:val="decimal"/>{more}<w:lvlText w:val="%{}"/></w:lvl>"#, n + 1);
    let numbering = format!(r#"<w:numbering xmlns:w="{W}"><w:abstractNum w:abstractNumId="1">{}{}{}</w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="1"/></w:num></w:numbering>"#, level(0, ""), level(1, ""), level(2, r#"<w:lvlRestart w:val="1"/>"#));
    let rels = format!(r#"<Relationship Id="rId1" Type="{REL}/numbering" Target="numbering.xml"/>"#);
    let body: String = [0, 1, 2, 1, 2, 0, 1, 2].iter().map(|l| listed(1, *l, "x")).collect();
    let t = text(&docx_with(&body, &[("word/numbering.xml", &numbering)], &rels, ""));
    assert_eq!(t.split_whitespace().filter(|w| *w != "x").collect::<String>(), "11122211");
}

#[test]
fn findings_with_the_same_start_but_another_end_stay_apart() {
    let doc = Document::read(&docx(&p("One two three"))).unwrap();
    let base = check_text(&data(), "the the").remove(0);
    let c = word::comments_for(&data(), &doc, &[Finding { at: Some(0..3), ..base.clone() }, Finding { at: Some(0..7), ..base }]);
    assert_eq!(c.iter().map(|c| c.at.clone().unwrap()).collect::<Vec<_>>(), [0..3, 0..7]);
}
