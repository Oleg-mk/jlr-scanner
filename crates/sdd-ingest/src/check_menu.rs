//! What the checks that SDD's menus start have in common on their way into
//! the library: the items of a menu, the cars of a model-year, and the
//! records, whose values are JSON.

use crate::menu_item::attribute;
use crate::routine_profile::{Above, MenuCondition};
use crate::{
    evidence_class_for, qualified_applicability, slugify, validation_state_for, ModelYearTimeline,
    YEAR_BREAKPOINT_DIMENSION,
};
use knowledge::{
    Applicability, ClaimKey, DimensionConstraint, EntityKind, EvidenceId, EvidenceRecord,
    IngestionBatch, KnowledgeEntity, KnowledgeError, KnowledgeRecord, KnowledgeValue,
    SourceLocator, SourceRecord, YearConstraint, KNOWLEDGE_SCHEMA_VERSION,
};
use roxmltree::{Document, Node};
use std::collections::{BTreeMap, BTreeSet};

/// The jobs of an item that set what its program is to go by.
const SETS: &str = "EVALUATE_EXPRESSION";

/// An item of a menu that starts one of the programs asked for.
pub(crate) struct Started<P = &'static str> {
    /// Which of them it is.
    pub program: P,
    /// What the item hands the program over with.
    pub operation: String,
    /// The ways a car can meet the item in.
    pub ways: Vec<BTreeSet<MenuCondition>>,
    /// What it sets for the program, each of the jobs that do in turn. Two that
    /// set the same differently are for two versions of the module.
    pub settings: Vec<BTreeMap<String, String>>,
}

/// The items of a menu that start these programs, each program by how its
/// name begins. An item no car can meet is on no screen, and is left out.
pub(crate) fn started(
    menu: &str,
    programs: &[&'static str],
) -> Result<Vec<Started>, KnowledgeError> {
    started_by(menu, |job| {
        let starts = attribute(job, "type");
        let mut its = programs.iter().copied();
        its.find(|program| starts.starts_with(program))
    })
}

/// The same by what a job of the item says of itself: `of` gives nothing for
/// one that was not asked for.
pub(crate) fn started_by<P>(
    menu: &str,
    of: impl Fn(Node<'_, '_>) -> Option<P>,
) -> Result<Vec<Started<P>>, KnowledgeError> {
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
    let mut found = Vec::new();
    for item in &items {
        let mut jobs = item
            .descendants()
            .filter(|node| node.has_tag_name("job"))
            .filter_map(|job| Some((job, of(job)?)));
        let Some((job, program)) = jobs.next() else {
            continue;
        };
        let ways = above.ways_of(*item);
        if !ways.is_empty() {
            found.push(Started {
                program,
                operation: attribute(job, "operation_type").into(),
                ways,
                settings: settings_of(*item),
            });
        }
    }
    Ok(found)
}

fn settings_of(item: Node<'_, '_>) -> Vec<BTreeMap<String, String>> {
    let named = |name: &'static str| move |node: &Node<'_, '_>| node.has_tag_name(name);
    let jobs = item.descendants().filter(named("job"));
    let jobs = jobs.filter(|job| attribute(*job, "type") == SETS);
    jobs.map(|job| {
        let its = job.descendants().filter(named("expression"));
        its.map(|one| {
            let [name, value] = ["stored_name", "value"].map(|of| attribute(one, of));
            (name.to_string(), value.to_string())
        })
        .collect::<BTreeMap<_, _>>()
    })
    .filter(|set| !set.is_empty())
    .collect()
}

/// What the records of a check are stated under.
pub(crate) struct Stated {
    pub parts_id: &'static str,
    pub parts_claim: &'static str,
    pub claim: &'static str,
    /// What was read, in a line.
    pub described: String,
}

/// What a check is for the cars of one model-year.
pub(crate) struct OfCars<'a> {
    pub program: &'a str,
    pub marker: &'a str,
    /// Tells apart two of one model-year.
    pub kind: &'a str,
    pub value: KnowledgeValue,
}

/// The parts of a check once for every car, and a record for each model-year
/// that has it.
pub(crate) fn batch_of<'a>(
    source: &SourceRecord,
    timeline: &ModelYearTimeline,
    stated: Stated,
    parts: KnowledgeValue,
    cars: impl Iterator<Item = Result<OfCars<'a>, KnowledgeError>>,
) -> Result<IngestionBatch, KnowledgeError> {
    source.validate()?;
    let named = &source.id.0;
    let evidence_id = EvidenceId::new(format!("{named}.ev.menus"))?;
    let record = |id: String, entity, claim: &str, value, applicability| KnowledgeRecord {
        id: format!("{named}.{id}"),
        entity,
        key: ClaimKey::Custom { name: claim.into() },
        value,
        applicability,
        evidence_ids: vec![evidence_id.clone()],
        validation_state: validation_state_for(source.source_type),
    };
    // Of the kinds a record may be of, those an application already with a
    // tester can read.
    let every_car = KnowledgeEntity {
        kind: EntityKind::DiagnosticCapability,
        id: stated.parts_id.into(),
    };
    let of_every_car = Applicability {
        model_year: YearConstraint::Any,
        ..qualified_applicability()
    };
    let mut records = vec![record(
        "parts".into(),
        every_car,
        stated.parts_claim,
        parts,
        of_every_car,
    )];
    for cars in cars {
        let OfCars {
            program,
            marker,
            kind,
            value,
        } = cars?;
        let place = format!("{program}-{marker}-{kind}");
        let programme = KnowledgeEntity {
            kind: EntityKind::VehicleProgram,
            id: program.into(),
        };
        records.push(record(
            slugify(&place, "the check's car")?,
            programme,
            stated.claim,
            value,
            of_a_model_year(timeline, program, marker)?,
        ));
    }
    Ok(IngestionBatch {
        schema_version: KNOWLEDGE_SCHEMA_VERSION,
        source: source.clone(),
        evidence: vec![EvidenceRecord {
            id: evidence_id,
            source_id: source.id.clone(),
            evidence_class: Some(evidence_class_for(source.source_type)),
            locator: SourceLocator {
                description: stated.described,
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

/// The cars of one model-year of a programme.
fn of_a_model_year(
    timeline: &ModelYearTimeline,
    program: &str,
    marker: &str,
) -> Result<Applicability, KnowledgeError> {
    let mut applicability = qualified_applicability();
    applicability.vehicle_program = DimensionConstraint::one_of([program.to_string()])?;
    applicability.other.insert(
        YEAR_BREAKPOINT_DIMENSION.to_string(),
        DimensionConstraint::one_of([marker.to_string()])?,
    );
    if let Some(range) = timeline.range_for(program, marker)? {
        applicability.model_year = range;
    }
    applicability.validate()?;
    Ok(applicability)
}

pub(crate) fn json(value: &impl serde::Serialize) -> Result<KnowledgeValue, KnowledgeError> {
    serde_json::to_string(value)
        .map(|value| KnowledgeValue::Text { value })
        .map_err(|error| KnowledgeError::Parse(error.to_string()))
}
