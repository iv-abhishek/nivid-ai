//! Word comments, second half (TASK-W1, steps 5 to 8): the file comes back from the officer,
//! and then the final draft, the decision summary and the publish copy. All text is made up.

use nivid_engine::word::{self, Document, Options, Point, Record, Reviewed, Status};
use nivid_engine::*;
use serde_json::Value;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const HINDI: &str = "\u{92a}\u{941}\u{930}\u{93e}\u{928}\u{93e} \u{905}\u{928}\u{941}\u{92c}\u{902}\u{927}";

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn data() -> Data {
    Data::load(&dir()).expect("seed data loads")
}

/// A copy of the data with one file changed.
fn data_with(name: &str, file: &str, edit: impl Fn(&mut Value)) -> Data {
    let to = std::env::temp_dir().join(format!("nivid-round-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&to).unwrap();
    for f in std::fs::read_dir(dir()).unwrap().flatten().filter(|f| f.path().is_file()) {
        std::fs::copy(f.path(), to.join(f.file_name())).unwrap();
    }
    let mut v: Value = serde_json::from_str(&std::fs::read_to_string(to.join(file)).unwrap()).unwrap();
    edit(&mut v);
    std::fs::write(to.join(file), v.to_string()).unwrap();
    Data::load(&to).unwrap()
}

// ---------- files ----------

type Parts = Vec<(String, Vec<u8>)>;

fn unzip(file: &[u8]) -> Parts {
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

fn zip(parts: &Parts) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, raw) in parts {
        zip.start_file(name.as_str(), SimpleFileOptions::default()).unwrap();
        zip.write_all(raw).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn part(file: &[u8], name: &str) -> String {
    let all = unzip(file);
    let found = all.iter().find(|(n, _)| n == name).unwrap_or_else(|| panic!("no part {name}"));
    String::from_utf8(found.1.clone()).unwrap()
}

fn has(file: &[u8], name: &str) -> bool {
    unzip(file).iter().any(|(n, _)| n == name)
}

/// The file with one part changed.
fn edit(file: &[u8], name: &str, change: impl Fn(&str) -> String) -> Vec<u8> {
    let mut all = unzip(file);
    let p = all.iter_mut().find(|(n, _)| n == name).unwrap_or_else(|| panic!("no part {name}"));
    let before = String::from_utf8(p.1.clone()).unwrap();
    let after = change(&before);
    assert_ne!(before, after, "nothing changed in {name}");
    p.1 = after.into_bytes();
    zip(&all)
}

fn replace(file: &[u8], from: &str, to: &str) -> Vec<u8> {
    edit(file, "word/document.xml", |x| x.replacen(from, to, 1))
}

fn add_part(file: &[u8], name: &str, text: &str, kind: &str, link: &str) -> Vec<u8> {
    let mut all = unzip(file);
    all.push((name.into(), text.as_bytes().to_vec()));
    let f = edit(&zip(&all), "[Content_Types].xml", |x| x.replace("</Types>", &format!(r#"<Override PartName="/{name}" ContentType="{kind}"/></Types>"#)));
    edit(&f, "word/_rels/document.xml.rels", |x| x.replace("</Relationships>", &format!(r#"<Relationship Id="rX{}" Type="{link}" Target="/{name}"/></Relationships>"#, name.len())))
}

fn docx(body: &str) -> Vec<u8> {
    let document = format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="{W}" xmlns:r="{REL}"><w:body>{body}<w:sectPr><w:pgSz w:w="11906" w:h="16838"/></w:sectPr></w:body></w:document>"#);
    let types = r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#;
    let top = format!(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{REL}/officeDocument" Target="word/document.xml"/></Relationships>"#);
    let links = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"></Relationships>"#;
    let all = [("[Content_Types].xml", types), ("_rels/.rels", &top), ("word/document.xml", &document), ("word/_rels/document.xml.rels", links)];
    zip(&all.iter().map(|(n, t)| (n.to_string(), t.as_bytes().to_vec())).collect())
}

fn p(text: &str) -> String {
    format!(r#"<w:p><w:r><w:t xml:space="preserve">{text}</w:t></w:r></w:p>"#)
}

fn text(file: &[u8]) -> String {
    Document::read(file).unwrap().text().to_string()
}

// ---------- what an officer does in Word ----------

/// Word gives each comment an id of its own when it saves the file.
fn with_ids(file: &[u8]) -> Vec<u8> {
    if part(file, "word/comments.xml").contains("w14:paraId") {
        return file.to_vec();
    }
    edit(file, "word/comments.xml", |x| {
        let mut out = String::new();
        for (n, piece) in x.split("</w:comment>").enumerate() {
            match piece.rfind("<w:p>") {
                Some(at) => out += &format!(r#"{}<w:p w14:paraId="{:08X}">{}</w:comment>"#, &piece[..at], 0x1000 + n, &piece[at + 5..]),
                None => out += piece,
            }
        }
        out.replacen("<w:comments ", r#"<w:comments xmlns:w14="http://schemas.microsoft.com/office/word/2010/wordml" "#, 1)
    })
}

/// The id in the file, and the id of the last paragraph, of the comment that holds `with`.
fn ids(file: &[u8], with: &str) -> (String, String) {
    let x = part(file, "word/comments.xml");
    let c = x.split("<w:comment ").find(|c| c.contains(with)).unwrap_or_else(|| panic!("no comment with {with}"));
    let after = |key: &str| c.rsplit_once(key).map(|(_, s)| s.split('"').next().unwrap().to_string()).unwrap_or_default();
    let id = c.split_once("w:id=\"").unwrap().1.split('"').next().unwrap().to_string();
    (id, after("w14:paraId=\""))
}

/// Replies to a comment, resolves it, or both.
fn answer(file: &[u8], with: &str, reply: Option<&str>, resolved: bool) -> Vec<u8> {
    let mut f = with_ids(file);
    let (id, para) = ids(&f, with);
    let mut list = format!(r#"<w15:commentEx w15:paraId="{para}" w15:done="{}"/>"#, u8::from(resolved));
    if let Some(reply) = reply {
        let own = format!("{:08X}", 0x9000 + id.parse::<u32>().unwrap());
        f = edit(&f, "word/comments.xml", |x| {
            x.replace("</w:comments>", &format!(r#"<w:comment w:id="9{id}" w:author="Officer Name" w:date="2026-12-01T10:00:00Z" w:initials="ON"><w:p w14:paraId="{own}"><w:r><w:t>{reply}</w:t></w:r></w:p></w:comment></w:comments>"#))
        });
        f = edit(&f, "word/document.xml", |x| {
            x.replace(&format!(r#"<w:commentRangeStart w:id="{id}"/>"#), &format!(r#"<w:commentRangeStart w:id="{id}"/><w:commentRangeStart w:id="9{id}"/>"#))
                .replace(&format!(r#"<w:r><w:commentReference w:id="{id}"/></w:r>"#), &format!(r#"<w:r><w:commentReference w:id="{id}"/></w:r><w:commentRangeEnd w:id="9{id}"/><w:r><w:rPr><w:rStyle w:val="CommentReference"/></w:rPr><w:commentReference w:id="9{id}"/></w:r>"#))
        });
        list += &format!(r#"<w15:commentEx w15:paraId="{own}" w15:paraIdParent="{para}" w15:done="{}"/>"#, u8::from(resolved));
    }
    if has(&f, "word/commentsExtended.xml") {
        return edit(&f, "word/commentsExtended.xml", |x| x.replace("</w15:commentsEx>", &format!("{list}</w15:commentsEx>")));
    }
    let all = format!(r#"<w15:commentsEx xmlns:w15="http://schemas.microsoft.com/office/word/2012/wordml">{list}</w15:commentsEx>"#);
    add_part(&f, "word/commentsExtended.xml", &all, "application/vnd.openxmlformats-officedocument.wordprocessingml.commentsExtended+xml", "http://schemas.microsoft.com/office/2011/relationships/commentsExtended")
}

fn delete_comment(file: &[u8], with: &str) -> Vec<u8> {
    let (id, _) = ids(file, with);
    let f = edit(file, "word/comments.xml", |x| {
        let at = x.find(&format!(r#"<w:comment w:id="{id}""#)).unwrap();
        let end = at + x[at..].find("</w:comment>").unwrap() + "</w:comment>".len();
        format!("{}{}", &x[..at], &x[end..])
    });
    edit(&f, "word/document.xml", |x| {
        x.replace(&format!(r#"<w:commentRangeStart w:id="{id}"/>"#), "").replace(&format!(r#"<w:commentRangeEnd w:id="{id}"/>"#), "").replace(&format!(r#"<w:r><w:commentReference w:id="{id}"/></w:r>"#), "")
    })
}

/// A comment that the officer writes on the words "own words".
fn own_comment(file: &[u8], text: &str) -> Vec<u8> {
    let body = format!(r#"<w:comment w:id="77" w:author="Officer Name" w:initials="ON"><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:comment>"#);
    let f = if has(file, "word/comments.xml") {
        edit(file, "word/comments.xml", |x| x.replace("</w:comments>", &format!("{body}</w:comments>")))
    } else {
        let all = format!(r#"<w:comments xmlns:w="{W}">{body}</w:comments>"#);
        add_part(file, "word/comments.xml", &all, "application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml", &format!("{REL}/comments"))
    };
    replace(&f, r#"<w:r><w:t xml:space="preserve">own words</w:t></w:r>"#, r#"<w:commentRangeStart w:id="77"/><w:r><w:t xml:space="preserve">own words</w:t></w:r><w:commentRangeEnd w:id="77"/><w:r><w:commentReference w:id="77"/></w:r>"#)
}

// ---------- Nivid ----------

fn with(record: &Record) -> Options<'_> {
    Options { record: Some(record), ..Options::default() }
}

fn first(body: &str) -> Reviewed {
    word::review(&data(), &docx(body), &Options::default()).unwrap()
}

fn again(file: &[u8], record: &Record) -> Reviewed {
    word::review(&data(), file, &with(record)).unwrap()
}

fn points(file: &[u8], record: &Record) -> Vec<Point> {
    word::decisions(&data(), file, &with(record)).unwrap().points
}

/// The only point with this rule id.
fn point(file: &[u8], record: &Record, rule: &str) -> Point {
    let mut all: Vec<Point> = points(file, record).into_iter().filter(|x| x.rule == rule).collect();
    assert_eq!(all.len(), 1, "{rule}: {all:?}");
    all.remove(0)
}

fn comments_with(file: &[u8], what: &str) -> usize {
    Document::read(file).unwrap().comments().iter().filter(|c| c.text.contains(what)).count()
}

const TWICE: &str = "The bidder shall submit the the form.";
/// It blocks the publish copy.
const BLANK: &str = "The place of delivery is TBC.";
const EITHER: &str = "Supply of lamps; or";

fn body() -> String {
    p("1.1 Scope of the work") + &p(TWICE) + &p("The lamps are for the hall.") + &p("own words") + &p(EITHER)
}

/// The words of a comment, changed inside the marks that Nivid put around them.
fn change_words(file: &[u8], from: &str, to: &str) -> Vec<u8> {
    replace(file, &format!(">{from}</w:t>"), &format!(">{to}</w:t>"))
}

// ---------- 5. round trip ----------

#[test]
fn a_file_that_nobody_touched_has_only_pending_points() {
    let r = first(&body());
    let all = points(&r.file, &r.record);
    assert_eq!(all.len(), r.findings.len());
    assert!(all.iter().all(|x| x.status == Status::Pending && x.reason.is_none()), "{all:?}");
}

// 12
#[test]
fn a_reply_is_the_reason_for_keeping_the_words() {
    let r = first(&body());
    for resolved in [true, false] {
        let f = answer(&r.file, "R010", Some("The form is called &quot;the the&quot;."), resolved);
        let x = point(&f, &r.record, "R010");
        assert_eq!((x.status, x.reason.as_deref()), (Status::Kept, Some("The form is called \"the the\".")));
        assert_eq!(point(&f, &r.record, "R011").status, Status::Pending);
        assert_eq!(comments_with(&again(&f, &r.record).file, "R010 \u{b7}"), 1, "not raised again");
    }
}

// 13
#[test]
fn a_comment_resolved_without_a_reply_has_no_reason() {
    let r = first(&body());
    let f = answer(&r.file, "R010", None, true);
    let x = point(&f, &r.record, "R010");
    assert_eq!((x.status, x.reason), (Status::KeptNoReason, None));
    assert_eq!(point(&answer(&r.file, "R010", Some(" "), false), &r.record, "R010").status, Status::Pending, "an empty reply says nothing");
}

// 14
#[test]
fn a_deleted_comment_means_that_the_words_were_kept() {
    let r = first(&body());
    let f = delete_comment(&r.file, "R010");
    assert_eq!(point(&f, &r.record, "R010").status, Status::KeptCommentDeleted);
    let second = again(&f, &r.record);
    assert_eq!(comments_with(&second.file, "R010"), 0, "not raised again");
    assert_eq!(point(&second.file, &second.record, "R010").status, Status::KeptCommentDeleted, "and still known in the round after");
}

// 15
#[test]
fn changed_words_are_checked_again() {
    let r = first(&body());
    let f = change_words(&r.file, "the the", "the");
    assert_eq!(point(&f, &r.record, "R010").status, Status::Changed);
    // Changed, but the point is still there.
    let f = change_words(&r.file, "the the", "form form");
    let x = point(&f, &r.record, "R010");
    assert_eq!(x.status, Status::Pending);
    let second = again(&f, &r.record);
    assert_eq!(comments_with(&second.file, "The words were changed, but the point is still there."), 1);
    assert_eq!(point(&second.file, &second.record, "R010").status, Status::Pending, "one point, not two");
    assert_eq!(text(&second.file), text(&f));
}

#[test]
fn a_point_that_was_settled_in_another_place_is_changed() {
    let r = first(&(p("Fill in Annexure 7.") + &p("The end.")));
    let f = replace(&r.file, r#"<w:p><w:r><w:t xml:space="preserve">The end."#, &(p("Annexure 7: Bid form") + r#"<w:p><w:r><w:t xml:space="preserve">The end."#));
    assert_eq!(point(&f, &r.record, "R016").status, Status::Changed);
}

#[test]
fn a_deleted_clause_is_not_a_changed_one() {
    let r = first(&body());
    let bare = delete_comment(&r.file, "R010");
    let x = part(&bare, "word/document.xml");
    let at = x.find("The bidder shall submit").unwrap();
    let clause = &x[x[..at].rfind("<w:p>").unwrap()..at + x[at..].find("</w:p>").unwrap() + 6];
    // Word takes the comment out with the words.
    let f = replace(&bare, clause, "");
    assert_eq!(point(&f, &r.record, "R010").status, Status::Deleted);
    // Typed over as a whole, so that the marks are gone too.
    let f = replace(&bare, clause, &p("The bidder shall submit the form."));
    assert_eq!(point(&f, &r.record, "R010").status, Status::Changed);
}

// 16
#[test]
fn a_kept_point_comes_back_when_its_rule_changes() {
    let r = first(&body());
    let f = answer(&r.file, "R010", Some("It is right."), true);
    let row = |key: &'static str, value: &'static str| {
        data_with(key, "rules.json", move |v| v["rules"].as_array_mut().unwrap().iter_mut().filter(|r| r["id"] == "R010").for_each(|r| r[key] = value.into()))
    };
    let second = word::review(&row("severity", "high"), &f, &with(&r.record)).unwrap();
    assert_eq!(comments_with(&second.file, "The rule behind this point has changed"), 1);
    let x = second.record.points.iter().find(|x| x.rule == "R010").unwrap();
    assert_eq!((x.status, x.reason.as_deref()), (Status::Pending, Some("It is right.")), "the old reason is not lost");
    // Other wording is not another rule.
    let second = word::review(&row("why", "Other words."), &f, &with(&r.record)).unwrap();
    assert_eq!(comments_with(&second.file, "The rule behind this point has changed"), 0);
}

#[test]
fn the_limit_behind_a_check_counts_as_its_rule() {
    let r = first(&(p("The comprehensive warranty is 5 years.") + &p("The PBG shall be valid for 42 months.")));
    let f = answer(&r.file, "R018", Some("The finance wing agreed."), true);
    let other = data_with("limit", "terms.json", |v| v["rows"].as_array_mut().unwrap().iter_mut().filter(|r| r["id"] == "PBG-08").for_each(|r| r["days"] = 90.into()));
    let second = word::review(&other, &f, &with(&r.record)).unwrap();
    assert_eq!(comments_with(&second.file, "The rule behind this point has changed"), 1);
}

#[test]
fn a_row_that_the_owner_verifies_does_not_raise_kept_points_again() {
    let project: Project = serde_json::from_str(r#"{"value_cr": 20, "quantity": 100, "terms": {"rule_set": "central", "channel": "gem", "method": "bid", "bid_date": "2026-12-23", "pbg_pct": 10}}"#).unwrap();
    let options = Options { project: Some(&project), ..Options::default() };
    let r = word::review(&data(), &docx(&p("Performance security")), &options).unwrap();
    let kept = r.record.points.iter().find(|x| x.rule.starts_with("PBG-")).expect("a point on the PBG").rule.clone();
    let f = answer(&r.file, &kept, Some("Approved."), true);
    let verified = data_with("verified", "terms.json", |v| v["rows"].as_array_mut().unwrap().iter_mut().for_each(|r| r["verified"] = true.into()));
    let all = word::decisions(&verified, &f, &with(&r.record)).unwrap().points;
    assert_eq!(all.iter().find(|x| x.rule == kept).unwrap().status, Status::Kept);
}

#[test]
fn a_new_mistake_in_the_returned_file_is_raised() {
    let r = first(&body());
    let f = replace(&r.file, "The lamps are for the hall.", "The lamps are for for the hall.");
    let second = again(&f, &r.record);
    assert_eq!(second.record.points.iter().filter(|x| x.rule == "R010").count(), 2);
    assert_eq!(comments_with(&second.file, "R010"), 2);
}

#[test]
fn the_pages_of_nivid_are_replaced_and_show_each_decision() {
    let r = first(&body());
    let f = answer(&r.file, "R010", Some("It is right."), true);
    let second = again(&f, &r.record);
    let x = part(&second.file, "word/document.xml");
    assert_eq!(x.matches("How to read Nivid comments").count(), 1);
    assert_eq!(x.matches("Findings summary").count(), 1);
    assert!(x.contains(">Kept<") && x.contains(">Pending decision<"), "{x}");
    assert_eq!(text(&second.file), text(&r.file));
    // Each page number in the summary points to a mark that is there.
    for name in x.split("PAGEREF ").skip(1).map(|s| s.split(' ').next().unwrap()) {
        assert!(x.contains(&format!(r#"w:name="{name}""#)), "{name}");
    }
}

// 20
#[test]
fn the_officers_own_comments_and_replies_are_never_touched() {
    let r = first(&body());
    let f = own_comment(&answer(&r.file, "R010", Some("It is right."), true), "Ask the finance wing");
    let second = again(&f, &r.record);
    let of = |file: &[u8]| part(file, "word/comments.xml").split("<w:comment ").filter(|c| c.contains("Officer Name")).map(|c| c.split("</w:comment>").next().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!(of(&f).len(), 2);
    assert_eq!(of(&second.file), of(&f));
    assert_eq!(part(&second.file, "word/commentsExtended.xml"), part(&f, "word/commentsExtended.xml"));
    let open = word::decisions(&data(), &f, &with(&r.record)).unwrap().open_comments;
    assert_eq!(open.iter().map(|c| c.text.as_str()).collect::<Vec<_>>(), ["Ask the finance wing"], "a reply to Nivid is not a comment of its own");
}

#[test]
fn without_the_record_nivid_says_what_it_cannot_tell() {
    let r = first(&body());
    let f = delete_comment(&answer(&r.file, "R011", Some("The list goes on."), true), "R010");
    let e = word::review(&data(), &f, &Options::default()).err().expect("a review needs the record");
    assert!(e.contains("record"), "{e}");
    let d = word::decisions(&data(), &f, &Options::default()).unwrap();
    assert!(d.notes.iter().any(|n| n.contains("cannot tell")), "{:?}", d.notes);
    let kept = d.points.iter().find(|x| x.rule == "R011").unwrap();
    assert_eq!((kept.status, kept.reason.as_deref()), (Status::Kept, Some("The list goes on.")));
    assert_eq!(d.points.iter().find(|x| x.rule == "R010").unwrap().status, Status::Pending, "never called deleted");
}

#[test]
fn a_record_of_another_file_is_refused() {
    let (one, other) = (first(&body()), first(&p("Pay the the bill.")));
    let e = word::review(&data(), &one.file, &with(&other.record)).err().expect("an error");
    assert!(e.contains("another file"), "{e}");
}

#[test]
fn the_record_can_be_saved_and_read_again() {
    let r = first(&body());
    let json = serde_json::to_string(&r.record).unwrap();
    assert_eq!(Record::parse(&json).unwrap(), r.record);
    assert!(Record::parse(&json.replacen("\"version\":1", "\"version\":9", 1)).is_err());
    assert!(!json.contains("Officer"), "no names");
}

#[test]
fn the_type_of_the_first_review_is_used_again() {
    let options = Options { kind: Some("goods"), ..Options::default() };
    let r = word::review(&data(), &docx(&p("The bidder shall pay minimum wages.")), &options).unwrap();
    assert_eq!(point(&r.file, &r.record, "R014").status, Status::Pending, "not settled only because the type was left out");
}

// ---------- 6. final draft ----------

// 18
#[test]
fn the_final_draft_has_nothing_of_nivid_and_keeps_the_officers_comments() {
    let r = first(&body());
    let f = own_comment(&answer(&r.file, "R010", Some("It is right."), true), "Ask the finance wing");
    let d = word::final_draft(&data(), &f, &with(&r.record)).unwrap();
    assert_eq!(text(&d.file), text(&docx(&body())));
    let left = Document::read(&d.file).unwrap();
    assert_eq!(left.comments().iter().map(|c| c.text.as_str()).collect::<Vec<_>>(), ["Ask the finance wing"]);
    assert_eq!(d.state.open_comments.len(), 1);
    for (name, raw) in unzip(&d.file) {
        let s = String::from_utf8_lossy(&raw);
        assert!(!s.contains("Nivid") && !s.contains("nivid"), "{name}: {s}");
    }
    let x = part(&d.file, "word/document.xml");
    assert_eq!((x.matches("commentRangeStart").count(), x.matches("commentRangeEnd").count(), x.matches("commentReference").count()), (1, 1, 1));
    assert!(!x.contains("CommentReference"), "no empty run is left");
    assert!(!part(&d.file, "word/commentsExtended.xml").contains("commentEx "));
}

#[test]
fn decisions_live_on_after_the_final_draft() {
    let r = first(&body());
    let f = answer(&r.file, "R010", Some("It is right."), true);
    let d = word::final_draft(&data(), &f, &with(&r.record)).unwrap();
    for record in [&d.record, &r.record] {
        let e = point(&d.file, record, "R011");
        assert_eq!(e.status, Status::Pending, "Nivid took the comment out, not the officer");
    }
    assert_eq!(point(&d.file, &d.record, "R010").status, Status::Kept);
}

// ---------- 6. decision summary ----------

fn summary_of(file: &[u8], record: &Record) -> String {
    text(&word::summary(&data(), file, &with(record)).unwrap().file)
}

// 17
#[test]
fn the_decision_summary_lists_each_high_and_medium_point_once() {
    let r = first(&(p("Fill in [insert the date] here.") + &p("The fee is \u{20b9} 500.") + &p(BLANK) + &body()));
    let f = answer(&r.file, "R020", Some("The form has this name, and costs \u{20b9} 500."), true);
    let s = summary_of(&f, &r.record);
    let d = data();
    for x in points(&f, &r.record) {
        let listed = ["high", "medium"].contains(&x.severity.as_str());
        assert_eq!(s.matches(x.message.as_str()).count(), usize::from(listed), "{} in {s}", x.rule);
    }
    let at = |what: &str| s.find(what).unwrap_or_else(|| panic!("no '{what}' in {s}"));
    let message = |id: &str| d.rules.iter().find(|r| r.id == id).unwrap().message.clone();
    assert!(at("Pending decision") < at(&message("R015")) && at(&message("R015")) < at(&message("R011")), "the serious ones first: {s}");
    assert!(at(&message("R011")) < at(&message("R020")), "decided ones after the pending ones");
    assert!(s.contains("The form has this name, and costs Rs. 500."), "{s}");
    assert!(s.contains("1.1 Scope of the work") && !s.contains('\u{20b9}'));
    assert!(!s.contains("Officer Name"));
    assert!(s.contains("Not for publication"));
}

// 19
#[test]
fn a_reply_that_is_not_in_english_is_flagged_and_not_translated() {
    let r = first(&(p(HINDI) + &body()));
    let f = answer(&r.file, "R011", Some(HINDI), true);
    let made = word::summary(&data(), &f, &with(&r.record)).unwrap();
    let s = text(&made.file);
    assert!(s.contains("not in English") && !s.contains(HINDI), "{s}");
    assert!(!s.chars().any(|c| ('\u{900}'..='\u{97f}').contains(&c)), "the summary is in English only: {s}");
    assert!(made.state.notes.iter().any(|n| n.contains("R011") && n.contains("English")), "{:?}", made.state.notes);
}

#[test]
fn open_tracked_changes_are_listed() {
    let r = first(&body());
    let f = replace(&r.file, "The lamps are for the hall.</w:t></w:r>", r#"The lamps are for the hall.</w:t></w:r><w:ins w:id="501" w:author="Officer Name" w:date="2026-12-01T10:00:00Z"><w:r><w:t> Two more lamps.</w:t></w:r></w:ins><w:del w:id="502" w:author="Officer Name"><w:r><w:delText>Old words</w:delText></w:r></w:del>"#);
    let f = replace(&f, r#"<w:pgSz w:w="11906" w:h="16838"/>"#, r#"<w:pgSz w:w="11906" w:h="16838"/><w:sectPrChange w:id="503" w:author="Officer Name"><w:sectPr/></w:sectPrChange>"#);
    let d = word::decisions(&data(), &f, &with(&r.record)).unwrap();
    assert_eq!(d.changes.len(), 3, "{:?}", d.changes);
    let s = summary_of(&f, &r.record);
    assert!(s.contains("Two more lamps.") && s.contains("Old words"), "{s}");
}

#[test]
fn the_lines_of_a_drawing_are_not_tracked_changes() {
    let shape = r#"<w:p><w:r><w:drawing><a:path xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:moveTo><a:pt x="0" y="0"/></a:moveTo></a:path></w:drawing></w:r></w:p>"#;
    assert_eq!(word::decisions(&data(), &docx(&(p("Text.") + shape)), &Options::default()).unwrap().changes, []);
}

// ---------- 6. publish copy ----------

fn clean_body() -> String {
    p("1.1 Scope of the work") + &p("The lamps are for the hall.") + &p("own words")
}

/// A file with all that Word may store about a person or a machine.
fn personal() -> Vec<u8> {
    let run = r#"<w:p w:rsidR="00AB12CD" w:rsidRDefault="00AB12CD" w14:paraId="0A0B0C0D" w14:textId="77777777"><w:sdt><w:sdtPr><w:alias w:val="Title"/><w:dataBinding w:xpath="/x" w:storeItemID="{6C3C8BC8}"/></w:sdtPr><w:sdtContent><w:r w:rsidRPr="00AB12CD"><w:t>Bid for lamps</w:t></w:r></w:sdtContent></w:sdt></w:p>"#;
    let f = edit(&docx(&(run.to_string() + &clean_body())), "word/document.xml", |x| x.replacen("<w:document ", r#"<w:document xmlns:w14="http://schemas.microsoft.com/office/word/2010/wordml" "#, 1));
    let f = replace(&f, "<w:pgSz", r#"<w:printerSettings r:id="rPrint"/><w:pgSz"#);
    let f = edit(&f, "word/document.xml", |x| x.replacen(r#"<w:printerSettings r:id="rPrint"/><w:pgSz w:w="11906" w:h="16838"/>"#, r#"<w:pgSz w:w="11906" w:h="16838"/><w:printerSettings r:id="rPrint"/>"#, 1));
    let mut all = unzip(&f);
    let secret = "Secret Person";
    let settings = format!(r#"<w:settings xmlns:w="{W}" xmlns:r="{REL}" xmlns:w15="http://schemas.microsoft.com/office/word/2012/wordml"><w:zoom w:percent="100"/><w:attachedTemplate r:id="rT"/><w:defaultTabStop w:val="720"/><w:rsids><w:rsidRoot w:val="00AB12CD"/><w:rsid w:val="00AB12CD"/></w:rsids><w:docVars><w:docVar w:name="x" w:val="{secret}"/></w:docVars><w15:docId w15:val="{{AAAA}}"/></w:settings>"#);
    let links = |list: &str| format!(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{list}</Relationships>"#);
    for (name, text) in [
        ("docProps/core.xml", format!(r#"<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:creator>{secret}</dc:creator></cp:coreProperties>"#)),
        ("docProps/app.xml", format!(r#"<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties"><Company>{secret}</Company><AppVersion>16.0000</AppVersion></Properties>"#)),
        ("docProps/custom.xml", secret.into()),
        ("docMetadata/LabelInfo.xml", secret.into()),
        ("customXml/item1.xml", secret.into()),
        ("customXml/itemProps1.xml", secret.into()),
        ("customXml/_rels/item1.xml.rels", links(&format!(r#"<Relationship Id="rId1" Type="{REL}/customXmlProps" Target="itemProps1.xml"/>"#))),
        ("word/settings.xml", settings),
        ("word/_rels/settings.xml.rels", links(&format!(r#"<Relationship Id="rT" Type="{REL}/attachedTemplate" Target="file:///C:\Users\{secret}\Normal.dotm" TargetMode="External"/>"#))),
        ("word/printerSettings1.bin", secret.into()),
        ("word/people.xml", secret.into()),
        ("word/theme/unknown.xml", "<keep/>".into()),
    ] {
        all.push((name.into(), text.into_bytes()));
    }
    let f = edit(&zip(&all), "[Content_Types].xml", |x| {
        let own = ["docProps/core.xml", "docProps/app.xml", "docProps/custom.xml", "docMetadata/LabelInfo.xml", "customXml/itemProps1.xml", "word/settings.xml", "word/people.xml"];
        x.replace("</Types>", &(own.map(|n| format!(r#"<Override PartName="/{n}" ContentType="application/xml"/>"#)).concat() + "</Types>"))
    });
    let link = |id: &str, kind: &str, to: &str| format!(r#"<Relationship Id="{id}" Type="{kind}" Target="{to}"/>"#);
    let f = edit(&f, "_rels/.rels", |x| {
        x.replace("</Relationships>", &(link("rId2", "http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties", "docProps/core.xml")
            + &link("rId3", &format!("{REL}/extended-properties"), "docProps/app.xml")
            + &link("rId4", &format!("{REL}/custom-properties"), "docProps/custom.xml")
            + &link("rId5", "http://schemas.microsoft.com/office/2020/02/relationships/classificationlabels", "docMetadata/LabelInfo.xml")
            + "</Relationships>"))
    });
    edit(&f, "word/_rels/document.xml.rels", |x| {
        x.replace("</Relationships>", &(link("rId6", &format!("{REL}/settings"), "settings.xml")
            + &link("rPrint", &format!("{REL}/printerSettings"), "printerSettings1.bin")
            + &link("rId8", &format!("{REL}/customXml"), "../customXml/item1.xml")
            + &link("rId9", "http://schemas.microsoft.com/office/2011/relationships/people", "people.xml")
            + &link("rId10", &format!("{REL}/theme"), "theme/unknown.xml")
            + "</Relationships>"))
    })
}

// 9
#[test]
fn the_publish_copy_has_no_comments_and_no_metadata() {
    let before = own_comment(&personal(), "Ask the finance wing");
    let e = word::publish(&data(), &before, &Options::default(), false).err().expect("the officer is asked first");
    assert!(e.iter().any(|x| x.contains("Ask the finance wing")), "{e:?}");
    let f = word::publish(&data(), &before, &Options::default(), true).unwrap().file;
    assert_eq!(text(&f), text(&before));
    let all = unzip(&f);
    let names: Vec<&str> = all.iter().map(|(n, _)| n.as_str()).collect();
    for gone in ["docProps/custom.xml", "docMetadata/LabelInfo.xml", "customXml/item1.xml", "customXml/itemProps1.xml", "word/printerSettings1.bin", "word/people.xml", "word/comments.xml"] {
        assert!(!names.contains(&gone), "{gone}");
    }
    for (name, raw) in &all {
        let s = String::from_utf8_lossy(raw);
        for bad in ["Secret", "Officer", "rsid", "paraId", "textId", "docId", "docVar", "attachedTemplate", "dataBinding", "printerSettings", "comment", "AppVersion", "dcterms", "custom", "nivid", "Nivid"] {
            assert!(!s.contains(bad), "{bad} in {name}: {s}");
        }
    }
    assert!(names.contains(&"word/theme/unknown.xml") && names.contains(&"word/settings.xml"), "{names:?}");
    assert!(part(&f, "word/settings.xml").contains("defaultTabStop"));
    // Every link and every content type has its part.
    for (name, raw) in all.iter().filter(|(n, _)| n.ends_with(".rels")) {
        let s = String::from_utf8_lossy(raw);
        for t in s.split("Target=\"").skip(1).map(|t| t.split('"').next().unwrap()) {
            assert!(names.iter().any(|n| n.ends_with(t.trim_start_matches(['/', '.']))), "{name} -> {t}");
        }
    }
    for t in part(&f, "[Content_Types].xml").split("PartName=\"/").skip(1).map(|t| t.split('"').next().unwrap()) {
        assert!(names.contains(&t), "{t}");
    }
}

#[test]
fn the_publish_copy_of_a_reviewed_file_has_nothing_of_the_review() {
    let r = first(&body());
    let f = answer(&r.file, "R010", Some("It is right."), true);
    let out = word::publish(&data(), &f, &with(&r.record), false).unwrap();
    assert_eq!(text(&out.file), text(&docx(&body())));
    let x = part(&out.file, "word/document.xml");
    assert!(!x.contains("bookmark") && !x.contains("omment") && !x.contains("sdt"), "{x}");
    assert!(out.state.points.iter().any(|x| x.status == Status::Pending), "what is still pending is told");
}

#[test]
fn the_times_inside_the_file_are_not_kept() {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let time = zip::DateTime::from_date_and_time(2026, 11, 5, 10, 20, 30).unwrap();
    for (name, raw) in unzip(&docx(&clean_body())) {
        zip.start_file(name, SimpleFileOptions::default().last_modified_time(time)).unwrap();
        zip.write_all(&raw).unwrap();
    }
    let out = word::publish(&data(), &zip.finish().unwrap().into_inner(), &Options::default(), false).unwrap().file;
    let mut z = ZipArchive::new(Cursor::new(out.as_slice())).unwrap();
    assert!((0..z.len()).all(|i| z.by_index(i).unwrap().last_modified().is_none_or(|t| t.year() == 1980)));
}

#[test]
fn camera_data_is_taken_out_of_pictures() {
    let chunk = |kind: &[u8], body: &[u8]| [&(body.len() as u32).to_be_bytes(), kind, body, &[0u8; 4]].concat();
    let png = [b"\x89PNG\r\n\x1a\n".to_vec(), chunk(b"IHDR", &[0; 13]), chunk(b"tEXt", b"Author\0Secret"), chunk(b"IDAT", b"pixels"), chunk(b"IEND", b"")].concat();
    let segment = |mark: u8, body: &[u8]| [&[0xFF, mark], ((body.len() + 2) as u16).to_be_bytes().as_slice(), body].concat();
    let jpg = [vec![0xFF, 0xD8], segment(0xE0, b"JFIF\0"), segment(0xE1, b"Exif\0\0Secret"), segment(0xFE, b"Secret"), segment(0xDA, b"scan"), b"pixels\xFF\xD9".to_vec()].concat();
    let mut all = unzip(&docx(&clean_body()));
    all.extend([("word/media/a.png".to_string(), png.clone()), ("word/media/b.jpeg".to_string(), jpg.clone()), ("word/media/c.png".to_string(), b"broken".to_vec())]);
    let links: String = ["a.png", "b.jpeg", "c.png"].iter().map(|n| format!(r#"<Relationship Id="{n}" Type="{REL}/image" Target="media/{n}"/>"#)).collect();
    let linked = edit(&zip(&all), "word/_rels/document.xml.rels", |x| x.replace("</Relationships>", &format!("{links}</Relationships>")));
    let made = word::publish(&data(), &linked, &Options::default(), false).unwrap();
    assert!(made.state.notes.iter().any(|n| n.contains("cannot clean") && n.contains("c.png") && !n.contains("a.png")), "{:?}", made.state.notes);
    let out = unzip(&made.file);
    let of = |name: &str| out.iter().find(|(n, _)| n == name).unwrap().1.clone();
    for (name, before, keeps) in [("word/media/a.png", &png, "pixels"), ("word/media/b.jpeg", &jpg, "pixels")] {
        let after = of(name);
        let s = String::from_utf8_lossy(&after).into_owned();
        assert!(!s.contains("Secret") && s.contains(keeps) && after.len() < before.len(), "{name}");
        assert_eq!(after[..4], before[..4]);
    }
    assert_eq!(of("word/media/c.png"), b"broken", "a picture that cannot be read stays, and the officer is told");
}

#[test]
fn the_publish_copy_is_refused_while_something_is_open() {
    let refused = |file: &[u8], options: &Options, why: &str| {
        let e = word::publish(&data(), file, options, false).err().unwrap_or_else(|| panic!("not refused: {why}"));
        assert!(e.iter().any(|x| x.contains(why)), "{why}: {e:?}");
    };
    let none = Options::default();
    refused(&docx(&p(BLANK)), &none, "R020");
    refused(&docx(&p(HINDI)), &none, "R012");
    let change = r#"<w:p><w:ins w:id="5" w:author="Officer Name"><w:r><w:t>New words</w:t></w:r></w:ins></w:p>"#;
    refused(&docx(change), &none, "New words");
    // The officer may keep a blank with a reason, but never text that is not in English.
    let r = first(&(p(BLANK) + &p(HINDI)));
    let f = answer(&answer(&r.file, "R020", Some("The bidder fills this in."), true), "R012", Some("Keep it."), true);
    let e = word::publish(&data(), &f, &with(&r.record), false).err().unwrap();
    assert!(e.iter().any(|x| x.contains("R012")) && !e.iter().any(|x| x.contains("R020")), "{e:?}");
    let f = delete_comment(&first(&p(BLANK)).file, "R020");
    refused(&f, &with(&first(&p(BLANK)).record), "R020");
    // A reference in Hindi does not stop it.
    let reference = "See \u{92a}\u{924}\u{94d}\u{930}\u{93e}\u{902}\u{915} 12/2026.";
    assert!(word::publish(&data(), &docx(&p(reference)), &none, false).is_ok());
}

#[test]
fn hidden_text_is_told_before_publishing() {
    let hidden = r#"<w:p><w:r><w:rPr><w:vanish/></w:rPr><w:t>Our own limit</w:t></w:r></w:p>"#;
    let out = word::publish(&data(), &docx(&(clean_body() + hidden)), &Options::default(), false).unwrap();
    assert!(out.state.notes.iter().any(|n| n.contains("Our own limit")), "{:?}", out.state.notes);
}

// ---------- what Word and people also do ----------

#[test]
fn word_may_give_the_comments_new_numbers() {
    let r = first(&body());
    let f = answer(&r.file, "R010", Some("It is right."), true);
    let swap = |x: &str| ["Start", "End", "Reference", ""].iter().fold(x.to_string(), |x, k| {
        let tag = if k.is_empty() { "<w:comment w:id=\"".to_string() } else { format!("<w:comment{}{k} w:id=\"", if *k == "Reference" { "" } else { "Range" }) };
        x.replace(&format!("{tag}0\""), &format!("{tag}X\"")).replace(&format!("{tag}1\""), &format!("{tag}0\"")).replace(&format!("{tag}X\""), &format!("{tag}1\""))
    });
    let f = edit(&edit(&f, "word/document.xml", swap), "word/comments.xml", swap);
    assert_eq!(point(&f, &r.record, "R010").status, Status::Kept);
    assert_eq!(point(&f, &r.record, "R011").status, Status::Pending);
}

#[test]
fn a_reason_typed_inside_the_comment_is_a_reason() {
    let r = first(&body());
    let f = edit(&r.file, "word/comments.xml", |x| x.replacen("</w:p></w:comment>", "</w:p><w:p><w:r><w:t>It is the name of the form.</w:t></w:r></w:p></w:comment>", 1));
    let x = point(&f, &r.record, "R010");
    assert_eq!((x.status, x.reason.as_deref()), (Status::Kept, Some("It is the name of the form.")));
    let second = again(&f, &r.record);
    assert_eq!(comments_with(&second.file, "It is the name of the form."), 1, "it is not lost");
    assert_eq!(point(&second.file, &second.record, "R010").status, Status::Kept, "and still known in the round after");
}

#[test]
fn findings_on_the_same_words_share_the_decision() {
    // A second rule that finds the same words.
    let d = data_with("twin", "rules.json", |v| {
        let all = v["rules"].as_array_mut().unwrap();
        let mut twin = all.iter().find(|r| r["id"] == "R010").unwrap().clone();
        twin["id"] = "R910".into();
        all.push(twin);
    });
    let r = word::review(&d, &docx(&body()), &Options::default()).unwrap();
    assert_eq!(comments_with(&r.file, "R010"), 1);
    let f = answer(&r.file, "R010", Some("Agreed."), true);
    let all = word::decisions(&d, &f, &with(&r.record)).unwrap().points;
    let kept: Vec<&str> = all.iter().filter(|x| x.status == Status::Kept).map(|x| x.rule.as_str()).collect();
    assert_eq!(kept, ["R010", "R910"]);
}

#[test]
fn equal_mistakes_are_told_apart() {
    let r = first(&(p("Pay the the bill.") + &p("Send the the form.") + &p("Pay the the bill.")));
    let id = ids(&r.file, "R010").0;
    assert_eq!(id, "0");
    // The first one is deleted, the last one is corrected.
    let f = delete_comment(&r.file, "R010");
    let f = edit(&f, "word/document.xml", |x| {
        let at = x.rfind(">the the<").unwrap();
        format!("{}>the<{}", &x[..at], &x[at + ">the the<".len()..])
    });
    let all: Vec<Status> = points(&f, &r.record).iter().map(|x| x.status).collect();
    assert_eq!(all, [Status::KeptCommentDeleted, Status::Pending, Status::Changed]);
}

// ---------- the program ----------

#[test]
fn the_program_goes_from_the_review_to_the_publish_copy() {
    let folder = std::env::temp_dir().join(format!("nivid-round-program-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = |name: &str| folder.join(name);
    let run = |more: &[&str]| {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_nivid-engine")).arg("--data").arg(dir()).args(more).current_dir(&folder).output().unwrap();
        (out.status.code(), String::from_utf8(out.stdout).unwrap() + &String::from_utf8(out.stderr).unwrap())
    };
    std::fs::write(path("Bid.docx"), docx(&(p(BLANK) + &body()))).unwrap();
    assert_eq!(run(&["review", "Bid.docx"]).0, Some(0));
    let copy = std::fs::read(path("Bid - Nivid file copy.docx")).unwrap();
    assert!(path("Bid - Nivid file copy.nivid.json").exists());

    // The blank has no reason yet.
    let (code, said) = run(&["publish", "Bid - Nivid file copy.docx"]);
    assert!(code == Some(1) && said.contains("R020") && !path("Bid - Publish copy.docx").exists(), "{said}");

    std::fs::write(path("Bid - Nivid file copy.docx"), answer(&copy, "R020", Some("The bidder fills this in."), true)).unwrap();
    let (code, said) = run(&["review", "Bid - Nivid file copy.docx"]);
    assert_eq!(code, Some(0), "{said}");
    assert!(path("Bid - Nivid file copy 2.docx").exists() && path("Bid - Nivid file copy 2.nivid.json").exists());
    let (code, said) = run(&["summary", "Bid - Nivid file copy 2.docx"]);
    assert!(code == Some(0) && said.contains("Pending decision: 0 high, 1 medium."), "{said}");
    assert!(text(&std::fs::read(path("Bid - Decision summary.docx")).unwrap()).contains("The bidder fills this in."));

    // The final draft has its own record, so that its reasons are not lost.
    assert_eq!(run(&["publish", "--final-draft", "Bid - Nivid file copy 2.docx"]).0, Some(0));
    let (code, said) = run(&["publish", "Bid - Final draft.docx"]);
    assert_eq!(code, Some(0), "{said}");
    assert_eq!(text(&std::fs::read(path("Bid - Publish copy.docx")).unwrap()), text(&docx(&(p(BLANK) + &body()))));
    // Nothing is written over.
    assert_eq!(run(&["publish", "Bid - Final draft.docx"]).0, Some(2));
    std::fs::remove_dir_all(&folder).unwrap();
}

// ---------- faults that the independent review found ----------

const CORE: &str = "http://schemas.openxmlformats.org/package/2006/relationships";

/// The words in the frame of Nivid's pages, or after it.
fn typed(file: &[u8], words: &str, inside: bool) -> Vec<u8> {
    let end = "</w:sdtContent></w:sdt>";
    let new = p(words);
    replace(file, end, &if inside { format!("{new}{end}") } else { format!("{end}{new}") })
}

fn refused(file: &[u8], record: &Record) -> [String; 3] {
    [
        word::review(&data(), file, &with(record)).err().expect("review"),
        word::final_draft(&data(), file, &with(record)).err().expect("final draft"),
        word::publish(&data(), file, &with(record), true).err().expect("publish").join("\n"),
    ]
}

#[test]
fn words_typed_on_the_pages_of_nivid_are_never_lost() {
    let r = first(&body());
    let f = typed(&r.file, "Annexure 9: The bidder shall pay for the hall.", true);
    for e in refused(&f, &r.record) {
        assert!(e.contains("Annexure 9") && e.contains("Move it"), "{e}");
    }
    let notes = word::decisions(&data(), &f, &with(&r.record)).unwrap().notes;
    assert!(notes.iter().any(|n| n.contains("Annexure 9")), "{notes:?}");
    // In the table of findings too.
    let f = replace(&r.file, "<w:t xml:space=\"preserve\">Pending decision</w:t>", "<w:t>Pending decision. The finance wing agreed.</w:t>");
    assert!(refused(&f, &r.record)[0].contains("finance wing"));
    // Without the record, the words between the tables are still seen.
    let f = typed(&r.file, "Annexure 9: The bidder shall pay for the hall.", true);
    assert!(word::final_draft(&data(), &f, &Options::default()).is_err());
}

#[test]
fn there_is_room_for_new_words_after_the_pages_of_nivid() {
    let r = first(&body());
    assert!(part(&r.file, "word/document.xml").contains("</w:sdt><w:p/><w:sectPr"));
    let f = typed(&r.file, "Annexure 9: The bidder shall paint the the hall.", false);
    let second = again(&f, &r.record);
    assert!(text(&second.file).contains("Annexure 9"));
    assert_eq!(comments_with(&second.file, "R010"), 2, "the new words are checked");
    // The empty paragraph does not add up from round to round.
    let third = again(&again(&r.file, &r.record).file, &again(&r.file, &r.record).record);
    assert_eq!(part(&third.file, "word/document.xml").matches("<w:p/><w:sectPr").count(), 1);
    let out = word::final_draft(&data(), &third.file, &with(&third.record)).unwrap().file;
    let paragraphs = |f: &[u8]| part(f, "word/document.xml").matches("<w:p").count() - part(f, "word/document.xml").matches("<w:pgSz").count();
    assert_eq!(paragraphs(&out), paragraphs(&docx(&body())), "nothing is left behind");
}

#[test]
fn page_numbers_that_word_filled_in_are_not_new_words() {
    let r = first(&body());
    let f = edit(&r.file, "word/document.xml", |x| {
        let at = x.find("<w:fldSimple").unwrap();
        let end = at + x[at..].find("</w:fldSimple>").unwrap() + "</w:fldSimple>".len();
        let field = r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText> PAGEREF _Nivid1 </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:del w:id="700" w:author="Officer Name"><w:r><w:delText>-</w:delText></w:r></w:del><w:ins w:id="701" w:author="Officer Name"><w:r><w:t>12</w:t></w:r></w:ins><w:r><w:fldChar w:fldCharType="end"/></w:r>"#;
        format!("{}{field}{}", &x[..at], &x[end..])
    });
    let state = word::decisions(&data(), &f, &with(&r.record)).unwrap();
    assert_eq!(state.changes, [], "changes on the pages of Nivid go with them");
    assert_eq!(state.notes, Vec::<String>::new());
    assert!(word::publish(&data(), &f, &with(&r.record), false).is_ok());
}

#[test]
fn a_comment_on_the_pages_of_nivid_is_not_lost_in_silence() {
    let r = first(&body());
    let f = own_comment(&r.file, "Who fills this in?");
    let mark = r#"<w:r><w:commentReference w:id="77"/></w:r>"#;
    let f = edit(&f, "word/document.xml", |x| {
        let x = x.replace(mark, "").replace(r#"<w:commentRangeStart w:id="77"/>"#, "").replace(r#"<w:commentRangeEnd w:id="77"/>"#, "");
        x.replacen("<w:tc>", &format!("<w:tc><w:p>{mark}</w:p>"), 1)
    });
    let one = [word::review(&data(), &f, &with(&r.record)).err(), word::final_draft(&data(), &f, &with(&r.record)).err()];
    let publish = word::publish(&data(), &f, &with(&r.record), false).err().map(|e| e.join(" "));
    for e in one.into_iter().chain([publish]) {
        assert!(e.unwrap().contains("Who fills this in?"));
    }
}

#[test]
fn word_may_take_the_names_off_the_comments() {
    let r = first(&(p(BLANK) + &body()));
    let f = answer(&r.file, "R010", Some("It is right."), true);
    let f = edit(&f, "word/comments.xml", |x| ["Nivid \u{2013} Rule", "Officer Name"].iter().fold(x.to_string(), |x, n| x.replace(n, "Author")));
    let now = points(&f, &r.record);
    let of = |rule: &str| now.iter().find(|x| x.rule == rule).unwrap();
    assert_eq!(of("R020").status, Status::Pending, "never called decided");
    assert_eq!((of("R010").status, of("R010").reason.as_deref()), (Status::Kept, Some("It is right.")));
    let out = word::final_draft(&data(), &f, &with(&r.record)).unwrap();
    assert_eq!(Document::read(&out.file).unwrap().comments().len(), 0);
    assert_eq!(out.state.open_comments, []);
}

#[test]
fn deleting_every_comment_and_the_pages_of_nivid_is_a_decision() {
    let r = first(&body());
    let f = delete_comment(&delete_comment(&r.file, "R010"), "R011");
    let f = edit(&f, "word/document.xml", |x| {
        let at = x.find("<w:sdt>").unwrap();
        format!("{}{}", &x[..at], &x[x.find("</w:sdt>").unwrap() + 8..])
    });
    assert!(points(&f, &r.record).iter().all(|x| x.status == Status::KeptCommentDeleted), "{:?}", points(&f, &r.record));
}

#[test]
fn a_point_that_goes_with_another_type_was_not_changed_by_the_officer() {
    let text = p("The bidder shall pay EPF and ESIC for the workers.") + &p(TWICE);
    let goods = Options { kind: Some("goods"), ..Options::default() };
    let r = word::review(&data(), &docx(&text), &goods).unwrap();
    assert!(r.record.points.iter().any(|x| x.rule == "R014"), "{:?}", r.record.points);
    let other = Options { kind: Some("services"), record: Some(&r.record), ..Options::default() };
    let now = word::decisions(&data(), &r.file, &other).unwrap().points;
    assert_eq!(now.iter().find(|x| x.rule == "R014").unwrap().status, Status::RuleChanged);
}

#[test]
fn a_corrected_page_or_message_does_not_raise_a_kept_point_again() {
    let r = first(&(p("The comprehensive warranty is 5 years.") + &p("The PBG shall be valid for 42 months.") + &p(TWICE)));
    let f = answer(&answer(&r.file, "R018", Some("The finance wing agreed."), true), "R010", Some("It is right."), true);
    let rows = data_with("page", "terms.json", |v| {
        for row in v["rows"].as_array_mut().unwrap().iter_mut().filter(|r| r["id"] == "PBG-08") {
            row["verified"] = true.into();
            row["source"]["page"] = 99.into();
            row["message"] = "Other words.".into();
        }
    });
    let rules = data_with("message", "rules.json", |v| v["rules"].as_array_mut().unwrap().iter_mut().filter(|r| r["id"] == "R010").for_each(|r| r["message"] = "Other words.".into()));
    for (d, rule) in [(rows, "R018"), (rules, "R010")] {
        let now = word::decisions(&d, &f, &with(&r.record)).unwrap().points;
        assert_eq!(now.iter().find(|x| x.rule == rule).unwrap().status, Status::Kept, "{rule}");
    }
}

/// Adds parts with their links from the document.
fn add(file: &[u8], parts: &[(&str, &str, Vec<u8>)]) -> Vec<u8> {
    let mut all = unzip(file);
    all.extend(parts.iter().map(|(name, _, raw)| (name.to_string(), raw.clone())));
    let links: String = parts.iter().enumerate().map(|(n, (name, kind, _))| format!(r#"<Relationship Id="rAdd{n}" Type="{kind}" Target="/{name}"/>"#)).collect();
    edit(&zip(&all), "word/_rels/document.xml.rels", |x| x.replace("</Relationships>", &format!("{links}</Relationships>")))
}

fn holds(file: &[u8], what: &str) -> Vec<String> {
    unzip(file).into_iter().filter(|(_, raw)| String::from_utf8_lossy(raw).contains(what)).map(|(n, _)| n).collect()
}

#[test]
fn a_sign_for_the_encoding_does_not_damage_the_publish_copy() {
    let f = zip(&unzip(&personal()).into_iter().map(|(n, raw)| if n.ends_with(".xml") || n.ends_with(".rels") { (n, [b"\xEF\xBB\xBF".to_vec(), raw].concat()) } else { (n, raw) }).collect());
    let plain = word::publish(&data(), &personal(), &Options::default(), false).unwrap().file;
    let out = word::publish(&data(), &f, &Options::default(), false).unwrap().file;
    let without = |f: &[u8]| unzip(f).into_iter().map(|(n, raw)| (n, raw.strip_prefix(b"\xEF\xBB\xBF").map(<[u8]>::to_vec).unwrap_or(raw))).collect::<Parts>();
    assert_eq!(without(&out), without(&plain));
}

#[test]
fn names_and_folders_in_less_common_places_are_taken_out() {
    let picture = r#"<w:p><w:r><w:drawing><wp:docPr xmlns:wp="x" id="1" name="Hall" descr="Description: C:\Users\Secret\hall.png"/></w:drawing></w:r><w:r><w:pict><v:shape xmlns:v="v" xmlns:o="o" alt="C:\Users\Secret\a.png"><v:imagedata o:title="/Users/Secret/a.png"/></v:shape></w:pict></w:r></w:p>"#;
    let web = r#"<w:p><w:r><w:drawing><wp:docPr xmlns:wp="x" id="2" name="Lamp" descr="See https://example.in/users/a: a lamp"/></w:drawing></w:r></w:p>"#;
    let f = add(&docx(&(clean_body() + picture + web)), &[("word/documenttasks/documenttasks1.xml", "http://schemas.microsoft.com/office/2019/05/relationships/documenttasks", b"<t>Secret</t>".to_vec())]);
    let mut all = unzip(&f);
    all.push(("docProps/app.xml".into(), b"<Properties><Company>Secret</Company></Properties>".to_vec()));
    let f = edit(&zip(&all), "_rels/.rels", |x| x.replace("</Relationships>", r#"<Relationship Id="rId7" Type="http://purl.oclc.org/ooxml/officeDocument/relationships/extendedProperties" Target="docProps/app.xml"/></Relationships>"#));
    let out = word::publish(&data(), &f, &Options::default(), false).unwrap().file;
    assert_eq!(holds(&out, "Secret"), Vec::<String>::new());
    assert!(part(&out, "word/document.xml").contains("a: a lamp") && part(&out, "word/document.xml").contains("name=\"Hall\""));
}

#[test]
fn fields_that_show_a_person_or_a_folder_stop_the_publish_copy() {
    let field = |parts: &[&str]| {
        let code: String = parts.iter().map(|c| format!("<w:r><w:instrText>{c}</w:instrText></w:r>")).collect();
        clean_body() + &format!(r#"<w:p><w:r><w:fldChar w:fldCharType="begin"/></w:r>{code}<w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>shown</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#)
    };
    for bad in [&[" AUTHOR "][..], &["LASTSAV", "EDBY"], &[r"FILENAME \p"], &[r#"INCLUDEPICTURE "C:\Users\Secret\a.png""#]] {
        let e = word::publish(&data(), &docx(&field(bad)), &Options::default(), false).err().unwrap_or_else(|| panic!("{bad:?}"));
        assert!(e.iter().any(|x| x.contains("Ctrl+Shift+F9")), "{e:?}");
    }
    for fine in [&["PAGE"][..], &["NUMPAGES"], &[r#"INCLUDEPICTURE "https://example.in/a.png""#], &["REF _Ref12"]] {
        let made = word::publish(&data(), &docx(&field(fine)), &Options::default(), false).unwrap();
        assert_eq!(made.state.notes, Vec::<String>::new());
    }
    let made = word::publish(&data(), &docx(&field(&["DOCPROPERTY Bid"])), &Options::default(), false).unwrap();
    assert!(made.state.notes.iter().any(|n| n.contains("DOCPROPERTY")));
}

#[test]
fn pictures_are_cleaned_whatever_their_end_or_name() {
    let chunk = |kind: &[u8], body: &[u8]| [&(body.len() as u32).to_be_bytes(), kind, body, &[0u8; 4]].concat();
    let png = [b"\x89PNG\r\n\x1a\n".to_vec(), chunk(b"tEXt", b"Secret"), chunk(b"IDAT", b"pixels"), chunk(b"IEND", b""), b"Secret".to_vec()].concat();
    let segment = |mark: u8, body: &[u8]| [&[0xFF, mark], ((body.len() + 2) as u16).to_be_bytes().as_slice(), body].concat();
    let jpg = [vec![0xFF, 0xD8, 0xFF], segment(0xE1, b"Secret"), segment(0xE2, b"MPF\0"), segment(0xE2, b"ICC_PROFILE\0colours"), segment(0xDA, b"scan"), b"pix\xFF\x00\xFF\xD0els".to_vec(), segment(0xC4, b"\xFF\xD9"), segment(0xDA, b"scan"), b"more\xFF\xD9Secret".to_vec()].concat();
    let image = format!("{REL}/image");
    let f = add(&docx(&clean_body()), &[("word/media/a.png", &image, png), ("word/media/b.jfif", &image, jpg), ("word/media/c.svg", &image, b"<svg/>".to_vec())]);
    let made = word::publish(&data(), &f, &Options::default(), false).unwrap();
    assert_eq!(holds(&made.file, "Secret"), Vec::<String>::new());
    let all = unzip(&made.file);
    let b = &all.iter().find(|(n, _)| n.ends_with("b.jfif")).unwrap().1;
    let want = [vec![0xFF, 0xD8], segment(0xE2, b"ICC_PROFILE\0colours"), segment(0xDA, b"scan"), b"pix\xFF\x00\xFF\xD0els".to_vec(), segment(0xC4, b"\xFF\xD9"), segment(0xDA, b"scan"), b"more\xFF\xD9".to_vec()].concat();
    assert_eq!(b, &want);
    assert!(made.state.notes.iter().any(|n| n.contains("c.svg") && !n.contains("a.png")), "{:?}", made.state.notes);
}

/// A sheet that can hold macros, with a comment, printer settings, and names in many places.
fn sheet() -> Vec<u8> {
    let links = |list: &str| format!(r#"<Relationships xmlns="{CORE}">{list}</Relationships>"#);
    let link = |id: &str, kind: &str, to: &str| format!(r#"<Relationship Id="{id}" Type="{kind}" Target="{to}"/>"#);
    let parts = [
        ("[Content_Types].xml", r#"<Types><Override PartName="/xl/workbook.xml" ContentType="application/vnd.ms-excel.sheet.macroEnabled.main+xml"/></Types>"#.to_string()),
        ("_rels/.rels", links(&link("rId1", &format!("{REL}/officeDocument"), "xl/workbook.xml"))),
        ("xl/workbook.xml", r#"<workbook xmlns:x15ac="a"><fileSharing userName="Secret"/><x15ac:absPath url="C:\Users\Secret\"/><sheets/></workbook>"#.into()),
        ("xl/_rels/workbook.xml.rels", links(&(link("rId1", &format!("{REL}/worksheet"), "worksheets/sheet1.xml") + &link("rId2", "http://schemas.microsoft.com/office/2017/10/relationships/person", "persons/person.xml")))),
        ("xl/persons/person.xml", "<p>Secret</p>".into()),
        ("xl/worksheets/sheet1.xml", r#"<worksheet xmlns:r="r"><sheetData/><pageSetup orientation="portrait" r:id="rId1"/><legacyDrawing r:id="rId2"/><legacyDrawingHF r:id="rId5"/></worksheet>"#.into()),
        ("xl/worksheets/_rels/sheet1.xml.rels", links(&(link("rId1", &format!("{REL}/printerSettings"), "../p.bin") + &link("rId2", &format!("{REL}/vmlDrawing"), "../v.vml") + &link("rId3", &format!("{REL}/comments"), "../c.xml") + &link("rId4", "http://schemas.microsoft.com/office/2017/10/relationships/threadedComment", "../t.xml") + &link("rId5", &format!("{REL}/vmlDrawing"), "../h.vml")))),
        ("xl/p.bin", "Secret".into()),
        ("xl/v.vml", "<xml/>".into()),
        ("xl/h.vml", "<xml/>".into()),
        ("xl/t.xml", "<t>Secret</t>".into()),
        ("xl/c.xml", "<c>Secret</c>".into()),
    ];
    zip(&parts.map(|(n, t)| (n.to_string(), t.into_bytes())).to_vec())
}

#[test]
fn office_files_in_the_document_are_cleaned_too() {
    let inner = docx(r#"<w:p><w:ins w:id="5" w:author="Secret" w:date="2026-12-01T10:00:00Z"><w:r><w:t>New</w:t></w:r></w:ins></w:p>"#);
    let package = format!("{REL}/package");
    let f = add(&docx(&clean_body()), &[("word/embeddings/a.xlsm", &package, sheet()), ("word/embeddings/b.docx", &package, inner), ("word/embeddings/c.xlsx", &package, b"locked".to_vec())]);
    let made = word::publish(&data(), &f, &Options::default(), false).unwrap();
    let all = unzip(&made.file);
    let of = |name: &str| all.iter().find(|(n, _)| n.ends_with(name)).unwrap().1.clone();
    let a = of("a.xlsm");
    assert_eq!(holds(&a, "Secret"), Vec::<String>::new());
    assert_eq!(part(&a, "xl/worksheets/sheet1.xml"), r#"<worksheet xmlns:r="r"><sheetData/><pageSetup orientation="portrait"/><legacyDrawingHF r:id="rId5"/></worksheet>"#);
    assert!(has(&a, "xl/h.vml") && !has(&a, "xl/v.vml"), "the picture in the header stays");
    let b = part(&of("b.docx"), "word/document.xml");
    assert!(b.contains(r#"<w:ins w:id="5" w:author="Author">"#), "{b}");
    assert!(made.state.notes.iter().any(|n| n.contains("cannot clean") && n.contains("c.xlsx")), "{:?}", made.state.notes);
}

#[test]
fn a_drawing_made_by_hand_stays() {
    let body = clean_body() + r#"<w:p><w:r><w14:contentPart xmlns:w14="w" r:id="rAdd0"/></w:r></w:p>"#;
    let f = add(&docx(&body), &[("word/ink/ink1.xml", &format!("{REL}/customXml"), b"<ink/>".to_vec())]);
    let f = edit(&f, "[Content_Types].xml", |x| x.replace("</Types>", r#"<Override PartName="/word/ink/ink1.xml" ContentType="application/inkml+xml"/></Types>"#));
    let out = word::publish(&data(), &f, &Options::default(), false).unwrap().file;
    assert!(has(&out, "word/ink/ink1.xml") && part(&out, "word/_rels/document.xml.rels").contains("ink1.xml"));
    assert!(part(&out, "word/document.xml").contains("contentPart"));
}

#[test]
fn the_name_of_a_picture_may_differ_in_small_letters() {
    let mut all = unzip(&docx(&clean_body()));
    all.push(("word/media/Image1.gif".into(), b"GIF89a".to_vec()));
    let f = edit(&zip(&all), "word/_rels/document.xml.rels", |x| x.replace("</Relationships>", &format!(r#"<Relationship Id="r1" Type="{REL}/image" Target="media/image1.gif"/></Relationships>"#)));
    assert!(has(&word::publish(&data(), &f, &Options::default(), false).unwrap().file, "word/media/Image1.gif"));
}

#[test]
fn a_long_list_of_replies_does_not_hold_the_program_up() {
    let many: String = (0..400).map(|n| p(&format!("Lamp {n} is for the the hall."))).collect();
    let r = first(&many);
    let f = with_ids(&r.file);
    let x = part(&f, "word/comments.xml");
    let ids: Vec<String> = x.split("w14:paraId=\"").skip(1).map(|s| s[..8].to_string()).collect();
    assert!(ids.len() >= 400);
    let (mut all, mut list) = (String::new(), String::new());
    for (n, id) in ids.iter().enumerate() {
        let own = format!("{:08X}", 0x9_0000 + n);
        all += &format!(r#"<w:comment w:id="{}" w:author="Officer Name" w:initials="O"><w:p w14:paraId="{own}"><w:r><w:t>Fine.</w:t></w:r></w:p></w:comment>"#, 90_000 + n);
        list += &format!(r#"<w15:commentEx w15:paraId="{id}" w15:done="0"/><w15:commentEx w15:paraId="{own}" w15:paraIdParent="{id}" w15:done="0"/>"#);
    }
    let f = edit(&f, "word/comments.xml", |x| x.replace("</w:comments>", &format!("{all}</w:comments>")));
    let list = format!(r#"<w15:commentsEx xmlns:w15="http://schemas.microsoft.com/office/word/2012/wordml">{list}</w15:commentsEx>"#);
    let f = add_part(&f, "word/commentsExtended.xml", &list, "application/x", "http://schemas.microsoft.com/office/2011/relationships/commentsExtended");
    let kept = points(&f, &r.record).iter().filter(|x| x.status == Status::Kept).count();
    assert_eq!(kept, 400);
}

#[test]
fn a_part_of_the_words_of_nivid_is_still_the_officers() {
    let r = first(&body());
    for words in ["Scope of the work", "High", "Pending decision"] {
        let e = refused(&typed(&r.file, words, true), &r.record);
        assert!(e.iter().all(|e| e.contains(words)), "{e:?}");
    }
    // Words beside a page number.
    let cell = edit(&r.file, "word/document.xml", |x| {
        let at = x.find("</w:fldSimple>").unwrap() + "</w:fldSimple>".len();
        format!("{}<w:r><w:t>Ask the finance wing</w:t></w:r>{}", &x[..at], &x[at..])
    });
    assert!(refused(&cell, &r.record)[0].contains("Ask the finance wing"));
    // Words that a link shows.
    let link = r#"<w:p><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText> HYPERLINK "https://example.in" </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>Site plan of the hall</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#;
    assert!(refused(&edit(&r.file, "word/document.xml", |x| x.replace("</w:sdtContent>", &format!("{link}</w:sdtContent>"))), &r.record)[0].contains("Site plan"));
    // A deleted line of Nivid is no loss.
    let title = "How to read Nivid comments";
    assert!(word::final_draft(&data(), &replace(&r.file, title, ""), &with(&r.record)).is_ok());
}

#[test]
fn an_officers_comment_that_quotes_nivid_is_not_nivids() {
    let r = first(&body());
    let quoted = r.comments[0].paragraphs.iter().map(|x| format!("<w:p><w:r><w:t>{x}</w:t></w:r></w:p>")).collect::<String>();
    let add = |author: &str| edit(&own_comment(&r.file, "OWN"), "word/comments.xml", |x| x.replace("Officer Name", author).replace("<w:p><w:r><w:t>OWN</w:t></w:r></w:p>", &format!("{quoted}<w:p><w:r><w:t>Finance must settle this.</w:t></w:r></w:p>")));
    let out = word::final_draft(&data(), &add("Officer Name"), &with(&r.record)).unwrap();
    assert!(part(&out.file, "word/comments.xml").contains("Finance must settle this."));
    assert_eq!(out.state.open_comments.len(), 1);
    // The first line alone does not make it Nivid's, even without a name.
    let title = &r.comments[0].paragraphs[0];
    let f = edit(&own_comment(&r.file, title), "word/comments.xml", |x| x.replace("Officer Name", "Author"));
    assert_eq!(word::final_draft(&data(), &f, &with(&r.record)).unwrap().state.open_comments.len(), 1);
}

#[test]
fn another_type_and_an_edit_elsewhere_do_not_say_changed() {
    let text = p("The bidder shall pay EPF and ESIC for the workers.") + &p(TWICE) + &p("Lamps.");
    let goods = Options { kind: Some("goods"), ..Options::default() };
    let r = word::review(&data(), &docx(&text), &goods).unwrap();
    let f = replace(&r.file, "Lamps.", "Lamps and bulbs.");
    let other = Options { kind: Some("services"), record: Some(&r.record), ..Options::default() };
    let now = word::decisions(&data(), &f, &other).unwrap().points;
    assert_eq!(now.iter().find(|x| x.rule == "R014").unwrap().status, Status::RuleChanged);
}

#[test]
fn a_paragraph_after_the_pages_goes_only_if_it_is_empty() {
    let r = first(&body());
    let put = |new: &str| edit(&r.file, "word/document.xml", |x| x.replace("</w:sdt><w:p/>", &format!("</w:sdt>{new}")));
    let draft = |f: &[u8]| part(&word::final_draft(&data(), f, &with(&r.record)).unwrap().file, "word/document.xml");
    let cursor = r#"<w:bookmarkStart w:id="90" w:name="_GoBack"/><w:bookmarkEnd w:id="90"/>"#;
    let clean = draft(&r.file);
    assert_eq!(draft(&put(&format!("<w:p>{cursor}</w:p>"))), clean);
    assert_eq!(draft(&put(&format!(r#"<w:p><w:pPr><w:jc w:val="left"/></w:pPr>{cursor}</w:p>"#))), clean);
    let words = r#"<w:p><w:pPr><w:jc w:val="left"/></w:pPr><w:r><w:t>Annexure 9</w:t></w:r></w:p>"#;
    assert!(draft(&put(words)).contains(words));
    // Another bookmark can be the target of a link.
    assert!(draft(&put(r#"<w:p><w:bookmarkStart w:id="90" w:name="Forms"/><w:bookmarkEnd w:id="90"/></w:p>"#)).contains("Forms"));
}

#[test]
fn comments_on_the_pages_of_nivid_may_be_left_out_of_the_publish_copy() {
    let r = first(&clean_body());
    let f = own_comment(&r.file, "Who fills this in?");
    let mark = r#"<w:r><w:commentReference w:id="77"/></w:r>"#;
    let f = edit(&f, "word/document.xml", |x| {
        let x = x.replace(mark, "").replace(r#"<w:commentRangeStart w:id="77"/>"#, "").replace(r#"<w:commentRangeEnd w:id="77"/>"#, "");
        x.replace("</w:sdtContent>", &format!("<w:p>{mark}</w:p></w:sdtContent>"))
    });
    assert!(word::publish(&data(), &f, &with(&r.record), false).err().unwrap().join(" ").contains("Your comment is still open"));
    let notes = word::publish(&data(), &f, &with(&r.record), true).unwrap().state.notes;
    assert!(!notes.join(" ").contains("Who fills"), "{notes:?}");
}

#[test]
fn a_link_with_another_prefix_does_not_point_to_nothing() {
    let body = clean_body() + &format!(r#"<w:p><w:r><w:altChunk xmlns:rel="{REL}" rel:id="rAdd0"/></w:r></w:p>"#);
    let f = add(&docx(&body), &[("word/glossary/document.xml", &format!("{REL}/glossaryDocument"), b"<g/>".to_vec())]);
    let out = word::publish(&data(), &f, &Options::default(), false).unwrap().file;
    assert!(!part(&out, "word/document.xml").contains("rAdd0"));
}

#[test]
fn a_correction_stays_the_officers_when_the_project_changes_too() {
    let project = |value: f64| -> Project { serde_json::from_value(serde_json::json!({"value_cr": value, "quantity": 5})).unwrap() };
    let (old, new) = (project(20.0), project(21.0));
    let options = |p, record| Options { kind: None, project: Some(p), record };
    let r = word::review(&data(), &docx(&(p("Fill in Annexure 7.") + &p("Lamps."))), &options(&old, None)).unwrap();
    let before = r.record.points.iter().find(|x| x.rule == "R016").expect("a missing annexure");
    assert_eq!(before.status, Status::Pending);
    let f = replace(&r.file, "Lamps.", "Annexure 7: Bid form");
    let now = word::decisions(&data(), &f, &options(&new, Some(&r.record))).unwrap().points;
    assert_eq!(now.iter().find(|x| x.rule == "R016").unwrap().status, Status::Changed);
}

#[test]
fn a_reply_that_quotes_nivid_is_still_a_reason() {
    let r = first(&body());
    let n = r.comments.iter().position(|c| c.paragraphs[0].contains("R010")).unwrap();
    let (last, others) = r.comments[n].paragraphs.split_last().unwrap();
    let f = answer(&r.file, "R010", Some("REASON"), true);
    let f = edit(&f, "word/comments.xml", |x| {
        // Word's id of a comment is on its last paragraph.
        let at = x[..x.find("REASON").unwrap()].rfind("<w:p ").unwrap();
        let before: String = others.iter().map(|w| p(w)).collect();
        let x = format!("{}{before}{}", &x[..at], x[at..].replace("REASON", last));
        ["Nivid \u{2013} Rule", "Officer Name"].iter().fold(x, |x, n| x.replace(n, "Author"))
    });
    let now = points(&f, &r.record);
    let of = now.iter().find(|x| x.rule == "R010").unwrap();
    assert!(of.status == Status::Kept && of.reason.is_some(), "{of:?}");
}

// ---------- legal comments ----------

/// The real data with two made-up legal rows, one high and one medium.
fn legal_data(name: &str) -> Data {
    let row = |id: &str, severity: &str, word: &str| {
        serde_json::json!({
            "id": id, "clause_type": "disputes", "point": id, "triggers": [{"kind": "text", "pattern": word}],
            "category": "challenge", "severity": severity, "message": format!("The {word} is risky."),
            "risk": "A court can strike it down.", "safer_wording": "Use other words.",
            "source": {"document": "Act X", "date": "2001-02-03", "para": "s. 7", "page": 4},
            "level": 0, "strength": "binding", "source_status": "in_force", "effective_from": "2020-01-01", "effective_to": null,
            "verified": false, "checked_by_lawyer": false
        })
    };
    data_with(name, "legal_risks.json", |v| v["rows"] = serde_json::json!([row("LEG-90", "high", "red clause"), row("LEG-91", "medium", "pink clause")]))
}

const LEGAL_PAGE: &str = "Points for the legal cell";

#[test]
fn a_legal_comment_says_what_can_go_wrong_and_that_it_is_not_advice() {
    let d = legal_data("legal-words");
    let r = word::review(&d, &docx(&(clean_body() + &p("A red clause and a pink clause stand here."))), &Options::default()).unwrap();
    let of = |id: &str| r.comments.iter().find(|c| c.findings[0].rule == id).unwrap_or_else(|| panic!("no comment {id}"));
    let high = of("LEG-90");
    assert_eq!(high.author, "Nivid \u{2013} Legal");
    let text = high.paragraphs.join("\n");
    for s in ["LEG-90 \u{b7} High", "What can go wrong: A court", "Safer wording: Use", "Source: Not verified yet", "Not legal advice. Ask your legal cell to vet this clause."] {
        assert!(text.contains(s), "'{s}' in: {text}");
    }
    assert!(!text.contains("Act X"));
    let medium = of("LEG-91").paragraphs.join("\n");
    assert!(medium.contains("Not legal advice.") && !medium.contains("legal cell"));
}

#[test]
fn the_page_for_the_legal_cell_needs_an_open_high_point() {
    let d = legal_data("legal-page");
    let page = |body: &str| part(&word::review(&d, &docx(&(clean_body() + &p(body))), &Options::default()).unwrap().file, "word/document.xml");
    let shown = page("A red clause and a pink clause stand here.");
    let list = shown.split(LEGAL_PAGE).nth(1).expect("the page is there");
    assert!(list.contains("LEG-90") && !list.contains("LEG-91"));
    assert!(!page("Only a pink clause stands here.").contains(LEGAL_PAGE));
    // Settled in the next round: the page goes.
    let r = word::review(&d, &docx(&(clean_body() + &p("A red clause stands here."))), &Options::default()).unwrap();
    let kept = word::review(&d, &r.file, &with(&r.record)).unwrap();
    assert_eq!(part(&kept.file, "word/document.xml").matches(LEGAL_PAGE).count(), 1, "it is written once");
    let changed = word::review(&d, &replace(&r.file, "red clause", "blue clause"), &with(&r.record)).unwrap();
    assert!(!part(&changed.file, "word/document.xml").contains(LEGAL_PAGE));
}

#[test]
fn a_legal_point_never_stops_the_publish_copy_and_never_goes_into_it() {
    let d = legal_data("legal-publish");
    let r = word::review(&d, &docx(&(clean_body() + &p("A red clause stands here."))), &Options::default()).unwrap();
    assert!(r.findings.iter().any(|f| f.rule == "LEG-90"));
    let out = word::publish(&d, &r.file, &with(&r.record), false).unwrap().file;
    let xml = part(&out, "word/document.xml");
    assert!(xml.contains("red clause") && !xml.contains(LEGAL_PAGE) && !xml.contains("LEG-90"));
    assert!(!has(&out, "word/comments.xml") || !part(&out, "word/comments.xml").contains("LEG-90"));
    // The final draft and the file without its record lose the page too.
    for options in [with(&r.record), Options::default()] {
        let f = word::final_draft(&d, &r.file, &options).unwrap().file;
        assert!(!part(&f, "word/document.xml").contains(LEGAL_PAGE));
    }
}

#[test]
fn a_legal_point_about_no_words_stands_at_its_section() {
    let row = serde_json::json!({
        "id": "LEG-90", "clause_type": "payment_conditions", "point": "x", "triggers": [{"kind": "missing", "about": "blue"}],
        "category": "statutory", "severity": "high", "message": "Late.", "risk": "Interest is due.", "safer_wording": "Pay on time.",
        "source": {"document": "Act X", "date": "2001-02-03", "para": "s. 7", "page": 4},
        "level": 0, "strength": "binding", "source_status": "in_force", "effective_from": "2020-01-01", "effective_to": null,
        "verified": false, "checked_by_lawyer": false
    });
    let d = data_with("legal-place", "legal_risks.json", |v| v["rows"] = serde_json::json!([row]));
    let r = word::review(&d, &docx(&(clean_body() + &p("2.1 Payment terms") + &p("Bills are sent to the office."))), &Options::default()).unwrap();
    let list = part(&r.file, "word/document.xml").split(LEGAL_PAGE).nth(1).unwrap().to_string();
    assert!(list.contains("2.1 Payment terms") && !list.contains("1.1 Scope"), "{list}");
    assert!(list.contains("Interest is due."), "the page says what can go wrong");
}

/// Task test 14: a large RFP with only a medium legal point has no page.
#[test]
fn a_large_rfp_without_a_high_legal_point_has_no_page() {
    let d = legal_data("legal-t5");
    let project: Project = serde_json::from_value(serde_json::json!({
        "value_cr": 200.0, "quantity": 5000, "modules": ["installation"], "terms": {"rule_set": "central", "channel": "outside_gem", "method": "bid", "bid_date": "2026-12-23"}
    })).unwrap();
    let options = || Options { project: Some(&project), kind: Some("turnkey"), ..Options::default() };
    let page = |text: &str| part(&word::review(&d, &docx(&(clean_body() + &p(text))), &options()).unwrap().file, "word/document.xml").contains(LEGAL_PAGE);
    assert!(!page("A pink clause stands here."));
    assert!(page("A red clause stands here."));
}
