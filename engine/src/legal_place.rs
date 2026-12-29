//! The usual city for the seat of arbitration and for the courts, and the names of cities.
//! The order of cities is the owner's choice (`data/legal_defaults.json`), not a rule. On
//! GeM, the courts are those at the buyer's main place of business, as its terms say.

use crate::terms::{Channel, Choices, is_date};
use serde::{Deserialize, Serialize};
use regex::Regex;
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// Which office issues the bid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IssuingLevel {
    District,
    State,
    Central,
}

/// Where the office that issues the bid is.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Location {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issuing_level: Option<IssuingLevel>,
    /// By its name in `legal_defaults.json`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// The town of the district headquarters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub district: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_office_city: Option<String>,
}

impl Location {
    pub fn is_empty(&self) -> bool {
        self.issuing_level.is_none() && [&self.state, &self.district, &self.head_office_city].into_iter().all(|x| given(x).is_none())
    }

    /// Whether two offices are in the same place. Capital letters and spaces do not matter.
    pub(crate) fn same(&self, o: &Location) -> bool {
        self.issuing_level == o.issuing_level && same_place(&self.state, &o.state) && same_place(&self.district, &o.district) && same_place(&self.head_office_city, &o.head_office_city)
    }

    /// What is wrong with it. The answers are not quoted, because they can come from a profile.
    pub(crate) fn error(&self, d: &LegalDefaults) -> Option<String> {
        if given(&self.state).is_some_and(|s| d.state(s).is_none()) {
            let known: Vec<&str> = d.states.iter().map(|s| s.name.as_str()).collect();
            return Some(format!("The State is not known. Write one of these names: {}", known.join(", ")));
        }
        [&self.state, &self.district, &self.head_office_city].into_iter().find_map(place_error)
    }

    /// The fields that the usual city needs and that have no answer.
    pub(crate) fn missing(&self) -> Vec<LocationField> {
        use LocationField::*;
        let needed: &[LocationField] = match self.issuing_level {
            None => &[Level],
            Some(IssuingLevel::District) => &[District],
            Some(IssuingLevel::State) => &[State, HeadOffice],
            Some(IssuingLevel::Central) => &[HeadOffice],
        };
        needed.iter().copied().filter(|f| *f == Level || given(f.of(self)).is_none()).collect()
    }
}

pub(crate) fn same_place(a: &Option<String>, b: &Option<String>) -> bool {
    same(given(a).unwrap_or_default(), given(b).unwrap_or_default())
}

/// These signs would break a table or look like a mark of the draft.
pub(crate) fn place_error(name: &Option<String>) -> Option<String> {
    let wrong = |n: &&String| n.contains(['|', '[', ']', '\n', '\r']) || !n.trim().is_empty() && !n.contains(char::is_alphabetic);
    name.as_ref().filter(wrong).map(|_| "The name of a place must be words on one line, without the signs | [ ]".into())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocationField {
    Level,
    State,
    District,
    HeadOffice,
}

impl LocationField {
    const ALL: [LocationField; 4] = [LocationField::Level, LocationField::State, LocationField::District, LocationField::HeadOffice];

    /// Its name in the profile and in the project.
    pub fn id(self) -> &'static str {
        match self {
            LocationField::Level => "issuing_level",
            LocationField::State => "state",
            LocationField::District => "district",
            LocationField::HeadOffice => "head_office_city",
        }
    }

    fn of(self, l: &Location) -> &Option<String> {
        match self {
            LocationField::Level => &None,
            LocationField::State => &l.state,
            LocationField::District => &l.district,
            LocationField::HeadOffice => &l.head_office_city,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocationQuestion {
    pub label: String,
    pub question: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StateCapital {
    pub name: String,
    pub capitals: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DefaultsSource {
    pub document: String,
    pub date: String,
}

/// What a filled-in city rests on.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    district: String,
    capital: String,
    head_office: String,
    main_place: String,
    /// With {label}, {city} and {rests_on}.
    confirm: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LegalDefaults {
    #[serde(rename = "_about")]
    _about: String,
    pub version: String,
    pub source: DefaultsSource,
    fields: BTreeMap<String, LocationQuestion>,
    words: Words,
    pub central_capital: String,
    pub states: Vec<StateCapital>,
    /// Older or shorter names of a State, with its usual name.
    other_names: BTreeMap<String, String>,
    /// Names of one city, the usual one first.
    same_city: Vec<Vec<String>>,
    not_cities: Vec<String>,
}

fn same(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

fn given(s: &Option<String>) -> Option<&str> {
    s.as_deref().map(str::trim).filter(|s| !s.is_empty())
}

impl LegalDefaults {
    pub(crate) fn parse(json: &str) -> Result<LegalDefaults, String> {
        let d: LegalDefaults = serde_json::from_str(json).map_err(|e| format!("legal_defaults.json: {e}"))?;
        let bad = |what: &str| Err(format!("legal_defaults.json: {what}"));
        if !is_date(&d.version) || !is_date(&d.source.date) || d.source.document.trim().is_empty() {
            return bad("the version and the source need real dates and a document");
        }
        if d.fields.len() != LocationField::ALL.len() || LocationField::ALL.iter().any(|f| !d.fields.contains_key(f.id())) {
            return bad("each field needs its question, and nothing else has one");
        }
        if d.states.iter().enumerate().any(|(n, s)| s.capitals.is_empty() || d.states[..n].iter().any(|x| same(&x.name, &s.name))) {
            return bad("a State has no capital, or is there twice");
        }
        let texts = d.states.iter().flat_map(|s| s.capitals.iter().chain([&s.name])).chain(d.same_city.iter().flatten()).chain(&d.not_cities).chain([&d.central_capital]);
        if texts.into_iter().any(|t| t.trim().is_empty()) || d.same_city.iter().any(|g| g.len() < 2) {
            return bad("a name is empty, or a city has no other name");
        }
        if d.other_names.values().any(|n| !d.states.iter().any(|s| s.name == *n)) {
            return bad("another name belongs to no State");
        }
        if ["{label}", "{city}", "{rests_on}"].iter().any(|x| !d.words.confirm.contains(x)) {
            return bad("the note on a suggestion needs {label}, {city} and {rests_on}");
        }
        Ok(d)
    }

    fn state(&self, name: &str) -> Option<&StateCapital> {
        let name = name.replace('&', "and");
        let name = self.other_names.iter().find(|(other, _)| same(other, &name)).map_or(name.as_str(), |(_, usual)| usual);
        self.states.iter().find(|s| same(&s.name, name))
    }

    pub fn question(&self, f: LocationField) -> &LocationQuestion {
        &self.fields[f.id()]
    }

    /// The usual name of a city.
    fn usual<'a>(&'a self, city: &'a str) -> &'a str {
        self.same_city.iter().find(|g| g.iter().any(|x| same(x, city))).map_or(city.trim(), |g| &g[0])
    }

    /// Whether two names mean one city. "Lucknow Bench" is in Lucknow.
    pub(crate) fn same_city(&self, a: &str, b: &str) -> bool {
        let within = |long: &str, short: &str| long.strip_prefix(short).is_some_and(|rest| rest.starts_with(' '));
        // Another name can stand in a longer one, as in "Delhi Cantonment".
        let usual = |city: &str| {
            let city = city.trim().to_lowercase();
            let group = self.same_city.iter().find(|g| g.iter().map(|x| x.to_lowercase()).any(|x| city == x || within(&city, &x)));
            group.map_or(city, |g| g[0].to_lowercase())
        };
        let (a, b) = (usual(a), usual(b));
        a == b || within(&a, &b) || within(&b, &a)
    }

    /// Whether words that stand where a city is expected can be one. "Courts in India" names none.
    fn can_be_city(&self, words: &str) -> bool {
        let capital = self.states.iter().flat_map(|s| &s.capitals).any(|c| same(c, words)) || self.same_city.iter().flatten().any(|c| same(c, words));
        let first = words.split(' ').next().unwrap_or("");
        capital || !(self.state(words).is_some() || self.not_cities.iter().any(|x| same(x, first)))
    }

    /// The cities in words such as "Kanpur or Lucknow" and "Gomti Nagar, Lucknow".
    pub(crate) fn cities_in<'a>(&self, words: &'a str) -> Vec<&'a str> {
        static BETWEEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*[,/&]\s*|\s+(?:and|or|at|in)\s+").expect("valid pattern"));
        let between = BETWEEN.split(words).map(|w| w.trim().trim_start_matches("and ").trim_start_matches("or "));
        between.filter(|w| !w.is_empty() && self.can_be_city(w)).collect()
    }

    /// The note on a city that the user should confirm.
    pub(crate) fn note(&self, label: &str, city: &str, rests_on: &str) -> String {
        self.words.confirm.replace("{label}", label).replace("{rests_on}", rests_on).replace("{city}", city)
    }
}

/// The usual city for the seat and the courts.
#[derive(Debug, Clone, PartialEq)]
pub struct LegalCity {
    /// None: something is missing. No city is guessed.
    pub city: Option<String>,
    /// What it rests on.
    pub rests_on: String,
    /// It is only a suggestion.
    pub confirm: bool,
    pub missing: Vec<LocationField>,
}

/// On GeM, the main place of business. There, nothing in `missing` means that this place is missing.
pub fn legal_city(data: &crate::Data, c: &Choices) -> LegalCity {
    let d = &data.legal_defaults;
    let found = |city: &str, rests_on: &str, confirm: bool| LegalCity { city: Some(city.trim().into()), rests_on: rests_on.into(), confirm, missing: Vec::new() };
    let none = |missing: Vec<LocationField>| LegalCity { city: None, rests_on: String::new(), confirm: false, missing };
    if c.channel == Channel::Gem {
        return given(&c.main_place).map_or_else(|| none(Vec::new()), |city| found(city, &d.words.main_place, true));
    }
    let l = &c.location;
    let missing = l.missing();
    if !missing.is_empty() {
        return none(missing);
    }
    if l.issuing_level == Some(IssuingLevel::District) {
        return found(given(&l.district).unwrap_or_default(), &d.words.district, false);
    }
    let head = given(&l.head_office_city).unwrap_or_default();
    let capitals = match l.issuing_level {
        Some(IssuingLevel::State) => given(&l.state).and_then(|s| d.state(s)).map(|s| s.capitals.as_slice()).unwrap_or_default(),
        _ => std::slice::from_ref(&d.central_capital),
    };
    match capitals.iter().find(|x| same(d.usual(x), d.usual(head))) {
        Some(capital) => found(capital, &d.words.capital, false),
        None => found(head, &d.words.head_office, true),
    }
}
