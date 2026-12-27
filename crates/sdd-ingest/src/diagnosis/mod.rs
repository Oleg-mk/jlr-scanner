//! From what the driver complains of to what SDD would look at first
//! (`ADR-0053`).
//!
//! A model-year's file names the maps its diagnosis goes by and what each
//! candidate is called; the maps hold the rules, and most of them are of
//! several cars at once. What the library keeps is the other way round: for
//! a programme every advice, with all the rules that lead to it, once for as
//! many of its model-years as have them the same.
//!
//! No rule is dropped in silence. One that cannot hold in a session of ours,
//! or for no engine of the model-year, is no rule of this product's; the
//! rest that is left out is counted by its reason.

mod condition;
mod fold;
mod names;
mod rules;

pub(crate) use names::plain_sentence;
pub use rules::RuleShelf;

use crate::model_year::parse_marker;
use crate::xml::{child_element, child_text};
use crate::{
    evidence_class_for, qualified_applicability, validation_state_for, ModelYearTimeline,
    YEAR_BREAKPOINT_DIMENSION,
};
use fold::Plain;
use knowledge::{
    AdviceKind, AdviceWay, Applicability, ClaimKey, Complaint, ComplaintList, DiagnosticAdvice,
    DimensionConstraint, EntityKind, EvidenceId, EvidenceRecord, IngestionBatch, KnowledgeEntity,
    KnowledgeError, KnowledgeRecord, KnowledgeValue, SourceLocator, SourceRecord, Wording,
    YearConstraint, COMPLAINT_LIST_CLAIM, COMPLAINT_LIST_ID, DIAGNOSTIC_ADVICE_CLAIM,
};
use roxmltree::{Document, Node};
use rules::{Dead, Rule};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

pub const DIAGNOSIS_PARSER_ID: &str = "sdd-diagnosis";
pub const DIAGNOSIS_PARSER_VERSION: &str = "1";

/// Keys of SDD's own window among its advice, by their numbers. To clear the
/// codes is to lose what the search goes by.
const KEYS_OF_THE_WINDOW: [&str; 2] = ["clearDTCs", "rereadDTCs"];

/// The reviewed words of the complaints and the advice. They are the
/// product's own and are kept with the library, not in the tree.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct DiagnosisWords {
    /// Complaint -> the heading of the screen's list that begins with it.
    #[serde(default)]
    pub groups: BTreeMap<String, Wording>,
    /// Complaint -> the whole of it in one phrase, Ukrainian.
    #[serde(default)]
    pub phrases: BTreeMap<String, String>,
    /// Name of an advice as [`DiagnosticAdviceAdapter`] reads it in English,
    /// in small letters -> what it is called here. English and Russian are
    /// stated only where SDD's own are not to be used.
    #[serde(default)]
    pub titles: BTreeMap<String, Wording>,
}

/// One model-year's diagnosis: its car, the maps it goes by and what its
/// advice is called.
#[derive(Clone, Debug, Default)]
pub struct DiagnosisYear {
    pub program: String,
    pub marker: String,
    maps: Vec<String>,
    /// Element and number -> English, Russian.
    titles: BTreeMap<(String, String), (String, String)>,
    engines: Vec<BTreeMap<String, String>>,
}

impl DiagnosisYear {
    pub fn read(english: &str) -> Result<Self, KnowledgeError> {
        let document = parse(english)?;
        let root = document.root_element();
        let of = |name: &str| root.attribute(name).unwrap_or_default().trim();
        if root.tag_name().name() != "isip" || of("model-name").is_empty() {
            return Err(KnowledgeError::Parse(
                "not a model-year's file of diagnosis".into(),
            ));
        }
        // `MY06` and quarter `50` is the half-year the library calls `MY06_5`.
        let quarter = of("quarter").trim_end_matches('0');
        let marker = if quarter.is_empty() {
            of("model-year").to_string()
        } else {
            format!("{}_{quarter}", of("model-year"))
        };
        parse_marker(&marker)?;
        let maps = root
            .descendants()
            .filter(|node| node.attribute("type") == Some("diag"))
            .flat_map(|session| session.descendants())
            .filter(|node| node.has_tag_name("gradex-symptom-map-procref"))
            .filter_map(|node| node.attribute("proc-uid"))
            .map(rules::plain)
            .collect();
        let mut year = Self {
            program: of("model-name").to_string(),
            marker,
            maps,
            ..Self::default()
        };
        for (key, title) in titles_of(root) {
            year.titles.entry(key).or_default().0 = title;
        }
        Ok(year)
    }

    /// The same file in Russian, whose names stand by the same numbers.
    pub fn with_russian(mut self, russian: &str) -> Result<Self, KnowledgeError> {
        let document = parse(russian)?;
        for (key, title) in titles_of(document.root_element()) {
            if let Some(names) = self.titles.get_mut(&key) {
                names.1 = title;
            }
        }
        Ok(self)
    }

    /// The variants SDD's list of cars has for this model-year, each by what
    /// it states of it. A rule for none of them is not this year's.
    pub fn with_engines(mut self, engines: Vec<BTreeMap<String, String>>) -> Self {
        self.engines = engines;
        self
    }

    pub fn maps(&self) -> &[String] {
        &self.maps
    }

    /// Whether the conditions of a rule can hold on some engine of the year.
    fn may_hold(&self, when: &BTreeSet<String>) -> bool {
        self.engines.is_empty()
            || self.engines.iter().any(|engine| {
                when.iter()
                    .all(|ways| ways.split('|').any(|way| may_hold_on(way, engine)))
            })
    }
}

/// No condition of a way is one this engine is known to fail.
fn may_hold_on(way: &str, engine: &BTreeMap<String, String>) -> bool {
    way.split('&').all(|condition| {
        let Some((qualifier, value)) = condition.split_once('=') else {
            return true;
        };
        let (qualifier, negated) = match qualifier.strip_suffix('!') {
            Some(qualifier) => (qualifier, true),
            None => (qualifier, false),
        };
        match engine.get(qualifier) {
            Some(held) => held.eq_ignore_ascii_case(value) != negated,
            None => true,
        }
    })
}

fn titles_of(root: Node<'_, '_>) -> BTreeMap<(String, String), String> {
    root.descendants()
        .filter(|node| node.tag_name().name().ends_with("-procref"))
        .filter_map(|node| {
            let title = node.attribute("title")?.trim();
            let number = node.attribute("proc-uid")?.trim();
            let kind = node.tag_name().name().trim_end_matches("-procref");
            (!title.is_empty()).then(|| {
                (
                    (kind.to_ascii_uppercase(), number.to_string()),
                    title.to_string(),
                )
            })
        })
        .collect()
}

/// Each advice with the model-years it is the same on.
pub type AdviceByYear = Vec<(DiagnosticAdvice, BTreeSet<String>)>;

/// What of the rules is not in the library, by its reason, and the names
/// nobody has written yet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiagnosisLeftOut {
    pub rules: BTreeMap<String, usize>,
    /// Name -> the kinds it is a name of, and Russian where SDD has it.
    pub names: BTreeMap<String, (BTreeSet<AdviceKind>, String)>,
}

/// SDD's rules of diagnosis for one programme.
#[derive(Clone, Debug)]
pub struct DiagnosticAdviceAdapter {
    source: SourceRecord,
    program: String,
    years: Vec<DiagnosisYear>,
    timeline: ModelYearTimeline,
    shelf: Arc<RuleShelf>,
    words: Arc<DiagnosisWords>,
}

type Found = BTreeMap<(AdviceKind, String, String, String), BTreeSet<(u8, Plain)>>;

impl DiagnosticAdviceAdapter {
    /// The years are those of one programme.
    pub fn new(
        source: SourceRecord,
        years: Vec<DiagnosisYear>,
        timeline: ModelYearTimeline,
        shelf: Arc<RuleShelf>,
        words: Arc<DiagnosisWords>,
    ) -> Result<Self, KnowledgeError> {
        source.validate()?;
        let program = years
            .first()
            .map(|year| year.program.clone())
            .ok_or_else(|| KnowledgeError::Parse("a programme with no model-year".into()))?;
        if years.iter().any(|year| year.program != program) {
            return Err(KnowledgeError::Parse(
                "the model-years are of more than one programme".into(),
            ));
        }
        Ok(Self {
            source,
            program,
            years,
            timeline,
            shelf,
            words,
        })
    }

    /// Every advice of the programme with the model-years it is the same on.
    pub fn advice(&self) -> Result<(AdviceByYear, DiagnosisLeftOut), KnowledgeError> {
        type Key = (AdviceKind, String, String, String, Vec<AdviceWay>);
        let mut left_out = DiagnosisLeftOut::default();
        let mut all: BTreeMap<Key, BTreeSet<String>> = BTreeMap::new();
        for year in &self.years {
            for ((kind, number, english, russian), rules) in self.of_year(year, &mut left_out)? {
                all.entry((kind, number, english, russian, fold::folded(rules)))
                    .or_default()
                    .insert(year.marker.clone());
            }
        }
        let advice = all
            .into_iter()
            .map(|((kind, number, english, russian, ways), markers)| {
                let title = self.title(kind, english, russian, &mut left_out);
                let advice = DiagnosticAdvice {
                    kind,
                    number,
                    title,
                    ways,
                };
                (advice, markers)
            })
            .collect();
        Ok((advice, left_out))
    }

    fn of_year(
        &self,
        year: &DiagnosisYear,
        left_out: &mut DiagnosisLeftOut,
    ) -> Result<Found, KnowledgeError> {
        let mut found = Found::new();
        let mut left = |reason: &str| {
            *left_out.rules.entry(reason.to_string()).or_default() += 1;
        };
        for map in &year.maps {
            let Some(rules) = self.shelf.map(map) else {
                return Err(KnowledgeError::Parse(format!("no such map: {map}")));
            };
            for rule in rules {
                let Some(kind) = kind_of(&rule.candidate) else {
                    left(&format!("not an advice: {}", rule.candidate));
                    continue;
                };
                if KEYS_OF_THE_WINDOW.contains(&rule.number.as_str()) {
                    left("a key of SDD's own window");
                    continue;
                }
                let terms = match self.shelf.rows_of(rule) {
                    Ok(terms) => terms,
                    Err(Dead::Never) => {
                        left("holds in no session of ours");
                        continue;
                    }
                    Err(Dead::NotRead(what)) => {
                        left(&format!("not read: {what}"));
                        continue;
                    }
                };
                let Some(ways) = fold::plain(terms) else {
                    left("not read: too many ways");
                    continue;
                };
                for way in ways {
                    if !way.is_tied() {
                        left("stands on every car, whatever its complaint and its codes");
                    } else if !year.may_hold(&way.when) {
                        left("for no engine of the model-year");
                    } else if kind == AdviceKind::Codes {
                        by_module(&mut found, way);
                    } else {
                        found
                            .entry(named(year, kind, rule))
                            .or_default()
                            .insert((rule.weight.min(100), way));
                    }
                }
            }
        }
        Ok(found)
    }

    fn title(
        &self,
        kind: AdviceKind,
        english: String,
        russian: String,
        left_out: &mut DiagnosisLeftOut,
    ) -> Wording {
        if english.is_empty() {
            return Wording::default();
        }
        let title = self.words.titles.get(&english.to_lowercase()).cloned();
        let title = title.unwrap_or_default();
        if title.ukr.is_empty() {
            let names = left_out.names.entry(english.clone()).or_default();
            names.0.insert(kind);
            if names.1.is_empty() {
                names.1 = russian.clone();
            }
        }
        let or = |own: String, sdds: String| if own.is_empty() { sdds } else { own };
        Wording {
            eng: or(title.eng, english),
            rus: or(title.rus, russian),
            ukr: title.ukr,
        }
    }

    fn applicability(&self, markers: &BTreeSet<String>) -> Result<Applicability, KnowledgeError> {
        let mut applicability = qualified_applicability();
        applicability.vehicle_program = DimensionConstraint::one_of([self.program.clone()])?;
        applicability.other.insert(
            YEAR_BREAKPOINT_DIMENSION.to_string(),
            DimensionConstraint::one_of(markers.iter().cloned())?,
        );
        let mut years: Option<(Option<u16>, Option<u16>)> = None;
        for marker in markers {
            let Some(YearConstraint::Range {
                model_year_from: from,
                model_year_to: to,
            }) = self.timeline.range_for(&self.program, marker)?
            else {
                years = None;
                break;
            };
            // From the earliest to the latest; `None` is no bound at all.
            years = Some(match years {
                None => (from, to),
                Some((first, last)) => (
                    first.zip(from).map(|(one, other)| one.min(other)),
                    last.zip(to).map(|(one, other)| one.max(other)),
                ),
            });
        }
        if let Some((model_year_from, model_year_to)) = years {
            applicability.model_year = YearConstraint::Range {
                model_year_from,
                model_year_to,
            };
        }
        applicability.validate()?;
        Ok(applicability)
    }

    pub fn batch(&self) -> Result<(IngestionBatch, DiagnosisLeftOut), KnowledgeError> {
        let (advice, left_out) = self.advice()?;
        let source = &self.source.id.0;
        let evidence_of =
            |marker: &str| EvidenceId::new(format!("{source}.ev.{}", marker.to_ascii_lowercase()));
        let evidence = self
            .years
            .iter()
            .map(|year| {
                Ok(EvidenceRecord {
                    id: evidence_of(&year.marker)?,
                    source_id: self.source.id.clone(),
                    evidence_class: Some(evidence_class_for(self.source.source_type)),
                    locator: SourceLocator {
                        description: format!(
                            "rules of diagnosis, {} {}: {} maps",
                            year.program,
                            year.marker,
                            year.maps.len()
                        ),
                        document_page: None,
                        document_section: Some("diagnosis".into()),
                        record_key: None,
                        capture_timestamp_us: None,
                    },
                    excerpt: None,
                    notes: None,
                })
            })
            .collect::<Result<Vec<_>, KnowledgeError>>()?;
        let records = advice
            .iter()
            .enumerate()
            .map(|(index, (advice, markers))| {
                Ok(KnowledgeRecord {
                    id: format!("{source}.advice.{index:04}"),
                    entity: KnowledgeEntity {
                        kind: EntityKind::VehicleProgram,
                        id: self.program.clone(),
                    },
                    key: ClaimKey::Custom {
                        name: DIAGNOSTIC_ADVICE_CLAIM.to_string(),
                    },
                    value: KnowledgeValue::Text {
                        value: serde_json::to_string(advice)
                            .map_err(|error| KnowledgeError::Parse(error.to_string()))?,
                    },
                    applicability: self.applicability(markers)?,
                    evidence_ids: markers
                        .iter()
                        .map(|marker| evidence_of(marker))
                        .collect::<Result<_, _>>()?,
                    validation_state: validation_state_for(self.source.source_type),
                })
            })
            .collect::<Result<Vec<_>, KnowledgeError>>()?;
        let batch = IngestionBatch {
            schema_version: knowledge::KNOWLEDGE_SCHEMA_VERSION,
            source: self.source.clone(),
            evidence,
            records,
        };
        Ok((batch, left_out))
    }
}

fn kind_of(candidate: &str) -> Option<AdviceKind> {
    Some(match candidate {
        "SPA-PINPOINT" => AdviceKind::Check,
        "DOC-TSB" => AdviceKind::Bulletin,
        "DOC-SSM" => AdviceKind::Message,
        "DOC-HELP" => AdviceKind::Help,
        "PAGMCP-SERVICEFN" | "PAL2-SERVICEFN" => AdviceKind::Service,
        "PAGMCP-FUNC" => AdviceKind::Function,
        "PAGMCP-TOOL" | "PAL2-TOOL" => AdviceKind::Tool,
        "PAGMCP-PROG" | "PAL2-PROG" => AdviceKind::Programming,
        "SPA-DUMMY" => AdviceKind::Codes,
        _ => return None,
    })
}

/// The advice a rule of the year leads to, by the name the year's own file
/// has for its number, or the rule's where the file has none.
fn named(
    year: &DiagnosisYear,
    kind: AdviceKind,
    rule: &Rule,
) -> (AdviceKind, String, String, String) {
    let key = (rule.candidate.clone(), rule.number.clone());
    let names = year.titles.get(&key).cloned().unwrap_or_default();
    let english = match names.0.is_empty() {
        true => rule.title.clone(),
        false => names.0.clone(),
    };
    // A Russian file repeats the English of what nobody has translated.
    let is_russian = names
        .1
        .chars()
        .any(|letter| ('\u{400}'..='\u{4ff}').contains(&letter));
    let russian = match is_russian {
        // Some were written over a mark their keyboard had not got.
        true => names::tidy(&rule.number, names.1.trim_start_matches('?')),
        false => String::new(),
    };
    (
        kind,
        rule.number.clone(),
        names::tidy(&rule.number, &english),
        russian,
    )
}

/// The rules that lead to nothing SDD shows are kept by the module of their
/// codes; one without a code and a complaint both ties nothing to anything.
fn by_module(found: &mut Found, way: Plain) {
    let wanted = |lists: &BTreeSet<BTreeSet<String>>| {
        lists
            .iter()
            .any(|list| list.iter().any(|item| !item.starts_with('!')))
    };
    if !wanted(&way.complaints) || !wanted(&way.codes) {
        return;
    }
    let mut modules: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let alone = way.codes.len() == 1;
    for code in way.codes.iter().flatten() {
        let module = code.trim_start_matches('!').split(' ').next();
        modules
            .entry(module.unwrap_or_default().to_string())
            .or_default()
            .insert(code.clone());
    }
    let mut add = |module: String, way: Plain| {
        found
            .entry((AdviceKind::Codes, module, String::new(), String::new()))
            .or_default()
            .insert((0, way));
    };
    if !alone {
        let module = modules.into_keys().next().unwrap_or_default();
        add(module, way);
        return;
    }
    for (module, codes) in modules {
        let way = Plain {
            codes: BTreeSet::from([codes]),
            ..way.clone()
        };
        add(module, way);
    }
}

/// SDD's list of complaints, the same for every car.
#[derive(Clone, Debug)]
pub struct ComplaintListAdapter {
    source: SourceRecord,
    words: Arc<DiagnosisWords>,
}

impl ComplaintListAdapter {
    pub fn new(source: SourceRecord, words: Arc<DiagnosisWords>) -> Result<Self, KnowledgeError> {
        source.validate()?;
        Ok(Self { source, words })
    }

    pub fn list(&self, english: &str, russian: &str) -> Result<ComplaintList, KnowledgeError> {
        let (english, russian) = (parse(english)?, parse(russian)?);
        let russian: BTreeMap<String, String> = rules::complaint_numbers(russian.root_element())
            .into_iter()
            .map(|(node, number)| (number, name_of(node)))
            .collect();
        let lines = rules::complaint_numbers(english.root_element());
        let numbers: BTreeMap<_, _> = lines
            .iter()
            .map(|(node, number)| (node.id().get_usize(), number.as_str()))
            .collect();
        let mut names: BTreeMap<String, usize> = BTreeMap::new();
        for (node, _) in &lines {
            *names.entry(name_of(*node).to_lowercase()).or_default() += 1;
        }
        let items: Vec<Complaint> = lines
            .iter()
            .map(|(node, number)| {
                let node = *node;
                let phrase = match self.words.phrases.get(number) {
                    Some(ukrainian) => {
                        let said = said_with_those_above(node, &names);
                        let phrase = |name: &dyn Fn(Node<'_, '_>) -> String| {
                            said.iter()
                                .map(|line| name(*line))
                                .collect::<Vec<_>>()
                                .join(": ")
                        };
                        Wording {
                            eng: phrase(&|line| name_of(line)),
                            rus: phrase(&|line| {
                                let number = numbers.get(&line.id().get_usize()).copied();
                                number
                                    .and_then(|number| russian.get(number))
                                    .cloned()
                                    .unwrap_or_default()
                            }),
                            ukr: ukrainian.clone(),
                        }
                    }
                    None => Wording::default(),
                };
                Complaint {
                    id: number.clone(),
                    up: node
                        .parent()
                        .and_then(|parent| numbers.get(&parent.id().get_usize()))
                        .map(|number| number.to_string()),
                    phrase,
                    group: self.words.groups.get(number).cloned(),
                    heading: node.attribute("selectable") == Some("false"),
                    rest: matches!(
                        node.attribute("selectionMode"),
                        Some("selectParent" | "lampsWarning")
                    ),
                    when: rules::enabled_by(node),
                }
            })
            .collect();
        if items.is_empty() {
            return Err(KnowledgeError::Parse("a list of no complaints".into()));
        }
        Ok(ComplaintList { items })
    }

    pub fn batch(&self, english: &str, russian: &str) -> Result<IngestionBatch, KnowledgeError> {
        let list = self.list(english, russian)?;
        let source = &self.source.id.0;
        let evidence_id = EvidenceId::new(format!("{source}.ev.list"))?;
        Ok(IngestionBatch {
            schema_version: knowledge::KNOWLEDGE_SCHEMA_VERSION,
            source: self.source.clone(),
            evidence: vec![EvidenceRecord {
                id: evidence_id.clone(),
                source_id: self.source.id.clone(),
                evidence_class: Some(evidence_class_for(self.source.source_type)),
                locator: SourceLocator {
                    description: format!("list of {} complaints", list.items.len()),
                    document_page: None,
                    document_section: Some("diagnosis".into()),
                    record_key: None,
                    capture_timestamp_us: None,
                },
                excerpt: None,
                notes: None,
            }],
            records: vec![KnowledgeRecord {
                id: format!("{source}.list"),
                entity: KnowledgeEntity {
                    // Of the kinds a record may be of, those an application
                    // already with a tester can read.
                    kind: EntityKind::DiagnosticCapability,
                    id: COMPLAINT_LIST_ID.into(),
                },
                key: ClaimKey::Custom {
                    name: COMPLAINT_LIST_CLAIM.to_string(),
                },
                value: KnowledgeValue::Text {
                    value: serde_json::to_string(&list)
                        .map_err(|error| KnowledgeError::Parse(error.to_string()))?,
                },
                applicability: Applicability {
                    model_year: YearConstraint::Any,
                    ..qualified_applicability()
                },
                evidence_ids: vec![evidence_id],
                validation_state: validation_state_for(self.source.source_type),
            }],
        })
    }
}

/// The lines whose names make one phrase of a complaint, from the top.
///
/// The first two steps of SDD's list are its headings and are not said. Below
/// them a name is enough where only one line has it; otherwise the one above
/// is said before it, and so on up. The lowest say only what is wrong, not
/// with what, so that the one above is always said.
fn said_with_those_above<'a, 'input>(
    node: Node<'a, 'input>,
    names: &BTreeMap<String, usize>,
) -> Vec<Node<'a, 'input>> {
    const HEADINGS: usize = 2;
    let mut way: Vec<_> = node
        .ancestors()
        .filter(|line| line.has_tag_name("TAXONOMY-ITEM"))
        .collect();
    way.truncate(way.len().saturating_sub(HEADINGS).max(1));
    let is_shared = |line: &Node<'_, '_>| names.get(&name_of(*line).to_lowercase()) != Some(&1);
    let lowest = way.len() > 2;
    let mut said = 1;
    while said < way.len() && (said == 1 && lowest || is_shared(&way[said - 1])) {
        said += 1;
    }
    way.truncate(said);
    way.reverse();
    way
}

/// A line's own name, its blanks put in order.
fn name_of(node: Node<'_, '_>) -> String {
    child_element(node, "Properties")
        .and_then(|properties| child_text(properties, "name"))
        .unwrap_or_default()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn parse(input: &str) -> Result<Document<'_>, KnowledgeError> {
    Document::parse(input.trim_start_matches('\u{feff}'))
        .map_err(|error| KnowledgeError::Parse(error.to_string()))
}
