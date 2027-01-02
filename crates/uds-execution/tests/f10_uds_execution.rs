//! F10 golden tests: from SDD-shaped knowledge to an offline UDS read.
//!
//! The store is built the way the product builds it — the platform and DID
//! fixtures through the F9 adapters, the adapter route bindings through the
//! documented manifest — and then resolved, prepared and executed offline.
//! Fixtures are synthetic and prove behaviour only.

use diagnostic_environment::{
    DiagnosticEnvironmentResolution, DiagnosticEnvironmentResolver, EnvironmentField, PlanField,
};
use diagnostic_simulator::{PayloadSimulatorBehavior, PayloadSimulatorScenario, SimulatorSource};
use knowledge::{
    sha256_bytes, ContentFingerprint, JsonManifestAdapter, KnowledgeStore, RedistributionStatus,
    SourceId, SourceRecord, SourceType, ValidationState, VehicleContext,
};
use sdd_ingest::{
    ConverterCatalogue, DidFormattingAdapter, ModelYearTimeline, PlatformAdapter,
    YEAR_BREAKPOINT_DIMENSION,
};
use std::collections::{BTreeMap, BTreeSet};
use transport_api::CanId;
use transport_replay::{PlaybackMode, ReplaySource};
use uds::NegativeResponseCode;
use uds_execution::{
    decode_memory_answer, decode_response, decode_service_response, decode_sub_network_answer,
    execute_replay, execute_simulator, prepare_memory_read, prepare_read_only_transaction,
    prepare_service_transaction, prepare_sub_network_read, reviewed_routine,
    DiagnosticTargetIdentity, DtcStatusMask, KeptOfDtc, MemoryAnswer, MemoryPlace, MemoryReadStep,
    OfflineExecutionSource, PreparationError, ProvenanceField, ReadOnlyUdsIntent, RoutineKind,
    RoutineRun, RoutineSession, RoutineStep, ServiceUdsIntent, SessionUse, StageTwoRoutine,
    SubNetworkAnswer, SubNetworkNode, SubNetworkStep, TransactionSafetyClass, UdsReadOutcome,
    UdsServiceOutcome, ALL_DTC_GROUPS, CLEAR_DIAGNOSTIC_INFORMATION_CAPABILITY,
    DTC_CLEAR_OPERATION, GATEWAY_MODE_CAPABILITY, GATEWAY_OPENED_BY_ROUTINE,
    READ_DATA_BY_IDENTIFIER_CAPABILITY, READ_DTC_INFORMATION_CAPABILITY, READ_MEMORY_CAPABILITY,
    STAGE_2_ROUTINES, SUB_NETWORK_READ_OPERATION,
};

const PLATFORM: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_platform.xml");
const DIDS: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_did_formatting.xml");
const CONVERTER: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_converter.xml");
const CONVERTER_KM: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_converter_km.xml");
const BINDINGS: &str =
    include_str!("../../../fixtures/knowledge/documented/mongoose_jlr_route_bindings.json");
const REPLAY: &str =
    include_str!("../../../fixtures/synthetic/f10_uds_did_multiframe_after_pending.json");

fn synthetic_source(id: &str, locator: &str, text: &str) -> SourceRecord {
    SourceRecord {
        id: SourceId::new(id).unwrap(),
        title: format!("F10 synthetic fixture {id}"),
        source_type: SourceType::Synthetic,
        origin: "F10 golden test".into(),
        source_locator: locator.into(),
        content_fingerprint: Some(
            ContentFingerprint::sha256(sha256_bytes(text.as_bytes())).unwrap(),
        ),
        acquired_on: None,
        declared_vehicle_programs: vec![],
        provenance: "Synthetic fixture reproducing the SDD element shape only".into(),
        redistribution_status: RedistributionStatus::Permitted,
        notes: None,
    }
}

fn timeline() -> ModelYearTimeline {
    let mut timeline = ModelYearTimeline::new();
    for marker in ["MY08", "MY10", "MY12"] {
        timeline.observe("SYNTHA", marker).unwrap();
    }
    timeline
}

fn store(with_bindings: bool) -> KnowledgeStore {
    let platform = PlatformAdapter::new(synthetic_source(
        "f10-plat",
        "fixtures/knowledge/synthetic/f9_platform.xml",
        PLATFORM,
    ))
    .unwrap()
    .with_timeline(timeline());
    let mut converters = ConverterCatalogue::new();
    converters.insert_from_xml(CONVERTER).unwrap();
    converters.insert_from_xml(CONVERTER_KM).unwrap();
    let dids = DidFormattingAdapter::new(
        synthetic_source(
            "f10-did",
            "fixtures/knowledge/synthetic/f9_did_formatting.xml",
            DIDS,
        ),
        converters,
    )
    .unwrap()
    .with_timeline(timeline());

    let mut store = KnowledgeStore::new();
    store.ingest(&platform, PLATFORM).unwrap();
    store.ingest(&dids, DIDS).unwrap();
    if with_bindings {
        store.ingest(&JsonManifestAdapter, BINDINGS).unwrap();
    }
    store
}

/// What a decoded vehicle would state for the fixture programme: the
/// programme, the year, the engine and SDD's own breakpoint marker.
fn context() -> VehicleContext {
    let mut other = BTreeMap::new();
    other.insert(YEAR_BREAKPOINT_DIMENSION.to_string(), "MY10".to_string());
    VehicleContext {
        vehicle_program: Some("SYNTHA".into()),
        model_year: Some(2010),
        powertrain: Some("SYNTHENGINE".into()),
        other,
        ..VehicleContext::default()
    }
}

fn resolved(capability: &str) -> DiagnosticEnvironmentResolution {
    DiagnosticEnvironmentResolver::resolve_ecu_family(
        &store(true),
        &context(),
        "SYNTHMOD",
        capability,
    )
    .unwrap()
}

fn unresolved_fields(resolution: &DiagnosticEnvironmentResolution) -> Vec<EnvironmentField> {
    let DiagnosticEnvironmentResolution::Indeterminate {
        unresolved_facts, ..
    } = resolution
    else {
        panic!("expected INDETERMINATE, got {resolution:?}");
    };
    unresolved_facts.iter().map(|fact| fact.field).collect()
}

fn family() -> DiagnosticTargetIdentity {
    DiagnosticTargetIdentity::family("SYNTHMOD").unwrap()
}

fn prepared_did_read(identifier: u16) -> uds_execution::PreparedUdsTransaction {
    let readable =
        DiagnosticEnvironmentResolver::readable_identifiers(&store(true), &context(), "SYNTHMOD");
    prepare_read_only_transaction(
        &resolved(READ_DATA_BY_IDENTIFIER_CAPABILITY),
        ReadOnlyUdsIntent::read_data_by_identifier(family(), identifier),
        &readable,
    )
    .unwrap()
}

/// The same read on a bus that wants a word before the first request, with
/// the record of it as `text`.
fn prepared_behind_an_opening(
    text: &str,
) -> Result<uds_execution::PreparedUdsTransaction, PreparationError> {
    let DiagnosticEnvironmentResolution::Resolved(mut plan) =
        resolved(READ_DATA_BY_IDENTIFIER_CAPABILITY)
    else {
        panic!("the plan is RESOLVED");
    };
    plan.network_opening = Some(PlanField {
        value: text.to_string(),
        evidence: plan.logical_network.evidence.clone(),
        validation_state: ValidationState::SourceBacked,
    });
    let readable =
        DiagnosticEnvironmentResolver::readable_identifiers(&store(true), &context(), "SYNTHMOD");
    prepare_read_only_transaction(
        &DiagnosticEnvironmentResolution::Resolved(plan),
        ReadOnlyUdsIntent::read_data_by_identifier(family(), 0x1945),
        &readable,
    )
}

/// ADR-0039, amendment of 2026-12-19: what a bus wants before the first
/// request travels with the request, as an ordinary read and a pause, with
/// the record it came from. A bus without one has none, and a record that
/// does not say both is refused, not completed by a guess.
#[test]
fn what_a_bus_wants_before_the_first_request_travels_with_the_request() {
    assert!(prepared_did_read(0x1945).opening().is_none());

    let transaction = prepared_behind_an_opening("read=0xD100;wait_ms=1000").unwrap();
    let opening = transaction.opening().expect("the bus wants one");
    assert_eq!(opening.request().as_bytes(), [0x22, 0xD1, 0x00]);
    assert_eq!(opening.wait(), std::time::Duration::from_millis(1000));
    assert!(!transaction
        .provenance()
        .traces_for(ProvenanceField::NetworkOpening)
        .is_empty());

    for unreadable in ["", "read=0xD100", "wait_ms=1000", "read=D1XX;wait_ms=1000"] {
        assert_eq!(
            prepared_behind_an_opening(unreadable),
            Err(PreparationError::UnreadableOpening(unreadable.to_string())),
            "{unreadable:?}"
        );
    }
}

fn simulate(
    transaction: &uds_execution::PreparedUdsTransaction,
    response_payload: Vec<u8>,
) -> SimulatorSource {
    SimulatorSource::script_payload(
        PayloadSimulatorScenario {
            expected_request_payload: transaction.encoded_payload().to_vec(),
            behavior: PayloadSimulatorBehavior::Response { response_payload },
        },
        transaction.encoded_payload(),
        transaction.backend_route(),
        transaction.expected_response_id(),
    )
    .unwrap()
}

#[test]
fn a_module_sdd_describes_resolves_to_a_family_level_plan() {
    let DiagnosticEnvironmentResolution::Resolved(plan) =
        resolved(READ_DATA_BY_IDENTIFIER_CAPABILITY)
    else {
        panic!("expected RESOLVED");
    };

    assert_eq!(plan.ecu_family.value, "SYNTHMOD");
    // SDD names no software build, so none is claimed (ADR-0013).
    assert_eq!(plan.diagnostic_implementation, None);
    assert_eq!(plan.logical_network.value, "CAN_HS");
    assert_eq!(plan.physical_route.value.connector, "J1962");
    assert_eq!(plan.physical_route.value.pins, vec![6, 14]);
    assert_eq!(plan.backend_route.value.backend, "mongoose-jlr");
    assert_eq!(plan.backend_route.value.route_id, "hs-can");
    assert_eq!(plan.bitrate_bps.value, 500_000);
    // The rate is the route's, stated by the binding alone; the platform's
    // per-module claim names the bus only (ADR-0015).
    let rate_sources: BTreeSet<_> = plan
        .bitrate_bps
        .evidence
        .iter()
        .map(|trace| trace.source_id.as_str())
        .collect();
    assert_eq!(
        rate_sources,
        BTreeSet::from(["jlr-scanner-mongoose-jlr-route-bindings"])
    );
    assert_eq!(plan.protocol_family.value, "ISO14229");
    assert_eq!(plan.addressing_mode.value, "normal");
    assert_eq!(plan.physical_request_id.value, 0x7E0);
    assert_eq!(plan.physical_response_id.value, 0x7E8);
    assert_eq!(plan.functional_request_id, None);
    assert_eq!(
        plan.read_only_capability.value.id,
        READ_DATA_BY_IDENTIFIER_CAPABILITY
    );
    // Synthetic sources can never lift the plan above Unverified.
    assert_eq!(plan.validation_state, ValidationState::Unverified);
}

#[test]
fn readable_identifiers_come_only_from_entries_qualified_to_the_module() {
    let readable =
        DiagnosticEnvironmentResolver::readable_identifiers(&store(true), &context(), "SYNTHMOD");
    let identifiers: Vec<_> = readable.iter().map(|entry| entry.identifier).collect();
    // 0x1945 is qualified to the module alone; 0x0347 to module, programme,
    // breakpoint and engine; 0xDD01 is the distance the mileage survey reads;
    // 0x4020, 0x4025, 0x4028, 0x402A and 0x4090 are the battery monitor the
    // platform names for this module (ADR-0030); the 0xF1xx rows are the module's
    // identification from the sets the platform names for it (ADR-0027),
    // qualified to the module by the ingest. 0x0301 and 0x0343 are
    // unqualified formatting entries and say nothing about what this module
    // exposes, and 0xDE05 is a turbocharger parameter the battery rule keeps
    // out of the card but the platform never declares here.
    assert_eq!(
        identifiers,
        vec![
            0x0347, 0x1945, 0x4020, 0x4025, 0x4028, 0x402A, 0x4090, 0xDD01, 0xF111, 0xF188, 0xF18C,
            0xF190, 0xF1A0
        ]
    );
    let module_scoped = readable.iter().find(|e| e.identifier == 0x1945).unwrap();
    assert_eq!(module_scoped.parameters.len(), 1);
    assert_eq!(
        module_scoped.parameters[0].name,
        "Synthetic module-scoped value"
    );
    assert_eq!(module_scoped.parameters[0].unit.as_deref(), Some("V"));
    assert!(!module_scoped.evidence.is_empty());

    // A different module has none of the catalogue's entries; only what the
    // platform names for it — its identification (ADR-0027) and the battery
    // monitor of the set it shares (ADR-0030).
    let other: Vec<_> =
        DiagnosticEnvironmentResolver::readable_identifiers(&store(true), &context(), "OTHERMOD")
            .iter()
            .map(|entry| entry.identifier)
            .collect();
    assert_eq!(
        other,
        vec![0x4020, 0x4025, 0x4028, 0x402A, 0xF111, 0xF188, 0xF190, 0xF1A0]
    );
}

#[test]
fn without_route_bindings_the_route_is_unresolved_and_named() {
    let resolution = DiagnosticEnvironmentResolver::resolve_ecu_family(
        &store(false),
        &context(),
        "SYNTHMOD",
        READ_DATA_BY_IDENTIFIER_CAPABILITY,
    )
    .unwrap();
    let fields = unresolved_fields(&resolution);
    assert!(fields.contains(&EnvironmentField::BackendRoute));
    assert!(fields.contains(&EnvironmentField::PhysicalRoute));
    // Everything SDD itself states is still known.
    assert!(!fields.contains(&EnvironmentField::LogicalNetwork));
    // The rate is the route's (ADR-0015), so without a binding it is
    // unresolved together with the route.
    assert!(fields.contains(&EnvironmentField::Bitrate));
    assert!(!fields.contains(&EnvironmentField::ProtocolFamily));
}

#[test]
fn a_bus_without_a_declared_protocol_yields_no_capability_and_no_plan() {
    let resolution = DiagnosticEnvironmentResolver::resolve_ecu_family(
        &store(true),
        &context(),
        "OTHERMOD",
        READ_DATA_BY_IDENTIFIER_CAPABILITY,
    )
    .unwrap();
    let fields = unresolved_fields(&resolution);
    assert!(fields.contains(&EnvironmentField::ProtocolFamily));
    assert!(fields.contains(&EnvironmentField::ReadOnlyCapability));
    // Its bus is bound, so the route itself is not what is missing.
    assert!(!fields.contains(&EnvironmentField::BackendRoute));
}

#[test]
fn an_unlisted_identifier_is_refused_before_anything_is_encoded() {
    let readable =
        DiagnosticEnvironmentResolver::readable_identifiers(&store(true), &context(), "SYNTHMOD");
    let error = prepare_read_only_transaction(
        &resolved(READ_DATA_BY_IDENTIFIER_CAPABILITY),
        ReadOnlyUdsIntent::read_data_by_identifier(family(), 0x0301),
        &readable,
    )
    .unwrap_err();
    assert_eq!(
        error,
        PreparationError::IdentifierNotReadable { identifier: 0x0301 }
    );

    // Passing no catalogue at all refuses everything.
    assert!(matches!(
        prepare_read_only_transaction(
            &resolved(READ_DATA_BY_IDENTIFIER_CAPABILITY),
            ReadOnlyUdsIntent::read_data_by_identifier(family(), 0x1945),
            &[],
        ),
        Err(PreparationError::IdentifierNotReadable { .. })
    ));
}

#[test]
fn a_prepared_read_names_the_wrong_capability_protocol_or_addressing() {
    let readable =
        DiagnosticEnvironmentResolver::readable_identifiers(&store(true), &context(), "SYNTHMOD");
    let DiagnosticEnvironmentResolution::Resolved(plan) =
        resolved(READ_DATA_BY_IDENTIFIER_CAPABILITY)
    else {
        panic!("expected RESOLVED");
    };

    // A DTC read against a plan resolved for identifier reads.
    assert_eq!(
        prepare_read_only_transaction(
            &DiagnosticEnvironmentResolution::Resolved(plan.clone()),
            ReadOnlyUdsIntent::read_dtc_information(family(), DtcStatusMask::Confirmed),
            &readable,
        )
        .unwrap_err(),
        PreparationError::UnsupportedCapability(READ_DATA_BY_IDENTIFIER_CAPABILITY.into())
    );

    let mut enhanced = plan.clone();
    enhanced.addressing_mode.value = "enhanced".into();
    assert_eq!(
        prepare_read_only_transaction(
            &DiagnosticEnvironmentResolution::Resolved(enhanced),
            ReadOnlyUdsIntent::read_data_by_identifier(family(), 0x1945),
            &readable,
        )
        .unwrap_err(),
        PreparationError::UnsupportedAddressingMode("enhanced".into())
    );

    let mut legacy = plan.clone();
    legacy.protocol_family.value = "KW2000".into();
    assert_eq!(
        prepare_read_only_transaction(
            &DiagnosticEnvironmentResolution::Resolved(legacy),
            ReadOnlyUdsIntent::read_data_by_identifier(family(), 0x1945),
            &readable,
        )
        .unwrap_err(),
        PreparationError::UnsupportedProtocol("KW2000".into())
    );

    // A caller naming a software build cannot be satisfied by a family plan.
    let build = DiagnosticTargetIdentity::implementation("SYNTHMOD", "build-x").unwrap();
    assert_eq!(
        prepare_read_only_transaction(
            &DiagnosticEnvironmentResolution::Resolved(plan),
            ReadOnlyUdsIntent::read_data_by_identifier(build, 0x1945),
            &readable,
        )
        .unwrap_err(),
        PreparationError::MissingDiagnosticImplementation
    );
}

#[test]
fn simulator_read_data_by_identifier_round_trip() {
    let transaction = prepared_did_read(0x1945);
    assert_eq!(transaction.safety_class(), TransactionSafetyClass::ReadOnly);
    assert_eq!(transaction.encoded_payload(), &[0x22, 0x19, 0x45]);
    assert_eq!(transaction.backend_route(), "hs-can");
    assert_eq!(transaction.physical_pins(), &[6, 14]);
    assert_eq!(
        transaction.physical_request_id(),
        CanId::standard(0x7E0).unwrap()
    );
    assert_eq!(
        transaction
            .readable_identifier()
            .map(|entry| entry.identifier),
        Some(0x1945)
    );
    assert!(!transaction
        .provenance()
        .traces_for(ProvenanceField::Identifier)
        .is_empty());
    assert!(transaction
        .provenance()
        .traces_for(ProvenanceField::DiagnosticImplementation)
        .is_empty());

    let mut source = simulate(&transaction, vec![0x62, 0x19, 0x45, 0x12, 0x34]);
    let result = execute_simulator(&transaction, &mut source, "f10-sim-did", 10_000).unwrap();
    assert_eq!(result.source, OfflineExecutionSource::Simulator);
    assert_eq!(
        result.outcome,
        UdsReadOutcome::DataByIdentifier {
            identifier: 0x1945,
            data: vec![0x12, 0x34],
        }
    );
    assert_eq!(
        result.raw_diagnostic_response,
        vec![0x62, 0x19, 0x45, 0x12, 0x34]
    );
    assert_eq!(result.responder, CanId::standard(0x7E8).unwrap());
}

#[test]
fn a_negative_response_is_a_result_with_its_code() {
    let transaction = prepared_did_read(0x0347);
    let mut source = simulate(&transaction, vec![0x7F, 0x22, 0x31]);
    let result = execute_simulator(&transaction, &mut source, "f10-sim-nrc", 10_000).unwrap();
    let UdsReadOutcome::Negative(negative) = result.outcome else {
        panic!("expected a negative outcome");
    };
    assert_eq!(negative.code, NegativeResponseCode::RequestOutOfRange);
    assert_eq!(negative.request_service_id, 0x22);
}

#[test]
fn dtc_report_decodes_sae_codes_with_failure_type() {
    let transaction = prepare_read_only_transaction(
        &resolved(READ_DTC_INFORMATION_CAPABILITY),
        ReadOnlyUdsIntent::read_dtc_information(family(), DtcStatusMask::Confirmed),
        &[],
    )
    .unwrap();
    assert_eq!(transaction.encoded_payload(), &[0x19, 0x02, 0x08]);
    assert!(transaction.readable_identifier().is_none());

    let mut source = simulate(
        &transaction,
        vec![
            0x59, 0x02, 0xFF, 0x03, 0x01, 0x00, 0x08, 0xC1, 0x23, 0x45, 0x2F,
        ],
    );
    let result = execute_simulator(&transaction, &mut source, "f10-sim-dtc", 10_000).unwrap();
    let UdsReadOutcome::DtcReport(report) = result.outcome else {
        panic!("expected a DTC report");
    };
    assert_eq!(report.status_availability_mask, 0xFF);
    let codes: Vec<_> = report
        .records
        .iter()
        .map(|record| (record.code_with_failure_type(), record.status))
        .collect();
    assert_eq!(
        codes,
        vec![
            ("P0301-00".to_string(), 0x08),
            ("U0123-45".to_string(), 0x2F)
        ]
    );
}

/// ADR-0052: what a module keeps of one code is asked by the code's own three
/// bytes, read-only, and an answer about another code is not taken for it.
#[test]
fn what_a_module_keeps_of_a_code_is_asked_by_the_code() {
    let prepared = |kept| {
        prepare_read_only_transaction(
            &resolved(READ_DTC_INFORMATION_CAPABILITY),
            ReadOnlyUdsIntent::read_dtc_records(family(), [0x90, 0x12, 0x11], kept),
            &[],
        )
        .unwrap()
    };
    let counters = prepared(KeptOfDtc::Counters);
    assert_eq!(counters.safety_class(), TransactionSafetyClass::ReadOnly);
    assert_eq!(
        counters.encoded_payload(),
        &[0x19, 0x06, 0x90, 0x12, 0x11, 0xFF]
    );
    let snapshot = prepared(KeptOfDtc::Snapshot);
    assert_eq!(
        snapshot.encoded_payload(),
        &[0x19, 0x04, 0x90, 0x12, 0x11, 0xFF]
    );

    let answer = [0x59, 0x04, 0x90, 0x12, 0x11, 0x2F, 0x00, 0x00];
    let Some(UdsReadOutcome::DtcRecords(records)) = decode_response(&snapshot, &answer).unwrap()
    else {
        panic!("expected the records of a code");
    };
    assert_eq!(records.dtc.code_with_failure_type(), "B1012-11");
    assert_eq!(records.data, [0x00, 0x00]);

    let another = [0x59, 0x04, 0x90, 0x13, 0x11, 0x2F, 0x00, 0x00];
    assert!(decode_response(&snapshot, &another).is_err());
    // A module that keeps none says so, and that is an answer.
    assert!(matches!(
        decode_response(&snapshot, &[0x7F, 0x19, 0x31]).unwrap(),
        Some(UdsReadOutcome::Negative(_))
    ));
}

#[test]
fn replay_waits_through_response_pending_and_reassembles_multiframe() {
    let transaction = prepared_did_read(0x1945);
    let mut source = ReplaySource::from_json(REPLAY, PlaybackMode::Deterministic).unwrap();
    let result = execute_replay(&transaction, &mut source, 10_000).unwrap();
    assert_eq!(result.source, OfflineExecutionSource::Replay);
    assert_eq!(
        result.execution_fixture.name,
        "f10-synthetic-uds-did-multiframe-after-pending"
    );
    assert_eq!(
        result.outcome,
        UdsReadOutcome::DataByIdentifier {
            identifier: 0x1945,
            data: b"SYNTH-DATA".to_vec(),
        }
    );
    assert_eq!(result.completed_timestamp_us, 3000);
}

#[test]
fn a_silent_module_is_a_timeout_not_a_result() {
    let transaction = prepared_did_read(0x1945);
    let mut source = SimulatorSource::script_payload(
        PayloadSimulatorScenario {
            expected_request_payload: transaction.encoded_payload().to_vec(),
            behavior: PayloadSimulatorBehavior::Timeout,
        },
        transaction.encoded_payload(),
        transaction.backend_route(),
        transaction.expected_response_id(),
    )
    .unwrap();
    assert!(matches!(
        execute_simulator(&transaction, &mut source, "f10-sim-timeout", 10_000),
        Err(uds_execution::ExecutionError::Timeout)
    ));
}

#[test]
fn capability_identifiers_match_the_ingester() {
    assert_eq!(
        READ_DATA_BY_IDENTIFIER_CAPABILITY,
        sdd_ingest::UDS_READ_DATA_BY_IDENTIFIER_CAPABILITY
    );
    assert_eq!(
        READ_DTC_INFORMATION_CAPABILITY,
        sdd_ingest::UDS_READ_DTC_INFORMATION_CAPABILITY
    );
    assert_eq!(
        uds_execution::UDS_PROTOCOL_FAMILY,
        sdd_ingest::UDS_DIAGNOSTIC_PROTOCOL
    );
}

/// ADR-0036, stage 2 step 1: the clear compiles against the plan the
/// fault-code read resolves to - the same route, the request ISO 14229
/// names, a class the read path refuses, and the session it may need - and
/// its answers decode as the clear's own.
#[test]
fn a_clear_prepares_as_a_service_on_the_reads_route_with_its_own_class() {
    let service = prepare_service_transaction(
        &resolved(READ_DTC_INFORMATION_CAPABILITY),
        ServiceUdsIntent::clear_diagnostic_information(family(), ALL_DTC_GROUPS),
    )
    .expect("the clear prepares from the read's plan");
    let transaction = service.transaction();
    assert_eq!(
        transaction.safety_class(),
        TransactionSafetyClass::ServiceRoutine
    );
    assert_eq!(transaction.encoded_payload(), [0x14, 0xFF, 0xFF, 0xFF]);
    assert_eq!(
        transaction.capability_id(),
        CLEAR_DIAGNOSTIC_INFORMATION_CAPABILITY
    );
    assert_eq!(service.operation(), DTC_CLEAR_OPERATION);
    assert_eq!(service.session_use(), SessionUse::DefaultThenExtended);
    assert!(transaction.readable_identifier().is_none());

    // The same module, the same identifiers, the same route as a read.
    let read = prepared_did_read(0x1945);
    assert_eq!(
        transaction.physical_request_id(),
        read.physical_request_id()
    );
    assert_eq!(
        transaction.expected_response_id(),
        read.expected_response_id()
    );
    assert_eq!(transaction.backend_route(), read.backend_route());

    // Its answers: accepted, still working, refused in this session.
    assert_eq!(
        decode_service_response(&service, &[0x54]).unwrap(),
        Some(UdsServiceOutcome::Cleared {
            group: ALL_DTC_GROUPS
        })
    );
    assert_eq!(
        decode_service_response(&service, &[0x7F, 0x14, 0x78]).unwrap(),
        None
    );
    match decode_service_response(&service, &[0x7F, 0x14, 0x7F]).unwrap() {
        Some(UdsServiceOutcome::Negative(negative)) => assert_eq!(
            negative.code,
            NegativeResponseCode::ServiceNotSupportedInActiveSession
        ),
        other => panic!("a refusal was expected, got {other:?}"),
    }
    // A read's answer is not the clear's.
    assert!(decode_service_response(&service, &[0x59, 0x02, 0xFF]).is_err());
}

/// ADR-0036, amendment of 2026-12-19: a routine is built from a line of the
/// reviewed table, the module's own name for it and the way SDD runs it, and
/// a byte the line does not cover builds nothing.
#[test]
fn a_routine_takes_only_the_byte_its_reviewed_line_covers() {
    let run = |option| RoutineRun {
        session: RoutineSession::Extended,
        option,
    };
    let name = "Reset DPF pressure sensor adaptation value";
    let reset =
        StageTwoRoutine::reviewed(0x4026, name, run(Some(0x0B))).expect("the sensor's byte");
    assert_eq!(reset.name(), name);
    assert_eq!(reset.kind(), RoutineKind::LearnedValues);
    for other in [None, Some(0x2C)] {
        assert_eq!(
            StageTwoRoutine::reviewed(0x4026, name, run(other)),
            None,
            "{other:?}"
        );
    }
    assert_eq!(
        StageTwoRoutine::reviewed(0x4026, "Component Replacement", run(Some(0x0B))),
        None,
        "another name of the number"
    );
    // The market the oil service is counted for is a choice, not a reset.
    assert!(reviewed_routine(0x4063, "Reset Oil Market Counter").is_none());
    // Every line covers something, and no line covers the same byte twice.
    for line in STAGE_2_ROUTINES {
        assert!(!line.options.is_empty(), "0x{:04X}", line.identifier);
        let mut options = line.options.to_vec();
        options.dedup();
        assert_eq!(options.len(), line.options.len());
    }
}

/// The steps of one run compile to the session SDD runs it in: opened and
/// held, or the default one asked for and nothing held.
#[test]
fn a_routines_steps_keep_to_the_session_it_is_run_in() {
    let step = |session, option, step| {
        let routine = StageTwoRoutine::reviewed(
            0x0406,
            "Reset All Adaptions",
            RoutineRun { session, option },
        )
        .expect("a line of the table");
        prepare_service_transaction(
            &resolved(READ_DTC_INFORMATION_CAPABILITY),
            ServiceUdsIntent::routine_control(family(), routine, step),
        )
        .expect("prepared from the read's plan")
    };
    let start = step(RoutineSession::Extended, Some(0x00), RoutineStep::Start);
    assert_eq!(
        start.transaction().encoded_payload(),
        [0x31, 0x01, 0x04, 0x06, 0x00]
    );
    assert_eq!(start.session_use(), SessionUse::OpenAndHold);
    assert_eq!(
        step(RoutineSession::Default, None, RoutineStep::Start).session_use(),
        SessionUse::DefaultFirst
    );
    // The byte is the start's alone: the routine is stopped and asked by its
    // number.
    for (asked, sub_function) in [
        (RoutineStep::Stop, 0x02),
        (RoutineStep::RequestResults, 0x03),
    ] {
        let service = step(RoutineSession::Extended, Some(0x00), asked);
        assert_eq!(
            service.transaction().encoded_payload(),
            [0x31, sub_function, 0x04, 0x06]
        );
        assert_eq!(
            service.session_use(),
            SessionUse::AsItStands(RoutineSession::Extended)
        );
    }
}

/// ADR-0036, amendment of 2026-12-17: the reading of a module behind a
/// gateway takes the gateway's own route, a class the read path refuses, and
/// exactly the three requests the amendment names besides the part number.
#[test]
fn a_reading_behind_a_gateway_prepares_on_the_gateways_route_with_its_own_class() {
    let node =
        SubNetworkNode::declared("BEHIND", "SYNTHMOD", GATEWAY_OPENED_BY_ROUTINE, "0x86").unwrap();
    let readable =
        DiagnosticEnvironmentResolver::readable_identifiers(&store(true), &context(), "SYNTHMOD");
    let listed = readable
        .iter()
        .find(|entry| entry.identifier == 0x1945)
        .expect("the fixture lists 0x1945");
    let read = prepare_sub_network_read(
        &resolved(READ_DTC_INFORMATION_CAPABILITY),
        node,
        Some(listed),
    )
    .expect("prepared from the gateway's plan");

    let transaction = read.transaction();
    assert_eq!(
        transaction.safety_class(),
        TransactionSafetyClass::ServiceRoutine
    );
    assert_eq!(transaction.capability_id(), GATEWAY_MODE_CAPABILITY);
    assert_eq!(transaction.target().ecu_family(), "SYNTHMOD");
    assert_eq!(read.operation(), SUB_NETWORK_READ_OPERATION);
    assert_eq!(read.node().ecu_family(), "BEHIND");
    let gateway_read = prepared_did_read(0x1945);
    assert_eq!(
        transaction.physical_request_id(),
        gateway_read.physical_request_id()
    );
    assert_eq!(transaction.backend_route(), gateway_read.backend_route());

    let asked = |step| read.payload(step).map(<[u8]>::to_vec);
    assert_eq!(
        asked(SubNetworkStep::Enter),
        Some(vec![0x31, 0x01, 0x03, 0x00, 0x00, 0x86])
    );
    assert_eq!(
        asked(SubNetworkStep::PartNumber),
        Some(vec![0x22, 0x19, 0x45])
    );
    assert_eq!(
        asked(SubNetworkStep::GatewayPartNumber),
        asked(SubNetworkStep::PartNumber)
    );
    assert_eq!(
        asked(SubNetworkStep::FaultCodes),
        Some(vec![0x19, 0x02, 0xAF])
    );
    assert_eq!(
        asked(SubNetworkStep::Leave),
        Some(vec![0x31, 0x02, 0x03, 0x00])
    );
    // The sessions are not this crate's to build.
    assert_eq!(asked(SubNetworkStep::OpenSession), None);
    assert_eq!(asked(SubNetworkStep::CloseSession), None);

    // Each answer is told by the step it answers.
    let told = |step, bytes: &[u8]| decode_sub_network_answer(&read, step, bytes);
    assert_eq!(
        told(SubNetworkStep::Enter, &[0x71, 0x01, 0x03, 0x00]).unwrap(),
        SubNetworkAnswer::Done
    );
    match told(SubNetworkStep::Enter, &[0x7F, 0x31, 0x31]).unwrap() {
        SubNetworkAnswer::Negative(negative) => {
            assert_eq!(negative.code, NegativeResponseCode::RequestOutOfRange)
        }
        other => panic!("a refusal was expected, got {other:?}"),
    }
    match told(
        SubNetworkStep::FaultCodes,
        &[0x59, 0x02, 0xFF, 0xC1, 0x40, 0x00, 0x08],
    )
    .unwrap()
    {
        SubNetworkAnswer::FaultCodes(report) => {
            assert_eq!(report.records.len(), 1);
            assert_eq!(report.records[0].j2012_code(), "U0140");
        }
        other => panic!("fault codes were expected, got {other:?}"),
    }
    assert!(
        told(SubNetworkStep::FaultCodes, &[0x62, 0x19, 0x45, 0x41]).is_err(),
        "the part number's late answer is not the fault codes'"
    );
}

/// ADR-0067: a reading of a module's memory takes the module's own route, the
/// class of a read and a capability of its own, and asks for the places it was
/// given, in their order.
#[test]
fn a_reading_of_a_memory_prepares_on_the_modules_route_as_a_read_of_its_own_kind() {
    let place = |address: &str, size| MemoryPlace::declared(address, size).unwrap();
    let prepared = |places: &[MemoryPlace]| {
        prepare_memory_read(
            &resolved(READ_DATA_BY_IDENTIFIER_CAPABILITY),
            family(),
            places,
        )
    };
    let read = prepared(&[place("0xA0000010", 2), place("0xA0000020", 4)]).unwrap();

    let transaction = read.transaction();
    assert_eq!(transaction.safety_class(), TransactionSafetyClass::ReadOnly);
    assert_eq!(transaction.capability_id(), READ_MEMORY_CAPABILITY);
    let ordinary = prepared_did_read(0x1945);
    assert_eq!(
        transaction.physical_request_id(),
        ordinary.physical_request_id()
    );
    assert_eq!(transaction.backend_route(), ordinary.backend_route());

    let asked: Vec<_> = read
        .steps()
        .into_iter()
        .map(|step| (step.name(), read.payload(step)))
        .collect();
    assert_eq!(
        asked,
        [
            // The sessions are not this crate's to build.
            ("OPEN_SESSION", None),
            (
                "READ_MEMORY",
                Some(&[0x23, 0x14, 0xA0, 0, 0, 0x10, 0x02][..])
            ),
            ("READ_MEMORY", Some(&[0x23, 0x14, 0xA0, 0, 0, 0x20, 0x04])),
            ("CLOSE_SESSION", None),
        ]
    );

    let told = |step, bytes: &[u8]| decode_memory_answer(&read, step, bytes);
    let [first, second] = [0, 1].map(MemoryReadStep::Place);
    assert_eq!(
        told(MemoryReadStep::OpenSession, &[0x50, 0x03, 0, 0x32, 1, 0xF4]).unwrap(),
        MemoryAnswer::Done
    );
    assert_eq!(
        told(first, &[0x63, 0x9B, 0x00]).unwrap(),
        MemoryAnswer::Bytes(vec![0x9B, 0x00])
    );
    assert!(
        told(second, &[0x63, 0x9B, 0x00]).is_err(),
        "two bytes are not the four asked for"
    );
    match told(second, &[0x7F, 0x23, 0x31]).unwrap() {
        MemoryAnswer::Negative(negative) => {
            assert_eq!(negative.code, NegativeResponseCode::RequestOutOfRange)
        }
        other => panic!("a refusal was expected, got {other:?}"),
    }
    assert!(told(MemoryReadStep::Place(2), &[0x63, 0x9B, 0x00]).is_err());

    // None, or more than one reading has.
    for count in [0, 5] {
        assert!(matches!(
            prepared(&vec![place("0xA0000010", 2); count]),
            Err(PreparationError::MemoryPlacesOutOfBounds(found)) if found == count
        ));
    }
}

/// The node is made from what the data declares and from nothing else: the
/// one way through a gateway, and an address that is there.
#[test]
fn a_node_behind_a_gateway_is_only_what_the_data_declares() {
    assert!(matches!(
        SubNetworkNode::declared("BEHIND", "SYNTHMOD", "NETWORK_ADDRESSED", "0x86"),
        Err(PreparationError::GatewayNotOpenedByRoutine(method)) if method == "NETWORK_ADDRESSED"
    ));
    for address in ["", "86", "0x", "0x00", "0x12345", "0xZZ"] {
        assert!(
            matches!(
                SubNetworkNode::declared("BEHIND", "SYNTHMOD", GATEWAY_OPENED_BY_ROUTINE, address),
                Err(PreparationError::InvalidNodeAddress(_))
            ),
            "{address:?} is no address"
        );
    }
    assert!(matches!(
        SubNetworkNode::declared("", "SYNTHMOD", GATEWAY_OPENED_BY_ROUTINE, "0x86"),
        Err(PreparationError::EmptyTargetIdentity)
    ));
}
