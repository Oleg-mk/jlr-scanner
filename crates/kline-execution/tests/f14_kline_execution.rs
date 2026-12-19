//! F14 golden tests: from SDD-shaped knowledge to a prepared K-line read.
//!
//! The store is built the way the product builds it — the synthetic platform
//! fixture through the F9 adapter, the K-line routes through their own
//! manifest — then resolved and prepared. The load-bearing tests are the
//! refusals: a plan that states no framing, a protocol this product does not
//! speak, an addressing mode that is not a node address. Fixtures are
//! synthetic and prove behaviour only.

use diagnostic_environment::{DiagnosticEnvironmentResolution, DiagnosticEnvironmentResolver};
use kline_execution::{
    decode_response, decode_service_response, prepare_kline_service, prepare_read_only_kline_read,
    DecodeError, KlineExchange, KlineReadOutcome, KlineRequest, KlineServiceOutcome, KlineTarget,
    Parity, PreparationError, ProvenanceField, ReadOnlyKlineIntent, SerialFraming,
    ServiceKlineIntent, TransactionSafetyClass, DTC_CLEAR_OPERATION, DTC_CLEAR_SERVICE_CAPABILITY,
    SERIAL_NODE_ADDRESSING_MODE,
};
use knowledge::{
    sha256_bytes, ContentFingerprint, JsonManifestAdapter, KnowledgeStore, RedistributionStatus,
    SourceId, SourceRecord, SourceType, VehicleContext,
};
use sdd_ingest::{ModelYearTimeline, PlatformAdapter, YEAR_BREAKPOINT_DIMENSION};
use std::collections::BTreeMap;

const PLATFORM: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_platform.xml");
const KLINE_ROUTES: &str =
    include_str!("../../../fixtures/knowledge/documented/mongoose_jlr_kline_routes.json");

fn synthetic_source(id: &str, text: &str) -> SourceRecord {
    SourceRecord {
        id: SourceId::new(id).unwrap(),
        title: format!("F14 synthetic fixture {id}"),
        source_type: SourceType::Synthetic,
        origin: "F14 golden test".into(),
        source_locator: "fixtures/knowledge/synthetic/f9_platform.xml".into(),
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

fn store() -> KnowledgeStore {
    let platform = PlatformAdapter::new(synthetic_source("f14-plat", PLATFORM))
        .unwrap()
        .with_timeline(timeline());
    let mut store = KnowledgeStore::new();
    store.ingest(&platform, PLATFORM).unwrap();
    store.ingest(&JsonManifestAdapter, KLINE_ROUTES).unwrap();
    store
}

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

fn resolved(family: &str, capability: &str) -> DiagnosticEnvironmentResolution {
    DiagnosticEnvironmentResolver::resolve_ecu_family(&store(), &context(), family, capability)
        .unwrap()
}

fn ds2_target() -> KlineTarget {
    KlineTarget::family("DS2MOD").unwrap()
}

fn prepared_identification() -> kline_execution::PreparedKlineTransaction {
    prepare_read_only_kline_read(
        &resolved("DS2MOD", ds2::ECU_IDENTIFICATION_CAPABILITY),
        ReadOnlyKlineIntent::Ds2Identification {
            target: ds2_target(),
        },
    )
    .expect("the fixture's DS2 module resolves")
}

/// A module's reply on the wire: our own request echoed back, then the
/// module's frame. A K-line always echoes.
fn on_the_wire(request: &[u8], reply: &[u8]) -> Vec<u8> {
    let mut stream = request.to_vec();
    stream.extend_from_slice(reply);
    stream
}

/// What the line carried after the transaction's request, as one exchange.
fn heard(
    transaction: &kline_execution::PreparedKlineTransaction,
    stream: &[u8],
) -> [KlineExchange; 1] {
    [KlineExchange {
        request: transaction.encoded_payload().to_vec(),
        heard: stream.to_vec(),
    }]
}

fn ds2_reply(node: u8, payload: &[u8]) -> Vec<u8> {
    let mut frame = vec![node, 0, ds2::REPLY_ACCEPTED];
    frame.extend_from_slice(payload);
    frame[1] = u8::try_from(frame.len() + 1).unwrap();
    let checksum = ds2::xor_checksum(&frame);
    frame.push(checksum);
    frame
}

#[test]
fn a_ds2_module_resolves_into_a_read_only_transaction_with_the_line_it_needs() {
    let transaction = prepared_identification();

    assert_eq!(transaction.safety_class(), TransactionSafetyClass::ReadOnly);
    assert_eq!(transaction.target().ecu_family(), "DS2MOD");
    assert_eq!(transaction.protocol_family(), "DS2");
    assert_eq!(transaction.logical_network(), "DS2_PIN7");
    assert_eq!(transaction.physical_pins(), [7]);
    assert_eq!(transaction.backend_route(), "k-line-7");
    assert_eq!(transaction.bitrate_bps(), 9_600);
    // The node address is the whole of the addressing (ADR-0029).
    assert_eq!(transaction.node_address(), 0x72);
    // The line's own framing and wake-up, as the document states them.
    assert_eq!(
        transaction.framing(),
        SerialFraming {
            data_bits: 8,
            parity: Parity::Even,
            stop_bits: 1
        }
    );
    assert_eq!(transaction.wakeup(), "bmw_ds2");
    assert_eq!(
        transaction.capability_id(),
        ds2::ECU_IDENTIFICATION_CAPABILITY
    );
    // The bytes are DS2's own frame: address, length, command, checksum.
    assert_eq!(transaction.encoded_payload(), [0x72, 0x04, 0x00, 0x76]);
    assert!(matches!(transaction.request(), KlineRequest::Ds2(_)));

    // Every fact the read rests on can be traced back to a record.
    for field in [
        ProvenanceField::EcuFamily,
        ProvenanceField::LogicalNetwork,
        ProvenanceField::PhysicalRoute,
        ProvenanceField::BackendRoute,
        ProvenanceField::Bitrate,
        ProvenanceField::ProtocolFamily,
        ProvenanceField::AddressingMode,
        ProvenanceField::SerialFraming,
        ProvenanceField::SerialWakeup,
        ProvenanceField::NodeAddress,
        ProvenanceField::Capability,
    ] {
        assert!(
            !transaction.provenance().traces_for(field).is_empty(),
            "{field:?} has no evidence"
        );
    }
}

#[test]
fn the_fault_memory_is_a_second_intent_and_a_different_capability() {
    let transaction = prepare_read_only_kline_read(
        &resolved("DS2MOD", ds2::FAULT_MEMORY_CAPABILITY),
        ReadOnlyKlineIntent::Ds2FaultMemory {
            target: ds2_target(),
            method: ds2::FaultMemoryMethod::Hvac,
        },
    )
    .expect("the fault memory resolves too");
    // The first question of the conversation: how many.
    assert_eq!(
        transaction.encoded_payload(),
        [0x72, 0x05, 0x04, 0x00, 0x73]
    );
    assert_eq!(transaction.capability_id(), ds2::FAULT_MEMORY_CAPABILITY);

    // A plan resolved for one capability does not carry another read.
    let error = prepare_read_only_kline_read(
        &resolved("DS2MOD", ds2::FAULT_MEMORY_CAPABILITY),
        ReadOnlyKlineIntent::Ds2Identification {
            target: ds2_target(),
        },
    )
    .expect_err("the capability must match the intent");
    assert!(matches!(error, PreparationError::UnsupportedCapability(_)));
}

#[test]
fn a_protocol_this_product_does_not_speak_is_refused_rather_than_tried() {
    // STARMOD sits on KW2000STAR, which ADR-0029 records as named and not
    // spoken: it has no read-only capability at all, so the plan does not
    // resolve and no request is ever built for it.
    let resolution = DiagnosticEnvironmentResolver::resolve_ecu_family(
        &store(),
        &context(),
        "STARMOD",
        kwp2000::READ_ECU_IDENTIFICATION_CAPABILITY,
    )
    .unwrap();
    let error = prepare_read_only_kline_read(
        &resolution,
        ReadOnlyKlineIntent::KwpEcuIdentification {
            target: KlineTarget::family("STARMOD").unwrap(),
            option: 0x80,
        },
    )
    .expect_err("a protocol we do not speak cannot be prepared");
    assert!(matches!(
        error,
        PreparationError::EnvironmentIndeterminate(_)
    ));

    // And a CAN module is refused on the addressing, not attempted.
    let can = DiagnosticEnvironmentResolver::resolve_ecu_family(
        &store(),
        &context(),
        "SYNTHMOD",
        ds2::ECU_IDENTIFICATION_CAPABILITY,
    )
    .unwrap();
    let error = prepare_read_only_kline_read(
        &can,
        ReadOnlyKlineIntent::Ds2Identification {
            target: KlineTarget::family("SYNTHMOD").unwrap(),
        },
    )
    .expect_err("a CAN module is not read over a K-line");
    assert!(matches!(
        error,
        PreparationError::EnvironmentIndeterminate(_) | PreparationError::UnsupportedProtocol(_)
    ));
}

#[test]
fn the_intent_and_the_plan_must_be_about_the_same_module() {
    let error = prepare_read_only_kline_read(
        &resolved("DS2MOD", ds2::ECU_IDENTIFICATION_CAPABILITY),
        ReadOnlyKlineIntent::Ds2Identification {
            target: KlineTarget::family("OTHERMOD").unwrap(),
        },
    )
    .expect_err("the target must be the plan's module");
    assert!(matches!(error, PreparationError::TargetEcuMismatch { .. }));
    assert!(KlineTarget::family("  ").is_err());
}

#[test]
fn a_framing_the_document_does_not_state_is_a_refusal_not_a_default() {
    assert_eq!(
        SerialFraming::parse("data_bits=8;parity=even;stop_bits=1").unwrap(),
        SerialFraming {
            data_bits: 8,
            parity: Parity::Even,
            stop_bits: 1
        }
    );
    assert_eq!(
        SerialFraming::parse("data_bits=8;parity=none;stop_bits=1")
            .unwrap()
            .parity,
        Parity::None
    );
    // Each missing field is named, and nothing is assumed in its place.
    assert!(matches!(
        SerialFraming::parse("data_bits=8;stop_bits=1"),
        Err(PreparationError::UnreadableFraming("parity"))
    ));
    assert!(matches!(
        SerialFraming::parse("parity=even;stop_bits=1"),
        Err(PreparationError::UnreadableFraming("data_bits"))
    ));
    assert!(matches!(
        SerialFraming::parse(""),
        Err(PreparationError::UnreadableFraming(_))
    ));
}

#[test]
fn the_addressing_mode_is_the_knowledge_models_own_word() {
    assert_eq!(
        SERIAL_NODE_ADDRESSING_MODE,
        knowledge::ISO9141_NODE_ADDRESSING_MODE
    );
    assert_eq!(
        SERIAL_NODE_ADDRESSING_MODE,
        sdd_ingest::ISO9141_NODE_ADDRESSING_MODE
    );
}

#[test]
fn a_ds2_answer_is_read_back_as_the_module_sent_it() {
    let transaction = prepared_identification();
    let payload = b"SYNTH-DS2-0001";
    let stream = on_the_wire(transaction.encoded_payload(), &ds2_reply(0x72, payload));

    let outcome =
        decode_response(&transaction, &heard(&transaction, &stream)).expect("the frame reads back");
    let KlineReadOutcome::Ds2Identification {
        node_address,
        bytes,
        text,
    } = outcome
    else {
        panic!("expected an identification, got {outcome:?}");
    };
    assert_eq!(node_address, 0x72);
    assert_eq!(bytes, payload);
    assert_eq!(text, "SYNTH-DS2-0001");

    // A module that did not accept the request says so in its own byte, and
    // nothing is invented in its place.
    let mut refused = vec![0x72, 0x04, 0x1F];
    refused.push(ds2::xor_checksum(&refused));
    let outcome = decode_response(
        &transaction,
        &heard(
            &transaction,
            &on_the_wire(transaction.encoded_payload(), &refused),
        ),
    )
    .expect("a refusal is an answer");
    assert_eq!(
        outcome,
        KlineReadOutcome::Ds2NotAccepted {
            node_address: 0x72,
            status: 0x1F
        }
    );

    // Silence is silence.
    assert!(matches!(
        decode_response(
            &transaction,
            &heard(&transaction, transaction.encoded_payload())
        ),
        Err(DecodeError::NoAnswer)
    ));
}

/// ADR-0029, amendment of 2026-12-19: a fault memory is a conversation, and
/// what a saved session kept of it reads back to the same faults.
#[test]
fn a_ds2_fault_memory_is_read_back_by_the_conversation_it_was_read_by() {
    let prepared = |method| {
        prepare_read_only_kline_read(
            &resolved("DS2MOD", ds2::FAULT_MEMORY_CAPABILITY),
            ReadOnlyKlineIntent::Ds2FaultMemory {
                target: ds2_target(),
                method,
            },
        )
        .unwrap()
    };
    // The line as a module leaves it, question by question; a question with
    // no answer keeps its echo alone.
    let exchanges = |transaction: &kline_execution::PreparedKlineTransaction,
                     answers: &[Option<&[u8]>]| {
        let mut reading = transaction
            .fault_reading()
            .expect("a fault memory is a conversation");
        let mut kept = Vec::new();
        for answer in answers {
            let request = reading
                .next_request()
                .expect("asked for")
                .as_bytes()
                .to_vec();
            let heard = match answer {
                Some(payload) => on_the_wire(&request, &ds2_reply(0x72, payload)),
                None => request.clone(),
            };
            reading.heard(&heard);
            kept.push(KlineExchange { request, heard });
        }
        assert!(reading.next_request().is_none(), "the conversation is over");
        kept
    };

    let hvac = prepared(ds2::FaultMemoryMethod::Hvac);
    let kept = exchanges(
        &hvac,
        &[
            Some(&[0x03]),
            Some(&[0x03, 0x12, 0x44, 0x02]),
            None,
            Some(&[0x03, 0x13, 0x82, 0x01]),
        ],
    );
    let KlineReadOutcome::Ds2FaultMemory {
        node_address,
        faults,
        missed,
    } = decode_response(&hvac, &kept).unwrap()
    else {
        panic!("a fault memory");
    };
    assert_eq!((node_address, missed), (0x72, 1));
    let read: Vec<(u16, Option<bool>)> = faults
        .iter()
        .map(|fault| (fault.code, fault.present))
        .collect();
    assert_eq!(read, [(0x1204, Some(true)), (0x1302, Some(false))]);

    // Nobody answered at all: silence, not an empty memory.
    let bpm = prepared(ds2::FaultMemoryMethod::Bpm);
    assert!(matches!(
        decode_response(&bpm, &exchanges(&bpm, &[None])),
        Err(DecodeError::NoAnswer)
    ));
    // An empty memory is an answer.
    let KlineReadOutcome::Ds2FaultMemory { faults, missed, .. } =
        decode_response(&bpm, &exchanges(&bpm, &[Some(&[0x00])])).unwrap()
    else {
        panic!("a fault memory");
    };
    assert!(faults.is_empty() && missed == 0);
    // An identification has no conversation.
    assert!(prepared_identification().fault_reading().is_none());
}

/// ADR-0029, amendment of 2026-12-19: SDD reads a module of a KWP2000 line by
/// two blocks of data, and so does this product. The fixture's other serial
/// module, put on such a line.
#[test]
fn a_kwp2000_module_is_read_by_the_two_blocks_sdd_reads() {
    let on_the_line = PLATFORM.replace("KW2000STAR", "KW2000").replace(
        "<wakeup type=\"bmw_kw2000_star\"/>",
        "<wakeup type=\"kw2000_fast\"/>\
         <connection><pin type=\"K_LINE\">K_LINE_PIN_7</pin></connection>",
    );
    let platform = PlatformAdapter::new(synthetic_source("f14-kwp", &on_the_line))
        .unwrap()
        .with_timeline(timeline());
    let mut store = KnowledgeStore::new();
    store.ingest(&platform, &on_the_line).unwrap();
    store.ingest(&JsonManifestAdapter, KLINE_ROUTES).unwrap();
    let resolution = DiagnosticEnvironmentResolver::resolve_ecu_family(
        &store,
        &context(),
        "STARMOD",
        kwp2000::READ_FAULT_BLOCKS_CAPABILITY,
    )
    .unwrap();
    let transaction = prepare_read_only_kline_read(
        &resolution,
        ReadOnlyKlineIntent::KwpFaultBlocks {
            target: KlineTarget::family("STARMOD").unwrap(),
        },
    )
    .expect("a module of this line is read");
    assert_eq!(transaction.safety_class(), TransactionSafetyClass::ReadOnly);
    assert_eq!(transaction.backend_route(), "k-line-7");
    assert_eq!(transaction.wakeup(), "kw2000_fast");
    assert_eq!(
        transaction.encoded_payload()[..5],
        [0x82, 0x12, 0xF1, 0x21, 0x47]
    );

    let message = |payload: &[u8]| {
        let mut bytes = vec![0x80 | payload.len() as u8, kwp2000::TESTER_ADDRESS, 0x12];
        bytes.extend_from_slice(payload);
        bytes.push(kwp2000::sum_checksum(&bytes));
        bytes
    };
    let block = |identifier: u8, first: u8| {
        let mut payload = vec![0x61, identifier, first];
        payload.extend([0u8; 11]);
        message(&payload)
    };
    let kept = |answers: &[Option<Vec<u8>>]| {
        let mut reading = transaction.fault_reading().expect("two questions");
        let mut kept = Vec::new();
        for answer in answers {
            let request = reading
                .next_request()
                .expect("asked for")
                .as_bytes()
                .to_vec();
            let heard = on_the_wire(&request, answer.as_deref().unwrap_or_default());
            reading.heard(&heard);
            kept.push(KlineExchange { request, heard });
        }
        assert!(reading.next_request().is_none(), "the conversation is over");
        kept
    };
    let KlineReadOutcome::KwpFaults(faults) = decode_response(
        &transaction,
        &kept(&[Some(block(0x47, 0x04)), Some(block(0x11, 0x08))]),
    )
    .unwrap() else {
        panic!("the faults of the two blocks");
    };
    let codes: Vec<String> = faults.iter().map(kwp2000::BlockFault::code).collect();
    assert_eq!(codes, ["DTC_12", "DTC_13"]);
    // The module's refusal is its own word, and silence is silence.
    assert!(matches!(
        decode_response(&transaction, &kept(&[Some(message(&[0x7F, 0x21, 0x11]))])),
        Ok(KlineReadOutcome::KwpNegative { code: 0x11, .. })
    ));
    assert!(matches!(
        decode_response(&transaction, &kept(&[None])),
        Err(DecodeError::NoAnswer)
    ));
}

/// Where no pin is stated SDD opens DS2 on pin 8 and KWP2000 on pin 7, and
/// the record stands on that and not on an assumption of ours
/// (ADR-0029, amendment of 2026-12-19).
#[test]
fn the_lines_are_the_ones_sdd_opens() {
    let store = store();
    let line = |bus: &str| {
        let route = store
            .get_record(&format!("kline-{bus}-route"))
            .expect("the pin of a bus with none stated");
        let backend = store
            .get_record(&format!("kline-{bus}-backend"))
            .expect("the route that carries it");
        assert_eq!(
            route.validation_state,
            knowledge::ValidationState::SourceBacked
        );
        let knowledge::KnowledgeValue::NetworkRoute { pins, .. } = &route.value else {
            panic!("{bus}: {:?}", route.value);
        };
        let knowledge::KnowledgeValue::BackendRoute { route_id, .. } = &backend.value else {
            panic!("{bus}: {:?}", backend.value);
        };
        (pins.clone(), route_id.clone())
    };
    assert_eq!(line("ds2"), (vec![8], "k-line-8".to_string()));
    assert_eq!(line("kw2000star"), (vec![7], "k-line-7".to_string()));
}

/// ADR-0036, stage 2 step 1: the DS2 clear compiles on the line the read
/// uses, framed as the protocol frames a command, with a class the read
/// path refuses; the module's acceptance and its refusal read as such, and
/// silence is no answer.
#[test]
fn a_ds2_clear_prepares_as_a_service_on_the_line_the_read_uses() {
    let service = prepare_kline_service(
        &resolved("DS2MOD", ds2::FAULT_MEMORY_CAPABILITY),
        ServiceKlineIntent::Ds2ClearFaultMemory {
            target: ds2_target(),
        },
    )
    .expect("the clear prepares from the fault memory's plan");
    let transaction = service.transaction();
    assert_eq!(
        transaction.safety_class(),
        TransactionSafetyClass::ServiceRoutine
    );
    assert_eq!(transaction.encoded_payload(), [0x72, 0x04, 0x05, 0x73]);
    assert_eq!(transaction.capability_id(), DTC_CLEAR_SERVICE_CAPABILITY);
    assert_eq!(transaction.node_address(), 0x72);
    assert_eq!(transaction.backend_route(), "k-line-7");
    assert_eq!(service.operation(), DTC_CLEAR_OPERATION);

    let accepted = on_the_wire(transaction.encoded_payload(), &ds2_reply(0x72, &[]));
    assert_eq!(
        decode_service_response(&service, &accepted).unwrap(),
        KlineServiceOutcome::Ds2Cleared { node_address: 0x72 }
    );
    let mut refusal = vec![0x72, 0x04, 0xA1];
    refusal.push(ds2::xor_checksum(&refusal));
    let refused = on_the_wire(transaction.encoded_payload(), &refusal);
    assert_eq!(
        decode_service_response(&service, &refused).unwrap(),
        KlineServiceOutcome::Ds2NotAccepted {
            node_address: 0x72,
            status: 0xA1
        }
    );
    assert!(matches!(
        decode_service_response(&service, transaction.encoded_payload()),
        Err(DecodeError::NoAnswer)
    ));
}
