//! The vehicle on the bench answers what the library describes and nothing
//! else: the synthetic SYNTHA vehicle of the F10 fixtures, built the way the
//! application builds a library, read through CAN frames on its routes.

use app_contracts::VehicleContextInput;
use bench_vehicle::{BenchMood, BenchVehicle};
use diagnostic_session::KnowledgeLibrary;
use knowledge::{
    live_list_id, sha256_bytes, AdviceKind, AdviceWay, Applicability, ClaimKey, ContentFingerprint,
    DiagnosticAdvice, DimensionConstraint, EntityKind, EvidenceClass, EvidenceId, EvidenceRecord,
    IngestionAdapter, IngestionBatch, KnowledgeEntity, KnowledgeRecord, KnowledgeValue, LiveList,
    LivePlace, LiveScale, LiveValue, LiveValueOf, RedistributionStatus, SourceId, SourceLocator,
    SourceRecord, SourceType, ValidationState, Wording, DIAGNOSTIC_ADVICE_CLAIM, LIVE_LIST_CLAIM,
};
use sdd_ingest::{
    ConverterCatalogue, DidFormattingAdapter, DtcDescriptionAdapter, ModelYearTimeline,
    ModuleTextAdapter, PlatformAdapter, VinDecodeAdapter,
};
use std::collections::{BTreeMap, BTreeSet};
use transport_api::{BenchBus, BenchRoute, CanFrame, CanId};

const PLATFORM: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_platform.xml");
/// A car whose multimedia ring is opened by a routine command (ADR-0036,
/// amendment of 2026-12-17).
const PLATFORM_ROUTINE_GATEWAY: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_platform_routine_gateway.xml");
const DIDS: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_did_formatting.xml");
const CONVERTER: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_converter.xml");
const CONVERTER_KM: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_converter_km.xml");
const MODULE_TEXT: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_module_text.xml");
const VIN_DECODE: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_vin_decode.xml");
/// Fault-code wording, so the bench has something to draw its codes from:
/// `P0100` stated for any module, `B1250` stated for SYNTHMOD.
const DTC_DESCRIPTIONS: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_dtc_descriptions.xml");

fn synthetic_source(id: &str, text: &str) -> SourceRecord {
    SourceRecord {
        id: SourceId::new(id).unwrap(),
        title: format!("bench fixture {id}"),
        source_type: SourceType::Synthetic,
        origin: "bench-vehicle test".into(),
        source_locator: format!("fixtures/knowledge/synthetic/{id}.xml"),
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

fn library() -> KnowledgeLibrary {
    library_of(PLATFORM)
}

/// The same library over another platform document.
fn library_of(platform_text: &str) -> KnowledgeLibrary {
    library_with(platform_text, None)
}

/// The same with one manifest more.
fn library_with(platform_text: &str, more: Option<IngestionBatch>) -> KnowledgeLibrary {
    let mut timeline = ModelYearTimeline::new();
    for marker in ["MY08", "MY10", "MY12"] {
        timeline.observe("SYNTHA", marker).unwrap();
    }
    let platform = PlatformAdapter::new(synthetic_source("bench-plat", platform_text))
        .unwrap()
        .with_timeline(timeline.clone());
    let mut converters = ConverterCatalogue::new();
    converters.insert_from_xml(CONVERTER).unwrap();
    converters.insert_from_xml(CONVERTER_KM).unwrap();
    let dids = DidFormattingAdapter::new(synthetic_source("bench-did", DIDS), converters)
        .unwrap()
        .with_timeline(timeline);
    let platform_batch = platform.parse(platform_text).unwrap();
    let did_batch = dids.parse(DIDS).unwrap();
    let text_batch = ModuleTextAdapter::new(synthetic_source("bench-text", MODULE_TEXT))
        .unwrap()
        .parse(MODULE_TEXT)
        .unwrap();
    let vin_batch = VinDecodeAdapter::new(synthetic_source("bench-vin", VIN_DECODE))
        .unwrap()
        .parse(VIN_DECODE)
        .unwrap();
    let dtc_batch = DtcDescriptionAdapter::new(synthetic_source("bench-dtc", DTC_DESCRIPTIONS))
        .unwrap()
        .parse(DTC_DESCRIPTIONS)
        .unwrap();
    let manifests = [
        (
            "platform.json".to_string(),
            serde_json::to_string(&platform_batch).unwrap(),
        ),
        (
            "bundle.json".to_string(),
            serde_json::to_string(&vec![did_batch, text_batch, vin_batch, dtc_batch]).unwrap(),
        ),
    ];
    let more = more.map(|batch| {
        let text = serde_json::to_string(&batch).unwrap();
        ("more.json".to_string(), text)
    });
    KnowledgeLibrary::from_manifests(
        manifests
            .iter()
            .chain(&more)
            .map(|(name, text)| (name.as_str(), text.as_str())),
    )
}

fn vehicle() -> VehicleContextInput {
    VehicleContextInput {
        vehicle_program: "SYNTHA".into(),
        model_year: Some(2010),
        powertrain: Some("SYNTHENGINE".into()),
        variant: None,
        market: None,
        year_breakpoint: Some("MY10".into()),
    }
}

fn request(route: BenchRoute, id: u16, data: &[u8]) -> CanFrame {
    let mut padded = data.to_vec();
    padded.resize(8, 0);
    CanFrame::new(0, route.as_str(), CanId::standard(id).unwrap(), padded).unwrap()
}

#[test]
fn the_vehicle_holds_the_modules_the_survey_can_reach_and_names_itself() {
    let library = library();
    let bench = BenchVehicle::from_library(
        &library,
        &vehicle(),
        Some("SAJTEST0000000001"),
        bench_vehicle::SCENARIO_DEFAULT,
    );
    let families = bench.families();
    assert!(families.contains(&"SYNTHMOD"), "{families:?}");
    assert!(families.contains(&"OTHERMOD"), "{families:?}");
    // No request identifier on a bound route: silent, so not on the bench.
    assert!(!families.contains(&"PROGONLY"), "{families:?}");
    assert!(bench.describe().contains("SYNTHA MY10"));
    assert!(bench.describe().contains("synthetic"));
}

#[test]
fn a_known_identifier_answers_with_the_catalogue_width_on_its_own_route_only() {
    let library = library();
    let mut bench =
        BenchVehicle::from_library(&library, &vehicle(), None, bench_vehicle::SCENARIO_DEFAULT);
    // SYNTHMOD sits on CAN_HS at 0x7E0/0x7E8; ask for the first identifier
    // the survey lists as readable for it, whatever the fixture names.
    let survey = library.survey(&vehicle());
    let synthmod = survey
        .modules
        .iter()
        .find(|module| module.ecu_family == "SYNTHMOD")
        .expect("SYNTHMOD is surveyed");
    let identifier = synthmod
        .readable_identifiers
        .first()
        .map(|entry| u16::from_str_radix(entry.identifier.trim_start_matches("0x"), 16).unwrap())
        .expect("SYNTHMOD has a readable identifier");
    let [hi, lo] = identifier.to_be_bytes();
    let answers = bench.on_frame(
        BenchRoute::HsCan,
        &request(BenchRoute::HsCan, 0x7E0, &[0x03, 0x22, hi, lo]),
    );
    assert_eq!(answers.len(), 1, "single frame for a short identifier");
    assert_eq!(answers[0].id.value(), 0x7E8);
    assert_eq!(&answers[0].data[1..4], &[0x62, hi, lo]);
    assert!(answers[0].data[0] >= 0x04, "positive response carries data");
    // The same module is not on the medium-speed bus.
    let silence = bench.on_frame(
        BenchRoute::MsCan,
        &request(BenchRoute::MsCan, 0x7E0, &[0x03, 0x22, hi, lo]),
    );
    assert!(silence.is_empty());
    // OTHERMOD lives on CAN_MS at 0x760/0x768.
    let answers = bench.on_frame(
        BenchRoute::MsCan,
        &request(BenchRoute::MsCan, 0x760, &[0x03, 0x22, 0xF1, 0x90]),
    );
    assert_eq!(answers[0].id.value(), 0x768);
}

#[test]
fn an_unknown_identifier_draws_request_out_of_range_and_an_unknown_service_not_supported() {
    let library = library();
    let mut bench =
        BenchVehicle::from_library(&library, &vehicle(), None, bench_vehicle::SCENARIO_DEFAULT);
    let answers = bench.on_frame(
        BenchRoute::HsCan,
        &request(BenchRoute::HsCan, 0x7E0, &[0x03, 0x22, 0xDE, 0xAD]),
    );
    assert_eq!(&answers[0].data[..4], &[0x03, 0x7F, 0x22, 0x31]);
    // A write (0x2E) is a service of a later step: not supported, as before.
    let answers = bench.on_frame(
        BenchRoute::HsCan,
        &request(
            BenchRoute::HsCan,
            0x7E0,
            &[0x05, 0x2E, 0x12, 0x59, 0x00, 0x01],
        ),
    );
    assert_eq!(&answers[0].data[..4], &[0x03, 0x7F, 0x2E, 0x11]);
}

/// ADR-0036, stage 2 step 1: the bench opens and leaves the extended
/// session, clears a module's codes - at once, or only after the session is
/// opened, by the module's half - and holds no codes for the rest of the
/// session.
#[test]
fn a_clear_empties_the_codes_for_the_session_and_the_session_is_opened_and_left() {
    let library = library();
    let mut bench =
        BenchVehicle::from_library(&library, &vehicle(), None, bench_vehicle::SCENARIO_DEFAULT);
    let ask = |bench: &mut BenchVehicle, data: &[u8]| {
        bench.on_frame(BenchRoute::HsCan, &request(BenchRoute::HsCan, 0x7E0, data))
    };
    // The codes the scenario gave the module, as a read reports them.
    let before = ask(&mut bench, &[0x03, 0x19, 0x02, 0xFF]);
    assert!(!before.is_empty());

    let mut answer = ask(&mut bench, &[0x04, 0x14, 0xFF, 0xFF, 0xFF]);
    if answer[0].data[..4] == [0x03, 0x7F, 0x14, 0x7F] {
        // The asking half: the extended session first, then the clear.
        let opened = ask(&mut bench, &[0x02, 0x10, 0x03]);
        assert_eq!(&opened[0].data[..3], &[0x06, 0x50, 0x03]);
        answer = ask(&mut bench, &[0x04, 0x14, 0xFF, 0xFF, 0xFF]);
    }
    assert_eq!(
        &answer[0].data[..2],
        &[0x01, 0x54],
        "{:02X?}",
        answer[0].data
    );

    // Nothing left: the report is the mask alone.
    let after = ask(&mut bench, &[0x03, 0x19, 0x02, 0xFF]);
    assert_eq!(&after[0].data[..4], &[0x03, 0x59, 0x02, 0xFF]);
    assert!(after[0].data[4..].iter().all(|byte| *byte == 0));

    // The way back is answered too, whatever session the module was in.
    let back = ask(&mut bench, &[0x02, 0x10, 0x01]);
    assert_eq!(&back[0].data[..3], &[0x06, 0x50, 0x01]);
    // A group this bench does not hold is out of range, not a clear.
    let partial = ask(&mut bench, &[0x04, 0x14, 0x00, 0x03, 0x00]);
    assert_eq!(&partial[0].data[..4], &[0x03, 0x7F, 0x14, 0x31]);
}

#[test]
fn the_vin_comes_as_a_first_frame_and_the_rest_after_flow_control() {
    let library = library();
    let mut bench = BenchVehicle::from_library(
        &library,
        &vehicle(),
        Some("SAJTEST0000000001"),
        bench_vehicle::SCENARIO_DEFAULT,
    );
    let first = bench.on_frame(
        BenchRoute::HsCan,
        &request(BenchRoute::HsCan, 0x7E0, &[0x03, 0x22, 0xF1, 0x90]),
    );
    assert_eq!(first.len(), 1);
    // First frame: length 20 = 62 F1 90 + 17 bytes of VIN.
    assert_eq!(&first[0].data[..5], &[0x10, 0x14, 0x62, 0xF1, 0x90]);
    // Nothing more until the tester's flow control.
    let rest = bench.on_frame(
        BenchRoute::HsCan,
        &request(BenchRoute::HsCan, 0x7E0, &[0x30, 0x00, 0x00]),
    );
    assert_eq!(rest.len(), 2);
    assert_eq!(rest[0].data[0], 0x21);
    assert_eq!(rest[1].data[0], 0x22);
    let mut vin = Vec::new();
    vin.extend_from_slice(&first[0].data[5..]);
    vin.extend_from_slice(&rest[0].data[1..]);
    vin.extend_from_slice(&rest[1].data[1..]);
    assert_eq!(&vin[..17], b"SAJTEST0000000001");
}

#[test]
fn fault_codes_answer_as_confirmed_records_and_calibration_as_one_id() {
    let library = library();
    let mut bench =
        BenchVehicle::from_library(&library, &vehicle(), None, bench_vehicle::SCENARIO_DEFAULT);
    let faults = reported_faults(&mut bench, 0x7E0);
    assert!(!faults.is_empty(), "SYNTHMOD reports codes on scenario 1");
    assert!(
        faults.iter().all(|(.., status)| *status == 0x09),
        "every record: test failed and confirmed"
    );

    let first = bench.on_frame(
        BenchRoute::HsCan,
        &request(BenchRoute::HsCan, 0x7E0, &[0x02, 0x09, 0x04]),
    );
    assert_eq!(&first[0].data[..5], &[0x10, 0x13, 0x49, 0x04, 0x01]);
}

/// The fault codes a module answers with, read off the wire as the tester's
/// own stack reads them — a single frame, or a first frame and the
/// consecutive ones that follow the flow control, because two codes no longer
/// fit in eight bytes. Code, failure type and status per record.
fn reported_faults(bench: &mut BenchVehicle, request_id: u16) -> Vec<(String, u8, u8)> {
    let answers = bench.on_frame(
        BenchRoute::HsCan,
        &request(BenchRoute::HsCan, request_id, &[0x03, 0x19, 0x02, 0x08]),
    );
    let first = &answers[0].data;
    let payload = match first[0] >> 4 {
        0x0 => first[1..1 + usize::from(first[0] & 0x0F)].to_vec(),
        0x1 => {
            let length = (usize::from(first[0] & 0x0F) << 8) | usize::from(first[1]);
            let mut payload = first[2..].to_vec();
            for frame in bench.on_frame(
                BenchRoute::HsCan,
                &request(BenchRoute::HsCan, request_id, &[0x30, 0x00, 0x00]),
            ) {
                payload.extend_from_slice(&frame.data[1..]);
            }
            payload.truncate(length);
            payload
        }
        other => panic!("neither a single nor a first frame: {other:#X}"),
    };
    assert_eq!(
        &payload[..3],
        &[0x59, 0x02, 0xFF],
        "the module answered at all"
    );
    payload[3..]
        .chunks(4)
        .map(|record| {
            let value = u16::from_be_bytes([record[0], record[1]]);
            let letter = ["P", "C", "B", "U"][usize::from(value >> 14)];
            (
                format!("{letter}{:04X}", value & 0x3FFF),
                record[2],
                record[3],
            )
        })
        .collect()
}

#[test]
fn the_healthy_scenario_leaves_every_module_quiet_and_still_answering() {
    let library = library();
    let mut bench =
        BenchVehicle::from_library(&library, &vehicle(), None, bench_vehicle::SCENARIO_HEALTHY);
    // Not silence: the module replies, and the reply carries no code. A car in
    // good order looks like this, and the application has to show it.
    assert!(reported_faults(&mut bench, 0x7E0).is_empty());
}

#[test]
fn a_number_paints_one_picture_every_time_and_another_number_a_different_one() {
    let library = library();
    let picture = |scenario| {
        let mut bench = BenchVehicle::from_library(&library, &vehicle(), None, scenario);
        reported_faults(&mut bench, 0x7E0)
    };
    assert_eq!(
        picture(1),
        picture(1),
        "the same number draws the same codes"
    );
    assert!(
        (2..=8).any(|scenario| picture(scenario) != picture(1)),
        "another number draws something else"
    );
}

#[test]
fn every_code_the_bench_reports_is_one_the_library_describes_for_that_module() {
    let library = library();
    let mut bench =
        BenchVehicle::from_library(&library, &vehicle(), None, bench_vehicle::SCENARIO_DEFAULT);
    let faults = reported_faults(&mut bench, 0x7E0);
    assert!(!faults.is_empty(), "scenario 1 gives SYNTHMOD codes");
    for (code, failure_type, _) in faults {
        assert!(
            library
                .describe_dtc(&code, failure_type, "SYNTHMOD")
                .description
                .is_some(),
            "{code} reported with no wording to show"
        );
    }
}

/// The legislated services, decoded by the codec after they crossed the
/// bench's wire: what a tester sees in the standard OBD-II panel.
fn legislated(
    bench: &mut BenchVehicle,
    route: BenchRoute,
    request_id: u16,
    asked: obd_j1979::J1979Request,
) -> Result<obd_j1979::J1979Response, obd_j1979::J1979Error> {
    let mut data = vec![asked.encoded().len() as u8];
    data.extend(asked.encoded());
    let answers = bench.on_frame(route, &request(route, request_id, &data));
    assert!(
        !answers.is_empty(),
        "the bench answered nothing to {asked:?}"
    );
    let first = &answers[0].data;
    let payload = match first[0] >> 4 {
        0x0 => first[1..1 + usize::from(first[0] & 0x0F)].to_vec(),
        0x1 => {
            let length = (usize::from(first[0] & 0x0F) << 8) | usize::from(first[1]);
            let mut payload = first[2..].to_vec();
            for frame in bench.on_frame(route, &request(route, request_id, &[0x30, 0x00, 0x00])) {
                payload.extend_from_slice(&frame.data[1..]);
            }
            payload.truncate(length);
            payload
        }
        other => panic!("neither a single nor a first frame: {other:#X}"),
    };
    obd_j1979::decode_response(asked, &payload)
}

#[test]
fn the_engine_controller_speaks_the_legislated_services_and_nobody_else_does() {
    use obd_j1979::{J1979Request, J1979Response, ParameterValue, VehicleInformation};
    let library = library();
    let mut bench = BenchVehicle::from_library(
        &library,
        &vehicle(),
        Some("SAJTEST0000000001"),
        bench_vehicle::SCENARIO_DEFAULT,
    );

    // Current data at the engine controller: idle, warm, at rest.
    match legislated(
        &mut bench,
        BenchRoute::HsCan,
        0x7E0,
        J1979Request::current_data(&[0x0C, 0x0D, 0x05]).unwrap(),
    )
    .unwrap()
    {
        J1979Response::CurrentData(values) => {
            assert_eq!(values[0].value, ParameterValue::Number(750.0));
            assert_eq!(values[1].value, ParameterValue::Number(0.0));
            assert_eq!(values[2].value, ParameterValue::Number(83.0));
        }
        other => panic!("{other:?}"),
    }
    // The support map names what the bench reports, and says a next map exists.
    match legislated(
        &mut bench,
        BenchRoute::HsCan,
        0x7E0,
        J1979Request::current_data(&[0x00]).unwrap(),
    )
    .unwrap()
    {
        J1979Response::CurrentData(values) => match &values[0].value {
            ParameterValue::Supported(pids) => {
                assert!(pids.contains(&0x0C) && pids.contains(&0x01) && pids.contains(&0x20));
            }
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
    // Stored codes are the scenario's own, and the lamp follows them.
    let stored = match legislated(
        &mut bench,
        BenchRoute::HsCan,
        0x7E0,
        J1979Request::stored_dtcs(),
    )
    .unwrap()
    {
        J1979Response::Dtcs { codes, .. } => codes,
        other => panic!("{other:?}"),
    };
    assert!(!stored.is_empty(), "scenario 1 gives SYNTHMOD codes");
    match legislated(
        &mut bench,
        BenchRoute::HsCan,
        0x7E0,
        J1979Request::current_data(&[0x01]).unwrap(),
    )
    .unwrap()
    {
        J1979Response::CurrentData(values) => {
            assert_eq!(values[0].value, ParameterValue::Flag(true), "lamp on");
            assert_eq!(values[1].value, ParameterValue::Number(stored.len() as f64));
        }
        other => panic!("{other:?}"),
    }
    // The VIN is the session's, over three frames.
    match legislated(
        &mut bench,
        BenchRoute::HsCan,
        0x7E0,
        J1979Request::vehicle_information(0x02).unwrap(),
    )
    .unwrap()
    {
        J1979Response::VehicleInformation(VehicleInformation::Vin(vin)) => {
            assert_eq!(vin, "SAJTEST0000000001");
        }
        other => panic!("{other:?}"),
    }
    // The functional request reaches the same controller.
    assert!(legislated(
        &mut bench,
        BenchRoute::HsCan,
        0x7DF,
        J1979Request::current_data(&[0x0C]).unwrap()
    )
    .is_ok());
    // A module outside the standard's addresses refuses the service — asked
    // on its own bus, because a module on the medium-speed pair hears nothing
    // sent on the high-speed one, and that is silence, not a refusal.
    let survey = library.survey(&vehicle());
    let other = survey
        .modules
        .iter()
        .find(|module| module.ecu_family == "OTHERMOD")
        .expect("OTHERMOD is surveyed");
    let other_id = other
        .request_id
        .as_deref()
        .map(|id| u16::from_str_radix(id.trim_start_matches("0x"), 16).unwrap())
        .expect("OTHERMOD has a request identifier");
    let other_route = match other.backend_route.as_deref() {
        Some("ms-can") => BenchRoute::MsCan,
        _ => BenchRoute::HsCan,
    };
    let refused = legislated(
        &mut bench,
        other_route,
        other_id,
        J1979Request::current_data(&[0x0C]).unwrap(),
    )
    .unwrap_err();
    assert!(matches!(
        refused,
        obd_j1979::J1979Error::NegativeResponse {
            service: 0x01,
            code: 0x11
        }
    ));
}

#[test]
fn the_healthy_scenario_has_no_codes_no_lamp_and_no_freeze_frame() {
    use obd_j1979::{J1979Request, J1979Response, ParameterValue};
    let library = library();
    let mut bench =
        BenchVehicle::from_library(&library, &vehicle(), None, bench_vehicle::SCENARIO_HEALTHY);
    match legislated(
        &mut bench,
        BenchRoute::HsCan,
        0x7E0,
        J1979Request::stored_dtcs(),
    )
    .unwrap()
    {
        J1979Response::Dtcs { codes, .. } => assert!(codes.is_empty()),
        other => panic!("{other:?}"),
    }
    match legislated(
        &mut bench,
        BenchRoute::HsCan,
        0x7E0,
        J1979Request::current_data(&[0x01]).unwrap(),
    )
    .unwrap()
    {
        J1979Response::CurrentData(values) => {
            assert_eq!(values[0].value, ParameterValue::Flag(false));
        }
        other => panic!("{other:?}"),
    }
    assert!(legislated(
        &mut bench,
        BenchRoute::HsCan,
        0x7E0,
        J1979Request::freeze_frame(0x0C, 0)
    )
    .is_err());
}

#[test]
fn the_freeze_frame_answers_its_map_and_its_code_whether_or_not_a_code_froze_one() {
    use obd_j1979::{J1979Request, J1979Response, ParameterValue};
    let library = library();
    let frame = |bench: &mut BenchVehicle, pid: u8| match legislated(
        bench,
        BenchRoute::HsCan,
        0x7E0,
        J1979Request::freeze_frame(pid, 0),
    ) {
        Ok(J1979Response::FreezeFrame {
            frame,
            mut parameters,
        }) => {
            assert_eq!(frame, 0);
            Some(parameters.remove(0).value)
        }
        Ok(other) => panic!("{other:?}"),
        Err(_) => None,
    };

    // Healthy: the map and "no code" answer; the frame's values do not exist.
    let mut bench =
        BenchVehicle::from_library(&library, &vehicle(), None, bench_vehicle::SCENARIO_HEALTHY);
    match frame(&mut bench, 0x00) {
        Some(ParameterValue::Supported(items)) => {
            assert!(items.contains(&0x02) && items.contains(&0x0C), "{items:?}");
            assert!(
                !items.contains(&0x01),
                "monitor status is no part of a frame"
            );
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        frame(&mut bench, 0x02),
        Some(ParameterValue::Text("none".into()))
    );
    assert_eq!(frame(&mut bench, 0x0C), None);

    // With a code: the code itself, then the standing engine behind it.
    let mut bench =
        BenchVehicle::from_library(&library, &vehicle(), None, bench_vehicle::SCENARIO_DEFAULT);
    match frame(&mut bench, 0x02) {
        Some(ParameterValue::Text(code)) => {
            assert!(code.starts_with(['P', 'C', 'B', 'U']), "{code}")
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(frame(&mut bench, 0x0C), Some(ParameterValue::Number(750.0)));
}

/// ADR-0036, amendment of 2026-12-17: a gateway passes requests on only in
/// the extended session and only to a module that is on its ring, the answers
/// come back with its own identifiers, and the way back ends it.
#[test]
fn a_gateway_passes_requests_on_only_while_it_is_told_to() {
    let mut timeline = ModelYearTimeline::new();
    timeline.observe("SYNTHG", "MY10").unwrap();
    let batch = PlatformAdapter::new(synthetic_source("bench-ring", PLATFORM_ROUTINE_GATEWAY))
        .unwrap()
        .with_timeline(timeline)
        .parse(PLATFORM_ROUTINE_GATEWAY)
        .unwrap();
    let library = KnowledgeLibrary::from_manifests([(
        "ring.json",
        serde_json::to_string(&batch).unwrap().as_str(),
    )]);
    let car = VehicleContextInput {
        vehicle_program: "SYNTHG".into(),
        powertrain: None,
        ..vehicle()
    };
    let mut bench =
        BenchVehicle::from_library(&library, &car, None, bench_vehicle::SCENARIO_HEALTHY);
    let mut ask = |data: &[u8]| -> Option<Vec<u8>> {
        let mut frames =
            bench.on_frame(BenchRoute::HsCan, &request(BenchRoute::HsCan, 0x7A5, data));
        frames.pop().map(|frame| {
            assert_eq!(frame.id.value(), 0x7AD, "the gateway's own identifier");
            frame.data
        })
    };
    let enter: &[u8] = &[0x06, 0x31, 0x01, 0x03, 0x00, 0x00, 0x86];
    let part_number: &[u8] = &[0x03, 0x22, 0xF1, 0x11];

    let own = ask(part_number).unwrap();
    // Not in the default session.
    assert_eq!(ask(enter).unwrap()[..4], [0x03, 0x7F, 0x31, 0x7F]);
    assert_eq!(ask(part_number).unwrap(), own);

    assert_eq!(ask(&[0x02, 0x10, 0x03]).unwrap()[1..3], [0x50, 0x03]);
    // No such module on the ring; and no start without an address.
    assert_eq!(
        ask(&[0x06, 0x31, 0x01, 0x03, 0x00, 0x00, 0x99]).unwrap()[..4],
        [0x03, 0x7F, 0x31, 0x22]
    );
    assert_eq!(
        ask(&[0x04, 0x31, 0x01, 0x03, 0x00]).unwrap()[..4],
        [0x03, 0x7F, 0x31, 0x13]
    );
    assert_eq!(ask(part_number).unwrap(), own);

    assert_eq!(ask(enter).unwrap()[..5], [0x05, 0x71, 0x01, 0x03, 0x00]);
    let behind = ask(part_number).unwrap();
    assert_ne!(behind, own, "another module's part number");
    assert_eq!(
        ask(&[0x04, 0x31, 0x02, 0x03, 0x00]).unwrap()[..5],
        [0x05, 0x71, 0x02, 0x03, 0x00]
    );
    assert_eq!(ask(part_number).unwrap(), own);

    // The default session ends it as the stop does.
    ask(enter).unwrap();
    assert_eq!(ask(part_number).unwrap(), behind);
    assert_eq!(ask(&[0x02, 0x10, 0x01]).unwrap()[1..3], [0x50, 0x01]);
    assert_eq!(ask(part_number).unwrap(), own);
}

/// The digital model's hand on the battery, the lines and the engine
/// (ADR-0049): each as it is set, whatever the scenario's number would say.
#[test]
fn a_mood_is_the_cars_whatever_its_scenarios_number_says() {
    let library = library();
    let millivolts = |scenario, mood| {
        BenchVehicle::in_a_mood(&library, &vehicle(), None, scenario, mood).connector_millivolts()
    };
    let calm = BenchMood::default();
    let low = BenchMood {
        low_battery: true,
        ..calm
    };
    assert_eq!(millivolts(9, calm), Some(14_000), "nine and no low battery");
    assert_eq!(millivolts(1, low), Some(11_200), "one and a low battery");
    assert_eq!(BenchMood::of(9), low, "the number alone says it as before");
    assert_eq!(BenchMood::of(0), calm);
}

#[test]
fn nobody_answers_on_a_line_that_is_silent() {
    let library = library();
    // OTHERMOD on the medium-speed bus, SYNTHMOD on the high-speed one.
    let answers = |mood| {
        let mut bench = BenchVehicle::in_a_mood(&library, &vehicle(), None, 1, mood);
        [(BenchRoute::MsCan, 0x760), (BenchRoute::HsCan, 0x7E0)].map(|(route, id)| {
            bench
                .on_frame(route, &request(route, id, &[0x03, 0x19, 0x02, 0xFF]))
                .len()
        })
    };
    assert_eq!(answers(BenchMood::default()), [1, 1]);
    let silent = BenchMood {
        silent_ms_can: true,
        ..BenchMood::default()
    };
    assert_eq!(answers(silent), [0, 1]);
}

/// The first half gives the engine an hour and the second a millisecond: with
/// one time for both, a computer that stood still for a moment between two
/// lines of the test had it fail (GitHub's, on 2026-12-28).
#[test]
fn a_slow_engine_says_that_it_is_working_until_it_answers() {
    // SYNTHMOD by the name an engine's module has.
    let library = library_of(&PLATFORM.replace("SYNTHMOD", "PCM"));
    let slow_by = |takes| {
        let mood = BenchMood {
            slow_engine: Some(takes),
            ..BenchMood::default()
        };
        BenchVehicle::in_a_mood(&library, &vehicle(), None, 0, mood)
    };
    let route = BenchRoute::HsCan;
    let faults = request(route, 0x7E0, &[0x03, 0x19, 0x02, 0xFF]);

    let mut bench = slow_by(std::time::Duration::from_secs(3_600));
    let first = bench.on_frame(route, &faults);
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].data[..4], [0x03, 0x7F, 0x19, 0x78]);
    assert!(bench.tick(route).is_empty(), "nothing new to say yet");
    assert!(bench.tick(BenchRoute::MsCan).is_empty());

    let takes = std::time::Duration::from_millis(1);
    let mut bench = slow_by(takes);
    assert_eq!(bench.on_frame(route, &faults)[0].data[3], 0x78);
    std::thread::sleep(takes);
    let answer = bench.tick(route);
    assert_eq!(answer.len(), 1);
    assert_eq!(answer[0].data[..4], [0x03, 0x59, 0x02, 0xFF]);
    assert!(bench.tick(route).is_empty(), "it answers once");
    // What is no reading of its faults comes at once.
    let other = bench.on_frame(route, &request(route, 0x7E0, &[0x02, 0x10, 0x01]));
    assert_eq!(other[0].data[1], 0x50);
}

/// What a made-up diagnosis of SYNTHA goes by: an advice for each of the codes.
fn rules_by(codes: &[&str]) -> IngestionBatch {
    let id = EvidenceId::new("made-up.ev").unwrap();
    let source = synthetic_source("bench-rules", "");
    let records = codes
        .iter()
        .map(|code| {
            let advice = DiagnosticAdvice {
                kind: AdviceKind::Check,
                number: (*code).into(),
                title: Wording::default(),
                ways: vec![AdviceWay {
                    weight: 80,
                    complaints: vec![vec!["11".into()]],
                    codes: vec![vec![(*code).into()]],
                    when: Vec::new(),
                }],
            };
            claimed(
                &id,
                &code[9..14],
                (EntityKind::VehicleProgram, "SYNTHA".into()),
                DIAGNOSTIC_ADVICE_CLAIM,
                serde_json::to_string(&advice).unwrap(),
            )
        })
        .collect();
    IngestionBatch {
        schema_version: knowledge::KNOWLEDGE_SCHEMA_VERSION,
        evidence: vec![EvidenceRecord {
            id: id.clone(),
            source_id: source.id.clone(),
            evidence_class: Some(EvidenceClass::SyntheticTest),
            locator: SourceLocator {
                description: "written for this test".into(),
                document_page: None,
                document_section: None,
                record_key: None,
                capture_timestamp_us: None,
            },
            excerpt: None,
            notes: None,
        }],
        source,
        records,
    }
}

fn claimed(
    evidence: &EvidenceId,
    name: &str,
    (kind, id): (EntityKind, String),
    claim: &str,
    value: String,
) -> KnowledgeRecord {
    KnowledgeRecord {
        id: format!("made-up.{name}"),
        entity: KnowledgeEntity { kind, id },
        key: ClaimKey::Custom { name: claim.into() },
        value: KnowledgeValue::Text { value },
        applicability: Applicability {
            vehicle_program: DimensionConstraint::one_of(["SYNTHA".to_string()]).unwrap(),
            ..Applicability::default()
        },
        evidence_ids: vec![evidence.clone()],
        validation_state: ValidationState::Unverified,
    }
}

/// The faults of forty ordinary cars, as their engine module tells them.
fn faults_of_ordinary_cars(library: &KnowledgeLibrary) -> BTreeSet<Vec<u8>> {
    let ordinary = BenchMood {
        ordinary: true,
        ..BenchMood::default()
    };
    let route = BenchRoute::HsCan;
    (1..40)
        .map(|scenario| {
            let mut bench = BenchVehicle::in_a_mood(library, &vehicle(), None, scenario, ordinary);
            bench.on_frame(route, &request(route, 0x7E0, &[0x03, 0x19, 0x02, 0xFF]))[0]
                .data
                .clone()
        })
        .filter(|answer| answer[0] > 3)
        .map(|answer| answer[4..7].to_vec())
        .collect()
}

/// An ordinary car has the faults its model is known for: the codes the rules
/// of its diagnosis go by, failure type and all (ADR-0053), and not whatever
/// the wording happens to hold.
#[test]
fn an_ordinary_cars_faults_are_those_its_rules_go_by() {
    // The second is a code no wording is held for: a car on the bench reports
    // what can be told.
    let rules = rules_by(&["SYNTHMOD B1250-15", "SYNTHMOD C1999-15"]);
    let library = library_with(PLATFORM, Some(rules));
    let told = faults_of_ordinary_cars(&library);
    assert_eq!(told, BTreeSet::from([vec![0x92, 0x50, 0x15]]));
}

/// Of those the ones come first that something can be looked at with: a
/// person without a car goes the whole way, from a code to its live values
/// (ADR-0061). Where the rules have no word on any, it is still such a code.
#[test]
fn an_ordinary_cars_faults_lead_to_what_can_be_looked_at() {
    let mut rules = rules_by(&["SYNTHMOD B1250-15", "SYNTHMOD P0100-15"]);
    let list = LiveList {
        cars: vec![String::new()],
        scales: vec![LiveScale {
            encoding: "scale=1;offset=0".into(),
            ..LiveScale::default()
        }],
        values: vec![LiveValue {
            name: Wording {
                eng: "Air flow".into(),
                ..Wording::default()
            },
            places: vec![LivePlace {
                cars: 0,
                identifier: 0x0324,
                place: "bytes=0..1;size=2;mask=0xffff".into(),
                scale: 0,
            }],
        }],
        codes: BTreeMap::from([("P0100".to_string(), vec![LiveValueOf::Own(0)])]),
        beyond: Vec::new(),
    };
    let of_the_module = claimed(
        &rules.evidence[0].id,
        "list",
        (EntityKind::DiagnosticCapability, live_list_id("SYNTHMOD")),
        LIVE_LIST_CLAIM,
        serde_json::to_string(&list).unwrap(),
    );
    let list_alone = IngestionBatch {
        records: vec![of_the_module.clone()],
        ..rules.clone()
    };
    rules.records.push(of_the_module);
    let told = faults_of_ordinary_cars(&library_with(PLATFORM, Some(rules)));
    assert_eq!(told, BTreeSet::from([vec![0x01, 0x00, 0x15]]));
    let told = faults_of_ordinary_cars(&library_with(PLATFORM, Some(list_alone)));
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told.iter().all(|fault| fault[..2] == [0x01, 0x00]));
}
