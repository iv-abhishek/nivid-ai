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
    let out = unzip(&word::publish(&data(), &linked, &Options::default(), false).unwrap().file);
    let of = |name: &str| out.iter().find(|(n, _)| n == name).unwrap().1.clone();
    for (name, before, keeps) in [("word/media/a.png", &png, "pixels"), ("word/media/b.jpeg", &jpg, "pixels")] {
        let after = of(name);
        let s = String::from_utf8_lossy(&after).into_owned();
        assert!(!s.contains("Secret") && s.contains(keeps) && after.len() < before.len(), "{name}");
        assert_eq!(after[..4], before[..4]);
    }
    assert_eq!(of("word/media/c.png"), b"broken", "a picture that cannot be read stays as it is");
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
