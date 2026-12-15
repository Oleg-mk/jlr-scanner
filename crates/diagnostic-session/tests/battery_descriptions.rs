//! What a battery value is for and what it counts in (ADR-0030, amended
//! 2026-12-15): JLR's own description of it, whatever name and whatever unit
//! the record carries. The synthetic platform names eight values for two
//! modules; one of the two has an index of its own that describes the bytes.

use app_contracts::VehicleContextInput;
use diagnostic_environment::DiagnosticEnvironmentResolver;
use diagnostic_session::{vehicle_context, KnowledgeLibrary};
use knowledge::{
    sha256_bytes, ContentFingerprint, IngestionAdapter, RedistributionStatus, SourceId,
    SourceRecord, SourceType,
};
use sdd_ingest::{BatteryFormatting, ModelYearTimeline, ModuleLayouts, PlatformAdapter};
use std::sync::Arc;

const PLATFORM: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_platform_battery.xml");
const INDEX: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_mdx_battery.xml");

fn exported_platform() -> String {
    let source = SourceRecord {
        id: SourceId::new("battery-plat").unwrap(),
        title: "battery descriptions fixture".into(),
        source_type: SourceType::Synthetic,
        origin: "diagnostic-session test".into(),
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
    // The formatting document gives the days SDD's word for no unit.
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
    assert_eq!(
        layouts.read("SYNTHB", "MY10", "BATTMOD", INDEX).unwrap(),
        7,
        "every other value of the set is laid out by the module's own index"
    );
    let batch = PlatformAdapter::new(source)
        .unwrap()
        .with_timeline(timeline)
        .with_battery_formatting(Arc::new(formatting))
        .with_module_layouts(Arc::new(layouts))
        .parse(PLATFORM)
        .unwrap();
    serde_json::to_string(&batch).unwrap()
}

fn vehicle() -> VehicleContextInput {
    VehicleContextInput {
        vehicle_program: "SYNTHB".into(),
        model_year: Some(2010),
        powertrain: None,
        variant: None,
        market: None,
        year_breakpoint: Some("MY10".into()),
    }
}

#[test]
fn a_battery_value_is_read_as_jlr_describes_it() {
    let exported = exported_platform();
    for recorded in ["\"unit\":\"pct\"", "\"unit\":\"Cn\"", "\"unit\":\"int\""] {
        assert!(
            exported.contains(recorded),
            "{recorded}: the record keeps what its document says, and only the reading of it changes"
        );
    }
    let library = KnowledgeLibrary::from_manifests([("platform.json", exported.as_str())]);
    let context = vehicle_context(&vehicle());

    let found = library.battery_parameters(&context, "BATTMOD");
    let shown: Vec<(u16, &str, Option<&str>)> = found
        .iter()
        .map(|parameter| {
            (
                parameter.identifier,
                parameter.role.as_str(),
                parameter.unit.as_deref(),
            )
        })
        .collect();
    // The drain first, then what the car remembers: the days on the card's
    // face, the four counters in one unit however their documents wrote it,
    // and the two ampere-hour values. Nothing here is a sign of ageing.
    assert_eq!(
        shown,
        [
            (0x4025, "DRAIN", Some("mA")),
            (0x4027, "HISTORY", Some("Day")),
            (0x401C, "HISTORY", Some("x90Ah")),
            (0x401E, "HISTORY", Some("x90Ah")),
            (0x4021, "HISTORY", Some("x90Ah")),
            (0x4026, "HISTORY", Some("x90Ah")),
            (0x402E, "HISTORY", Some("Ah")),
            (0x4047, "HISTORY", Some("Ah")),
        ]
    );
    // SDD's name stays the row's name: it is what every record keeps.
    assert!(found
        .iter()
        .any(|parameter| parameter.parameter == "Vehicle Battery - Amp Hour Charge Loss"));

    // A single read, a live read and the bench are prepared from the readable
    // list, not from the battery's own: it says the same of every value.
    let readable =
        DiagnosticEnvironmentResolver::readable_identifiers(library.store(), &context, "BATTMOD");
    for parameter in &found {
        let entry = readable
            .iter()
            .find(|entry| entry.identifier == parameter.identifier)
            .expect("the platform names it for this module");
        assert_eq!(
            entry.parameters[0].unit, parameter.unit,
            "0x{:04X}",
            parameter.identifier
        );
    }
}

/// The module beside it shares the set and has no index: bytes nothing
/// describes are no number, and no number is given a unit. The days are laid
/// out by the formatting document, which is not any one module's.
#[test]
fn a_value_nothing_describes_is_given_no_unit() {
    let exported = exported_platform();
    let library = KnowledgeLibrary::from_manifests([("platform.json", exported.as_str())]);
    let found = library.battery_parameters(&vehicle_context(&vehicle()), "BAREMOD");
    assert_eq!(found.len(), 8, "{found:?}");
    for parameter in &found {
        let expected = (parameter.identifier == 0x4027).then_some("Day");
        assert_eq!(
            parameter.unit.as_deref(),
            expected,
            "0x{:04X}",
            parameter.identifier
        );
    }
}
