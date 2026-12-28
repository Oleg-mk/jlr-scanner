//! SDD's check of the stop-start system into the library's own form
//! (`ADR-0055`): the numbers, the limits and the flags of its two tables, and
//! the reviewed words of this product.
//!
//! Nothing is dropped in silence. What a car's list names and the table does
//! not describe, SDD cannot show either; it is counted by its number.

use crate::xml::{child_element, child_text};
use crate::{
    evidence_class_for, qualified_applicability, slugify, validation_state_for, ENGINE_QUALIFIER,
    LAST_MODEL_YEAR,
};
use knowledge::{
    Applicability, ClaimKey, DimensionConstraint, EntityKind, EvidenceId, EvidenceRecord,
    IngestionBatch, KnowledgeEntity, KnowledgeError, KnowledgeRecord, KnowledgeValue,
    SourceLocator, SourceRecord, StopStartAdvice, StopStartCheck, StopStartCondition,
    StopStartParts, StopStartReason, StopStartRole, StopStartRow, Wording, YearConstraint,
    KNOWLEDGE_SCHEMA_VERSION, STOP_START_CLAIM, STOP_START_PARTS_CLAIM, STOP_START_PARTS_ID,
};
use roxmltree::{Document, Node};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

pub const STOP_START_PARSER_ID: &str = "sdd-stop-start";
pub const STOP_START_PARSER_VERSION: &str = "1";

/// The qualifier of the gearbox, and an automatic one.
const GEARBOX_QUALIFIER: &str = "CM_QUAL_TRANS_TYPE";
const AUTOMATIC: &str = "VAL_AUTO";

/// The module of the flags whose table names none.
const FLAGS_ARE_OF: &str = "PCM";

/// How SDD writes a unit, and how the rest of the library does. The road
/// speed is asked for twice, in kilometres and in miles: once is enough.
const UNITS: [(&str, Option<&str>); 6] = [
    ("deg C", Some("degC")),
    ("Rpm", Some("rpm")),
    ("km/h", Some("kph")),
    ("Mph", None),
    ("%", Some("pct")),
    ("V", Some("V")),
];

/// The reviewed words of the check. They are the product's own and are kept
/// with the library, not in the tree.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct StopStartWords {
    /// The lines of the screen, in its order. Which are the driver's is
    /// SDD's to say.
    pub rows: Vec<StopStartRow>,
    /// By SDD's number of the condition.
    pub conditions: BTreeMap<String, ConditionWords>,
    /// By `047D-31`.
    pub reasons: BTreeMap<String, ReasonWords>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ConditionWords {
    pub name: Wording,
    pub advice: StopStartAdvice,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ReasonWords {
    pub row: String,
    #[serde(default)]
    pub name: Option<Wording>,
    pub advice: StopStartAdvice,
}

/// What of the tables is not in the library, by its number or its name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StopStartLeftOut {
    /// Named by a list and described nowhere.
    pub not_described: BTreeSet<String>,
    /// Described, and nobody has written words for it.
    pub no_words: BTreeSet<String>,
    /// Cars whose list the table has not got.
    pub no_list: BTreeSet<String>,
    /// Cars an earlier line of the table answers for: SDD takes the first.
    pub answered_before: BTreeSet<String>,
}

/// One list of the table: conditions and reasons by their numbers.
#[derive(Default)]
struct List {
    conditions: Vec<String>,
    reasons: Vec<String>,
}

pub struct StopStartAdapter {
    source: SourceRecord,
}

impl StopStartAdapter {
    pub fn new(source: SourceRecord) -> Result<Self, KnowledgeError> {
        source.validate()?;
        Ok(Self { source })
    }

    /// `parameters` is the table of what is asked and of the lists, `cars`
    /// the one of which car has which list.
    pub fn batch(
        &self,
        parameters: &str,
        cars: &str,
        words: &StopStartWords,
    ) -> Result<(IngestionBatch, StopStartLeftOut), KnowledgeError> {
        let mut left_out = StopStartLeftOut::default();
        let parameters = parse(parameters)?;
        let lists = lists(parameters.root_element())?;
        let parts = parts(parameters.root_element(), &lists, words, &mut left_out)?;
        let source = &self.source.id.0;
        let evidence_id = EvidenceId::new(format!("{source}.ev.tables"))?;
        let mut records = vec![KnowledgeRecord {
            id: format!("{source}.parts"),
            entity: KnowledgeEntity {
                // Of the kinds a record may be of, those an application
                // already with a tester can read.
                kind: EntityKind::DiagnosticCapability,
                id: STOP_START_PARTS_ID.into(),
            },
            key: ClaimKey::Custom {
                name: STOP_START_PARTS_CLAIM.into(),
            },
            value: json(&parts)?,
            applicability: Applicability {
                model_year: YearConstraint::Any,
                ..qualified_applicability()
            },
            evidence_ids: vec![evidence_id.clone()],
            validation_state: validation_state_for(self.source.source_type),
        }];
        let cars = parse(cars)?;
        for (car, check) in checks(cars.root_element(), &lists, &parts, &mut left_out)? {
            let mut applicability = qualified_applicability();
            applicability.vehicle_program = DimensionConstraint::one_of([car.program.clone()])?;
            applicability.model_year = YearConstraint::Range {
                model_year_from: Some(car.from),
                model_year_to: Some(car.to),
            };
            let place = format!("{}-{}-{}", car.program, car.from, check.when);
            records.push(KnowledgeRecord {
                id: format!("{source}.{}", slugify(&place, "the check's car")?),
                entity: KnowledgeEntity {
                    kind: EntityKind::VehicleProgram,
                    id: car.program,
                },
                key: ClaimKey::Custom {
                    name: STOP_START_CLAIM.into(),
                },
                value: json(&check)?,
                applicability,
                evidence_ids: vec![evidence_id.clone()],
                validation_state: validation_state_for(self.source.source_type),
            });
        }
        let batch = IngestionBatch {
            schema_version: KNOWLEDGE_SCHEMA_VERSION,
            source: self.source.clone(),
            evidence: vec![EvidenceRecord {
                id: evidence_id,
                source_id: self.source.id.clone(),
                evidence_class: Some(evidence_class_for(self.source.source_type)),
                locator: SourceLocator {
                    description: format!(
                        "check of the stop-start system: {} conditions, {} reasons, {} cars",
                        parts.conditions.len(),
                        parts.reasons.len(),
                        records.len() - 1
                    ),
                    document_page: None,
                    document_section: Some("param_data".into()),
                    record_key: None,
                    capture_timestamp_us: None,
                },
                excerpt: None,
                notes: None,
            }],
            records,
        };
        Ok((batch, left_out))
    }
}

/// A line of the table of cars, for one programme and years in a row.
struct Car {
    program: String,
    from: u16,
    to: u16,
}

fn parse(text: &str) -> Result<Document<'_>, KnowledgeError> {
    Document::parse(text.trim_start_matches('\u{feff}'))
        .map_err(|error| KnowledgeError::Parse(error.to_string()))
}

fn json(value: &impl serde::Serialize) -> Result<KnowledgeValue, KnowledgeError> {
    serde_json::to_string(value)
        .map(|value| KnowledgeValue::Text { value })
        .map_err(|error| KnowledgeError::Parse(error.to_string()))
}

fn each<'a>(node: Node<'a, 'a>, name: &'static str) -> impl Iterator<Item = Node<'a, 'a>> {
    node.descendants()
        .filter(move |child| child.has_tag_name(name))
}

fn required<'a>(node: Node<'a, 'a>, name: &str) -> Result<&'a str, KnowledgeError> {
    child_text(node, name).ok_or_else(|| {
        KnowledgeError::Parse(format!("<{}> has no <{name}>", node.tag_name().name()))
    })
}

fn number<T: FromStr>(node: Node<'_, '_>, name: &str) -> Result<T, KnowledgeError> {
    let text = child_text(node, name).unwrap_or_default();
    text.parse().map_err(|_| {
        KnowledgeError::Parse(format!(
            "<{name}> of <{}> is no number: {text:?}",
            node.tag_name().name()
        ))
    })
}

fn is_true(node: Node<'_, '_>, name: &str) -> bool {
    child_text(node, name).is_some_and(|text| text.eq_ignore_ascii_case("true"))
}

fn hexadecimal(text: &str) -> Result<u32, KnowledgeError> {
    u32::from_str_radix(text.trim().trim_start_matches("0x"), 16)
        .map_err(|_| KnowledgeError::Parse(format!("{text:?} is no hexadecimal number")))
}

/// `31,29,28` as the numbers of the conditions, or of the flags of `ident`.
fn numbers(node: Node<'_, '_>, ident: Option<&str>) -> Vec<String> {
    child_text(node, "pid_idents")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|number| !number.is_empty())
        .map(|number| match ident {
            Some(ident) => format!("{ident}-{number}"),
            None => number.to_string(),
        })
        .collect()
}

fn lists(root: Node<'_, '_>) -> Result<BTreeMap<String, List>, KnowledgeError> {
    let mut lists = BTreeMap::new();
    for node in each(root, "param_list") {
        let mut list = List::default();
        for part in node.children() {
            match part.tag_name().name() {
                "standard_params" => list.conditions.extend(numbers(part, None)),
                "bitmapped_params" => {
                    let ident = required(part, "ident")?;
                    list.reasons.extend(numbers(part, Some(ident)));
                }
                _ => {}
            }
        }
        let name = required(node, "param_list_name")?.to_string();
        if lists.insert(name.clone(), list).is_some() {
            return Err(KnowledgeError::Parse(format!("two lists named {name:?}")));
        }
    }
    Ok(lists)
}

/// What any list names, described and with its words.
fn parts(
    root: Node<'_, '_>,
    lists: &BTreeMap<String, List>,
    words: &StopStartWords,
    left_out: &mut StopStartLeftOut,
) -> Result<StopStartParts, KnowledgeError> {
    let mut named: BTreeSet<&str> = lists
        .values()
        .flat_map(|list| list.conditions.iter().chain(&list.reasons))
        .map(String::as_str)
        .collect();
    let mut parts = StopStartParts {
        rows: words.rows.clone(),
        ..StopStartParts::default()
    };
    let described = |name: &'static str| {
        root.children()
            .filter(move |child| child.has_tag_name(name))
            .flat_map(|table| each(table, "param").map(move |param| (table, param)))
    };
    for (_, node) in described("standard_params") {
        let id = required(node, "param_number")?;
        let unit = required(node, "units")?;
        let Some((_, unit)) = UNITS.iter().find(|(theirs, _)| *theirs == unit) else {
            return Err(KnowledgeError::Parse(format!("unit {unit:?} is not known")));
        };
        let is_named = named.remove(id);
        let Some(unit) = unit.filter(|_| is_named) else {
            continue;
        };
        let Some(said) = words.conditions.get(id) else {
            left_out.no_words.insert(id.to_string());
            continue;
        };
        let stopped = match child_text(node, "engine_stop_max") {
            Some(_) => Some(number(node, "engine_stop_max")?),
            None => None,
        };
        parts.conditions.push(StopStartCondition {
            id: id.to_string(),
            role: match unit {
                "rpm" => Some(StopStartRole::EngineSpeed),
                "kph" => Some(StopStartRole::RoadSpeed),
                _ => None,
            },
            module: required(node, "module")?.to_string(),
            identifier: hexadecimal(required(node, "address")?)? as u16,
            length: number(node, "length")?,
            scale: number(node, "scale")?,
            // SDD states what is taken away.
            offset: -number::<f64>(node, "offset")? + 0.0,
            unit: unit.to_string(),
            min: number(node, "min")?,
            max: number(node, "max")?,
            stopped,
            automatic_only: is_true(node, "auto_vehicles_only"),
            name: said.name.clone(),
            advice: said.advice.clone(),
        });
    }
    let mut by_driver: BTreeMap<String, BTreeSet<bool>> = BTreeMap::new();
    for (table, node) in described("bitmapped_params") {
        let ident = required(table, "ident")?;
        let id = format!("{ident}-{}", required(node, "param_number")?);
        if !named.remove(id.as_str()) {
            continue;
        }
        // One SDD itself passes over whatever it says.
        if is_true(node, "ignore_failure_status") {
            continue;
        }
        let Some(said) = words.reasons.get(&id) else {
            left_out.no_words.insert(id);
            continue;
        };
        if !words.rows.iter().any(|row| row.id == said.row) {
            return Err(KnowledgeError::Parse(format!(
                "{id} stands in {:?}, which is no line of the screen",
                said.row
            )));
        }
        let title = child_element(node, "title");
        by_driver
            .entry(said.row.clone())
            .or_default()
            .insert(title.is_some_and(|title| is_true(title, "driver_influence_section")));
        parts.reasons.push(StopStartReason {
            id,
            row: said.row.clone(),
            module: child_text(table, "module")
                .unwrap_or(FLAGS_ARE_OF)
                .to_string(),
            identifier: hexadecimal(ident)? as u16,
            mask: hexadecimal(required(node, "mask")?)?,
            set_for_stop: !is_true(node, "pass_is_zero_on_stop"),
            set_for_start: !is_true(node, "pass_is_zero_on_start"),
            not_counted: child_text(node, "include_check") == Some("false"),
            name: said.name.clone(),
            advice: said.advice.clone(),
        });
    }
    // Which lines are the driver's, SDD's sections say.
    parts.rows.retain(|row| by_driver.contains_key(&row.id));
    for row in &mut parts.rows {
        let said = &by_driver[&row.id];
        if said.len() > 1 {
            return Err(KnowledgeError::Parse(format!(
                "SDD has the reasons of {:?} in both of its sections",
                row.id
            )));
        }
        row.by_driver = said.contains(&true);
    }
    left_out
        .not_described
        .extend(named.into_iter().map(str::to_string));
    Ok(parts)
}

/// Every line of the table of cars, by the programme and years in a row.
fn checks(
    root: Node<'_, '_>,
    lists: &BTreeMap<String, List>,
    parts: &StopStartParts,
    left_out: &mut StopStartLeftOut,
) -> Result<Vec<(Car, StopStartCheck)>, KnowledgeError> {
    let mut checks = Vec::new();
    // Programme, year, engine and gearbox -> the further conditions a line
    // before this one had.
    let mut answered: BTreeMap<(String, u16, String), BTreeSet<String>> = BTreeMap::new();
    for node in each(root, "vehicle") {
        let texts = |name: &'static str| -> Vec<&str> {
            each(node, name)
                .filter(|child| !child.children().any(|inner| inner.is_element()))
                .filter_map(|child| child.text())
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .collect()
        };
        let list_name = required(node, "param_list_name")?;
        let named = [list_name, required(node, "standard_param_list")?];
        let found: Vec<&List> = named.iter().filter_map(|name| lists.get(*name)).collect();
        if found.len() < named.len() {
            left_out.no_list.insert(list_name.to_string());
            continue;
        }
        let engine = required(node, "engine")?;
        let gearbox = required(node, "transmission")?;
        let mut further = String::new();
        for qualifier in each(node, "qualifier") {
            further += &format!(
                "&{}={}",
                required(qualifier, "qual_name")?,
                required(qualifier, "qual_value")?
            );
        }
        let car = format!("{ENGINE_QUALIFIER}={engine}&{GEARBOX_QUALIFIER}={gearbox}");
        let kept = |ids: Vec<&String>, has: &dyn Fn(&str) -> bool| {
            ids.into_iter()
                .filter(|id| has(id))
                .cloned()
                .collect::<Vec<String>>()
        };
        let check = StopStartCheck {
            when: format!("{car}{further}"),
            automatic: gearbox == AUTOMATIC,
            conditions: kept(
                found.iter().flat_map(|list| &list.conditions).collect(),
                &|id| parts.conditions.iter().any(|condition| condition.id == id),
            ),
            reasons: kept(
                found.iter().flat_map(|list| &list.reasons).collect(),
                &|id| parts.reasons.iter().any(|reason| reason.id == id),
            ),
        };
        for program in texts("model") {
            let mut years = BTreeSet::new();
            for marker in texts("my") {
                let year = marker
                    .strip_prefix("MY")
                    .and_then(|digits| digits.parse::<u16>().ok())
                    .map(|digits| 2000 + digits)
                    .ok_or_else(|| KnowledgeError::Parse(format!("{marker:?} is no model-year")))?;
                let before = answered
                    .entry((program.to_string(), year, car.clone()))
                    .or_default();
                if before.contains("") || before.contains(&further) {
                    left_out
                        .answered_before
                        .insert(format!("{list_name} {program} {marker}"));
                    continue;
                }
                before.insert(further.clone());
                // The rest of the library ends with SDD's last model-year.
                if year <= LAST_MODEL_YEAR {
                    years.insert(year);
                }
            }
            for (from, to) in in_a_row(&years) {
                let program = program.to_string();
                checks.push((Car { program, from, to }, check.clone()));
            }
        }
    }
    Ok(checks)
}

/// The years as spans without a gap: a year the table leaves out has no check.
fn in_a_row(years: &BTreeSet<u16>) -> Vec<(u16, u16)> {
    let mut spans: Vec<(u16, u16)> = Vec::new();
    for year in years {
        match spans.last_mut() {
            Some((_, to)) if *to + 1 == *year => *to = *year,
            _ => spans.push((*year, *year)),
        }
    }
    spans
}
