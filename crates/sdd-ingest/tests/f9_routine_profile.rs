//! F9 golden tests for how SDD runs a module's routines (`ADR-0036`,
//! amendment of 2026-12-19): the run profile of a programme-year, joined to
//! the engines its configuration menu offers each procedure on.

use knowledge::{
    sha256_bytes, ClaimKey, ContentFingerprint, DimensionConstraint, IngestionAdapter,
    KnowledgeStore, KnowledgeValue, RedistributionStatus, SourceId, SourceRecord, SourceType,
};
use sdd_ingest::{Engines, ProcedureOffers, RoutineProfileAdapter, ROUTINE_RUN_NAMESPACE};
use std::collections::BTreeSet;

const PROFILE: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_routine_profile.xml");
const MENU: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_routine_menu.xml");

fn source() -> SourceRecord {
    SourceRecord {
        id: SourceId::new("f9-runs").unwrap(),
        title: "F9 run profile fixture".into(),
        source_type: SourceType::Synthetic,
        origin: "F9 golden test".into(),
        source_locator: "fixtures/knowledge/synthetic".into(),
        content_fingerprint: Some(
            ContentFingerprint::sha256(sha256_bytes(PROFILE.as_bytes())).unwrap(),
        ),
        acquired_on: None,
        declared_vehicle_programs: vec![],
        provenance: "Synthetic fixture reproducing the SDD element shape only".into(),
        redistribution_status: RedistributionStatus::Permitted,
        notes: None,
    }
}

fn engines(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| name.to_string()).collect()
}

fn store(adapter: RoutineProfileAdapter) -> KnowledgeStore {
    let mut store = KnowledgeStore::new();
    store.ingest(&adapter, PROFILE).unwrap();
    store
}

fn read() -> KnowledgeStore {
    store(
        RoutineProfileAdapter::new(source(), "SYNTHA", "MY10")
            .unwrap()
            .with_offers(ProcedureOffers::read(MENU).unwrap()),
    )
}

fn encoding(store: &KnowledgeStore, id: &str) -> String {
    match &store.get_record(id).expect("record").value {
        KnowledgeValue::IdentifierDefinition { encoding, .. } => {
            encoding.clone().expect("an encoding")
        }
        other => panic!("expected an identifier definition, found {other:?}"),
    }
}

#[test]
fn a_procedure_says_its_session_its_time_its_bytes_and_whether_its_results_are_asked_for() {
    let store = read();
    let record = store
        .get_record("f9-runs.run.synthmod.0406.synthmod_0406")
        .expect("the reset");
    assert_eq!(
        record.key,
        ClaimKey::IdentifierDefinition {
            namespace: ROUTINE_RUN_NAMESPACE.into(),
        }
    );
    assert_eq!(record.entity.id, "ROUTINE-0x0406");
    assert_eq!(
        record.applicability.ecu_family,
        DimensionConstraint::one_of(["SYNTHMOD".to_string()]).unwrap()
    );
    assert_eq!(
        record.applicability.vehicle_program,
        DimensionConstraint::one_of(["SYNTHA".to_string()]).unwrap()
    );
    // No results asked for, so nothing is said of how they are judged; and
    // the menu does not offer it, so nothing says it does.
    assert_eq!(
        encoding(&store, "f9-runs.run.synthmod.0406.synthmod_0406"),
        "procedure=SYNTHMOD_0406;access=open;session=03;time_ms=1000;start=00"
    );
}

#[test]
fn a_name_written_twice_is_the_first_of_the_two() {
    assert_eq!(
        encoding(&read(), "f9-runs.run.synthmod.0202.synthmod_0202"),
        "procedure=SYNTHMOD_0202;access=open;session=03;time_ms=2500;results=yes;stop=yes;answer=completion;offered=yes"
    );
}

#[test]
fn the_default_session_two_bytes_and_the_judged_half_byte_are_kept() {
    assert_eq!(
        encoding(&read(), "f9-runs.run.synthmod.0410.synthmod_0410_d"),
        "procedure=SYNTHMOD_0410_D;access=open;session=01;time_ms=5000;start=0B01;results=yes;answer=state;offered=yes"
    );
}

/// The level and the bytes of a procedure behind a module's security stay in
/// SDD's document: this product does not open a module's security.
#[test]
fn a_procedure_behind_security_is_recorded_as_that_and_no_more() {
    let store = read();
    let encoding = encoding(&store, "f9-runs.run.synthmod.0420.synthmod_0420");
    assert_eq!(
        encoding,
        "procedure=SYNTHMOD_0420;access=protected;offered=yes"
    );
}

#[test]
fn a_session_left_alone_and_a_computed_value_are_said_as_such() {
    // `SYNTHMOD_SYSTEM_A` is the same module the rest of the library names.
    assert_eq!(
        encoding(&read(), "f9-runs.run.synthmod.0430.synthmod_0430"),
        "procedure=SYNTHMOD_0430;access=open;time_ms=5000;start=stored;results=yes;answer=any;offered=yes"
    );
}

#[test]
fn the_pattern_the_other_entries_are_written_from_is_no_module() {
    let batch = RoutineProfileAdapter::new(source(), "SYNTHA", "MY10")
        .unwrap()
        .parse(PROFILE)
        .unwrap();
    let ids: Vec<&str> = batch
        .records
        .iter()
        .map(|record| record.id.as_str())
        .collect();
    assert_eq!(
        ids,
        vec![
            "f9-runs.run.synthmod.0202.synthmod_0202",
            "f9-runs.run.synthmod.0406.synthmod_0406",
            "f9-runs.run.synthmod.0410.synthmod_0410_d",
            "f9-runs.run.synthmod.0420.synthmod_0420",
            "f9-runs.run.synthmod.0430.synthmod_0430",
        ]
    );
}

#[test]
fn the_engine_is_the_items_or_the_headings_above_it() {
    let offers = ProcedureOffers::read(MENU).unwrap();
    assert_eq!(
        offers.engines("SYNTHMOD_0410_D"),
        Some(&Engines::Of(engines(&["V6SYNTH"])))
    );
    assert_eq!(
        offers.engines("SYNTHMOD_0420"),
        Some(&Engines::Of(engines(&["V8SYNTH"])))
    );
    // Offered on one engine and offered on every car: every car.
    assert_eq!(offers.engines("SYNTHMOD_0202"), Some(&Engines::Every));
    // Two items that name each other as parent end the walk.
    assert_eq!(offers.engines("SYNTHMOD_0430"), Some(&Engines::Every));
    assert_eq!(offers.engines("SYNTHMOD_0406"), None);

    let powertrain = |id: &str| {
        read()
            .get_record(id)
            .expect("record")
            .applicability
            .powertrain
            .clone()
    };
    assert_eq!(
        powertrain("f9-runs.run.synthmod.0410.synthmod_0410_d"),
        DimensionConstraint::one_of(["V6SYNTH".to_string()]).unwrap()
    );
}

#[test]
fn a_procedure_under_no_engine_is_its_documents_engines() {
    let by_document = |offers: ProcedureOffers| {
        let store = store(
            RoutineProfileAdapter::new(source(), "SYNTHA", "MY10")
                .unwrap()
                .with_offers(offers)
                .with_definition_engines([
                    ("MDX_SYNTHMOD_D".to_string(), engines(&["I4SYNTH"])),
                    ("MDX_SYNTHMOD".to_string(), BTreeSet::new()),
                ]),
        );
        let powertrain = |id: &str| {
            store
                .get_record(id)
                .expect("record")
                .applicability
                .powertrain
                .clone()
        };
        (
            powertrain("f9-runs.run.synthmod.0410.synthmod_0410_d"),
            powertrain("f9-runs.run.synthmod.0406.synthmod_0406"),
        )
    };
    let (diesel, every) = by_document(ProcedureOffers::default());
    assert_eq!(
        diesel,
        DimensionConstraint::one_of(["I4SYNTH".to_string()]).unwrap()
    );
    assert!(
        !matches!(every, DimensionConstraint::OneOf { .. }),
        "a document of no engine narrows nothing: {every:?}"
    );
    // The menu's own word comes before the document's.
    let (menu, _) = by_document(ProcedureOffers::read(MENU).unwrap());
    assert_eq!(
        menu,
        DimensionConstraint::one_of(["V6SYNTH".to_string()]).unwrap()
    );
}
