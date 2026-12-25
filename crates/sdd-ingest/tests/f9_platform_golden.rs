//! F9 golden tests for SDD platform documents.
//!
//! The load-bearing test is that programming-session addressing never enters the
//! knowledge base. A route that exists there is a route something can be built
//! on, so software-download addressing is not ingested at all rather than
//! recorded and trusted to be ignored.

use knowledge::{
    sha256_bytes, CanIdFormat, ClaimKey, ContentFingerprint, DimensionConstraint, EntityKind,
    EvidenceClass, KnowledgeQuery, KnowledgeStore, KnowledgeValue, RedistributionStatus, SourceId,
    SourceRecord, SourceType, ValidationState, YearConstraint,
};
use sdd_ingest::{
    BatteryFormatting, ModelYearTimeline, PlatformAdapter, CONNECT_METHOD_CLAIM, FITMENT_CLAIM,
    FITMENT_CONDITION_CLAIM, GATEWAY_CLAIM, NETWORK_CLAIM, PARAMETER_TEXT_NAMESPACE,
};

const FIXTURE: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_platform.xml");
/// A document that declares one acronym several times, each under its own
/// `<qualifier>`, which is how SDD says the same module sits at a different
/// address depending on the engine, the build year or the market.
const QUALIFIED: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_platform_qualified.xml");

fn source(source_type: SourceType) -> SourceRecord {
    SourceRecord {
        id: SourceId::new("f9-plat").unwrap(),
        title: "F9 platform fixture".into(),
        source_type,
        origin: "F9 golden test".into(),
        source_locator: "fixtures/knowledge/synthetic/f9_platform.xml".into(),
        content_fingerprint: source_type
            .is_real_evidence()
            .then(|| ContentFingerprint::sha256(sha256_bytes(FIXTURE.as_bytes())).unwrap()),
        acquired_on: None,
        declared_vehicle_programs: vec![],
        provenance: "Synthetic fixture reproducing the SDD element shape only".into(),
        redistribution_status: RedistributionStatus::Permitted,
        notes: None,
    }
}

fn ingest(source_type: SourceType) -> KnowledgeStore {
    let adapter = PlatformAdapter::new(source(source_type)).unwrap();
    let mut store = KnowledgeStore::new();
    store.ingest(&adapter, FIXTURE).unwrap();
    store
}

fn reject(input: &str) -> String {
    let adapter = PlatformAdapter::new(source(SourceType::Documented)).unwrap();
    let mut store = KnowledgeStore::new();
    let error = store
        .ingest(&adapter, input)
        .expect_err("input must be rejected");
    assert_eq!(store.sources().iter().count(), 0, "no partial write");
    error.to_string()
}

#[test]
fn programming_session_addressing_never_enters_the_knowledge_base() {
    let store = ingest(SourceType::Documented);
    let all = store.query(&KnowledgeQuery::default().include_indeterminate(true));

    // The fixture declares 0x111 and 0x222 for the programming session and
    // 0x333/0x33B for a module that has no diagnostic pair at all. None of them
    // may appear anywhere.
    for entry in &all.records {
        if let KnowledgeValue::DiagnosticAddressing {
            request_id,
            response_id,
            ..
        } = &entry.record.value
        {
            for forbidden in [0x111, 0x222, 0x333, 0x33B] {
                assert_ne!(*request_id, Some(forbidden), "{}", entry.record.id);
                assert_ne!(*response_id, Some(forbidden), "{}", entry.record.id);
            }
        }
    }

    // A module with only programming addresses yields no claim at all.
    assert!(store
        .get_record("f9-plat.module.PROGONLY.addressing")
        .is_none());
}

#[test]
fn a_module_carries_its_diagnostic_route_and_its_bus() {
    let store = ingest(SourceType::Documented);

    let record = store
        .get_record("f9-plat.module.SYNTHMOD.addressing")
        .unwrap();
    assert_eq!(record.entity.kind, EntityKind::EcuFamily);
    assert_eq!(record.entity.id, "SYNTHMOD");
    let KnowledgeValue::DiagnosticAddressing {
        request_id,
        response_id,
        can_id_format,
        addressing_mode,
        functional_request_id,
    } = &record.value
    else {
        panic!("expected diagnostic addressing");
    };
    assert_eq!(*request_id, Some(0x7E0));
    assert_eq!(*response_id, Some(0x7E8));
    // Width and mode come from the bus the module sits on, not from the module.
    assert_eq!(*can_id_format, Some(CanIdFormat::Standard11Bit));
    assert_eq!(addressing_mode.as_deref(), Some("normal"));
    // The platform states no functional address, so none is invented.
    assert_eq!(*functional_request_id, None);

    let network = store.get_record("f9-plat.module.SYNTHMOD.network").unwrap();
    assert_eq!(
        network.key,
        ClaimKey::Custom {
            name: NETWORK_CLAIM.into()
        }
    );
    assert_eq!(
        network.value,
        KnowledgeValue::Text {
            value: "CAN_HS".into()
        }
    );

    // The module's <fitment> is recorded verbatim, as SDD's screen reads it.
    let fitment = |id: &str| store.get_record(id).map(|record| record.value.clone());
    assert_eq!(
        fitment("f9-plat.module.SYNTHMOD.fitment"),
        Some(KnowledgeValue::Text {
            value: "mandatory".into()
        })
    );
    assert_eq!(
        store
            .get_record("f9-plat.module.OTHERMOD.fitment")
            .map(|record| (record.key.clone(), record.value.clone())),
        Some((
            ClaimKey::Custom {
                name: FITMENT_CLAIM.into()
            },
            KnowledgeValue::Text {
                value: "optional".into()
            }
        ))
    );

    // Which car has the optional module, the platform does not say here.
    assert!(store
        .get_record("f9-plat.module.OTHERMOD.fitment_condition")
        .is_none());

    // The module SDD connects OTHERMOD through before reading it, and the
    // method: recorded as text, never run. SYNTHMOD needs none.
    assert_eq!(
        store
            .get_record("f9-plat.module.OTHERMOD.connect")
            .map(|record| (record.key.clone(), record.value.clone())),
        Some((
            ClaimKey::Custom {
                name: CONNECT_METHOD_CLAIM.into()
            },
            KnowledgeValue::Text {
                value: "module=SYNTHMOD_SYSTEM_A;method=OTHERMOD_CONNECT_01".into()
            }
        ))
    );
    assert!(store
        .get_record("f9-plat.module.SYNTHMOD.connect")
        .is_none());

    // A module on the slower bus inherits that bus's width, not the first one's.
    let other = store
        .get_record("f9-plat.module.OTHERMOD.addressing")
        .unwrap();
    let KnowledgeValue::DiagnosticAddressing { can_id_format, .. } = &other.value else {
        panic!("expected diagnostic addressing");
    };
    assert_eq!(*can_id_format, Some(CanIdFormat::Extended29Bit));
}

/// On which car SDD fits an optional module, in the words of the car's own
/// configuration (ADR-0046, amended 2026-12-25): recorded as stated, without
/// the stray space SDD writes before a value. One that names no value is no
/// condition anybody could read, and the document is refused.
#[test]
fn an_optional_module_is_recorded_with_the_configuration_it_is_fitted_on() {
    let name = "OTHERMOD_SYSTEM_A</module_code_name>";
    let with = |condition: &str| FIXTURE.replace(name, &format!("{name}{condition}"));
    let platform = with(r#"<CCF_qualifier type="CM_QUAL_SYNTH_TV" value=" VAL_SYNTH_TV"/>"#);
    let mut store = KnowledgeStore::new();
    store
        .ingest(
            &PlatformAdapter::new(source(SourceType::Documented)).unwrap(),
            &platform,
        )
        .unwrap();
    let condition = store
        .get_record("f9-plat.module.OTHERMOD.fitment_condition")
        .expect("the condition is recorded");
    let fitment = store.get_record("f9-plat.module.OTHERMOD.fitment").unwrap();
    assert_eq!(
        (&condition.key, &condition.value),
        (
            &ClaimKey::Custom {
                name: FITMENT_CONDITION_CLAIM.into()
            },
            &KnowledgeValue::Text {
                value: "when=CM_QUAL_SYNTH_TV=VAL_SYNTH_TV".into()
            }
        )
    );
    assert_eq!(
        (&condition.entity, &condition.applicability),
        (&fitment.entity, &fitment.applicability)
    );
    assert!(reject(&with(r#"<CCF_qualifier type="CM_QUAL_SYNTH_TV"/>"#)).contains("value"));
}

#[test]
fn buses_are_recorded_with_their_rate_but_never_with_assumed_pins() {
    let store = ingest(SourceType::Documented);

    let fast = store.get_record("f9-plat.network.CAN_HS").unwrap();
    assert_eq!(fast.entity.kind, EntityKind::NetworkRoute);
    assert_eq!(fast.entity.id, "SYNTHA-CAN_HS");
    let KnowledgeValue::NetworkRoute {
        logical_name,
        bitrate_bps,
        connector,
        pins,
    } = &fast.value
    else {
        panic!("expected a network route");
    };
    assert_eq!(logical_name, "CAN_HS");
    // SDD states kbit/s; the record holds bit/s.
    assert_eq!(*bitrate_bps, Some(500_000));
    // The platform never states J1962 pins, so none are fabricated.
    assert!(pins.is_empty());
    assert_eq!(*connector, None);

    let slow = store.get_record("f9-plat.network.CAN_MS").unwrap();
    let KnowledgeValue::NetworkRoute { bitrate_bps, .. } = &slow.value else {
        panic!("expected a network route");
    };
    assert_eq!(*bitrate_bps, Some(125_000));
}

#[test]
fn the_program_and_marker_come_from_the_document_not_the_file_name() {
    let store = ingest(SourceType::Documented);
    let record = store
        .get_record("f9-plat.module.SYNTHMOD.addressing")
        .unwrap();

    assert_eq!(
        record.applicability.vehicle_program,
        DimensionConstraint::one_of(["SYNTHA".to_string()]).unwrap()
    );
    // Without a timeline the marker is kept and no year is claimed.
    assert_eq!(record.applicability.model_year, YearConstraint::Unknown);
    assert_eq!(
        record
            .applicability
            .other
            .get(sdd_ingest::YEAR_BREAKPOINT_DIMENSION),
        Some(&DimensionConstraint::one_of(["MY10".to_string()]).unwrap())
    );

    // A document naming more than one program would make every claim in it
    // ambiguous, so it is refused rather than resolved arbitrarily.
    let ambiguous = FIXTURE.replace(
        "<qualifier model=\"SYNTHA\" year=\"MY10\"/>",
        "<qualifier model=\"SYNTHA\" year=\"MY10\"/><qualifier model=\"SYNTHB\" year=\"MY10\"/>",
    );
    assert!(reject(&ambiguous).contains("exactly one program"));
}

#[test]
fn opting_in_derives_the_year_range_for_every_claim() {
    let mut timeline = ModelYearTimeline::new();
    for marker in ["MY08", "MY10", "MY12"] {
        timeline.observe("SYNTHA", marker).unwrap();
    }
    let adapter = PlatformAdapter::new(source(SourceType::Documented))
        .unwrap()
        .with_timeline(timeline);
    let mut store = KnowledgeStore::new();
    store.ingest(&adapter, FIXTURE).unwrap();

    assert_eq!(
        store
            .get_record("f9-plat.module.SYNTHMOD.addressing")
            .unwrap()
            .applicability
            .model_year,
        YearConstraint::Range {
            model_year_from: Some(2010),
            model_year_to: Some(2011)
        }
    );
}

#[test]
fn malformed_documents_are_rejected_and_classification_follows_the_source() {
    assert!(reject("<other><platform/></other>").contains("expected a <platform> root"));

    let bad_width = FIXTURE.replace("<identifier>11</identifier>", "<identifier>7</identifier>");
    assert!(reject(&bad_width).contains("unsupported identifier width"));

    let bad_address = FIXTURE.replace(">0x7E0<", ">not-a-number<");
    assert!(reject(&bad_address).contains("not a usable identifier"));

    let synthetic = ingest(SourceType::Synthetic);
    assert_eq!(
        synthetic
            .get_record("f9-plat.module.SYNTHMOD.addressing")
            .unwrap()
            .validation_state,
        ValidationState::Unverified
    );
    assert_eq!(
        synthetic
            .trace_back("f9-plat.module.SYNTHMOD.addressing")
            .unwrap()[0]
            .evidence
            .evidence_class,
        Some(EvidenceClass::SyntheticTest)
    );
}

#[test]
fn a_bus_records_the_application_protocol_it_declares() {
    let store = ingest(SourceType::Documented);

    // F6 needs the application protocol, and the platform is the only place in
    // the corpus that states it.
    let protocol = store.get_record("f9-plat.network.CAN_HS.protocol").unwrap();
    assert_eq!(
        protocol.value,
        KnowledgeValue::ProtocolFamily {
            name: "ISO14229".into()
        }
    );
    assert_eq!(protocol.key, ClaimKey::UsesProtocolFamily);

    // A bus that declares none gets no claim rather than an assumed default.
    assert!(store
        .get_record("f9-plat.network.CAN_MS.protocol")
        .is_none());
}

#[test]
fn connector_pins_are_recorded_as_listed_and_not_assigned_to_buses() {
    let store = ingest(SourceType::Documented);

    let connector = store.get_record("f9-plat.connector").unwrap();
    let KnowledgeValue::NetworkRoute {
        logical_name,
        connector: name,
        pins,
        bitrate_bps,
    } = &connector.value
    else {
        panic!("expected a network route");
    };
    assert_eq!(logical_name, "J1962");
    assert_eq!(name.as_deref(), Some("J1962"));
    assert_eq!(pins, &vec![5, 6, 7, 8, 14]);
    // A connector has no bit rate of its own.
    assert_eq!(*bitrate_bps, None);

    // The pin names imply which bus each belongs to, but implying is not
    // stating, so the CAN bus records still carry no pins. A K-line bus that
    // states its connection by name is the one exception (ADR-0029, below).
    let bus = store.get_record("f9-plat.network.CAN_HS").unwrap();
    let KnowledgeValue::NetworkRoute { pins, .. } = &bus.value else {
        panic!("expected a network route");
    };
    assert!(pins.is_empty());
}

/// ADR-0029: a K-line bus states what a CAN bus never does — its pin, its
/// baud rate, its byte framing and its wake-up — and those statements are
/// recorded on the bus's own name, where the resolver looks for a physical
/// route. A module on it gets its one-byte node address as its addressing
/// under a mode no CAN path accepts. Only a protocol this product speaks
/// earns read-only capabilities; one it merely names earns none.
#[test]
fn k_line_buses_carry_pin_rate_framing_and_wakeup_and_their_modules_a_node_address() {
    let store = ingest(SourceType::Documented);
    let all = store.query(&KnowledgeQuery::default().include_indeterminate(true));

    // The pinned bus, on its own name.
    let pinned = store.get_record("f9-plat.iso.DS2_PIN7.route").unwrap();
    assert_eq!(pinned.entity.id, "DS2_PIN7");
    assert_eq!(
        pinned.value,
        KnowledgeValue::NetworkRoute {
            logical_name: "DS2_PIN7".into(),
            connector: Some("J1962".into()),
            pins: vec![7],
            bitrate_bps: Some(9600),
        }
    );
    let settings = store.get_record("f9-plat.iso.DS2_PIN7.settings").unwrap();
    assert_eq!(
        settings.value,
        KnowledgeValue::Text {
            value: "data_bits=8;parity=even;stop_bits=1".into()
        }
    );
    let wakeup = store.get_record("f9-plat.iso.DS2_PIN7.wakeup").unwrap();
    assert_eq!(
        wakeup.value,
        KnowledgeValue::Text {
            value: "bmw_ds2".into()
        }
    );
    // The bus that states no pin gets no pin and no connector: nothing is
    // assumed; its rate and framing are still its own.
    let unpinned = store.get_record("f9-plat.iso.KW2000STAR.route").unwrap();
    assert_eq!(
        unpinned.value,
        KnowledgeValue::NetworkRoute {
            logical_name: "KW2000STAR".into(),
            connector: None,
            pins: vec![],
            bitrate_bps: Some(9600),
        }
    );

    // The DS2 module: its node address in both fields, under the K-line mode.
    let ds2 = store
        .get_record("f9-plat.module.DS2MOD.node_address")
        .unwrap();
    assert_eq!(
        ds2.value,
        KnowledgeValue::DiagnosticAddressing {
            request_id: Some(0x72),
            response_id: Some(0x72),
            functional_request_id: None,
            can_id_format: None,
            addressing_mode: Some("iso9141_node".into()),
        }
    );
    // The physical address text is still there beside it, as for every
    // physically addressed module.
    assert!(store
        .get_record("f9-plat.module.DS2MOD.physical_address")
        .is_some());
    // No CAN identifier was invented for it.
    assert!(store
        .get_record("f9-plat.module.DS2MOD.addressing")
        .is_none());

    let capabilities = |family: &str| -> Vec<String> {
        let mut found: Vec<String> = all
            .records
            .iter()
            .filter(|resolved| {
                resolved.record.entity.kind == EntityKind::EcuFamily
                    && resolved.record.entity.id == family
            })
            .filter_map(|resolved| match &resolved.record.value {
                KnowledgeValue::Capability {
                    name,
                    supported: true,
                    ..
                } => Some(name.clone()),
                _ => None,
            })
            .collect();
        found.sort();
        found
    };
    assert_eq!(
        capabilities("DS2MOD"),
        vec![
            "ds2.ecu_identification.read_only".to_string(),
            "ds2.fault_memory.read_only".to_string()
        ]
    );
    // KWP2000* is named on its module and not spoken: no capability.
    assert!(capabilities("STARMOD").is_empty());
    let star_protocol = store.get_record("f9-plat.module.STARMOD.protocol").unwrap();
    assert_eq!(
        star_protocol.value,
        KnowledgeValue::ProtocolFamily {
            name: "KW2000STAR".into()
        }
    );
    assert!(store
        .get_record("f9-plat.module.STARMOD.node_address")
        .is_some());
    // Every K-line capability is read-only, like every other.
    for resolved in &all.records {
        if let KnowledgeValue::Capability { safety_class, .. } = &resolved.record.value {
            assert_eq!(
                *safety_class,
                Some(knowledge::DiagnosticSafetyClass::ReadOnly)
            );
        }
    }
}

#[test]
fn a_module_carries_its_bus_and_protocol_as_its_own_claims() {
    // ADR-0013: the resolver relates a module only to claims that mention it,
    // so the bus facts SDD states once per network are recorded per module.
    let store = ingest(SourceType::Documented);

    let bus = store.get_record("f9-plat.module.SYNTHMOD.bus").unwrap();
    assert_eq!(bus.entity.kind, EntityKind::EcuFamily);
    assert_eq!(bus.entity.id, "SYNTHMOD");
    assert_eq!(bus.key, ClaimKey::NetworkRoute);
    assert_eq!(
        bus.value,
        KnowledgeValue::NetworkRoute {
            logical_name: "CAN_HS".into(),
            connector: None,
            pins: vec![],
            bitrate_bps: None,
        }
    );
    // The evidence cites both the module's network and the network itself.
    let trace = &store.trace_back("f9-plat.module.SYNTHMOD.bus").unwrap()[0];
    assert!(trace
        .evidence
        .locator
        .description
        .contains("@acronym='SYNTHMOD'"));
    assert!(trace
        .evidence
        .locator
        .description
        .contains("@net_id='CAN_HS'"));

    let protocol = store
        .get_record("f9-plat.module.SYNTHMOD.protocol")
        .unwrap();
    assert_eq!(protocol.entity.id, "SYNTHMOD");
    assert_eq!(
        protocol.value,
        KnowledgeValue::ProtocolFamily {
            name: "ISO14229".into()
        }
    );

    // A module on a bus that declares no protocol gets its bus but no
    // protocol claim, rather than an assumed one. The rate is the route's.
    let other = store.get_record("f9-plat.module.OTHERMOD.bus").unwrap();
    let KnowledgeValue::NetworkRoute { bitrate_bps, .. } = &other.value else {
        panic!("expected a network route");
    };
    assert_eq!(*bitrate_bps, None);
    assert!(store
        .get_record("f9-plat.module.OTHERMOD.protocol")
        .is_none());
}

#[test]
fn uds_read_capabilities_follow_the_declared_diagnostic_protocol() {
    let store = ingest(SourceType::Documented);

    for (suffix, name) in [
        (
            "read_data_by_identifier",
            sdd_ingest::UDS_READ_DATA_BY_IDENTIFIER_CAPABILITY,
        ),
        (
            "read_dtc_information",
            sdd_ingest::UDS_READ_DTC_INFORMATION_CAPABILITY,
        ),
    ] {
        let record = store
            .get_record(&format!("f9-plat.module.SYNTHMOD.capability.{suffix}"))
            .unwrap();
        assert_eq!(record.entity.id, "SYNTHMOD");
        assert_eq!(
            record.key,
            ClaimKey::SupportsCapability {
                capability: name.into()
            }
        );
        assert_eq!(
            record.value,
            KnowledgeValue::Capability {
                name: name.into(),
                supported: true,
                safety_class: Some(knowledge::DiagnosticSafetyClass::ReadOnly),
            }
        );
        // No protocol declared for OTHERMOD's bus, so no capability is claimed.
        assert!(store
            .get_record(&format!("f9-plat.module.OTHERMOD.capability.{suffix}"))
            .is_none());
    }
}

#[test]
fn a_physically_addressed_module_is_recorded_without_can_identifiers() {
    // Older platforms and gatewayed sub-networks give a node address and an
    // addressing scheme instead of CAN identifiers. The module is recorded so
    // it is seen; no identifier is derived, so it cannot be routed yet.
    let store = ingest(SourceType::Documented);

    assert!(store
        .get_record("f9-plat.module.LEGACYMOD.addressing")
        .is_none());
    let physical = store
        .get_record("f9-plat.module.LEGACYMOD.physical_address")
        .unwrap();
    assert_eq!(physical.entity.kind, EntityKind::EcuFamily);
    assert_eq!(physical.entity.id, "LEGACYMOD");
    assert_eq!(
        physical.key,
        ClaimKey::Custom {
            name: sdd_ingest::PHYSICAL_ADDRESS_CLAIM.into()
        }
    );
    assert_eq!(
        physical.value,
        KnowledgeValue::Text {
            value: "0x10".into()
        }
    );
    // Its bus is still stated, so a survey can place it and say why it is out
    // of reach.
    assert!(store
        .get_record("f9-plat.module.LEGACYMOD.network")
        .is_some());
    assert!(store.get_record("f9-plat.module.LEGACYMOD.bus").is_some());
}

const ISO15765_MANIFEST: &str =
    include_str!("../../../fixtures/knowledge/documented/iso15765_normal_fixed_addressing.json");
const TESTER_ADDRESS_MANIFEST: &str =
    include_str!("../../../fixtures/knowledge/documented/normal_fixed_tester_address.json");

const NETWORK_ADDRESSED_MANIFEST: &str = include_str!(
    "../../../fixtures/knowledge/documented/mongoose_jlr_network_addressed_routes.json"
);

/// ADR-0039, decision 6: a physical address in the 11-bit identifier range
/// on a normal 11-bit bus is derived, on request only, to the request
/// identifier and the response eight above it - a hypothesis citing the
/// measured convention, Unverified until the module answers.
#[test]
fn eleven_bit_identifiers_are_derived_from_a_physical_address_only_on_request() {
    use knowledge::JsonManifestAdapter;
    use sdd_ingest::ELEVEN_BIT_RESPONSE_OFFSET_EVIDENCE;

    let plain = ingest(SourceType::Documented);
    assert!(plain
        .get_record("f9-plat.module.TVPHYS.addressing")
        .is_none());
    assert!(plain
        .get_record("f9-plat.module.TVPHYS.physical_address")
        .is_some());

    let adapter = PlatformAdapter::new(source(SourceType::Documented))
        .unwrap()
        .with_derived_eleven_bit_identifiers();
    // The evidence it cites must be in the store first.
    let mut without = KnowledgeStore::new();
    assert!(without.ingest(&adapter, FIXTURE).is_err());

    let mut store = KnowledgeStore::new();
    store
        .ingest(&JsonManifestAdapter, NETWORK_ADDRESSED_MANIFEST)
        .unwrap();
    store.ingest(&adapter, FIXTURE).unwrap();
    let derived = store
        .get_record("f9-plat.module.TVPHYS.addressing")
        .expect("derived addressing");
    assert_eq!(
        derived.value,
        KnowledgeValue::DiagnosticAddressing {
            request_id: Some(0x781),
            response_id: Some(0x789),
            functional_request_id: None,
            can_id_format: Some(CanIdFormat::Standard11Bit),
            addressing_mode: Some("normal".into()),
        }
    );
    assert_eq!(derived.validation_state, ValidationState::Unverified);
    let cited: Vec<&str> = derived
        .evidence_ids
        .iter()
        .map(|id| id.0.as_str())
        .collect();
    assert!(cited.contains(&"f9-plat.ev.f9-plat.module.TVPHYS.physical_address"));
    // A module with a declared pair is not touched by the rule.
    let declared = store.get_record("f9-plat.module.TVMOD.addressing").unwrap();
    assert_eq!(declared.validation_state, ValidationState::SourceBacked);
    assert!(cited.contains(&ELEVEN_BIT_RESPONSE_OFFSET_EVIDENCE));
    // A one-byte address on an 11-bit bus is a node address, not an
    // identifier: not derived. A 29-bit normal_fixed bus is ADR-0017's.
    assert!(store
        .get_record("f9-plat.module.LEGACYMOD.addressing")
        .is_none());
    assert!(store
        .get_record("f9-plat.module.FIXEDMOD.addressing")
        .is_none());
}

#[test]
fn normal_fixed_identifiers_are_derived_only_on_request_and_stay_unverified() {
    use knowledge::JsonManifestAdapter;
    use sdd_ingest::{ISO15765_NORMAL_FIXED_LAYOUT_EVIDENCE, NORMAL_FIXED_TESTER_ADDRESS_EVIDENCE};

    // Without the request: the physical address text and no identifiers.
    let plain = ingest(SourceType::Documented);
    assert!(plain
        .get_record("f9-plat.module.FIXEDMOD.physical_address")
        .is_some());
    assert!(plain
        .get_record("f9-plat.module.FIXEDMOD.addressing")
        .is_none());

    // With the request, the built-in manifests must be there to cite.
    let adapter = PlatformAdapter::new(source(SourceType::Documented))
        .unwrap()
        .with_derived_normal_fixed_identifiers();
    let mut without = KnowledgeStore::new();
    assert!(without.ingest(&adapter, FIXTURE).is_err());

    let mut store = KnowledgeStore::new();
    for text in [ISO15765_MANIFEST, TESTER_ADDRESS_MANIFEST] {
        store.ingest(&JsonManifestAdapter, text).unwrap();
    }
    store.ingest(&adapter, FIXTURE).unwrap();
    let derived = store
        .get_record("f9-plat.module.FIXEDMOD.addressing")
        .expect("derived addressing");
    assert_eq!(
        derived.value,
        KnowledgeValue::DiagnosticAddressing {
            request_id: Some(0x18DA_60F1),
            response_id: Some(0x18DA_F160),
            functional_request_id: None,
            can_id_format: Some(CanIdFormat::Extended29Bit),
            addressing_mode: Some("normal_fixed".into()),
        }
    );
    assert_eq!(derived.validation_state, ValidationState::Unverified);
    let cited: Vec<&str> = derived
        .evidence_ids
        .iter()
        .map(|id| id.0.as_str())
        .collect();
    assert!(cited.contains(&"f9-plat.ev.f9-plat.module.FIXEDMOD.physical_address"));
    assert!(cited.contains(&ISO15765_NORMAL_FIXED_LAYOUT_EVIDENCE));
    assert!(cited.contains(&NORMAL_FIXED_TESTER_ADDRESS_EVIDENCE));

    // A physically addressed module on a normal 11-bit bus is not derived.
    assert!(store
        .get_record("f9-plat.module.LEGACYMOD.addressing")
        .is_none());
    // Records that cite only the platform's own evidence keep the source state.
    assert_eq!(
        store
            .get_record("f9-plat.module.FIXEDMOD.physical_address")
            .unwrap()
            .validation_state,
        ValidationState::SourceBacked
    );
}

/// A qualified module keeps every address the document gives it, and the
/// described car chooses between them.
///
/// Before 2026-09-09 the record id held no qualifier and the applicability
/// carried none, so two rows for one acronym collided and only the last
/// address in the document survived. On an X250 of 2010 that cost the
/// instrument cluster and the parking-brake module their address on the V6
/// and the 4.2 V8; on L405 and L494 it cost the ABS module its address on
/// cars built in 2014. The cross-check recorded in `docs/evidence/` found it.
#[test]
fn a_module_qualified_by_engine_build_or_market_keeps_every_address() {
    let adapter = PlatformAdapter::new(SourceRecord {
        id: SourceId::new("f9-qual").unwrap(),
        source_locator: "fixtures/knowledge/synthetic/f9_platform_qualified.xml".into(),
        content_fingerprint: Some(
            ContentFingerprint::sha256(sha256_bytes(QUALIFIED.as_bytes())).unwrap(),
        ),
        ..source(SourceType::Documented)
    })
    .unwrap();
    let mut store = KnowledgeStore::new();
    store.ingest(&adapter, QUALIFIED).unwrap();

    fn address_for(
        store: &KnowledgeStore,
        family: &str,
        powertrain: Option<&str>,
        variant: Option<&str>,
        market: Option<&str>,
        other: &[(&str, &str)],
    ) -> Vec<(Option<u32>, Option<u32>)> {
        let context = knowledge::VehicleContext {
            vehicle_program: Some("SYNTHQ".into()),
            model_year: None,
            powertrain: powertrain.map(str::to_string),
            variant: variant.map(str::to_string),
            market: market.map(str::to_string),
            // The document qualifies every claim by its own marker, so a car
            // that does not state one is not this car.
            other: std::iter::once(("sdd_year_breakpoint".to_string(), "MY10".to_string()))
                .chain(
                    other
                        .iter()
                        .map(|(key, value)| (key.to_string(), value.to_string())),
                )
                .collect(),
            ..knowledge::VehicleContext::default()
        };
        let result = store.query(
            // Indeterminate is included because this fixture has no
            // timeline, so the model year stays unknown; a row for the wrong
            // engine is still refused, which is what is being tested.
            &KnowledgeQuery::for_vehicle(context)
                .with_ecu_family(family)
                .include_indeterminate(true),
        );
        result
            .records
            .iter()
            .filter(|resolved| resolved.record.key == ClaimKey::DiagnosticAddressing)
            .map(|resolved| match &resolved.record.value {
                KnowledgeValue::DiagnosticAddressing {
                    request_id,
                    response_id,
                    ..
                } => (*request_id, *response_id),
                other => panic!("addressing expected, found {other:?}"),
            })
            .collect()
    }

    // The engine decides. Each car gets one address, and it is its own.
    assert_eq!(
        address_for(&store, "QUALMOD", Some("SMALLENGINE"), None, None, &[]),
        vec![(Some(0x7B2), Some(0x7BA))]
    );
    assert_eq!(
        address_for(
            &store,
            "QUALMOD",
            Some("BIGENGINE"),
            Some("5L"),
            Some("VAL_SYNTH_USA"),
            &[]
        ),
        vec![(Some(0x720), Some(0x728))]
    );
    // The bigger engine outside that market, or of another displacement,
    // matches nothing rather than borrowing the other engine's address.
    assert!(address_for(
        &store,
        "QUALMOD",
        Some("BIGENGINE"),
        Some("5L"),
        Some("VAL_SYNTH_ROW"),
        &[]
    )
    .is_empty());
    assert!(address_for(
        &store,
        "QUALMOD",
        Some("BIGENGINE"),
        Some("4_2L"),
        Some("VAL_SYNTH_USA"),
        &[]
    )
    .is_empty());

    // A test SDD has no dimension for keeps SDD's own name, and still selects.
    assert_eq!(
        address_for(
            &store,
            "BUILDMOD",
            None,
            None,
            None,
            &[("sdd_qual_cm_qual_synth_build", "VAL_SYNTH_2014")]
        ),
        vec![(Some(0x760), Some(0x768))]
    );
    assert_eq!(
        address_for(
            &store,
            "BUILDMOD",
            None,
            None,
            None,
            &[("sdd_qual_cm_qual_synth_build", "VAL_SYNTH_2015")]
        ),
        vec![(Some(0x7E6), Some(0x7EE))]
    );

    // A module with no test of its own keeps the id it always had: the fix
    // must not move the unqualified majority.
    let plain = store
        .get_record("f9-qual.module.PLAINMOD.addressing")
        .unwrap();
    assert_eq!(plain.applicability.powertrain, DimensionConstraint::Any);
    assert!(store
        .get_record("f9-qual.module.PLAINMOD.network")
        .is_some());
}

/// ADR-0027: a module's identification identifiers are recorded in the DID
/// catalogue's own shape, from the sets the platform names for it — and
/// only those. The NET set's non-identification members, a member read with
/// another service, a set the document never defines, and a module without a
/// diagnostic address all yield nothing.
#[test]
fn identification_identifiers_are_recorded_per_module_in_the_catalogue_shape() {
    let store = ingest(SourceType::Documented);
    let all = store.query(&KnowledgeQuery::default().include_indeterminate(true));

    /// identifier, parameter name, encoding, the set's own qualifiers.
    type Row = (String, String, Option<String>, Vec<(String, String)>);
    fn identification(all: &knowledge::KnowledgeQueryResult, family: &str) -> Vec<Row> {
        let mut rows: Vec<_> = all
            .records
            .iter()
            .filter(|resolved| {
                resolved.record.entity.kind == EntityKind::IdentifierParameter
                    // The battery parameters of ADR-0030 share the entity
                    // kind and the module; this list is the identification.
                    && resolved.record.id.contains(".identification.")
                    && resolved.record.applicability.ecu_family
                        == DimensionConstraint::one_of([family.to_string()]).unwrap()
            })
            .map(|resolved| {
                let (identifier, encoding) = match &resolved.record.value {
                    KnowledgeValue::IdentifierDefinition {
                        identifier,
                        encoding,
                        ..
                    } => (identifier.clone(), encoding.clone()),
                    other => panic!("unexpected value {other:?}"),
                };
                let parameter = match &resolved.record.key {
                    ClaimKey::ParameterDefinition { parameter } => parameter.clone(),
                    other => panic!("unexpected key {other:?}"),
                };
                let quals: Vec<(String, String)> = resolved
                    .record
                    .applicability
                    .other
                    .iter()
                    .filter(|(key, _)| key.starts_with("sdd_qual_"))
                    .map(|(key, value)| {
                        let value = match value {
                            DimensionConstraint::OneOf { values } => values.join("|"),
                            other => format!("{other:?}"),
                        };
                        (key.clone(), value)
                    })
                    .collect();
                (identifier, parameter, encoding, quals)
            })
            .collect();
        rows.sort();
        rows
    }

    let synth = identification(&all, "SYNTHMOD");
    let identifiers: Vec<&str> = synth.iter().map(|row| row.0.as_str()).collect();
    assert_eq!(
        identifiers,
        vec!["0xF111", "0xF124", "0xF125", "0xF188", "0xF188", "0xF188", "0xF18C", "0xF190", "0xF1A0"],
        "NET gives its F1xx members, SWDL its two qualified lists, PDI its two; DD01 and the 0x09 member stay out: {synth:?}"
    );
    for (identifier, parameter, encoding, _) in &synth {
        assert_eq!(
            encoding.as_deref(),
            Some("text=ascii"),
            "{identifier} is a text"
        );
        assert!(!parameter.is_empty());
    }
    // SDD's human text is the parameter's name; the attribute name only
    // when there is no text.
    assert!(synth
        .iter()
        .any(|row| row.0 == "0xF111" && row.1 == "ECU Core Assembly Number"));
    assert!(synth
        .iter()
        .any(|row| row.0 == "0xF1A0" && row.1 == "synth_no_text"));
    // The software list a qualifier chooses is narrowed by that qualifier;
    // the unqualified NET row of the same identifier stays unqualified.
    let f188: Vec<_> = synth.iter().filter(|row| row.0 == "0xF188").collect();
    assert_eq!(f188.len(), 3);
    assert!(
        f188.iter().any(|row| row.3.is_empty()),
        "the NET row carries no set qualifier"
    );
    assert!(f188.iter().any(|row| row.3
        == vec![(
            "sdd_qual_cm_qual_synth_hw".to_string(),
            "VAL_STD".to_string()
        )]));
    assert!(f188.iter().any(|row| row.3
        == vec![(
            "sdd_qual_cm_qual_synth_hw".to_string(),
            "VAL_PLUS".to_string()
        )]));

    // OTHERMOD names the same NET set and an undefined PDI set: the NET
    // identification only.
    let other: Vec<String> = identification(&all, "OTHERMOD")
        .into_iter()
        .map(|row| row.0)
        .collect();
    assert_eq!(other, vec!["0xF111", "0xF188", "0xF190", "0xF1A0"]);

    // A module with no diagnostic address is not seen at all, sets or not.
    assert!(identification(&all, "PROGONLY").is_empty());
    // Every identification record cites this document's own evidence and
    // is documented, like the addressing beside it.
    for resolved in all
        .records
        .iter()
        .filter(|resolved| resolved.record.entity.kind == EntityKind::IdentifierParameter)
    {
        assert_eq!(
            resolved.record.validation_state,
            ValidationState::SourceBacked
        );
        assert!(resolved
            .record
            .evidence_ids
            .iter()
            .all(|id| id.0.starts_with("f9-plat.ev.f9-plat.module.")));
    }
}

/// ADR-0030: the battery monitor's identifiers are recorded per module, from
/// whichever of the module's sets names them, and the rule admits them by
/// identifier *and* by name — so a turbocharger parameter whose name merely
/// contains "charge" is not the battery. Where the exporter has given the
/// adapter SDD's own byte description, the record carries it; where it has
/// not, the platform's own name stands alone and the value is bytes.
#[test]
fn the_battery_monitors_identifiers_are_recorded_for_the_module_that_serves_them() {
    let store = ingest(SourceType::Documented);

    // From the module's own NET set, under its "Additional PIDS".
    let charge = store
        .get_record("f9-plat.module.SYNTHMOD.battery.0x4028.0")
        .expect("the state of charge is recorded for the module that serves it");
    assert_eq!(
        charge.entity,
        knowledge::KnowledgeEntity {
            kind: EntityKind::IdentifierParameter,
            id: "DID-0x4028".into(),
        }
    );
    assert_eq!(
        charge.key,
        ClaimKey::ParameterDefinition {
            parameter: "Vehicle Battery Estimated State of Charge".into(),
        }
    );
    assert_eq!(
        charge.value,
        KnowledgeValue::IdentifierDefinition {
            identifier: "0x4028".into(),
            // Nothing describes these bytes in this ingest, so nothing is
            // invented: the reading will be shown as the bytes it is.
            encoding: None,
            unit: None,
        }
    );
    // Scoped to the module that declares it, not to every module on the car.
    assert_eq!(
        charge.applicability.ecu_family,
        DimensionConstraint::one_of(["SYNTHMOD".to_string()]).unwrap()
    );

    // The drain and the history members of the same set.
    assert!(store
        .get_record("f9-plat.module.SYNTHMOD.battery.0x4025.0")
        .is_some());
    assert!(store
        .get_record("f9-plat.module.SYNTHMOD.battery.0x4020.0")
        .is_some());
    // And the one member of the dedicated BATT set.
    let current = store
        .get_record("f9-plat.module.SYNTHMOD.battery.0x4090.0")
        .expect("the dedicated battery set is read like any other");
    assert_eq!(
        current.key,
        ClaimKey::ParameterDefinition {
            parameter: "Battery current".into(),
        }
    );

    // The one a word match would have let in.
    assert!(
        store
            .get_record("f9-plat.module.SYNTHMOD.battery.0xde05.0")
            .is_none(),
        "a turbocharger parameter is not the battery"
    );
    // OTHERMOD declares the same NET set, so the document says it serves
    // these parameters too, and the record follows the document.
    assert!(store
        .get_record("f9-plat.module.OTHERMOD.battery.0x4028.0")
        .is_some());
    // A module that declares no set at all gets no battery record.
    assert!(store
        .get_record("f9-plat.module.FIXEDMOD.battery.0x4028.0")
        .is_none());
}

/// ADR-0030, amended 2026-12-15: a battery parameter the formatting document
/// does not describe takes its bytes from the index of the same module of
/// the same car; one it does describe keeps that description, and a module
/// or a model year the index is not of takes nothing from it.
#[test]
fn the_modules_own_index_describes_the_battery_values_nothing_else_does() {
    let field = |number: &str, size: u32, resolution: &str, offset: &str, units: &str| {
        format!(
            "<DID><NUMBER>{number}</NUMBER><BYTE_SIZE>{size}</BYTE_SIZE><SUB_FIELD>\
             <LEAST_SIG_BIT>0</LEAST_SIG_BIT><MOST_SIG_BIT>{}</MOST_SIG_BIT><DATA_DEFINITION>\
             <DATA_TYPE>unsigned</DATA_TYPE><NUMERIC_PARAMETERS><RESOLUTION>{resolution}</RESOLUTION>\
             <OFFSET>{offset}</OFFSET><UNITS>{units}</UNITS></NUMERIC_PARAMETERS>\
             </DATA_DEFINITION></SUB_FIELD></DID>",
            size * 8 - 1
        )
    };
    let index = format!(
        "<MDX><ECU_DATA><DATA_IDENTIFIERS>{}{}</DATA_IDENTIFIERS></ECU_DATA></MDX>",
        field("0x4025", 2, "0.5", "-250", "mA"),
        field("0x4028", 1, "3", "7", "wrong"),
    );
    let plain = ingest(SourceType::Documented);
    let charge = plain
        .get_record("f9-plat.module.SYNTHMOD.battery.0x4025.0")
        .unwrap();
    let one = |constraint: &DimensionConstraint| match constraint {
        DimensionConstraint::OneOf { values } => values[0].clone(),
        other => panic!("one value, not {other:?}"),
    };
    let program = one(&charge.applicability.vehicle_program);
    let marker = one(&charge.applicability.other["sdd_year_breakpoint"]);

    let mut formatting = BatteryFormatting::new();
    formatting.insert(
        0x4028,
        "Vehicle battery state of charge  -  Estimated",
        Some("size=1;mask=0xff;scale=1;offset=0;offset_first=true"),
        Some("pct"),
    );
    let encoding_of = |marker: &str, record: &str| {
        let mut layouts = sdd_ingest::ModuleLayouts::new();
        assert_eq!(
            layouts.read(&program, marker, "SYNTHMOD", &index).unwrap(),
            2
        );
        let adapter = PlatformAdapter::new(source(SourceType::Documented))
            .unwrap()
            .with_battery_formatting(std::sync::Arc::new(formatting.clone()))
            .with_module_layouts(std::sync::Arc::new(layouts));
        let mut store = KnowledgeStore::new();
        store.ingest(&adapter, FIXTURE).unwrap();
        match &store.get_record(record).unwrap().value {
            KnowledgeValue::IdentifierDefinition { encoding, unit, .. } => {
                (encoding.clone(), unit.clone())
            }
            other => panic!("an identifier, not {other:?}"),
        }
    };
    assert_eq!(
        encoding_of(&marker, "f9-plat.module.SYNTHMOD.battery.0x4025.0"),
        (
            Some("size=2;mask=0xffff;scale=0.5;offset=-250;offset_first=false".into()),
            Some("mA".into())
        )
    );
    assert_eq!(
        encoding_of(&marker, "f9-plat.module.SYNTHMOD.battery.0x4028.0"),
        (
            Some("size=1;mask=0xff;scale=1;offset=0;offset_first=true".into()),
            Some("pct".into())
        ),
        "what the formatting document describes is not described twice"
    );
    for (marker, record) in [
        (marker.as_str(), "f9-plat.module.OTHERMOD.battery.0x4025.0"),
        ("MY99", "f9-plat.module.SYNTHMOD.battery.0x4025.0"),
    ] {
        assert_eq!(encoding_of(marker, record), (None, None), "{record}");
    }
}

/// The join of ADR-0030: SDD describes the bytes of the state of charge in
/// its DID formatting document and names no module there; the platform
/// document names the module and not the bytes. Given both, the record
/// carries the formatting document's own name, encoding and unit.
#[test]
fn the_byte_description_joins_the_module_that_serves_the_parameter() {
    let mut formatting = BatteryFormatting::new();
    let kept = formatting.insert(
        0x4028,
        "Vehicle battery state of charge  -  Estimated",
        Some("size=1;mask=0xff;converter=CVT_N_PCT_OFF_0_RES_1;scale=1;offset=0;offset_first=true"),
        Some("pct"),
    );
    assert_eq!(kept, Some(0));
    // The same name in SDD's Russian, found by identifier and index — the
    // structure both packs share — never by text (ADR-0034, amended
    // 2026-10-03). A row that is not there, or a language this product
    // knows no pack of, takes nothing.
    assert!(formatting.insert_text(
        0x4028,
        0,
        "rus",
        "Расчетная степень заряженности аккумулятора"
    ));
    assert!(!formatting.insert_text(0x4028, 1, "rus", "Нет такой строки"));
    assert!(!formatting.insert_text(0x4028, 0, "deu", "Ladezustand"));
    assert_eq!(formatting.named_in("rus"), 1);
    // A parameter the rule does not recognise is not kept, whatever the
    // formatting document says about it.
    assert_eq!(
        formatting.insert(
            0xDE05,
            "Turbocharger valve offset values",
            Some("size=2"),
            None,
        ),
        None
    );
    assert_eq!(formatting.identifiers(), 1);

    let adapter = PlatformAdapter::new(source(SourceType::Documented))
        .unwrap()
        .with_battery_formatting(std::sync::Arc::new(formatting));
    let mut store = KnowledgeStore::new();
    store.ingest(&adapter, FIXTURE).unwrap();

    let charge = store
        .get_record("f9-plat.module.SYNTHMOD.battery.0x4028.0")
        .unwrap();
    assert_eq!(
        charge.key,
        ClaimKey::ParameterDefinition {
            parameter: "Vehicle battery state of charge  -  Estimated".into(),
        }
    );
    assert_eq!(
        charge.value,
        KnowledgeValue::IdentifierDefinition {
            identifier: "0x4028".into(),
            encoding: Some(
                "size=1;mask=0xff;converter=CVT_N_PCT_OFF_0_RES_1;scale=1;offset=0;offset_first=true"
                    .into()
            ),
            unit: Some("pct".into()),
        }
    );
    // The twin (ADR-0034, amended 2026-10-03): the Russian name under the
    // English record's id with the language appended, keyed as the
    // catalogue's own twins are, the same identifier on the same module.
    let twin = store
        .get_record("f9-plat.module.SYNTHMOD.battery.0x4028.0.rus")
        .expect("the Russian name is recorded beside the English");
    assert_eq!(twin.entity, charge.entity);
    assert_eq!(
        twin.key,
        ClaimKey::IdentifierDefinition {
            namespace: format!("{PARAMETER_TEXT_NAMESPACE}.rus"),
        }
    );
    assert_eq!(
        twin.value,
        KnowledgeValue::IdentifierDefinition {
            identifier: "0x4028".into(),
            encoding: Some("name=Расчетная степень заряженности аккумулятора".into()),
            unit: None,
        }
    );
    assert_eq!(twin.applicability, charge.applicability);
    // A row the Russian pack does not name has no twin.
    assert!(store
        .get_record("f9-plat.module.SYNTHMOD.battery.0x4020.0.rus")
        .is_none());
    // The ones the formatting document says nothing about keep the
    // platform's own name and no encoding.
    let resets = store
        .get_record("f9-plat.module.SYNTHMOD.battery.0x4020.0")
        .unwrap();
    assert_eq!(
        resets.key,
        ClaimKey::ParameterDefinition {
            parameter: "Number of Vehicle Battery Monitor Resets".into(),
        }
    );
    assert!(matches!(
        &resets.value,
        KnowledgeValue::IdentifierDefinition { encoding: None, .. }
    ));
}

/// ADR-0039: the gateway in front of a sub-network is recorded on each of
/// its modules, verbatim, as SDD declares it; a module on a main bus gets
/// nothing.
#[test]
fn a_sub_network_gateway_is_recorded_on_its_modules_as_sdd_states_it() {
    let store = ingest(SourceType::Documented);
    let gateway = store.get_record("f9-plat.module.TVMOD.gateway").unwrap();
    assert_eq!(gateway.entity.kind, EntityKind::EcuFamily);
    assert_eq!(gateway.entity.id, "TVMOD");
    assert_eq!(
        gateway.key,
        ClaimKey::Custom {
            name: GATEWAY_CLAIM.into()
        }
    );
    assert_eq!(
        gateway.value,
        KnowledgeValue::Text {
            value: "main_net=CAN_HS;sub_net=SUB_SYNTH;gateway=SYNTHMOD_SYSTEM_A;access=NETWORK_ADDRESSED"
                .into()
        }
    );
    assert_eq!(gateway.validation_state, ValidationState::SourceBacked);
    // The module keeps its bus and its identifiers as any module does: the
    // gateway is a fact about the bus, not a change to the address.
    let network = store.get_record("f9-plat.module.TVMOD.network").unwrap();
    assert_eq!(
        network.value,
        KnowledgeValue::Text {
            value: "SUB_SYNTH".into()
        }
    );
    let addressing = store.get_record("f9-plat.module.TVMOD.addressing").unwrap();
    let KnowledgeValue::DiagnosticAddressing {
        request_id,
        response_id,
        ..
    } = &addressing.value
    else {
        panic!("expected diagnostic addressing");
    };
    assert_eq!(*request_id, Some(0x707));
    assert_eq!(*response_id, Some(0x70F));
    // A module on a main bus has no gateway record.
    assert!(store
        .get_record("f9-plat.module.SYNTHMOD.gateway")
        .is_none());
    assert!(store
        .get_record("f9-plat.module.OTHERMOD.gateway")
        .is_none());
}
