//! Which of SDD's service procedures are this car's, and what of them is
//! given to be read (`ADR-0051`). Every record here is made up for the test.

use app_contracts::{
    ProcedureAnswer, ProcedureStepKind, ServiceProcedureList, VehicleContextInput,
};
use diagnostic_session::KnowledgeLibrary;
use knowledge::{
    Applicability, ClaimKey, DimensionConstraint, EntityKind, EvidenceClass, EvidenceId,
    EvidenceRecord, IngestionAdapter, IngestionBatch, KnowledgeEntity, KnowledgeRecord,
    KnowledgeValue, RedistributionStatus, SourceId, SourceLocator, SourceRecord, SourceType,
    ValidationState, SERVICE_PROCEDURE_CLAIM,
};
use sdd_ingest::{
    CcfAdapter, ModelYearTimeline, VariantQualifiersAdapter, YEAR_BREAKPOINT_DIMENSION,
};
use std::collections::BTreeMap;

const CCF: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_ccf_data.xml");
const LIST_OF_CARS: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_vehicle_manifest.xml");

fn source(id: &str) -> SourceRecord {
    SourceRecord {
        id: SourceId::new(id).unwrap(),
        title: "Made up".into(),
        source_type: SourceType::Synthetic,
        origin: "diagnostic-session test".into(),
        source_locator: "written for this test".into(),
        content_fingerprint: None,
        acquired_on: None,
        declared_vehicle_programs: vec![],
        provenance: "written for this test".into(),
        redistribution_status: RedistributionStatus::Permitted,
        notes: None,
    }
}

/// A procedure in the library's words: its name, its heading, its conditions
/// and its steps.
fn procedure(name: &str, group: &str, when: &str, steps: &str) -> String {
    let words = |text: &str| format!(r#"{{"eng":"{text}","rus":"{text} (р)","ukr":"{text} (у)"}}"#);
    let when = match when {
        "" => String::new(),
        when => format!(r#""when":"{when}","#),
    };
    format!(
        r#"{{"title":{},"group":{},{when}"why":[],"steps":[{steps}],"fails":[]}}"#,
        words(name),
        words(group)
    )
}

fn procedures(records: &[(&str, String)]) -> IngestionBatch {
    let source = source("made-up-procedures");
    let mut batch = IngestionBatch {
        schema_version: knowledge::KNOWLEDGE_SCHEMA_VERSION,
        source: source.clone(),
        evidence: Vec::new(),
        records: Vec::new(),
    };
    for (index, (marker, value)) in records.iter().enumerate() {
        let id = EvidenceId::new(format!("made-up.ev.{index}")).unwrap();
        batch.evidence.push(EvidenceRecord {
            id: id.clone(),
            source_id: source.id.clone(),
            evidence_class: Some(EvidenceClass::SyntheticTest),
            locator: SourceLocator {
                description: "made up".into(),
                document_page: None,
                document_section: None,
                record_key: None,
                capture_timestamp_us: None,
            },
            excerpt: None,
            notes: None,
        });
        let mut applicability = Applicability {
            vehicle_program: DimensionConstraint::one_of(["SYNTHA".to_string()]).unwrap(),
            ..Applicability::default()
        };
        applicability.other.insert(
            YEAR_BREAKPOINT_DIMENSION.into(),
            DimensionConstraint::one_of([marker.to_string()]).unwrap(),
        );
        batch.records.push(KnowledgeRecord {
            id: format!("made-up.procedure.{index}"),
            entity: KnowledgeEntity {
                kind: EntityKind::VehicleProgram,
                id: "SYNTHA".into(),
            },
            key: ClaimKey::Custom {
                name: SERVICE_PROCEDURE_CLAIM.into(),
            },
            value: KnowledgeValue::Text {
                value: value.clone(),
            },
            applicability,
            evidence_ids: vec![id],
            validation_state: ValidationState::Unverified,
        });
    }
    batch
}

/// The configuration of the made-up car, whose heated seats set a condition.
fn configuration() -> IngestionBatch {
    let mut timeline = ModelYearTimeline::new();
    for marker in ["MY08", "MY10", "MY12"] {
        timeline.observe("SYNTHA", marker).unwrap();
    }
    CcfAdapter::new(source("ccf-test"))
        .unwrap()
        .with_timeline(timeline)
        .parse(CCF)
        .unwrap()
}

fn library(batches: &[IngestionBatch]) -> KnowledgeLibrary {
    let manifests: Vec<(String, String)> = batches
        .iter()
        .enumerate()
        .map(|(at, batch)| (format!("{at}.json"), serde_json::to_string(batch).unwrap()))
        .collect();
    let manifests = manifests.iter();
    let library = KnowledgeLibrary::from_manifests(
        manifests.map(|(name, text)| (name.as_str(), text.as_str())),
    );
    assert_eq!(library.snapshot().failures, []);
    library
}

fn car(engine: Option<&str>) -> VehicleContextInput {
    VehicleContextInput {
        vehicle_program: "SYNTHA".into(),
        model_year: Some(2010),
        year_breakpoint: Some("MY10".into()),
        powertrain: engine.map(str::to_string),
        variant: None,
        market: None,
    }
}

fn names(list: &ServiceProcedureList) -> Vec<&str> {
    let procedures = list.procedures.iter();
    procedures.map(|one| one.title.eng.as_str()).collect()
}

const ON: &str = r#"{"who":"YOU","do":"IGNITION_ON"}"#;
const SEAT: &str = r#"{"who":"YOU","do":"IGNITION_ON"},
    {"who":"YOU","do":"CHOICE","text":[{"eng":"Which seat?","rus":"","ukr":"Яке сидіння?"}],"options":[
      {"label":{"eng":"Left","rus":"","ukr":"Ліве"},"steps":[
        {"who":"BLOCK","do":"ROUTINE","block":"DSM","seconds":40,"protected":true,"routine":"0x0406"},
        {"who":"PROGRAM","do":"CLEAR_CODES","block":"DSM"}]},
      {"answer":"NO","steps":[{"who":"BLOCK","do":"READ","block":"PSM"}]}]}"#;

#[test]
fn a_cars_procedures_are_those_sdds_menu_offers_it_and_each_is_given_whole() {
    let library = library(&[
        configuration(),
        procedures(&[
            ("MY10", procedure("Seat", "Seats", "", SEAT)),
            ("MY10", procedure("Seat", "Body", "", SEAT)),
            ("MY12", procedure("Next year's", "Seats", "", ON)),
            (
                "MY10",
                procedure(
                    "Heater",
                    "Seats",
                    "CM_QUAL_SYNTH_HEATER=VAL_SYNTH_HEATER",
                    ON,
                ),
            ),
            (
                "MY10",
                procedure("Hybrid", "Engine", "CM_ENGINE_TYPE=HYSYNTH", ON),
            ),
            (
                "MY10",
                procedure(
                    "Of a later program",
                    "Seats",
                    "",
                    r#"{"who":"YOU","do":"SOMETHING_NEW"}"#,
                ),
            ),
        ]),
    ]);

    // Nothing is known of the engine or the configuration: the hybrid's waits
    // for the engine, and the heater's is listed with a word on why it may
    // not be the car's.
    let unknown = library.service_procedures(&car(None), None);
    assert_eq!(names(&unknown), ["Seat", "Heater"]);
    assert_eq!(unknown.waiting_for_engine, 1);
    assert!(unknown.by_configuration);

    let read = |option: &str| {
        BTreeMap::from([("PARAM_SYNTH_HEATED_SEATS".to_string(), option.to_string())])
    };
    let hybrid = library.service_procedures(&car(Some("HYSYNTH")), Some(&read("FALSE")));
    assert_eq!(names(&hybrid), ["Seat", "Hybrid"]);
    assert_eq!(hybrid.waiting_for_engine, 0);
    assert!(!hybrid.by_configuration);
    let heated = library.service_procedures(&car(Some("V6SYNTH")), Some(&read("TRUE")));
    assert_eq!(names(&heated), ["Seat", "Heater"]);

    let seat = &unknown.procedures[0];
    assert_eq!(seat.title.ukr, "Seat (у)");
    assert_eq!(seat.group.eng, "Seats");
    assert_eq!(seat.ecu_families, ["DSM", "PSM"]);
    assert_eq!(seat.length, 4);
    let options = &seat.steps[1].options;
    assert_eq!(options[0].label.as_ref().unwrap().ukr, "Ліве");
    assert_eq!(options[1].answer, Some(ProcedureAnswer::No));
    let routine = &options[0].steps[0];
    assert_eq!(routine.kind, ProcedureStepKind::Routine);
    assert_eq!(routine.routine.as_deref(), Some("0x0406"));
    assert_eq!(routine.seconds, Some(40));
    assert!(routine.protected);

    // A car of another programme has none of them.
    let mut other = car(None);
    other.vehicle_program = "SYNTHB".into();
    assert_eq!(library.service_procedures(&other, None).procedures, []);
}

/// SDD's list of cars gives a capacity only where one engine comes in two: a
/// procedure of a capacity is no procedure of an engine that has none there,
/// and does not wait for an engine that has been stated.
#[test]
fn an_engine_sdd_gives_no_capacity_waits_for_none() {
    let list = VariantQualifiersAdapter::new(source("cars-test"))
        .unwrap()
        .parse(LIST_OF_CARS)
        .unwrap();
    let library = library(&[
        list,
        procedures(&[
            (
                "MY10",
                procedure("Of 3 litres", "Engine", "CM_ENGINE_SUB_TYPE=3L", ON),
            ),
            (
                "MY10",
                procedure("Of the others", "Engine", "CM_ENGINE_SUB_TYPE!=3L", ON),
            ),
        ]),
    ]);
    let of = |engine| library.service_procedures(&car(engine), None);
    assert_eq!(of(None).waiting_for_engine, 2);
    let six = of(Some("V6SYNTH"));
    assert_eq!(
        (names(&six), six.waiting_for_engine),
        (vec!["Of the others"], 0)
    );
    let hybrid = of(Some("HYSYNTH"));
    assert_eq!(
        (names(&hybrid), hybrid.waiting_for_engine),
        (vec!["Of 3 litres"], 0)
    );
}
