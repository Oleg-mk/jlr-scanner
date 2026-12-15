//! The bench's battery through the library's own description of its bytes
//! (ADR-0030, amended 2026-12-15): asked over CAN frames, decoded the way the
//! application decodes a car's answer, each value is the number the bench
//! means, in the unit JLR's documents describe it in.

use app_contracts::VehicleContextInput;
use bench_vehicle::{BenchVehicle, SCENARIO_HEALTHY};
use diagnostic_environment::DiagnosticEnvironmentResolver;
use diagnostic_session::decode::decode_parameters;
use diagnostic_session::{vehicle_context, KnowledgeLibrary};
use knowledge::{
    sha256_bytes, ContentFingerprint, IngestionAdapter, RedistributionStatus, SourceId,
    SourceRecord, SourceType,
};
use sdd_ingest::{BatteryFormatting, ModelYearTimeline, ModuleLayouts, PlatformAdapter};
use std::sync::Arc;
use transport_api::{BenchBus, BenchRoute, CanFrame, CanId};

const PLATFORM: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_platform_battery.xml");
const INDEX: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_mdx_battery.xml");

fn library() -> KnowledgeLibrary {
    let source = SourceRecord {
        id: SourceId::new("bench-battery-plat").unwrap(),
        title: "bench battery fixture".into(),
        source_type: SourceType::Synthetic,
        origin: "bench-vehicle test".into(),
        source_locator: "fixtures/knowledge/synthetic/f9_platform_battery.xml".into(),
        content_fingerprint: Some(
            ContentFingerprint::sha256(sha256_bytes(PLATFORM.as_bytes())).unwrap(),
        ),
        acquired_on: None,
        declared_vehicle_programs: vec![],
        provenance: "Synthetic fixture reproducing the SDD element shape only".into(),
        redistribution_status: RedistributionStatus::Permitted,
        notes: None,
    };
    let mut timeline = ModelYearTimeline::new();
    timeline.observe("SYNTHB", "MY10").unwrap();
    let mut formatting = BatteryFormatting::new();
    formatting
        .insert(
            0x4027,
            "Vehicle battery  -  Time in service",
            Some("bytes=0..1;size=2;mask=0xffff;scale=1;offset=0;offset_first=true"),
            Some("int"),
        )
        .expect("the time in service is a battery parameter");
    let mut layouts = ModuleLayouts::new();
    layouts.read("SYNTHB", "MY10", "BATTMOD", INDEX).unwrap();
    let batch = PlatformAdapter::new(source)
        .unwrap()
        .with_timeline(timeline)
        .with_battery_formatting(Arc::new(formatting))
        .with_module_layouts(Arc::new(layouts))
        .parse(PLATFORM)
        .unwrap();
    let platform = serde_json::to_string(&batch).unwrap();
    KnowledgeLibrary::from_manifests([("platform.json", platform.as_str())])
}

#[test]
fn every_battery_value_reads_as_the_bench_means_it_in_its_own_unit() {
    let library = library();
    let vehicle = VehicleContextInput {
        vehicle_program: "SYNTHB".into(),
        model_year: Some(2010),
        powertrain: None,
        variant: None,
        market: None,
        year_breakpoint: Some("MY10".into()),
    };
    let mut bench = BenchVehicle::from_library(&library, &vehicle, None, SCENARIO_HEALTHY);
    let readable = DiagnosticEnvironmentResolver::readable_identifiers(
        library.store(),
        &vehicle_context(&vehicle),
        "BATTMOD",
    );

    let mut read = |identifier: u16| {
        let [hi, lo] = identifier.to_be_bytes();
        let request = CanFrame::new(
            0,
            BenchRoute::HsCan.as_str(),
            CanId::standard(0x7E0).unwrap(),
            vec![0x03, 0x22, hi, lo, 0, 0, 0, 0],
        )
        .unwrap();
        let answers = bench.on_frame(BenchRoute::HsCan, &request);
        assert_eq!(answers.len(), 1, "two bytes fit a single frame");
        let frame = &answers[0].data;
        assert_eq!(&frame[..4], &[0x05, 0x62, hi, lo]);
        let parameters = &readable
            .iter()
            .find(|entry| entry.identifier == identifier)
            .expect("the platform names it for this module")
            .parameters;
        let decoded = decode_parameters(parameters, &frame[4..6]).remove(0);
        (
            decoded.value.expect("the index describes its bytes"),
            decoded.unit.expect("and says what they count in"),
        )
    };
    for (identifier, value, unit) in [
        (0x4025, "23.0", "mA"),
        (0x4027, "1287", "Day"),
        (0x401C, "7.90", "x90Ah"),
        (0x401E, "41.3", "x90Ah"),
        (0x4021, "27.5", "x90Ah"),
        (0x4026, "5.2", "x90Ah"),
        (0x402E, "3.20", "Ah"),
        (0x4047, "1.40", "Ah"),
    ] {
        let answer = read(identifier);
        assert_eq!(
            (answer.0.as_str(), answer.1.as_str()),
            (value, unit),
            "0x{identifier:04X}"
        );
    }
}
