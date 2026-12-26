//! The benchmark tool (TASK-015e). Numbers follow the task's test table.
//! The "finished" RFP is made up. Every name and figure in it is invented.

use nivid_engine::compare::{Comparison, Named, Request, Sides, WordList, compare};
use nivid_engine::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

fn here() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn words() -> Value {
    serde_json::from_slice(&std::fs::read(here().join("benchmark/words.json")).unwrap()).unwrap()
}

fn file(body: &str) -> Vec<u8> {
    use std::io::{Cursor, Write};
    const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
    const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    const PACK: &str = "http://schemas.openxmlformats.org/package/2006";
    let styles = format!(r#"<w:styles xmlns:w="{W}"><w:style w:type="paragraph" w:styleId="H1"><w:name w:val="heading 1"/><w:pPr><w:outlineLvl w:val="0"/></w:pPr></w:style></w:styles>"#);
    let types = format!(
        r#"<Types xmlns="{PACK}/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/></Types>"#
    );
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, text) in [
        ("[Content_Types].xml", types),
        ("_rels/.rels", format!(r#"<Relationships xmlns="{PACK}/relationships"><Relationship Id="r1" Type="{REL}/officeDocument" Target="word/document.xml"/></Relationships>"#)),
        ("word/document.xml", format!(r#"<w:document xmlns:w="{W}"><w:body>{body}<w:sectPr/></w:body></w:document>"#)),
        ("word/_rels/document.xml.rels", format!(r#"<Relationships xmlns="{PACK}/relationships"><Relationship Id="r1" Type="{REL}/styles" Target="styles.xml"/></Relationships>"#)),
        ("word/styles.xml", styles),
    ] {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn run(text: &str) -> String {
    // A line break inside a cell.
    text.split('\n').map(|t| format!("<w:t>{t}</w:t>")).collect::<Vec<_>>().join("<w:br/>")
}

fn title(text: &str) -> String {
    format!(r#"<w:p><w:pPr><w:pStyle w:val="H1"/></w:pPr><w:r>{}</w:r></w:p>"#, run(text))
}

fn bold(text: &str) -> String {
    format!("<w:p><w:r><w:rPr><w:b/></w:rPr>{}</w:r></w:p>", run(text))
}

fn p(text: &str) -> String {
    format!("<w:p><w:r>{}</w:r></w:p>", run(text))
}

fn table(rows: &[&[&str]]) -> String {
    let row = |cells: &&[&str]| format!("<w:tr>{}</w:tr>", cells.iter().map(|c| format!("<w:tc><w:tcPr/>{}</w:tc>", p(c))).collect::<String>());
    format!("<w:tbl><w:tblPr/>{}</w:tbl>", rows.iter().map(row).collect::<String>())
}

/// A small RFP with the sections, items and lines that every test starts from.
fn final_rfp(more: &str) -> Vec<u8> {
    let body = [
        bold("Brindlewick Council"),
        bold("Request for proposal 7741"),
        title("Definitions"),
        p("Purchaser means Brindlewick Council."),
        title("Earnest Money Deposit (EMD)"),
        p("The deposit is Rs. 98765."),
        bold("Force Majeure"),
        p("Neither side is liable. Write to Orlando Quimby, 14 Harbour Row."),
        title("Technical Specification for Desktop"),
        table(&[
            &["S.No", "Feature", "Description"],
            &["1", "RAM", "8 GB\nor higher"],
            &["2", "Operating\nSystem", "Any"],
            &["3", "Warranty", "5 years"],
        ]),
    ];
    file(&(body.concat() + more))
}

fn project() -> Value {
    json!({
        "value_cr": 40, "quantity": 30, "items": {"Desktop": 30}, "specifications": {"Desktop": {"item": "desktop_computer"}},
        "warranty_months": 36, "om_months": 0, "delivery_days": 90, "modules": ["installation", "training"],
        "terms": {"rule_set": "central", "channel": "gem", "method": "bid", "bid_date": "2026-12-23", "supply": "goods"},
        "document": {"type": "goods"}
    })
}

fn compared(words: Value, project: Value, rfp: &[u8], studied: &[&str], open: bool) -> Result<Comparison, String> {
    let folder = here().join("../data");
    let data = Data::load(&folder).unwrap();
    let t = Templates::load(&data, &folder).unwrap();
    let words: WordList = serde_json::from_value(words).unwrap();
    let made = draft(&data, &t, &serde_json::from_value(project).unwrap(), None).unwrap();
    let ask = Request { label: "R1", studied: studied.iter().map(|s| s.to_string()).collect(), open };
    compare(&data, &t, &words, rfp, &made, &ask)
}

fn result(more: &str) -> Comparison {
    compared(words(), project(), &final_rfp(more), &[], false).unwrap()
}

fn names(all: &[Named]) -> Vec<&str> {
    all.iter().map(|n| n.name.as_str()).collect()
}

fn every(s: &Sides) -> Vec<String> {
    let named = s.only_final.iter().chain(&s.by_hand).map(|n| n.name.clone());
    s.both.iter().chain(&s.without_title).cloned().chain(named).collect()
}

// 1
#[test]
fn a_section_an_item_and_a_parameter_too_many_are_each_named() {
    let base = result("");
    assert_eq!(names(&base.sections.only_final), Vec::<&str>::new());
    let more = [
        title("Fire Safety"),
        title("Technical Specification for Web Camera"),
        table(&[&["S.No", "Feature", "Description"], &["1", "Microphone", "Built in"]]),
        title("Technical Specification for Fire Test Equipment"),
        table(&[&["S.No", "Feature", "Description"], &["1", "Weight", "Any"]]),
        title("Technical Specification for Desktop"),
        table(&[&["S.No", "Feature", "Description"], &["1", "Colour", "Blue"]]),
    ];
    let mut p = project();
    p["items"]["Desktop two"] = json!(4);
    p["specifications"]["Desktop two"] = json!({"item": "desktop_computer"});
    let got = compared(words(), p, &final_rfp(&more.concat()), &[], false).unwrap();
    assert_eq!(names(&got.sections.only_final), ["Fire Safety"]);
    let items = names(&got.items.only_final);
    assert!(items.contains(&"Web camera") && items.contains(&"Technical Specification for Fire Test Equipment"), "{items:?}");
    assert_eq!(names(&got.parameters["Desktop computer (2)"].only_final), ["Colour"]);
}

#[test]
fn an_item_counts_as_often_as_it_has_a_specification() {
    let twice = [title("Technical Specification for Desktop"), table(&[&["S.No", "Feature", "Description"], &["1", "RAM", "8 GB"]])].concat();
    let got = result(&twice);
    assert_eq!(got.items.both, ["Desktop computer"]);
    assert_eq!(names(&got.items.only_final), ["Desktop computer"]);
    let mut p = project();
    p["items"]["Camera"] = json!(4);
    p["specifications"]["Camera"] = json!({"item": "web_camera"});
    assert_eq!(compared(words(), p.clone(), &final_rfp(""), &[], false).unwrap().items.only_nivid, ["Web camera"]);
    // An item that only stands in the supply list is there too.
    let list = [title("Supply of goods"), table(&[&["S.No", "Item", "Quantity"], &["1", "Web camera for the desktop", "4"]])].concat();
    let got = compared(words(), p, &final_rfp(&list), &[], false).unwrap();
    assert_eq!(got.items.both, ["Desktop computer", "Web camera"]);
}

#[test]
fn one_table_can_hold_several_items() {
    let mut p = project();
    for (name, item) in [("Table", "computer_table"), ("Chair", "chair")] {
        p["items"][name] = json!(4);
        p["specifications"][name] = json!({"item": item});
    }
    let rooms = [
        title("Technical Specification for Furniture"),
        table(&[&["S.No", "Item", "Feature", "Description"], &["1", "Computer Table", "Height", "Any"], &["", "", "Material", "Any"], &["2", "Chair", "Type", "Any"]]),
    ];
    let got = compared(words(), p, &final_rfp(&rooms.concat()), &[], false).unwrap();
    assert_eq!(got.parameters["Computer table"].both, ["Height", "Material"]);
    assert_eq!(got.parameters["Chair for a computer table"].both, ["Type"]);
}

// 2
#[test]
fn another_title_is_matched_or_left_to_be_checked_by_hand() {
    let got = result(&[title("Settlement of Disputes"), title("Insurance Cover"), title("Rules on the evaluation of offers")].concat());
    for one in ["Definitions", "Earnest money deposit", "Force majeure", "Settlement of disputes and arbitration", "Insurance"] {
        assert!(got.sections.both.iter().any(|b| b == one), "{one}: {:?}", got.sections.both);
    }
    let hand = &got.sections.by_hand;
    assert!(hand.iter().any(|n| n.name.contains("evaluation") && n.reason.contains("may be the same")), "{hand:?}");
    // Lines of a specification: "RAM" is Memory, and a line break does not cut a cell in two.
    let desktop = &got.parameters["Desktop computer"];
    assert_eq!(desktop.both, ["Memory", "Operating system"]);
    assert_eq!(names(&desktop.by_hand), ["Warranty"]);
    assert!(desktop.only_final.is_empty() && desktop.only_nivid.iter().any(|x| x == "Graphics"));
}

// 3
#[test]
fn the_report_has_no_name_place_or_figure_of_the_rfp() {
    let private = [
        title("About Brindlewick Council"),
        title("Annexure 3: Letter to Orlando Quimby, Harbour Row"),
        title("Technical Specification for the Zorbex 5000"),
        table(&[&["S.No", "Feature", "Description"], &["1", "Zorbex power 4417 W", "Brindlewick only"]]),
        title("Technical Specification for Desktop"),
        table(&[&["S.No", "Feature", "Description"], &["1", "Zorbex colour 98765", "Brindlewick only"]]),
        bold("Prices of Orlando Quimby 98765"),
        p("Orlando Quimby signs for Harbour Row."),
    ];
    let mut p = project();
    p["items"]["Desktop two"] = json!(4);
    p["specifications"]["Desktop two"] = json!({"item": "desktop_computer"});
    let rfp = final_rfp(&private.concat());
    let got = compared(words(), p.clone(), &rfp, &[], false).unwrap();
    let shown = got.markdown() + &serde_json::to_string(&got).unwrap();
    for secret in ["Brindlewick", "Orlando", "Quimby", "Harbour", "Zorbex", "98765", "7741", "4417", "5000"] {
        assert!(!shown.to_lowercase().contains(&secret.to_lowercase()), "{secret}");
    }
    assert!(shown.contains("… colour …"), "{shown}");
    // With the open report, the owner can find the line.
    let open = compared(words(), p, &rfp, &[], true).unwrap().markdown();
    assert!(open.contains("Zorbex colour 98765"));
}

// 4
#[test]
fn every_section_of_the_rfp_is_matched_or_has_a_reason() {
    let got = compared(words(), project(), &final_rfp(&[title("Fire Safety"), title("PART 9: ANNEXURES"), title("Manpower Deployment")].concat()), &["pq_turnover", "helpdesk"], false).unwrap();
    assert!(got.sections.without_title.iter().any(|s| s == "Bidder: turnover and net worth"));
    let missing = names(&got.sections.only_final);
    assert!(missing.contains(&"Help desk and escalation") && missing.contains(&"Manpower and project team"), "{missing:?}");
    for s in [&got.sections, &got.forms, &got.items, &got.tables] {
        assert!(s.only_final.iter().chain(&s.by_hand).all(|n| !n.reason.is_empty()));
    }
    assert_eq!(got.groups, 1);
    let all = every(&got.sections);
    for one in ["Cover and bid title", "Definitions", "Fire Safety"] {
        assert_eq!(all.iter().filter(|x| *x == one).count(), 1, "{one}");
    }
}

#[test]
fn kinds_of_condition_tables_words_and_questions_are_counted() {
    let got = result(&[title("Payment Terms"), table(&[&["S.No", "Milestone", "Percent"], &["1", "Mobilisation advance", "5"]]), title("Annexure 1: Covering Letter"), p("one two three")].concat());
    assert!(names(&got.tables.only_final).contains(&"Payment milestones"));
    assert!(got.conditions.both.iter().any(|c| c == "Force majeure") && got.conditions.only_nivid.iter().any(|c| c == "Arbitration"));
    assert!(got.questions > 0 && got.words_nivid[0] > 0);
    // The title and three words. The number of the annexure is a word of its own.
    assert_eq!(got.words_final[1], 7);
    let shown = got.markdown();
    assert!(shown.contains(&format!("Open questions in the draft: {}.", got.questions)));
    assert!(shown.contains("| Items | 1 | 0 | 0 | 0 |"), "{shown}");
}

#[test]
fn the_rfp_itself_is_checked() {
    let faulty = result(&p("As said in Annexure 44, the deposit is due."));
    assert!(faulty.findings.values().sum::<usize>() > result("").findings.values().sum::<usize>(), "{:?}", faulty.findings);
}

#[test]
fn a_wrong_name_in_the_word_list_is_an_error() {
    for (list, wrong) in [("sections", "no_such_section"), ("items", "no_such_item"), ("reasons", "no_such_reason")] {
        let mut w = words();
        w[list][wrong] = if list == "reasons" { json!("Because.") } else { json!(["x"]) };
        let e = compared(w, project(), &final_rfp(""), &[], false).unwrap_err();
        assert!(e.contains(wrong), "{e}");
    }
    for (item, wrong) in [("no_such_item", "memory"), ("desktop_computer", "no_such_line")] {
        let mut w = words();
        w["parameters"][item] = json!({wrong: ["x"]});
        assert!(compared(w, project(), &final_rfp(""), &[], false).is_err(), "{item} {wrong}");
    }
}

/// The two finals stay outside git. NIVID_REFERENCE_RFPS names their folder, and
/// NIVID_BENCHMARK_FILES the two file names, in the order S5 and S8, with a comma between them.
#[test]
#[ignore = "needs the reference RFPs, which are not in git"]
fn each_section_of_the_two_finals_is_matched_or_has_a_reason() {
    let folder = PathBuf::from(std::env::var("NIVID_REFERENCE_RFPS").expect("NIVID_REFERENCE_RFPS is set"));
    let files = std::env::var("NIVID_BENCHMARK_FILES").expect("NIVID_BENCHMARK_FILES is set");
    let files: Vec<&str> = files.split(',').collect();
    assert_eq!(files.len(), 2);
    let read = |name: &str| -> Value { serde_json::from_slice(&std::fs::read(here().join("../data/templates").join(name)).unwrap()).unwrap() };
    let list = |v: &Value| -> Vec<Value> { v["parts"].as_array().unwrap().iter().flat_map(|p| p["sections"].as_array().unwrap().clone()).collect() };
    let (skeleton, template) = (list(&read("master-skeleton.json")), list(&read("sections.json")));
    for (label, name) in ["S5", "S8"].iter().zip(files) {
        let studied: Vec<&Value> = skeleton.iter().filter(|s| s["seen_in"].as_array().unwrap().contains(&json!(label))).collect();
        assert_eq!(studied.len(), 96, "{label}");
        let ids: Vec<&str> = studied.iter().map(|s| s["id"].as_str().unwrap()).collect();
        let got = compared(words(), project(), &std::fs::read(folder.join(name)).unwrap(), &ids, false).unwrap();
        let (sections, forms) = (every(&got.sections), every(&got.forms));
        for id in &ids {
            let title = template.iter().find(|s| s["id"] == *id).unwrap()["title"].as_str().unwrap();
            let all = if id.starts_with("form_") { &forms } else { &sections };
            assert_eq!(all.iter().filter(|x| x.as_str() == title).count(), 1, "{label}: {title}");
        }
        for s in [&got.sections, &got.forms] {
            assert!(s.only_final.iter().chain(&s.by_hand).all(|n| !n.reason.is_empty()), "{label}");
        }
    }
}
