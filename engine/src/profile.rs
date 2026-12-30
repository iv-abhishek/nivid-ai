//! The department profile: what a department enters once, and every later document uses.
//! It stays on this machine. No message made here quotes a value or a key from a profile,
//! because any of them could be an officer's name. Officers are named by their position.

use crate::precedence::Adoption;
use crate::legal_place::{IssuingLevel, Location, place_error, same_place};
use crate::terms::{is_date, state_department_error};
use crate::{Channel, Choices, Data, Finding, Intake, Method, Project, finding, is_foreign};
use regex::{Captures, Regex};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::io::{Read, Write};
use std::path::{Component, Path};
use std::sync::LazyLock;

/// Only the name and the rule set are required.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Profile {
    pub name: String,
    /// Whose rules apply, by id in `terms.json`.
    #[serde(deserialize_with = "crate::terms::rule_set_id")]
    pub rule_set: String,
    /// By id in `terms.json`. None: the buyer follows its rule set.
    pub entity_type: Option<String>,
    pub gfr_adoption: Option<Adoption>,
    /// For a body other than a department: whether a State department is over it, and which.
    pub under_state_department: Option<bool>,
    pub state_department: Option<String>,
    pub office: Option<String>,
    pub address: Option<String>,
    /// Which office issues the bids, and where it is. They give the usual seat and courts.
    pub issuing_level: Option<IssuingLevel>,
    pub state: Option<String>,
    /// The town of the district headquarters.
    pub district: Option<String>,
    pub head_office_city: Option<String>,
    /// The town of the main place of business. On GeM, the courts are there.
    pub principal_place: Option<String>,
    /// A PNG or JPEG file, from the folder of the profile file.
    pub logo: Option<String>,
    pub header: Option<String>,
    pub footer: Option<String>,
    pub watermark: Option<String>,
    pub officers: Vec<Officer>,
    pub show_officer_names: bool,
    /// In the order they are printed.
    pub signature_blocks: Vec<SignatureBlock>,
    /// The RFP title, with {department}, {title} and {quantity}.
    pub title_format: Option<String>,
    /// The department's own starting ratios, by formula id.
    pub ratios: BTreeMap<String, f64>,
    /// What the department answers in most bids, by blank. Empty until the officer saves an answer.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub usual_answers: BTreeMap<String, serde_json::Value>,
}

#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Officer {
    /// What a signature block points to. It is not printed.
    pub id: String,
    pub name: Option<String>,
    pub designation: String,
    pub office: Option<String>,
}

#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct SignatureBlock {
    /// The id of an officer.
    pub officer: String,
}

// Written by hand, so that a log line can never show who the officers are.
impl fmt::Debug for Officer {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("Officer(hidden)")
    }
}

impl fmt::Debug for SignatureBlock {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("SignatureBlock(hidden)")
    }
}

/// What a valid profile still has to tell the user.
#[derive(Debug, Clone)]
pub struct Review {
    pub findings: Vec<Finding>,
    /// Details a document will leave out.
    pub missing: Vec<String>,
    pub notes: Vec<String>,
}

/// A project with the profile filled in.
#[derive(Clone)]
pub struct Applied {
    pub project: Project,
    pub notes: Vec<String>,
}

static PLACEHOLDER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{([^{}]*)\}").expect("valid pattern"));
const PLACEHOLDERS: [&str; 3] = ["department", "title", "quantity"];
/// The first bytes of a PNG and of a JPEG file.
const SIGNATURES: [&[u8]; 2] = [b"\x89PNG\r\n\x1a\n", b"\xff\xd8\xff"];

impl Profile {
    /// Reads a profile file. A profile with errors is refused.
    pub fn load(data: &Data, path: &Path) -> Result<Profile, String> {
        let text = fs::read_to_string(path).map_err(|e| format!("The profile cannot be read: {}", e.kind()))?;
        // The parser's own message can quote the file, so only the place is passed on.
        // Some editors put a byte-order mark first.
        let profile: Profile = serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .map_err(|e| format!("The profile is not in the right form, at line {}, column {}", e.line(), e.column()))?;
        refuse(profile.errors(data, folder_of(path)))?;
        Ok(profile)
    }

    /// The logo, for a profile that was read from `path`.
    pub fn read_logo(&self, path: &Path) -> Result<Option<Vec<u8>>, String> {
        let Some(logo) = self.logo.as_deref().filter(|l| !l.trim().is_empty()) else { return Ok(None) };
        fs::read(folder_of(path).join(logo)).map(Some).map_err(|e| format!("The logo cannot be read: {}", e.kind()))
    }

    /// Saves the profile. If it has errors, or cannot be written, an old file stays as it was.
    pub fn save(&self, data: &Data, path: &Path) -> Result<(), String> {
        refuse(self.errors(data, folder_of(path)))?;
        let text = serde_json::to_string_pretty(self).map_err(|_| "The profile cannot be written")?;
        let mut temporary = path.as_os_str().to_owned();
        temporary.push(format!(".{}.tmp", std::process::id()));
        let temporary = Path::new(&temporary);
        let write = || -> std::io::Result<()> {
            let mut file = fs::File::create(temporary)?;
            file.write_all(text.as_bytes())?;
            file.sync_all()?;
            drop(file);
            fs::rename(temporary, path)
        };
        write().map_err(|e| {
            let _ = fs::remove_file(temporary);
            format!("The profile cannot be saved: {}", e.kind())
        })
    }

    /// Everything that is wrong. `folder` is where the logo path starts.
    pub fn errors(&self, data: &Data, folder: &Path) -> Vec<String> {
        let mut out = self.field_errors(data);
        out.extend(self.logo.as_deref().filter(|l| !l.trim().is_empty()).and_then(|logo| logo_error(data, &folder.join(logo), Path::new(logo))));
        out
    }

    /// The errors that can be found without reading the logo.
    pub(crate) fn field_errors(&self, data: &Data) -> Vec<String> {
        let mut out = Vec::new();
        let table = &data.terms;
        if self.name.trim().is_empty() {
            out.push("The name is required".to_string());
        }
        if table.rule_set(&self.rule_set).is_none() {
            let known: Vec<&str> = table.rule_sets.iter().map(|s| s.id.as_str()).collect();
            let what = if self.rule_set.trim().is_empty() { "is required" } else { "is not known" };
            out.push(format!("The rule set {what}. Use one of: {}", known.join(", ")));
        }
        let central = table.rule_set(&self.rule_set).is_some_and(|s| s.government == crate::Government::Central);
        let left_out = self.usual_answers.get("follows_local_policy").is_some_and(|v| v == false || v == "false");
        if central && left_out {
            out.push(crate::local::CENTRAL_FOLLOWS.into());
        }
        if self.entity_type.as_deref().is_some_and(|id| table.entity_type(id).is_none()) {
            let known: Vec<&str> = table.entity_types.iter().map(|e| e.id.as_str()).collect();
            out.push(format!("The entity type is not known. Use one of: {}", known.join(", ")));
        }
        if let Some(a) = &self.gfr_adoption {
            if a.document.trim().is_empty() {
                out.push("The adopting order needs a document".into());
            }
            if !is_date(&a.date) {
                out.push("The adopting order needs a real date, as YYYY-MM-DD".into());
            }
        }
        out.extend(state_department_error(self.under_state_department, self.state_department.as_deref()).map(String::from));
        out.extend(self.location().error(&data.legal_defaults).or_else(|| place_error(&self.principal_place)));
        if let Some(format) = &self.title_format {
            for c in PLACEHOLDER.captures_iter(format).filter(|c| !PLACEHOLDERS.contains(&&c[1])) {
                // Only a plain word is repeated: anything else could be a name.
                let plain = !c[1].is_empty() && c[1].chars().all(|x| x.is_ascii_lowercase() || x == '_');
                let which = if plain { format!(" {{{}}}", &c[1]) } else { String::new() };
                out.push(format!("The title format has an unknown placeholder{which}"));
            }
            if PLACEHOLDER.replace_all(format, "").contains(['{', '}']) {
                out.push("The title format has a bracket that is not matched".into());
            }
        }
        let mut ids = BTreeSet::new();
        for (n, o) in self.officers.iter().enumerate() {
            if o.designation.trim().is_empty() {
                out.push(format!("Officer {}: the designation is required", n + 1));
            }
            if !ids.insert(&o.id) {
                out.push(format!("Officer {}: the id is used twice", n + 1));
            }
        }
        for (n, block) in self.signature_blocks.iter().enumerate() {
            if self.officer(&block.officer).is_none() {
                out.push(format!("Signature block {}: it points to an officer who is not listed", n + 1));
            }
        }
        for (n, (id, ratio)) in self.ratios.iter().enumerate() {
            match data.formula(id) {
                None => out.push(format!("Ratio {}: it is not for a known formula", n + 1)),
                Some(f) if f.ratio.is_none() => out.push(format!("Ratio {}: {} is set for each RFP, not in the profile", n + 1, f.id)),
                Some(f) if !(ratio.is_finite() && *ratio > 0.0) => out.push(format!("Ratio {}: {} must be a number above zero", n + 1, f.id)),
                Some(_) => {}
            }
        }
        out
    }

    /// Warnings, missing details and notes.
    pub fn review(&self, data: &Data) -> Review {
        let mut findings = Vec::new();
        for r in data.rules.iter().filter(|r| r.check == "non_english") {
            for (field, text) in self.texts() {
                if text.chars().any(is_foreign) {
                    findings.push(finding(r, format!("Profile field: {field}")));
                }
            }
        }
        let covered = self.entity_type.as_deref().and_then(|id| data.terms.rule_set(&self.rule_set)?.under_department(id)).is_some();
        let missing = [
            ("Entity type", self.entity_type.is_none()),
            ("State department over this body", covered && self.under_state_department != Some(true)),
            ("Office", blank(&self.office)),
            ("Address", blank(&self.address)),
            ("Logo", blank(&self.logo)),
            ("Header text", blank(&self.header)),
            ("Footer text", blank(&self.footer)),
            ("Watermark text", blank(&self.watermark)),
            ("Officers", self.officers.is_empty()),
            ("Signature blocks", self.signature_blocks.is_empty()),
            ("RFP title format", blank(&self.title_format)),
        ];
        let places = self.location().missing().into_iter().map(|f| data.legal_defaults.question(f).label.clone());
        let main = blank(&self.principal_place).then(|| "Main place of business".to_string());
        let missing = missing.into_iter().filter(|(_, gone)| *gone).map(|(what, _)| what.to_string()).chain(places).chain(main).collect();
        Review { findings, missing, notes: buyer_notes(data, &self.buyer()) }
    }

    /// Fills in the project. The project's own ratios win. Where the two name a different
    /// rule set, entity type or adopting order, the engine does not choose.
    pub fn apply(&self, data: &Data, project: &Project) -> Result<Applied, String> {
        refuse(self.field_errors(data))?;
        let mut out = project.clone();
        for (id, ratio) in &self.ratios {
            out.ratio_overrides.entry(id.clone()).or_insert(*ratio);
        }
        let mut notes = buyer_notes(data, &self.buyer());
        if let Some(c) = &mut out.terms {
            let differ = |what: &str| format!("The project and the profile name a different {what}");
            if c.rule_set != self.rule_set {
                return Err(differ("rule set"));
            }
            if c.entity_type.is_some() && self.entity_type.is_some() && c.entity_type != self.entity_type {
                return Err(differ("entity type"));
            }
            if c.gfr_adoption.is_some() && self.gfr_adoption.is_some() && c.gfr_adoption != self.gfr_adoption {
                return Err(differ("adopting order"));
            }
            if c.under_state_department.is_some_and(|a| self.under_state_department.is_some_and(|b| a != b)) {
                return Err("The project and the profile do not agree on whether a State department is over this body".into());
            }
            if c.state_department.is_some() && self.state_department.is_some() && c.state_department != self.state_department {
                return Err(differ("State department"));
            }
            c.state_department = c.state_department.take().or_else(|| self.state_department.clone());
            c.entity_type = c.entity_type.take().or_else(|| self.entity_type.clone());
            c.gfr_adoption = c.gfr_adoption.take().or_else(|| self.gfr_adoption.clone());
            c.under_state_department = c.under_state_department.or(self.under_state_department);
            notes = buyer_notes(data, &Buyer::of(c));
            // The answers on one office belong together, so they are not mixed with those on another.
            let mine = self.location();
            if c.location.is_empty() {
                c.location = mine;
            } else if !mine.is_empty() && !c.location.same(&mine) {
                notes.push("The project's own level, State, district and head office are used, not those of the profile.".into());
            }
            if blank(&c.main_place) {
                c.main_place = self.principal_place.clone();
            } else if !blank(&self.principal_place) && !same_place(&c.main_place, &self.principal_place) {
                notes.push("The project's own main place of business is used, not that of the profile.".into());
            }
        }
        Ok(Applied { notes, project: out })
    }

    /// Fills in the buyer for the intake. The same checks apply as for a project.
    pub fn apply_to_intake(&self, data: &Data, answers: &Intake) -> Result<Intake, String> {
        let mut out = answers.clone();
        let rule_set = out.rule_set.get_or_insert_with(|| self.rule_set.clone()).clone();
        // The route and date play no part in who the buyer is.
        let choices = out.buyer(Choices::new(&rule_set, Channel::Gem, Method::Bid, ""));
        let filled = self.apply(data, &Project { terms: Some(choices), ..Project::default() })?.project;
        if let Some(c) = filled.terms {
            out.entity_type = c.entity_type;
            out.gfr_adoption = c.gfr_adoption;
            out.under_state_department = c.under_state_department;
            out.state_department = c.state_department;
        }
        Ok(out)
    }

    /// The RFP title, if the profile has a format.
    pub fn title(&self, title: &str, project: &Project) -> Option<String> {
        let format = self.title_format.as_deref()?;
        let filled = PLACEHOLDER.replace_all(format, |c: &Captures| match &c[1] {
            "department" => self.name.clone(),
            "title" => title.to_string(),
            "quantity" => project.quantity.to_string(),
            _ => c[0].to_string(),
        });
        Some(filled.into_owned())
    }

    /// The lines of each signature block. The name is printed only if ticked.
    pub fn signature_lines(&self) -> Vec<Vec<String>> {
        let officers = self.signature_blocks.iter().filter_map(|b| self.officer(&b.officer));
        officers
            .map(|o| {
                let name = o.name.as_ref().filter(|_| self.show_officer_names);
                let lines = [name, Some(&o.designation), o.office.as_ref()];
                lines.into_iter().flatten().filter(|l| !l.trim().is_empty()).cloned().collect()
            })
            .collect()
    }

    fn location(&self) -> Location {
        Location { issuing_level: self.issuing_level, state: self.state.clone(), district: self.district.clone(), head_office_city: self.head_office_city.clone() }
    }

    fn buyer(&self) -> Buyer<'_> {
        Buyer { rule_set: &self.rule_set, entity: self.entity_type.as_deref(), adopted: self.gfr_adoption.is_some(), under: self.under_state_department == Some(true) }
    }

    fn officer(&self, id: &str) -> Option<&Officer> {
        self.officers.iter().find(|o| o.id == id)
    }

    /// Every text that can reach a document, with the name of its field.
    fn texts(&self) -> Vec<(String, &str)> {
        let order = self.gfr_adoption.as_ref();
        let fields = [
            ("name", Some(&self.name)),
            ("State department", self.state_department.as_ref()),
            ("office", self.office.as_ref()),
            ("address", self.address.as_ref()),
            ("district", self.district.as_ref()),
            ("city of the head office", self.head_office_city.as_ref()),
            ("main place of business", self.principal_place.as_ref()),
            ("header", self.header.as_ref()),
            ("footer", self.footer.as_ref()),
            ("watermark", self.watermark.as_ref()),
            ("title format", self.title_format.as_ref()),
            ("adopting order document", order.map(|a| &a.document)),
            ("adopting order para", order.and_then(|a| a.para.as_ref())),
        ];
        let mut out: Vec<(String, &str)> = fields.into_iter().filter_map(|(f, t)| Some((f.to_string(), t?.as_str()))).collect();
        for (n, v) in self.usual_answers.values().enumerate() {
            let all = v.as_array().map_or(std::slice::from_ref(v), Vec::as_slice);
            out.extend(all.iter().filter_map(|x| Some((format!("usual answer {}", n + 1), x.as_str()?))));
        }
        for (n, o) in self.officers.iter().enumerate() {
            let fields = [("name", o.name.as_ref()), ("designation", Some(&o.designation)), ("office", o.office.as_ref())];
            out.extend(fields.into_iter().filter_map(|(f, t)| Some((format!("officer {} {f}", n + 1), t?.as_str()))));
        }
        out
    }
}

/// The notes on a project that names its kind of buyer, or an adopting order, itself.
pub fn project_notes(data: &Data, p: &Project) -> Option<Vec<String>> {
    let c = p.terms.as_ref().filter(|c| c.entity_type.is_some() || c.gfr_adoption.is_some() || c.under_state_department.is_some())?;
    Some(buyer_notes(data, &Buyer::of(c)))
}

/// The notes on the buyer of an intake. Unlike for a project, a missing entity type is always named.
pub(crate) fn choice_notes(data: &Data, c: &Choices) -> Vec<String> {
    buyer_notes(data, &Buyer::of(c))
}

/// What a profile or a project says about the kind of buyer.
struct Buyer<'a> {
    rule_set: &'a str,
    entity: Option<&'a str>,
    /// An adopting order is recorded.
    adopted: bool,
    /// It is said to be under a State department.
    under: bool,
}

impl Buyer<'_> {
    fn of(c: &Choices) -> Buyer<'_> {
        Buyer { rule_set: &c.rule_set, entity: c.entity_type.as_deref(), adopted: c.gfr_adoption.is_some(), under: c.under_state_department == Some(true) }
    }
}

/// What the engine says about the kind of buyer.
fn buyer_notes(data: &Data, buyer: &Buyer) -> Vec<String> {
    let entity = buyer.entity;
    let Some(usual) = data.terms.entity_types.iter().find(|e| e.follows_rule_set) else { return Vec::new() };
    let mut notes = Vec::new();
    if entity.is_none() {
        notes.push(format!("No entity type is given, so the buyer is treated as: {}.", usual.label));
    }
    if buyer.adopted && entity.is_none_or(|id| id == usual.id) {
        notes.push("The recorded adopting order has no effect, because this buyer follows its rule set.".into());
    }
    if buyer.under && entity.and_then(|id| data.terms.rule_set(buyer.rule_set)?.under_department(id)).is_none() {
        notes.push("Being under a State department has no effect for this kind of buyer and rule set.".into());
    }
    notes
}

pub(crate) fn refuse(errors: Vec<String>) -> Result<(), String> {
    if errors.is_empty() { Ok(()) } else { Err(errors.join("\n")) }
}

fn folder_of(path: &Path) -> &Path {
    path.parent().unwrap_or(Path::new(""))
}

fn blank(text: &Option<String>) -> bool {
    text.as_deref().is_none_or(|t| t.trim().is_empty())
}

/// What is wrong with the logo at `full`, which the profile gives as `given`.
fn logo_error(data: &Data, full: &Path, given: &Path) -> Option<String> {
    if !given.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir)) {
        return Some("The logo must be in the folder of the profile, or in a folder inside it".into());
    }
    let unreadable = || Some("The logo file cannot be read".into());
    // Looked at before it is opened: opening something that is not a file can hang.
    let Ok(info) = fs::metadata(full) else { return unreadable() };
    if !info.is_file() {
        return unreadable();
    }
    if info.len() > data.logo_max_kb.saturating_mul(1024) {
        return Some(format!("The logo is larger than {} KB", data.logo_max_kb));
    }
    let longest = SIGNATURES.iter().map(|s| s.len() as u64).max().unwrap_or(0);
    let mut start = Vec::new();
    if fs::File::open(full).and_then(|f| f.take(longest).read_to_end(&mut start)).is_err() {
        return unreadable();
    }
    (!SIGNATURES.iter().any(|s| start.starts_with(s))).then(|| "The logo is not a PNG or JPEG file".into())
}
