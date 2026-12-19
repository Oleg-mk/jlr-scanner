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
        let document = roxmltree::Document::parse(input)
            .map_err(|error| KnowledgeError::Parse(error.to_string()))?;
        let root = document.root_element();
        if root.tag_name().name() != "vehicle_master" {
            return Err(KnowledgeError::Parse(format!(
                "expected a <vehicle_master> root, found <{}>",
                root.tag_name().name()
            )));
        }
        let mut evidence = BTreeMap::new();
        let mut records = BTreeMap::new();
        for variant in root
            .descendants()
            .filter(|node| node.is_element() && node.tag_name().name() == "variant")
        {
            let child = |name: &str| {
                variant
                    .children()
                    .find(|node| node.is_element() && node.tag_name().name() == name)
            };
            let Some(qualifier) = child("qualifier") else {
                continue;
            };
            let attribute = |name: &str| {
                qualifier
                    .attribute(name)
                    .map(str::trim)
                    .filter(|text| !text.is_empty())
            };
            let (Some(program), Some(marker)) = (attribute("model"), attribute("year")) else {
                continue;
            };
            let mut maps: Vec<(String, String)> = variant
                .children()
                .filter(|node| node.is_element() && node.tag_name().name() == "qualifier_map")
                .filter_map(|map| {
                    let id = map.attribute("id")?.trim();
                    let value = map.attribute("id_value")?.trim();
                    (!id.is_empty() && !value.is_empty())
                        .then(|| (id.to_string(), value.to_string()))
                })
                .collect();
            let said = |kind: &str| {
                qualifier
                    .children()
                    .filter(|node| node.is_element() && node.tag_name().name() == "qual")
                    .find(|qual| {
                        qual.attribute("type")
                            .is_some_and(|written| written.trim().eq_ignore_ascii_case(kind))
                    })
                    .and_then(|qual| qual.attribute("value"))
                    .map(str::trim)
                    .filter(|text| !text.is_empty())
            };
            let engine = said("type");
            let capacity = said("subtype");
            maps.extend(engine.map(|engine| (ENGINE_QUALIFIER.to_string(), engine.to_string())));
            maps.extend(
                capacity
                    .map(|capacity| (ENGINE_SUB_TYPE_QUALIFIER.to_string(), capacity.to_string())),
            );
            maps.sort();
            maps.dedup();
            // A variant that states nothing, its engine neither, says
            // nothing of a car.
            if maps.is_empty() {
                continue;
            }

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

            let name = variant.attribute("id").map(str::trim).unwrap_or_default();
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

/// The separators of this encoding, escaped inside a part.
fn escape(text: &str) -> String {
    text.replace('%', "%25")
        .replace(';', "%3B")
        .replace('&', "%26")
        .replace('=', "%3D")
}
