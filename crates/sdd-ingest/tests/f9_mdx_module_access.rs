//! F9 golden tests for what a module declares it will accept (`ADR-0035`).
//!
//! The per-module index names three accesses beside an identifier. This
//! adapter takes two of them — writeable and controllable — and the
//! routines, and leaves the readable half to the catalogues that already
//! hold it. Nothing here sends anything: the records are knowledge, and the
//! service, the session and the security level are recorded as SDD writes
//! them so that a reader can see what an operation would cost before any
//! decision is taken to allow one.

use knowledge::{
    sha256_bytes, ClaimKey, ContentFingerprint, DimensionConstraint, KnowledgeStore,
    KnowledgeValue, RedistributionStatus, SourceId, SourceRecord, SourceType,
};
use sdd_ingest::{
    ModuleAccessAdapter, MODULE_CONTROL_NAMESPACE, MODULE_ROUTINE_NAMESPACE, MODULE_WRITE_NAMESPACE,
};

const MODULE: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_mdx_module.xml");
const CLUSTER: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_mdx_cluster.xml");

fn source(id: &str) -> SourceRecord {
    SourceRecord {
        id: SourceId::new(id).unwrap(),
        title: "F9 module index fixture".into(),
        source_type: SourceType::Documented,
        origin: "F9 golden test".into(),
        source_locator: "fixtures/knowledge/synthetic".into(),
        content_fingerprint: Some(
            ContentFingerprint::sha256(sha256_bytes(MODULE.as_bytes())).unwrap(),
        ),
        acquired_on: None,
        declared_vehicle_programs: vec![],
        provenance: "Synthetic fixture reproducing the SDD element shape only".into(),
        redistribution_status: RedistributionStatus::Permitted,
        notes: None,
    }
}

fn adapter(id: &str) -> ModuleAccessAdapter {
    ModuleAccessAdapter::new(source(id), "SYNTHA", "MY10").unwrap()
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
fn a_writeable_identifier_carries_its_service_and_session_and_nothing_sends_it() {
    let mut store = KnowledgeStore::new();
    store.ingest(&adapter("f9-mdx"), MODULE).unwrap();

    let record = store.get_record("f9-mdx.synthmod.wr.0200").unwrap();
    assert_eq!(
        record.key,
        ClaimKey::IdentifierDefinition {
            namespace: MODULE_WRITE_NAMESPACE.into(),
        }
    );
    let encoding = encoding(&store, "f9-mdx.synthmod.wr.0200");
    assert!(
        encoding.contains("name=Synthetic written value"),
        "{encoding}"
    );
    assert!(encoding.contains("service=0x2E"), "{encoding}");
    assert!(encoding.contains("session=03"), "{encoding}");
    assert!(!encoding.contains("security="), "{encoding}");

    // The module and the programme-year it was read for travel with it.
    assert_eq!(
        record.applicability.ecu_family,
        DimensionConstraint::one_of(["SYNTHMOD".to_string()]).unwrap()
    );
    assert_eq!(
        record.applicability.vehicle_program,
        DimensionConstraint::one_of(["SYNTHA".to_string()]).unwrap()
    );
}

#[test]
fn a_controllable_identifier_keeps_the_security_level_standing_in_front_of_it() {
    let mut store = KnowledgeStore::new();
    store.ingest(&adapter("f9-mdx"), MODULE).unwrap();

    let record = store.get_record("f9-mdx.synthmod.ct.0300").unwrap();
    assert_eq!(
        record.key,
        ClaimKey::IdentifierDefinition {
            namespace: MODULE_CONTROL_NAMESPACE.into(),
        }
    );
    let encoding = encoding(&store, "f9-mdx.synthmod.ct.0300");
    assert!(encoding.contains("service=0x2F"), "{encoding}");
    assert!(encoding.contains("security=level_1"), "{encoding}");
    assert!(encoding.contains("iocp=iocp_00 iocp_03"), "{encoding}");
}

#[test]
fn the_routines_a_module_declares_are_listed_with_sdds_own_words() {
    let mut store = KnowledgeStore::new();
    store.ingest(&adapter("f9-mdx"), MODULE).unwrap();

    let record = store.get_record("f9-mdx.synthmod.ro.0400").unwrap();
    assert_eq!(
        record.key,
        ClaimKey::IdentifierDefinition {
            namespace: MODULE_ROUTINE_NAMESPACE.into(),
        }
    );
    let encoding = encoding(&store, "f9-mdx.synthmod.ro.0400");
    assert!(
        encoding.contains("name=Synthetic clear adaptions"),
        "{encoding}"
    );
    assert!(encoding.contains("service=0x31"), "{encoding}");
    assert!(encoding.contains("max_run_time=30"), "{encoding}");
    assert!(encoding.contains("restart_while_running=no"), "{encoding}");

    // The self-test routine is one of these too, and it is recorded like any
    // other: listing it is what ADR-0032 already does, and running it is
    // still stage 2.
    assert!(store.get_record("f9-mdx.synthmod.ro.0202").is_some());
}

#[test]
fn the_readable_half_is_left_to_the_catalogues_that_already_hold_it() {
    let mut store = KnowledgeStore::new();
    store.ingest(&adapter("f9-mdx"), MODULE).unwrap();

    // 0x0100 is readable and nothing else: this adapter writes no record for
    // it, and none of the three namespaces claims a readable access.
    assert!(store.get_record("f9-mdx.synthmod.wr.0100").is_none());
    assert!(store.get_record("f9-mdx.synthmod.ct.0100").is_none());
    // An entry with no number cannot be addressed, so it is passed over
    // rather than recorded with a hole in it. Seven records: the write, the
    // control, four routines (0x0400, 0x0202, 0x0406 - the reset of the
    // reviewed table, ADR-0036 of 2026-11-28 - and 0x0500 of the second
    // section) and the second section's write.
    assert_eq!(store.record_count(), 7);
}

/// The one exception (ADR-0024, amended 2026-12-19): the odometer an
/// instrument cluster keeps, which the catalogue names on half of the cars
/// whose clusters declare it.
#[test]
fn the_clusters_own_odometer_is_taken_where_the_catalogue_does_not_name_it() {
    let mut store = KnowledgeStore::new();
    store.ingest(&adapter("f9-mdx"), CLUSTER).unwrap();

    let record = store.get_record("f9-mdx.ipc.rd.61bb").unwrap();
    // In the catalogue's form, so that it is read as the catalogue's are.
    assert_eq!(
        record.key,
        ClaimKey::ParameterDefinition {
            parameter: "Odometer store".into(),
        }
    );
    assert_eq!(
        record.value,
        KnowledgeValue::IdentifierDefinition {
            identifier: "0x61BB".into(),
            encoding: Some("size=3;mask=0xffffff;scale=1;offset=0;offset_first=false".into()),
            unit: Some("km".into()),
        }
    );
    // Nothing else of the readable half comes with it.
    assert_eq!(store.record_count(), 1);

    // Where the catalogue names it, its record stands alone.
    let mut store = KnowledgeStore::new();
    store
        .ingest(&adapter("f9-mdx").with_catalogued_odometer(), CLUSTER)
        .unwrap();
    assert_eq!(store.record_count(), 0);

    // And it is the cluster's: another module's is not the car's odometer.
    let mut store = KnowledgeStore::new();
    store
        .ingest(
            &adapter("f9-mdx").with_file_module("SYNTHPCM", true),
            CLUSTER,
        )
        .unwrap();
    assert_eq!(store.record_count(), 0);
}

/// Seven documents in SDD 169 carry a second `<DATA_IDENTIFIERS>` or a
/// second `<ROUTINE_IDENTIFIERS>`. Reading only the first of each dropped
/// what stood in the others and said nothing about it.
#[test]
fn a_second_section_of_either_kind_is_read_as_well_as_the_first() {
    let mut store = KnowledgeStore::new();
    store.ingest(&adapter("f9-mdx"), MODULE).unwrap();

    let write = encoding(&store, "f9-mdx.synthmod.wr.0500");
    assert!(
        write.contains("name=Synthetic value in a second section"),
        "{write}"
    );
    let routine = encoding(&store, "f9-mdx.synthmod.ro.0500");
    assert!(
        routine.contains("name=Synthetic routine in a second section"),
        "{routine}"
    );
}

#[test]
fn a_document_that_is_not_a_module_index_is_refused() {
    let mut store = KnowledgeStore::new();
    let error = store
        .ingest(&adapter("f9-mdx"), "<configuration_data/>")
        .expect_err("only an <MDX> document is a module index");
    assert!(error.to_string().contains("MDX"), "{error}");
    assert_eq!(store.sources().iter().count(), 0, "no partial write");
}

#[test]
fn the_programme_and_the_marker_are_required_because_the_document_names_neither() {
    assert!(ModuleAccessAdapter::new(source("f9-mdx"), "", "MY10").is_err());
    assert!(ModuleAccessAdapter::new(source("f9-mdx"), "SYNTHA", "  ").is_err());
}

#[test]
fn a_document_whose_header_names_another_module_is_filed_under_its_file_where_sdd_lists_that_module(
) {
    // SDD's petrol engine documents are headed PDM in 22 programme-years;
    // the file and the programme-year's module list say PCM.
    let mut store = KnowledgeStore::new();
    store
        .ingest(
            &adapter("f9-mdx").with_file_module("SYNTHPCM", true),
            MODULE,
        )
        .unwrap();
    assert!(store.get_record("f9-mdx.synthpcm.ro.0400").is_some());
    assert!(store.get_record("f9-mdx.synthmod.ro.0400").is_none());
    assert_eq!(
        store
            .get_record("f9-mdx.synthpcm.ro.0400")
            .unwrap()
            .applicability
            .ecu_family,
        DimensionConstraint::one_of(["SYNTHPCM".to_string()]).unwrap()
    );

    // Where the list does not name the file's module (SDD's MDX_SCR: no
    // SCR module exists), the header stands.
    let mut store = KnowledgeStore::new();
    store
        .ingest(
            &adapter("f9-mdx").with_file_module("SYNTHSCR", false),
            MODULE,
        )
        .unwrap();
    assert!(store.get_record("f9-mdx.synthmod.ro.0400").is_some());
    assert!(store.get_record("f9-mdx.synthscr.ro.0400").is_none());

    // And where they agree nothing moves.
    let mut store = KnowledgeStore::new();
    store
        .ingest(
            &adapter("f9-mdx").with_file_module("SYNTHMOD", true),
            MODULE,
        )
        .unwrap();
    assert!(store.get_record("f9-mdx.synthmod.ro.0400").is_some());
}

#[test]
fn one_engines_document_applies_to_the_engines_it_serves_and_no_other() {
    let mut store = KnowledgeStore::new();
    store
        .ingest(
            &adapter("f9-mdx").with_powertrains(["V6DIESEL".to_string(), " V8DIESEL".to_string()]),
            MODULE,
        )
        .unwrap();
    for id in ["f9-mdx.synthmod.ro.0400", "f9-mdx.synthmod.wr.0200"] {
        assert_eq!(
            store.get_record(id).unwrap().applicability.powertrain,
            DimensionConstraint::one_of(["V6DIESEL".to_string(), "V8DIESEL".to_string()]).unwrap(),
            "{id}"
        );
    }
    // Without engines the document serves every engine, as before.
    let mut store = KnowledgeStore::new();
    store.ingest(&adapter("f9-mdx"), MODULE).unwrap();
    assert_eq!(
        store
            .get_record("f9-mdx.synthmod.ro.0400")
            .unwrap()
            .applicability
            .powertrain,
        DimensionConstraint::Any
    );
}
