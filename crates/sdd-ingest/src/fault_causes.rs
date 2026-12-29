//! What may be wrong where a module keeps a fault code (`ADR-0054`): of
//! SDD's help on codes the possible causes, without the rest of its screens.
//!
//! A screen is a column of texts and every text has a name. The heading of
//! the causes begins them, that of the actions ends them, and between the two
//! stand titles and notes as well; SDD's own name for a text says which it
//! is. An older text holds several rows, each a cause of its own, and often
//! the heading too.
//!
//! The Russian of a cause is the same row of the same text in JLR's Russian
//! pack. The Ukrainian is written for this product and comes with the
//! library.

use crate::diagnosis::plain_sentence;
use crate::dtc::{
    applicability_from_qualifier, help_screens, mnemonic_texts, MODEL_YEAR_DESIGNATION_DIMENSION,
};
use crate::help_choice::{told_of_places, OfEngine};
use crate::xml::child_text;
use crate::{evidence_class_for, slugify, validation_state_for, CarList, ModelYearTimeline};
use knowledge::{
    Applicability, CausesOfType, ClaimKey, EntityKind, EvidenceId, EvidenceRecord, FaultCauses,
    IngestionBatch, KnowledgeEntity, KnowledgeError, KnowledgeRecord, KnowledgeValue,
    SourceLocator, SourceRecord, Wording, FAULT_CAUSES_CLAIM, KNOWLEDGE_SCHEMA_VERSION,
};
use roxmltree::Document;
use serde::Deserialize;
use std::collections::BTreeMap;

pub const FAULT_CAUSES_PARSER_ID: &str = "sdd-fault-causes";
pub const FAULT_CAUSES_PARSER_VERSION: &str = "3";

/// What SDD's name for a text says of one that is no cause.
const OTHER_KINDS: [&str; 6] = ["NOTE", "ACTION", "TITLE", "DESC", "SYMPTOM", "WARN"];

/// What a row of the Russian pack begins with where the English one begins
/// with the heading.
const HEADING_IN_RUSSIAN: &str = "Возможные причины:";

/// The reviewed words of the causes. They are the product's own and are kept
/// with the library, not in the tree.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct CauseWords {
    /// SDD's English row -> the Ukrainian of it, or nothing where the row
    /// says no cause: it is left out in every language.
    #[serde(default)]
    pub rows: BTreeMap<String, Option<String>>,
}

/// One row of SDD's: the English, and the Russian where there is one.
type Row = (String, String);
/// The causes of each code by its failure types.
type Codes = BTreeMap<String, BTreeMap<Option<u8>, Vec<Row>>>;

/// What one module of one model-year says of its codes: what every car of it
/// is told, and what one engine alone is.
#[derive(Clone, Debug)]
struct Shelved {
    applicability: Applicability,
    told: BTreeMap<OfEngine, Codes>,
}

/// SDD's help read document by document, a code in each, and turned over: by
/// the cars and the modules it is for.
#[derive(Clone, Debug, Default)]
pub struct CauseShelf {
    timeline: ModelYearTimeline,
    cars: CarList,
    /// Programme, model-year, module.
    places: BTreeMap<(String, String, String), Shelved>,
}

impl CauseShelf {
    /// `cars` is SDD's own list: which engines each model-year has.
    pub fn new(timeline: ModelYearTimeline, cars: CarList) -> Self {
        Self {
            timeline,
            cars,
            places: BTreeMap::new(),
        }
    }

    /// The help on one code, and the same document of the Russian pack.
    pub fn insert(&mut self, english: &str, russian: Option<&str>) -> Result<(), KnowledgeError> {
        let document = parse(english)?;
        let root = document.root_element();
        let code = child_text(root, "dtcCode")
            .ok_or_else(|| KnowledgeError::Parse("<dtcHelp> has no <dtcCode>".into()))?;
        let ours = mnemonic_texts(root);
        let theirs = match russian {
            Some(russian) => mnemonic_texts(parse(russian)?.root_element()),
            None => BTreeMap::new(),
        };
        let screens: BTreeMap<String, Vec<Row>> = help_screens(root)
            .into_iter()
            .map(|(id, (_, items))| (id, causes_of(&items, &ours, &theirs)))
            .collect();
        let says = |screen: &str| screens.get(screen).filter(|rows| !rows.is_empty());
        for said in told_of_places(root, &self.cars, says) {
            if said.told.is_empty() {
                continue;
            }
            let kind = match said.fault_type {
                Some(kind) => Some(kind.parse::<u8>().map_err(|_| {
                    KnowledgeError::Parse(format!("{code}: {kind:?} is no failure type"))
                })?),
                None => None,
            };
            let of = |name: &str| {
                let value = said.qualifier.attribute(name).unwrap_or_default();
                value.trim().to_string()
            };
            let place = (of("model"), of("year"), of("module"));
            let shelved = match self.places.get_mut(&place) {
                Some(shelved) => shelved,
                None => {
                    let mut applicability =
                        applicability_from_qualifier(said.qualifier, Some(&self.timeline))?;
                    // How the module keeps its codes and the file SDD
                    // describes it in part no two cars of a model-year.
                    applicability
                        .other
                        .retain(|dimension, _| dimension == MODEL_YEAR_DESIGNATION_DIMENSION);
                    self.places.entry(place).or_insert(Shelved {
                        applicability,
                        told: BTreeMap::new(),
                    })
                }
            };
            for told in said.told {
                let codes = shelved.told.entry(told.of).or_default();
                let lists = codes.entry(code.to_string()).or_default();
                lists.insert(kind, told.what.clone());
            }
        }
        Ok(())
    }

    /// One record for every module of every model-year, and one more for each
    /// engine told something of its own. Beside them stand the rows nobody has
    /// written yet, each with its Russian.
    pub fn batch(
        &self,
        source: &SourceRecord,
        words: &CauseWords,
    ) -> Result<(IngestionBatch, BTreeMap<String, String>), KnowledgeError> {
        source.validate()?;
        let mut unwritten = BTreeMap::new();
        let mut evidence = Vec::new();
        let mut records = Vec::new();
        let told = self.places.iter().flat_map(|(place, shelved)| {
            shelved.told.iter().map(move |told| (place, shelved, told))
        });
        for ((program, year, module), shelved, (of, codes)) in told {
            let causes = folded(codes, words, &mut unwritten);
            if causes.codes.is_empty() {
                continue;
            }
            let mut applicability = shelved.applicability.clone();
            of.narrow(&mut applicability)?;
            let engine = of.in_a_name();
            let place = slugify(
                &format!("{program}-{year}-{module}{engine}"),
                "the causes' car",
            )?;
            let evidence_id = EvidenceId::new(format!("{}.ev.{place}", source.id.0))?;
            evidence.push(EvidenceRecord {
                id: evidence_id.clone(),
                source_id: source.id.clone(),
                evidence_class: Some(evidence_class_for(source.source_type)),
                locator: SourceLocator {
                    description: format!(
                        "help on fault codes, {module} of {program} {year}{engine}: {} documents",
                        codes.len()
                    ),
                    document_page: None,
                    document_section: Some("helpScreenList".into()),
                    record_key: None,
                    capture_timestamp_us: None,
                },
                excerpt: None,
                notes: None,
            });
            records.push(KnowledgeRecord {
                id: format!("{}.{place}", source.id.0),
                entity: KnowledgeEntity {
                    kind: EntityKind::EcuFamily,
                    id: module.clone(),
                },
                key: ClaimKey::Custom {
                    name: FAULT_CAUSES_CLAIM.to_string(),
                },
                value: KnowledgeValue::Text {
                    value: serde_json::to_string(&causes)
                        .map_err(|error| KnowledgeError::Parse(error.to_string()))?,
                },
                applicability,
                evidence_ids: vec![evidence_id],
                validation_state: validation_state_for(source.source_type),
            });
        }
        let batch = IngestionBatch {
            schema_version: KNOWLEDGE_SCHEMA_VERSION,
            source: source.clone(),
            evidence,
            records,
        };
        Ok((batch, unwritten))
    }
}

/// A cause stands in a list of its own: the colon some rows end with led to
/// what SDD's screen has under them.
fn a_line_of_a_list(written: &str) -> String {
    plain_sentence(written)
        .trim_end_matches([':', ';', ',', ' '])
        .to_string()
}

/// Where a row says no cause and names the code whose causes these are:
/// `Refer to P0300-00 possible sources`.
fn sent_to(row: &str) -> Option<(&str, u8)> {
    let named = row.strip_prefix("Refer to ")?;
    let named = named.strip_suffix(" possible sources")?;
    let (code, kind) = (named.get(..5)?, named.get(5..)?);
    let kind = kind.strip_prefix('-').unwrap_or(kind);
    Some((code, u8::from_str_radix(kind, 16).ok()?))
}

/// The causes a row sends to, or the row itself. SDD writes those of a
/// misfire once and sends there from the code of each cylinder; nobody can
/// look them up under a code their car does not have.
fn in_its_place<'a>(codes: &'a Codes, row: &'a Row) -> Vec<&'a Row> {
    let there = sent_to(&row.0).and_then(|(code, kind)| codes.get(code)?.get(&Some(kind)));
    let causes: Vec<&Row> = there
        .into_iter()
        .flatten()
        .filter(|one| sent_to(&one.0).is_none())
        .collect();
    match causes.is_empty() {
        true => vec![row],
        false => causes,
    }
}

/// Every cause said once, and the lists by their places among them.
fn folded(
    codes: &Codes,
    words: &CauseWords,
    unwritten: &mut BTreeMap<String, String>,
) -> FaultCauses {
    let mut causes = FaultCauses::default();
    let mut places: BTreeMap<Row, u32> = BTreeMap::new();
    for (code, lists) in codes {
        let mut told: Vec<CausesOfType> = Vec::new();
        for (kind, rows) in lists {
            let mut list: Vec<u32> = Vec::new();
            for row in rows.iter().flat_map(|row| in_its_place(codes, row)) {
                let written = words.rows.get(&row.0);
                if written.is_none() {
                    unwritten.insert(row.0.clone(), row.1.clone());
                }
                let Some(ukr) = written.cloned().unwrap_or(Some(String::new())) else {
                    continue;
                };
                let place = *places.entry(row.clone()).or_insert_with(|| {
                    causes.said.push(Wording {
                        eng: a_line_of_a_list(&row.0),
                        rus: a_line_of_a_list(&row.1),
                        ukr,
                    });
                    causes.said.len() as u32 - 1
                });
                let said = |place: u32| &causes.said[place as usize];
                let the_same = |other: &u32| {
                    let (one, other) = (said(place), said(*other));
                    one.eng == other.eng || !one.ukr.is_empty() && one.ukr == other.ukr
                };
                if !list.iter().any(the_same) {
                    list.push(place);
                }
            }
            if list.is_empty() {
                continue;
            }
            // A list of the code itself is kept apart from those of its types.
            let same = told
                .iter_mut()
                .find(|other| other.causes == list && other.types.is_empty() == kind.is_none());
            match same {
                Some(other) => other.types.extend(kind),
                None => told.push(CausesOfType {
                    types: kind.iter().copied().collect(),
                    causes: list,
                }),
            }
        }
        if !told.is_empty() {
            causes.codes.insert(code.clone(), told);
        }
    }
    causes
}

/// The rows of a screen that say a cause, in the order it shows them.
fn causes_of(
    items: &[String],
    ours: &BTreeMap<String, String>,
    theirs: &BTreeMap<String, String>,
) -> Vec<Row> {
    #[derive(PartialEq)]
    enum Under {
        /// Nothing yet, or a title before any cause.
        Nothing,
        Causes,
        Title,
        Actions,
    }
    let mut under = Under::Nothing;
    let mut causes: Vec<Row> = Vec::new();
    for name in items {
        let english = rows_of(ours.get(name));
        let russian = rows_of(theirs.get(name));
        let capitals = name.to_uppercase();
        let other = OTHER_KINDS.iter().find(|kind| capitals.contains(**kind));
        let is_cause = other.is_none() && capitals.contains("CAUSE");
        for (at, row) in english.iter().enumerate() {
            let mut row = row.as_str();
            if let Some(rest) = after_the_heading(row) {
                under = Under::Causes;
                if rest.is_empty() {
                    continue;
                }
                row = rest;
            } else if row.to_lowercase().starts_with("action") {
                under = Under::Actions;
                continue;
            } else if under == Under::Causes
                && (other == Some(&"TITLE")
                    || row.ends_with(':') && !is_cause && without_number(row) == row)
            {
                if other == Some(&"TITLE") || !causes.is_empty() {
                    under = Under::Title;
                }
                continue;
            }
            let says_a_cause = match under {
                Under::Causes => other.is_none(),
                Under::Nothing => is_cause,
                Under::Title | Under::Actions => false,
            };
            if says_a_cause {
                // A row stands beside its own where both have as many.
                let russian = match russian.len() == english.len() {
                    true => russian[at].as_str(),
                    false => "",
                };
                let russian = russian
                    .strip_prefix(HEADING_IN_RUSSIAN)
                    .map_or(russian, str::trim_start);
                causes.push((
                    without_number(row).to_string(),
                    without_number(russian).to_string(),
                ));
            }
        }
    }
    causes
}

/// The rows of a text, each with single blanks.
fn rows_of(text: Option<&String>) -> Vec<String> {
    text.into_iter()
        .flat_map(|text| text.lines())
        .map(|row| row.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|row| !row.is_empty())
        .collect()
}

/// What the row goes on with where it begins as the heading of the causes.
fn after_the_heading(row: &str) -> Option<&str> {
    let after = |row: &'_ str, words: &str| -> Option<usize> {
        row.get(..words.len())
            .is_some_and(|begins| begins.eq_ignore_ascii_case(words))
            .then_some(words.len())
    };
    let mut rest = &row[after(row, "possible cause")?..];
    for words in ["s", " of this diagnostic trouble code"] {
        rest = &rest[after(rest, words).unwrap_or(0)..];
    }
    let rest = rest.trim_start();
    match rest.strip_prefix(':') {
        Some(cause) => Some(cause.trim_start()),
        None => rest.is_empty().then_some(rest),
    }
}

/// `2) ` before a cause numbers it on its screen and is no word of it.
fn without_number(row: &str) -> &str {
    let rest = row.trim_start_matches(|letter: char| letter.is_ascii_digit());
    match rest.strip_prefix(") ") {
        Some(cause) if rest.len() < row.len() => cause,
        _ => row,
    }
}

fn parse(text: &str) -> Result<Document<'_>, KnowledgeError> {
    Document::parse(text).map_err(|error| KnowledgeError::Parse(error.to_string()))
}
