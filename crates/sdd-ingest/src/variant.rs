//! What SDD's own list of cars says of each car in it.
//!
//! `VEHICLE_MANIFEST.xml` names every car SDD knows as a variant: its
//! programme and model-year marker, its engine and, where the programme has
//! two of one kind, the engine's capacity. Beside those it states values of
//! qualifiers no configuration file holds — the fuel, whether the engine is
//! supercharged, whether the powertrain is a hybrid's — in the same
//! `qualifier_map` pairs a configuration option carries
//! (`CM_QUAL_POWERTRAIN_SYSTEM = VAL_HYBRID_SYSTEM`).
//!
//! SDD's menus ask for these values (ADR-0036, amendment of 2026-12-19, the
//! second): a reset offered to the hybrid alone is the hybrid's by this
//! list, and no other document says so.
//!
//! One record per variant: its engine and capacity under the names SDD's
//! tables keep them by, then the pairs as SDD states them, under the
//! programme, the marker, the engine and the capacity the variant names.
//! The engine and the capacity are said in the value as well as in what the
//! record applies to, because a description that names no capacity is every
//! variant of its engine, and which capacities those are is then read off
//! the records it may be. Nothing here judges a pair: what it means for a
//! procedure is decided where the car is known.

use crate::platform::slug;
use crate::{
    evidence_class_for, qualified_applicability, validation_state_for, ModelYearTimeline,
    ENGINE_QUALIFIER, ENGINE_SUB_TYPE_QUALIFIER, YEAR_BREAKPOINT_DIMENSION,
};
use knowledge::{
    ClaimKey, DimensionConstraint, EntityKind, EvidenceId, EvidenceRecord, IngestionAdapter,
    IngestionBatch, KnowledgeEntity, KnowledgeError, KnowledgeRecord, KnowledgeValue,
    SourceLocator, SourceRecord, ValidationState,
};
use std::collections::BTreeMap;

pub const VARIANT_QUALIFIERS_PARSER_ID: &str = "sdd-vehicle-manifest";
const PARSER_VERSION: &str = "1.0.0";

/// Claim of the qualifier values SDD's list of cars states for one variant:
/// `ID=VALUE&ID=VALUE`, each part escaped as a menu condition's is.
pub const VARIANT_QUALIFIERS_CLAIM: &str = "sdd_variant_qualifiers";

/// SDD's list of cars, read for the qualifier values it states per variant.
#[derive(Clone, Debug)]
pub struct VariantQualifiersAdapter {
    source: SourceRecord,
    timeline: Option<ModelYearTimeline>,
}

impl VariantQualifiersAdapter {
    pub fn new(source: SourceRecord) -> Result<Self, KnowledgeError> {
        source.validate()?;
        Ok(Self {
            source,
            timeline: None,
        })
    }

    pub fn with_timeline(mut self, timeline: ModelYearTimeline) -> Self {
        self.timeline = Some(timeline);
        self
    }
}

impl IngestionAdapter for VariantQualifiersAdapter {
    fn parser_id(&self) -> &'static str {
        VARIANT_QUALIFIERS_PARSER_ID
    }

    fn parser_version(&self) -> &'static str {
        PARSER_VERSION
    }

    fn parse(&self, input: &str) -> Result<IngestionBatch, KnowledgeError> {
        let document = parsed(input)?;
        let mut evidence = BTreeMap::new();
        let mut records = BTreeMap::new();
        for car in listed_cars(&document) {
            let ListedCar {
                name,
                program,
                marker,
                engine,
                capacity,
                states: maps,
            } = car;
            let mut applicability = qualified_applicability();
            applicability.vehicle_program = DimensionConstraint::one_of([program.to_string()])?;
            applicability.other.insert(
                YEAR_BREAKPOINT_DIMENSION.to_string(),
                DimensionConstraint::one_of([marker.to_string()])?,
            );
            if let Some(timeline) = &self.timeline {
                if let Some(range) = timeline.range_for(program, marker)? {
                    applicability.model_year = range;
                }
            }
            if let Some(engine) = engine {
                applicability.powertrain = DimensionConstraint::one_of([engine.to_string()])?;
            }
            if let Some(capacity) = capacity {
                applicability.variant = DimensionConstraint::one_of([capacity.to_string()])?;
            }
            applicability.validate()?;

            let value = maps
                .iter()
                .map(|(id, value)| format!("{}={}", escape(id), escape(value)))
                .collect::<Vec<_>>()
                .join("&");
            // A name written twice is the same car said twice; the second
            // keeps its place in the list beside the first.
            let mut record_id = format!("{}.variant.{}", self.source.id.0, slug(name));
            while records.contains_key(&record_id) {
                record_id.push_str(".again");
            }
            let entity = KnowledgeEntity {
                kind: EntityKind::VehicleProgram,
                id: program.to_string(),
            };
            entity.validate()?;
            let evidence_id = format!("{}.ev.{record_id}", self.source.id.0);
            evidence.insert(
                evidence_id.clone(),
                EvidenceRecord {
                    id: EvidenceId::new(evidence_id.clone())?,
                    source_id: self.source.id.clone(),
                    evidence_class: None,
                    locator: SourceLocator {
                        description: format!("vehicle_master//variant[@id='{name}']"),
                        document_page: None,
                        document_section: Some("vehicle_manifest".into()),
                        record_key: Some(name.to_string()),
                        capture_timestamp_us: None,
                    },
                    excerpt: Some(
                        format!(
                            "{program} {marker} {} {}: {value}",
                            engine.unwrap_or("-"),
                            capacity.unwrap_or("-")
                        )
                        .chars()
                        .take(500)
                        .collect(),
                    ),
                    notes: None,
                },
            );
            records.insert(
                record_id.clone(),
                KnowledgeRecord {
                    id: record_id,
                    entity,
                    key: ClaimKey::Custom {
                        name: VARIANT_QUALIFIERS_CLAIM.to_string(),
                    },
                    value: KnowledgeValue::Text { value },
                    applicability,
                    evidence_ids: vec![EvidenceId::new(evidence_id)?],
                    validation_state: ValidationState::Unverified,
                },
            );
        }
        let class = evidence_class_for(self.source.source_type);
        let state = validation_state_for(self.source.source_type);
        Ok(IngestionBatch {
            schema_version: knowledge::KNOWLEDGE_SCHEMA_VERSION,
            source: self.source.clone(),
            evidence: evidence
                .into_values()
                .map(|mut record: EvidenceRecord| {
                    record.evidence_class = Some(class);
                    record
                })
                .collect(),
            records: records
                .into_values()
                .map(|mut record: KnowledgeRecord| {
                    record.validation_state = state;
                    record
                })
                .collect(),
        })
    }
}

/// One car of the list, as its document writes it.
struct ListedCar<'a> {
    name: &'a str,
    program: &'a str,
    marker: &'a str,
    engine: Option<&'a str>,
    capacity: Option<&'a str>,
    /// Every value it states, its engine's and the capacity's among them.
    states: Vec<(String, String)>,
}

fn parsed(input: &str) -> Result<roxmltree::Document<'_>, KnowledgeError> {
    let document = roxmltree::Document::parse(input)
        .map_err(|error| KnowledgeError::Parse(error.to_string()))?;
    match document.root_element().tag_name().name() {
        "vehicle_master" => Ok(document),
        other => Err(KnowledgeError::Parse(format!(
            "expected a <vehicle_master> root, found <{other}>"
        ))),
    }
}

/// The cars of the list in its order. One that states nothing, its engine
/// neither, says nothing of a car and is left out.
fn listed_cars<'a>(document: &'a roxmltree::Document<'a>) -> impl Iterator<Item = ListedCar<'a>> {
    let written = |text: Option<&'a str>| text.map(str::trim).filter(|text| !text.is_empty());
    document
        .root_element()
        .descendants()
        .filter(|node| node.has_tag_name("variant"))
        .filter_map(move |variant| {
            let qualifier = variant
                .children()
                .find(|node| node.has_tag_name("qualifier"))?;
            let said = |kind: &str| {
                let of_kind = qualifier.children().find(|node| {
                    node.has_tag_name("qual")
                        && node
                            .attribute("type")
                            .is_some_and(|written| written.trim().eq_ignore_ascii_case(kind))
                })?;
                written(of_kind.attribute("value"))
            };
            let (engine, capacity) = (said("type"), said("subtype"));
            let mut states: Vec<(String, String)> = variant
                .children()
                .filter(|node| node.has_tag_name("qualifier_map"))
                .filter_map(|map| {
                    Some((
                        written(map.attribute("id"))?,
                        written(map.attribute("id_value"))?,
                    ))
                })
                .chain(engine.map(|engine| (ENGINE_QUALIFIER, engine)))
                .chain(capacity.map(|capacity| (ENGINE_SUB_TYPE_QUALIFIER, capacity)))
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect();
            states.sort();
            states.dedup();
            (!states.is_empty()).then_some(ListedCar {
                name: written(variant.attribute("id")).unwrap_or_default(),
                program: written(qualifier.attribute("model"))?,
                marker: written(qualifier.attribute("year"))?,
                engine,
                capacity,
                states,
            })
        })
}

/// SDD's list of cars by model-year: what it states of each car, name to
/// value, the engine and its capacity among it. The names are in capitals and
/// the values as they are written.
#[derive(Clone, Debug, Default)]
pub struct CarList {
    cars: BTreeMap<(String, String), Vec<BTreeMap<String, String>>>,
}

impl CarList {
    pub fn read(input: &str) -> Result<Self, KnowledgeError> {
        let document = parsed(input)?;
        let mut list = Self::default();
        for car in listed_cars(&document) {
            let states = car.states.into_iter();
            list.cars
                .entry(place(car.program, car.marker))
                .or_default()
                .push(
                    states
                        .map(|(name, value)| (name.to_ascii_uppercase(), value))
                        .collect(),
                );
        }
        Ok(list)
    }

    /// The cars of a model-year; none where the list has not got it.
    pub fn of(&self, program: &str, marker: &str) -> &[BTreeMap<String, String>] {
        self.cars
            .get(&place(program, marker))
            .map_or(&[], Vec::as_slice)
    }
}

fn place(program: &str, marker: &str) -> (String, String) {
    (
        program.trim().to_ascii_uppercase(),
        marker.trim().to_ascii_uppercase(),
    )
}

/// The separators of this encoding, escaped inside a part.
fn escape(text: &str) -> String {
    text.replace('%', "%25")
        .replace(';', "%3B")
        .replace('&', "%26")
        .replace('=', "%3D")
}
