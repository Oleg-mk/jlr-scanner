//! SDD's check of what an automatic gearbox has learned, into the library's
//! own form (`ADR-0057`).
//!
//! What the check asks for and the limits it holds the answers against stand
//! in a program of SDD's and in no table: the kinds of gearbox are handed in
//! as the library is to keep them. Which cars have the check, of which kind
//! and under what conditions, SDD's menus say.

use crate::menu_item::attribute;
use crate::routine_profile::{widest, written, Above, MenuCondition};
use crate::{
    evidence_class_for, qualified_applicability, slugify, validation_state_for, ModelYearTimeline,
    YEAR_BREAKPOINT_DIMENSION,
};
use knowledge::{
    Applicability, ClaimKey, DimensionConstraint, EntityKind, EvidenceId, EvidenceRecord,
    GearboxCheck, GearboxKind, GearboxMeasure, GearboxParts, GearboxRange, GearboxRole,
    IngestionBatch, KnowledgeEntity, KnowledgeError, KnowledgeRecord, KnowledgeValue,
    SourceLocator, SourceRecord, YearConstraint, GEARBOX_CLAIM, GEARBOX_PARTS_CLAIM,
    GEARBOX_PARTS_ID, KNOWLEDGE_SCHEMA_VERSION,
};
use roxmltree::{Document, Node};
use std::collections::{BTreeMap, BTreeSet};

pub const GEARBOX_PARSER_ID: &str = "sdd-gearbox";
pub const GEARBOX_PARSER_VERSION: &str = "1";

/// The program a menu's item starts, and what of that job says which kind of
/// gearbox it is for.
const PROGRAM: &str = "SA_TcmAdaptDispScr";
const KIND: &str = "operation_type";

/// A gear higher than this no gearbox of SDD's cars has.
const HIGHEST_GEAR: u8 = 9;

/// The model-years whose menus have the check.
pub struct GearboxShelf {
    parts: GearboxParts,
    timeline: ModelYearTimeline,
    /// Programme, marker and kind -> the ways the check is offered.
    cars: BTreeMap<(String, String, String), Vec<BTreeSet<MenuCondition>>>,
}

impl GearboxShelf {
    pub fn new(parts: GearboxParts, timeline: ModelYearTimeline) -> Result<Self, KnowledgeError> {
        parts.kinds.iter().try_for_each(makes_sense)?;
        Ok(Self {
            parts,
            timeline,
            cars: BTreeMap::new(),
        })
    }

    /// The menu of one model-year of a programme.
    pub fn insert(
        &mut self,
        menu: &str,
        program: &str,
        marker: &str,
    ) -> Result<(), KnowledgeError> {
        let document = Document::parse(menu.trim_start_matches('\u{feff}'))
            .map_err(|error| KnowledgeError::Parse(error.to_string()))?;
        let items: Vec<Node<'_, '_>> = document
            .descendants()
            .filter(|node| node.has_tag_name("menuitem"))
            .collect();
        let mut by_id: BTreeMap<&str, Vec<Node<'_, '_>>> = BTreeMap::new();
        for item in &items {
            by_id.entry(attribute(*item, "id")).or_default().push(*item);
        }
        let mut above = Above::new(&by_id);
        for item in &items {
            let started = item
                .descendants()
                .filter(|node| node.has_tag_name("job"))
                .find(|job| attribute(*job, "type").starts_with(PROGRAM));
            let Some(kind) = started.map(|job| attribute(job, KIND)) else {
                continue;
            };
            let ways = above.ways_of(*item);
            // An item no car can meet is on no screen.
            if ways.is_empty() {
                continue;
            }
            if !self.parts.kinds.iter().any(|one| one.id == kind) {
                return Err(KnowledgeError::Parse(format!(
                    "the menu of {program} {marker} checks a gearbox of the kind {kind:?}, \
                     which is not described"
                )));
            }
            self.cars
                .entry((program.into(), marker.into(), kind.into()))
                .or_default()
                .extend(ways);
        }
        Ok(())
    }

    /// The kinds once, and a record for every model-year that has the check.
    pub fn batch(&self, source: &SourceRecord) -> Result<IngestionBatch, KnowledgeError> {
        source.validate()?;
        let named = &source.id.0;
        let evidence_id = EvidenceId::new(format!("{named}.ev.menus"))?;
        let state = validation_state_for(source.source_type);
        let mut records = vec![KnowledgeRecord {
            id: format!("{named}.parts"),
            entity: KnowledgeEntity {
                // Of the kinds a record may be of, those an application
                // already with a tester can read.
                kind: EntityKind::DiagnosticCapability,
                id: GEARBOX_PARTS_ID.into(),
            },
            key: ClaimKey::Custom {
                name: GEARBOX_PARTS_CLAIM.into(),
            },
            value: json(&self.parts)?,
            applicability: Applicability {
                model_year: YearConstraint::Any,
                ..qualified_applicability()
            },
            evidence_ids: vec![evidence_id.clone()],
            validation_state: state,
        }];
        for ((program, marker, kind), ways) in &self.cars {
            let place = format!("{program}-{marker}-{kind}");
            records.push(KnowledgeRecord {
                id: format!("{named}.{}", slugify(&place, "the check's car")?),
                entity: KnowledgeEntity {
                    kind: EntityKind::VehicleProgram,
                    id: program.clone(),
                },
                key: ClaimKey::Custom {
                    name: GEARBOX_CLAIM.into(),
                },
                value: json(&GearboxCheck {
                    kind: kind.clone(),
                    when: written(&widest(ways.clone())),
                })?,
                applicability: self.of_a_car(program, marker)?,
                evidence_ids: vec![evidence_id.clone()],
                validation_state: state,
            });
        }
        Ok(IngestionBatch {
            schema_version: KNOWLEDGE_SCHEMA_VERSION,
            source: source.clone(),
            evidence: vec![EvidenceRecord {
                id: evidence_id,
                source_id: source.id.clone(),
                evidence_class: Some(evidence_class_for(source.source_type)),
                locator: SourceLocator {
                    description: format!(
                        "check of what the gearbox has learned: {} kinds, {} model-years",
                        self.parts.kinds.len(),
                        self.cars.len()
                    ),
                    document_page: None,
                    document_section: Some("configmenu".into()),
                    record_key: None,
                    capture_timestamp_us: None,
                },
                excerpt: None,
                notes: None,
            }],
            records,
        })
    }

    fn of_a_car(&self, program: &str, marker: &str) -> Result<Applicability, KnowledgeError> {
        let mut applicability = qualified_applicability();
        applicability.vehicle_program = DimensionConstraint::one_of([program.to_string()])?;
        applicability.other.insert(
            YEAR_BREAKPOINT_DIMENSION.to_string(),
            DimensionConstraint::one_of([marker.to_string()])?,
        );
        if let Some(range) = self.timeline.range_for(program, marker)? {
            applicability.model_year = range;
        }
        applicability.validate()?;
        Ok(applicability)
    }
}

fn json(value: &impl serde::Serialize) -> Result<KnowledgeValue, KnowledgeError> {
    serde_json::to_string(value)
        .map(|value| KnowledgeValue::Text { value })
        .map_err(|error| KnowledgeError::Parse(error.to_string()))
}

/// Written down by hand, so held against itself before it is kept.
fn makes_sense(kind: &GearboxKind) -> Result<(), KnowledgeError> {
    let wrong = |what: String| {
        Err(KnowledgeError::Parse(format!(
            "the gearbox of the kind {:?}: {what}",
            kind.id
        )))
    };
    let is_range = |range: &GearboxRange| range.min < range.max;
    if kind.clutches.is_empty() || kind.module.is_empty() || kind.learned_from == 0 {
        return wrong("no clutch, no module or no count to go by".into());
    }
    for measure in [&kind.time, &kind.pressure] {
        let GearboxMeasure { limits, scale, .. } = measure;
        let is_on_the_scale = limits.as_ref().map_or(true, |limits| {
            is_range(limits) && scale.min <= limits.min && limits.max <= scale.max
        });
        if !is_range(scale) || !is_on_the_scale {
            return wrong(format!("limits off the scale in {}", measure.unit));
        }
    }
    for role in [
        GearboxRole::Gear,
        GearboxRole::EngineSpeed,
        GearboxRole::Torque,
        GearboxRole::Oil,
    ] {
        let its = kind.readings.iter().filter(|one| one.role == role);
        if its.filter(|one| (1..=4).contains(&one.length)).count() != 1 {
            return wrong(format!("not one reading of {role:?}"));
        }
    }
    for lesson in &kind.lessons {
        let ranges = [
            Some(&lesson.revs),
            lesson.torque.as_ref(),
            lesson.speed.as_ref(),
        ];
        if !kind.clutches.iter().any(|one| one.name == lesson.clutch)
            || !(1..=HIGHEST_GEAR).contains(&lesson.gear)
            || !ranges.into_iter().flatten().all(is_range)
        {
            return wrong(format!("a lesson of {:?} cannot be", lesson.clutch));
        }
    }
    match is_range(&kind.oil) {
        true => Ok(()),
        false => wrong("the oil's temperature is no range".into()),
    }
}
