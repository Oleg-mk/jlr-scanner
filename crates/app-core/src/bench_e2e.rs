//! The bench end to end (ADR-0020): the shell's own services over the bench
//! transport, reading the SYNTHA vehicle the F10 fixtures describe. No serial
//! port is opened, and nothing here is evidence of any vehicle.

use super::adapter_service::{AdapterService, SystemAdapterBackend, BENCH_PORT, BENCH_TRANSPORT};
use super::battery_service::{BatteryService, BATTERY_READ_TIMEOUT};
use super::capture_service::CaptureService;
use super::ccf_service::{CcfService, CCF_READ_TIMEOUT};
use super::dtc_clear_service::{ClearResult, DtcClearService, PreparedDtcClear, DTC_CLEAR_TIMEOUT};
use super::kline_read_service::KlineReadService;
use super::live_read_service::{LiveReadService, LIVE_READ_TIMEOUT};
use super::mileage_service::{MileageService, MILEAGE_READ_TIMEOUT};
use super::module_read_service::{map_live_error, ModuleReadService, PreparedModuleRead};
use super::passport_service::{PassportService, PASSPORT_READ_TIMEOUT};
use super::routine_run_service::{self, RoutineDue, RoutineRunService, ROUTINE_STEP_TIMEOUT};
use super::session_report_service::{SessionReportService, SESSION_MODE_BENCH, SESSION_MODE_REAL};
use super::session_service::SessionService;
use super::standard_obd_service::{StandardObdService, STANDARD_OBD_TIMEOUT};
use super::sub_network_service::{SubNetworkDue, SubNetworkService};
use super::{
    lock_battery, lock_session_report, lock_sub_network, refresh_bench, unix_ms, AppCore,
    BenchBuild,
};
use app_contracts::{
    AdapterErrorCode, AdapterInfo, AdapterState, BatteryReadRequest, BatteryReadSnapshot,
    BatteryReadState, CarIdentificationState, CarNumberOutcome, CcfReadRequest, CcfReadState,
    DiagnosticErrorCategory, FaultRecords, FaultRecordsRequest, FaultRecordsState,
    LiveReadEntryRequest, LiveReadRequest, LiveReadState, MileageKind, MileageSurveyRequest,
    MileageSurveyState, ModulePassportRequest, ModulePassportState, ModuleReadKind,
    ModuleReadRequest, ModuleReadState, RouteStatus, RoutineRunRequest, RoutineRunState,
    RoutineVerdict, RoutineWithheld, StandardObdReadKind, StandardObdRequest, SubNetworkModuleRead,
    SubNetworkOutcome, SubNetworkReadRequest, SubNetworkReadSnapshot, SubNetworkReadState,
    VehicleContextInput,
};
use app_contracts::{DtcClearRequest, DtcClearState};
use bench_vehicle::BenchMood;
use diagnostic_session::KnowledgeLibrary;
use knowledge::{
    sha256_bytes, ContentFingerprint, IngestionAdapter, RedistributionStatus, SourceId,
    SourceRecord, SourceType,
};
use mongoose_jlr::bench::share_bus;
use mongoose_jlr::{
    MongooseDiagnosticError, MongooseSubNetworkResult, SubNetworkExchange, VehicleRouteId,
};
use sdd_ingest::{
    BatteryFormatting, CcfAdapter, ConverterCatalogue, DidFormattingAdapter, ModelYearTimeline,
    ModuleAccessAdapter, ModuleTextAdapter, OdstInfoAdapter, PlatformAdapter, ProcedureOffers,
    RoutineProfileAdapter, VinDecodeAdapter,
};
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use transport_api::{BenchBus, BenchRoute, CanFrame, EmptyBench};
use uds_execution::SubNetworkStep;

const PLATFORM: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_platform.xml");
/// A car whose multimedia ring is opened by a routine command (ADR-0036,
/// amendment of 2026-12-17).
const PLATFORM_ROUTINE_GATEWAY: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_platform_routine_gateway.xml");
const DIDS: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_did_formatting.xml");
const CONVERTER: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_converter.xml");
/// The Russian twins (ADR-0034, amended 2026-10-03).
const DIDS_RUS: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_did_formatting_rus.xml");
const CONVERTER_RUS: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_converter_rus.xml");
const CONVERTER_KM: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_converter_km.xml");
const MODULE_TEXT: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_module_text.xml");
const VIN_DECODE: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_vin_decode.xml");
const CCF: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_ccf_data.xml");
const CCF_OF_A_NEWER_CAR: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_ccf_data_vdf.xml");
/// The right half of a module index (`ADR-0035`): what SYNTHMOD declares it
/// will accept. It is on the bench so that the list can be walked at the
/// desk, and so that walking it proves what it is meant to prove — that
/// nothing is sent.
const MDX: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_mdx_module.xml");
/// How the car's routines are run (`ADR-0036`, amendment of 2026-12-19).
const RUN_PROFILE: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_routine_profile.xml");
/// The self tests SYNTHMOD declares, with the screen of 0x0202 (ADR-0036, step 2).
const ODST: &str = include_str!("../../../fixtures/knowledge/synthetic/f9_odst_info.xml");
/// The method the bench's DS2 module gives its fault memory by (ADR-0029,
/// amendment of 2026-12-19).
const DS2_METHOD: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_ds2_fault_memory_method.json");
/// The test-side binding of the synthetic sub-network to the adapter
/// (ADR-0039, decision 5).
const SUB_NETWORK_ROUTE: &str =
    include_str!("../../../fixtures/knowledge/synthetic/f9_sub_network_route_hypothesis.json");

fn synthetic_source(id: &str, text: &str) -> SourceRecord {
    SourceRecord {
        id: SourceId::new(id).unwrap(),
        title: format!("bench fixture {id}"),
        source_type: SourceType::Synthetic,
        origin: "shell bench test".into(),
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

/// The SYNTHA library, built the way the application builds one.
fn library() -> KnowledgeLibrary {
    library_run_by(RUN_PROFILE)
}

/// The same car with its routines run as `profile` says.
fn library_run_by(profile: &str) -> KnowledgeLibrary {
    library_of(PLATFORM, profile)
}

/// The car of a platform document, its routines run as `profile` says and
/// offered by its menu on every car.
fn library_of(platform_text: &str, profile: &str) -> KnowledgeLibrary {
    library_offered(platform_text, profile, "")
}

/// A menu in SDD's shape with one item for every procedure of a profile,
/// each under the conditions given (`<qual .../>` elements, or nothing).
fn menu_offering(profile: &str, quals: &str) -> String {
    let items: String = profile
        .split("<run_routine id=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .enumerate()
        .map(|(at, name)| {
            format!(
                "<menuitem id=\"{}\" parentid=\"0\"><qualifier>{quals}</qualifier><job_list>\
                 <job id=\"J_10\" target=\"{name}\" type=\"GA_MDXServices_01\" \
                 funcName=\"ControlRoutine\"/></job_list></menuitem>",
                100 + at
            )
        })
        .collect();
    format!("<configmenu>{items}</configmenu>")
}

/// The same car, its menu offering every procedure under `quals`.
fn library_offered(platform_text: &str, profile: &str, quals: &str) -> KnowledgeLibrary {
    library_configured(platform_text, profile, quals, CCF)
}

/// The same car, its configuration described by `ccf`.
fn library_configured(
    platform_text: &str,
    profile: &str,
    quals: &str,
    ccf: &str,
) -> KnowledgeLibrary {
    library_described(platform_text, profile, quals, ccf, DIDS)
}

/// The same car, its identifiers described by `did_text`.
fn library_described(
    platform_text: &str,
    profile: &str,
    quals: &str,
    ccf: &str,
    did_text: &str,
) -> KnowledgeLibrary {
    library_from(&manifests(platform_text, profile, quals, ccf, did_text))
}

fn library_from(manifests: &[(String, String)]) -> KnowledgeLibrary {
    KnowledgeLibrary::from_manifests(
        manifests
            .iter()
            .map(|(name, text)| (name.as_str(), text.as_str())),
    )
}

/// The catalogue, and in it these numbers of SYNTHMOD's: the identifier, its
/// bytes, the mask and SDD's name.
fn dids_with(numbers: &[(u16, usize, u32, &str)]) -> String {
    let more: String = numbers
        .iter()
        .map(|(identifier, size, mask, name)| {
            format!(
                "<KeyedData id=\"DID 0x{identifier:04X} SYNTHMOD\"><Properties><enable>\
                 <STRING-TEST-TACTIC id=\"module\"><Properties>\
                 <string1 xlink:href=\"../snapshot.xml#ModuleId\"/><string2>SYNTHMOD</string2>\
                 </Properties></STRING-TEST-TACTIC></enable><keySize>{identifier}</keySize>\
                 <dataSize>{size}</dataSize></Properties>\
                 <ReadParameter id=\"1\" mask=\"{mask}\" lsbNumber=\"0\" msbNumber=\"{}\">\
                 <Properties><name><![CDATA[{name}]]></name></Properties>\
                 <SHORTCUT id=\"CVT_SYNTH_KM\" xlink:href=\"../Converters/CVT_SYNTH_KM.xml#CVT_SYNTH_KM\"/>\
                 </ReadParameter></KeyedData>",
                size - 1
            )
        })
        .collect();
    let end = "</KeyedDataRecordContainer>";
    DIDS.replacen(end, &format!("{more}{end}"), 1)
}

fn manifests(
    platform_text: &str,
    profile: &str,
    quals: &str,
    ccf: &str,
    did_text: &str,
) -> Vec<(String, String)> {
    let mut timeline = ModelYearTimeline::new();
    for marker in ["MY08", "MY10", "MY12"] {
        timeline.observe("SYNTHA", marker).unwrap();
    }
    // The battery join of ADR-0030: the platform names the module, the
    // formatting document describes the bytes. The exporter hands the one to
    // the other, and so does the bench.
    let mut battery_formatting = BatteryFormatting::new();
    battery_formatting.insert(
        0x4028,
        "Vehicle Battery Estimated State of Charge",
        Some("size=1;mask=0xff;converter=CVT_N_PCT_OFF_0_RES_1;scale=1;offset=0;offset_first=true"),
        Some("pct"),
    );
    // The headline voltage, read the way the library converts it: (raw + 120)
    // x 0.05 V. The bench answers 132 counts, 12.6 V, and 104 on a scenario
    // ending in nine, 11.2 V (ADR-0030, 2026-09-19).
    battery_formatting.insert(
        0x402A,
        "Vehicle Battery Voltage",
        Some("size=1;mask=0xff;converter=CVT_N_VOLT_OFF_6_RES_0PT05;scale=0.05;offset=120;offset_first=true"),
        Some("V"),
    );
    // The same name in SDD's Russian, as the exporter joins it from the
    // Russian catalogue by structure (ADR-0034, amended 2026-10-03).
    assert!(battery_formatting.insert_text(0x402A, 0, "rus", "Напряжение аккумуляторной батареи"));
    let platform = PlatformAdapter::new(synthetic_source("bench-plat", platform_text))
        .unwrap()
        .with_timeline(timeline.clone())
        .with_battery_formatting(std::sync::Arc::new(battery_formatting));
    let ccf_adapter = CcfAdapter::new(synthetic_source("bench-ccf", ccf))
        .unwrap()
        .with_timeline(timeline.clone());
    let mut converters = ConverterCatalogue::new();
    converters.insert_from_xml(CONVERTER).unwrap();
    converters.insert_from_xml(CONVERTER_KM).unwrap();
    let dids = DidFormattingAdapter::new(synthetic_source("bench-did", did_text), converters)
        .unwrap()
        .with_timeline(timeline.clone());
    let platform_batch = platform.parse(platform_text).unwrap();
    let did_batch = dids.parse(did_text).unwrap();
    let mut russian_converters = ConverterCatalogue::new();
    russian_converters.insert_from_xml(CONVERTER_RUS).unwrap();
    let did_rus_batch = DidFormattingAdapter::new(
        synthetic_source("bench-did-rus", DIDS_RUS),
        russian_converters,
    )
    .unwrap()
    .with_timeline(timeline)
    .with_language("rus")
    .unwrap()
    .parse(DIDS_RUS)
    .unwrap();
    let ccf_batch = ccf_adapter.parse(ccf).unwrap();
    let text_batch = ModuleTextAdapter::new(synthetic_source("bench-text", MODULE_TEXT))
        .unwrap()
        .parse(MODULE_TEXT)
        .unwrap();
    let vin_batch = VinDecodeAdapter::new(synthetic_source("bench-vin", VIN_DECODE))
        .unwrap()
        .parse(VIN_DECODE)
        .unwrap();
    let access_batch =
        ModuleAccessAdapter::new(synthetic_source("bench-mdx", MDX), "SYNTHA", "MY10")
            .unwrap()
            .parse(MDX)
            .unwrap();
    let runs_batch =
        RoutineProfileAdapter::new(synthetic_source("bench-runs", profile), "SYNTHA", "MY10")
            .unwrap()
            .with_offers(ProcedureOffers::read(&menu_offering(profile, quals)).unwrap())
            .parse(profile)
            .unwrap();
    let odst_batch = OdstInfoAdapter::new(synthetic_source("bench-odst", ODST))
        .unwrap()
        .parse(ODST)
        .unwrap();
    vec![
        (
            "platform.json".to_string(),
            serde_json::to_string(&platform_batch).unwrap(),
        ),
        (
            "bundle.json".to_string(),
            serde_json::to_string(&vec![
                did_batch,
                did_rus_batch,
                text_batch,
                vin_batch,
                ccf_batch,
                access_batch,
                runs_batch,
                odst_batch,
            ])
            .unwrap(),
        ),
        (
            "sub_network_route.json".to_string(),
            SUB_NETWORK_ROUTE.to_string(),
        ),
        ("ds2_method.json".to_string(), DS2_METHOD.to_string()),
    ]
}

/// Every diagnostic service the application put on the bus during one bench
/// session, gathered where the vehicle receives it.
///
/// The static guard in `scripts/check-architecture.mjs` says the request
/// constructors for the stage-2 services do not exist in the live path. This
/// says the same thing from the other end, at run time and with the module's
/// declared writes, controls and routines loaded: a whole session went by and
/// the vehicle was never asked for one of them.
struct WatchingBench {
    inner: Box<dyn BenchBus>,
    seen: Arc<Mutex<BTreeSet<u8>>>,
}

impl WatchingBench {
    fn wrap(bench: &mongoose_jlr::bench::SharedBenchBus) -> Arc<Mutex<BTreeSet<u8>>> {
        let seen = Arc::new(Mutex::new(BTreeSet::new()));
        let mut guard = bench.lock().unwrap();
        let inner = std::mem::replace(&mut *guard, Box::new(EmptyBench) as Box<dyn BenchBus>);
        *guard = Box::new(WatchingBench {
            inner,
            seen: seen.clone(),
        });
        seen
    }
}

/// The service byte of a request frame, or `None` when the frame carries no
/// request: a consecutive frame, a flow control, or a payload too short. The
/// medium-speed bus of this vehicle is extended-addressed, so its ISO-TP
/// header starts one byte in; reading the layout of the wrong bus would
/// invent services that were never sent.
fn service_of(route: BenchRoute, data: &[u8]) -> Option<u8> {
    let frame = if route == BenchRoute::MsCan {
        data.get(1..)?
    } else {
        data
    };
    match frame.first()? >> 4 {
        0x0 => frame.get(1).copied(),
        0x1 => frame.get(2).copied(),
        _ => None,
    }
}

impl BenchBus for WatchingBench {
    fn on_frame(&mut self, route: BenchRoute, frame: &CanFrame) -> Vec<CanFrame> {
        if let Some(service) = service_of(route, &frame.data) {
            self.seen.lock().unwrap().insert(service);
        }
        self.inner.on_frame(route, frame)
    }

    fn tick(&mut self, route: BenchRoute) -> Vec<CanFrame> {
        self.inner.tick(route)
    }

    fn on_line_bytes(&mut self, route: BenchRoute, bytes: &[u8]) -> Vec<u8> {
        // A serial line carries its own framing, not ISO-TP; what is counted
        // here is the CAN side, where every service of stage 2 would live.
        self.inner.on_line_bytes(route, bytes)
    }

    fn has_serial_modules(&self, route: BenchRoute) -> bool {
        self.inner.has_serial_modules(route)
    }

    fn describe(&self) -> String {
        self.inner.describe()
    }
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

/// The bench is built from the library, and that build is the expensive part
/// of it: one pass over the library per surveyed module. It used to run again
/// on every connection of the bench, over a vehicle the survey had already
/// built, so switching the bench off and on after a survey stood for minutes
/// (the owner, 2026-09-18). It now runs when what it is built from changes,
/// and not otherwise.
#[test]
fn the_bench_is_built_when_what_it_is_built_from_changes_and_not_otherwise() {
    let bench = share_bus(Box::new(EmptyBench));
    let built = BenchBuild(Mutex::new(None));
    let mut session = SessionService::with_library(library());
    let scenario = bench_vehicle::SCENARIO_DEFAULT;

    // Nothing described yet: the empty bench, and asking twice changes nothing.
    assert!(!refresh_bench(&bench, &built, &session, scenario));

    // The survey describes a vehicle: the bench is built for it.
    session.survey(&vehicle());
    assert!(refresh_bench(&bench, &built, &session, scenario));
    assert!(bench.lock().unwrap().describe().contains("SYNTHA"));

    // Connecting the bench over the same vehicle and the same scenario asks
    // for the bench already standing. This is the minutes the owner waited.
    assert!(!refresh_bench(&bench, &built, &session, scenario));
    assert!(!refresh_bench(&bench, &built, &session, scenario));
    assert!(bench.lock().unwrap().describe().contains("SYNTHA"));

    // Another scenario is another set of faults: built again, and the new
    // number is what the next connection is measured against.
    assert!(refresh_bench(&bench, &built, &session, scenario + 1));
    assert!(!refresh_bench(&bench, &built, &session, scenario + 1));
    assert!(refresh_bench(&bench, &built, &session, scenario));

    // A new session describes nothing: the vehicle leaves the bench rather
    // than answering for a session that never surveyed it.
    session.clear_session();
    assert!(refresh_bench(&bench, &built, &session, scenario));
    assert!(!bench.lock().unwrap().describe().contains("SYNTHA"));
}

/// With a cable in, nobody asks the digital model anything: a car on the
/// cable does not wait for it to be built, and it is built when it is put on.
/// The first car ProwlOne DX met waited a minute and a half for what was not
/// asked of it (2027-01-01).
#[test]
fn a_car_on_a_cable_does_not_wait_for_the_digital_model_to_be_built() {
    let core = core_at(library(), vehicle());
    let built_of = || {
        let built = core.bench_build.0.lock().unwrap();
        built
            .as_ref()
            .map(|built| built.of.0.year_breakpoint.clone())
    };
    assert_eq!(built_of(), Some(Some("MY10".into())));
    let another = VehicleContextInput {
        model_year: Some(2012),
        year_breakpoint: Some("MY12".into()),
        ..vehicle()
    };

    super::lock_service(&core.adapter).pass_for_a_cable();
    core.survey_vehicle(another).unwrap();
    assert_eq!(built_of(), Some(Some("MY10".into())), "built for nobody");

    core.disconnect_adapter().unwrap();
    core.connect_bench(None).unwrap();
    assert_eq!(built_of(), Some(Some("MY12".into())));
}

/// Connecting the bench while the survey is running is answered at once.
///
/// The bench is built from what the survey finds, so it needs the session
/// the survey is holding. Waiting for it held the adapter service too, and
/// the adapter service is what every poll of the connection card takes: the
/// card stood on its empty state, offering to look for hardware, for the
/// length of the survey (the owner, 2026-09-18). The wait is now a refusal
/// with a reason, and the adapter is left alone.
#[test]
fn the_bench_refuses_at_once_while_the_session_is_busy_rather_than_waiting_for_it() {
    let bench = share_bus(Box::new(EmptyBench));
    let mut adapter = AdapterService::new(SystemAdapterBackend::new(bench.clone()));
    let session = Mutex::new(SessionService::with_library(library()));

    // The survey has the session. Nothing else may build a bench from it.
    let held = session.lock().unwrap();
    let busy = matches!(session.try_lock(), Err(std::sync::TryLockError::WouldBlock));
    assert!(
        busy,
        "the session is held, as it is for the length of a survey"
    );

    let refused = adapter.refuse_bench_while_busy();
    let error = refused.error.expect("a refusal says why");
    assert_eq!(error.code, AdapterErrorCode::SessionBusy);
    assert!(error.technical_details.is_some());
    // Refusing is not a failure of the connection: whatever was connected
    // stays, and the adapter is not put into an error state.
    assert_ne!(refused.state, AdapterState::Error);

    // The survey ends; the bench can be built and connected as usual.
    drop(held);
    let mut session = session.lock().unwrap();
    session.survey(&vehicle());
    let built = BenchBuild(Mutex::new(None));
    assert!(refresh_bench(
        &bench,
        &built,
        &session,
        bench_vehicle::SCENARIO_DEFAULT
    ));
    drop(session);
    let connected = adapter.connect_bench(bench_vehicle::SCENARIO_DEFAULT);
    assert_eq!(connected.state, AdapterState::Connected);
    assert!(bench.lock().unwrap().describe().contains("SYNTHA"));
}

/// The bench's two voltages, through the whole stack (ADR-0030, amendment
/// of 2026-09-19): a scenario ending in nine reads 11.2 V for the headline
/// voltage, inside SDD's low band, and the snapshot carries SDD's own edge;
/// the default scenario reads 12.6 V. This is the read the precondition
/// line stands on, so the line is provable without a car.
/// ADR-0030, amended 2026-11-15: the voltage at the connector through the
/// whole shell — the bench's rail, 14.0 V, or 11.2 V on a scenario ending in
/// nine, the same rail PID `0x42` reads — and a `BUSY` answer at once, with
/// nothing asked, while an operation holds the adapter.
#[test]
fn the_voltage_at_the_connector_is_read_between_operations_and_never_waits() {
    fn measured(scenario: u32) -> super::AdapterVoltageSnapshot {
        let bench = share_bus(Box::new(EmptyBench));
        let adapter = Mutex::new(AdapterService::new(SystemAdapterBackend::new(
            bench.clone(),
        )));
        let mut session = SessionService::with_library(library());
        session.survey(&vehicle());
        let built = BenchBuild(Mutex::new(None));
        assert!(refresh_bench(&bench, &built, &session, scenario));

        // No adapter yet: nothing to ask.
        let none = super::read_adapter_voltage_now(&adapter);
        assert_eq!(none.state, app_contracts::AdapterVoltageState::NoAdapter);

        let connected = adapter.lock().unwrap().connect_bench(scenario);
        assert_eq!(connected.state, AdapterState::Connected, "{connected:?}");

        // An operation holds the adapter: the answer is BUSY, at once.
        let held = adapter.lock().unwrap();
        let busy = super::read_adapter_voltage_now(&adapter);
        assert_eq!(busy.state, app_contracts::AdapterVoltageState::Busy);
        assert_eq!(busy.read_unix_ms, 0);
        drop(held);

        super::read_adapter_voltage_now(&adapter)
    }

    let healthy = measured(bench_vehicle::SCENARIO_DEFAULT);
    assert_eq!(healthy.state, app_contracts::AdapterVoltageState::Measured);
    assert_eq!(healthy.millivolts, Some(14_000));
    assert_eq!(healthy.status.as_deref(), Some("0x00000000"));
    assert_eq!(healthy.status_name.as_deref(), Some("eSuccess"));
    assert!(healthy.synthetic);
    assert!(healthy.read_unix_ms > 0);

    let low = measured(9);
    assert_eq!(low.millivolts, Some(11_200));

    // The bundle keeps the answers and is not made available by them.
    let mut report = SessionReportService::new();
    report
        .add_adapter_voltage_read(&serde_json::to_string(&healthy).unwrap())
        .unwrap();
    assert!(!report.snapshot().report_available);
}

/// A cable whose voltage stands at the end of its scale, whatever the car's is.
struct EndOfScale;

impl BenchBus for EndOfScale {
    fn on_frame(&mut self, _route: BenchRoute, _frame: &CanFrame) -> Vec<CanFrame> {
        Vec::new()
    }

    fn connector_millivolts(&self) -> Option<u32> {
        Some(36_264)
    }

    fn describe(&self) -> String {
        "SYNTHETIC: a cable that does not measure its voltage".into()
    }
}

/// ADR-0030, amended 2026-12-19: a cable that answers the end of its scale has
/// measured nothing. No number is handed on, so that nobody takes it for the
/// battery's; the record says what the cable answered.
#[test]
fn a_cable_at_the_end_of_its_scale_hands_on_no_voltage() {
    let adapter = Mutex::new(AdapterService::new(SystemAdapterBackend::new(share_bus(
        Box::new(EndOfScale),
    ))));
    let connected = adapter
        .lock()
        .unwrap()
        .connect_bench(bench_vehicle::SCENARIO_DEFAULT);
    assert_eq!(connected.state, AdapterState::Connected, "{connected:?}");

    let answer = super::read_adapter_voltage_now(&adapter);
    assert_eq!(answer.state, app_contracts::AdapterVoltageState::OffScale);
    assert_eq!(answer.millivolts, None);
    assert_eq!(answer.status_name.as_deref(), Some("eSuccess"));
    assert_eq!(
        answer.message.as_deref(),
        Some("36264 mV, the end of the adapter's scale: not a measurement")
    );
    assert!(answer.read_unix_ms > 0);
    assert!(serde_json::to_string(&answer)
        .unwrap()
        .contains("\"state\":\"OFF_SCALE\",\"millivolts\":null"));
}

/// A cable whose connector carries what it is given: nothing of a car's, or a battery.
struct Connector(u32);

impl BenchBus for Connector {
    fn on_frame(&mut self, _route: BenchRoute, _frame: &CanFrame) -> Vec<CanFrame> {
        Vec::new()
    }

    fn connector_millivolts(&self) -> Option<u32> {
        Some(self.0)
    }

    fn describe(&self) -> String {
        format!("SYNTHETIC: a connector at {} mV", self.0)
    }
}

/// ADR-0030, amended 2026-12-22: a real cable in no car read between 0 and
/// 7.9 V. Under 9 V no number is handed on, so that nobody takes the noise for
/// the battery's; the record says what was measured. At 9 V it is a battery.
#[test]
fn a_cable_in_no_car_hands_on_no_voltage() {
    fn read(millivolts: u32) -> super::AdapterVoltageSnapshot {
        let adapter = Mutex::new(AdapterService::new(SystemAdapterBackend::new(share_bus(
            Box::new(Connector(millivolts)),
        ))));
        let connected = adapter
            .lock()
            .unwrap()
            .connect_bench(bench_vehicle::SCENARIO_DEFAULT);
        assert_eq!(connected.state, AdapterState::Connected, "{connected:?}");
        super::read_adapter_voltage_now(&adapter)
    }

    let noise = read(7_900);
    assert_eq!(noise.state, app_contracts::AdapterVoltageState::NoBattery);
    assert_eq!(noise.millivolts, None);
    assert_eq!(noise.status_name.as_deref(), Some("eSuccess"));
    assert_eq!(
        noise.message.as_deref(),
        Some("7900 mV, less than a car's battery gives: the cable is not in a car, or its battery is flat")
    );
    assert!(noise.read_unix_ms > 0);
    let words = serde_json::to_value(&noise).unwrap();
    assert_eq!(words["state"], "NO_BATTERY");
    assert!(words["millivolts"].is_null());

    let nothing = read(0);
    assert_eq!(nothing.state, app_contracts::AdapterVoltageState::NoBattery);

    let battery = read(9_000);
    assert_eq!(battery.state, app_contracts::AdapterVoltageState::Measured);
    assert_eq!(battery.millivolts, Some(9_000));

    // A cable in no car has left whatever car was read (ADR-0036, amended the
    // same day); a battery at the connector has not.
    let link_after = |millivolts: u32| {
        let adapter = Mutex::new(AdapterService::new(SystemAdapterBackend::new(share_bus(
            Box::new(Connector(millivolts)),
        ))));
        adapter
            .lock()
            .unwrap()
            .connect_bench(bench_vehicle::SCENARIO_DEFAULT);
        let before = adapter.lock().unwrap().car_link();
        let _ = super::read_adapter_voltage_now(&adapter);
        let after = adapter.lock().unwrap().car_link();
        (before, after)
    };
    let (before, after) = link_after(7_900);
    assert_ne!(before, after);
    let (before, after) = link_after(12_600);
    assert_eq!(before, after);
}

/// ADR-0036, amended 2026-12-22: what a clear erases is what was read of the
/// car it is sent to. A cable connected again, or a connector that showed no
/// car's battery, wants the codes read again first.
#[test]
fn a_clear_needs_the_codes_read_on_the_same_link_to_the_car() {
    let core = core_at(library(), vehicle());
    core.set_service_mode(true).unwrap();
    let read = || {
        core.read_module(ModuleReadRequest {
            ecu_family: "SYNTHMOD".into(),
            kind: ModuleReadKind::FaultCodes,
            identifier: None,
            context: vehicle(),
        })
        .unwrap()
    };
    let clear = |link: u64| {
        core.clear_dtcs(DtcClearRequest {
            ecu_family: "SYNTHMOD".into(),
            context: vehicle(),
            link,
        })
        .unwrap()
    };
    let link = || super::lock_service(&core.adapter).car_link();
    let why = |snapshot: &app_contracts::DtcClearSnapshot| {
        snapshot
            .error
            .as_ref()
            .and_then(|error| error.technical_details.clone())
            .unwrap_or_default()
    };

    let before = read();
    assert_eq!(before.state, ModuleReadState::Succeeded);
    core.connect_bench(None).unwrap();
    core.set_service_mode(true).unwrap();
    // Named by the read the person saw: confirmed on another link.
    let refused = clear(before.link);
    assert_eq!(refused.state, DtcClearState::Failed, "{refused:?}");
    assert!(why(&refused).contains("confirm again"), "{refused:?}");
    // Named by the link in hand: nothing was read over it.
    let refused = clear(link());
    assert_eq!(refused.state, DtcClearState::Failed, "{refused:?}");
    assert!(why(&refused).contains("read them first"), "{refused:?}");

    let before = read();
    assert_eq!(before.state, ModuleReadState::Succeeded);
    super::lock_service(&core.adapter).car_link_ended();
    let refused = clear(before.link);
    assert_eq!(refused.state, DtcClearState::Failed, "{refused:?}");

    let before = read();
    assert_eq!(before.state, ModuleReadState::Succeeded);
    assert_eq!(before.link, link());
    let cleared = clear(before.link);
    assert_eq!(cleared.state, DtcClearState::Cleared, "{cleared:?}");
}

/// ADR-0036, amended 2026-12-22: a configuration read of a car stands while
/// the cable is on that car. Described again on the same link it is kept, as
/// the rule of 2026-12-19 wants; read on another link, it is forgotten, and the
/// read's own state is no longer shown as the car's.
#[test]
fn a_configuration_counts_on_the_link_it_was_read_on() {
    let core = core_at(library(), vehicle());
    let mut options = std::collections::BTreeMap::new();
    options.insert("OPTION".to_string(), "VALUE".to_string());
    let link = super::lock_service(&core.adapter).car_link();
    super::lock_session(&core.session).settle_by_configuration(&vehicle(), options, link);
    super::lock_ccf(&core.ccf).on_link(link);

    core.survey_vehicle(vehicle()).unwrap();
    assert!(super::lock_session(&core.session).holds_configuration());
    assert!(!super::lock_ccf(&core.ccf).read_on_another_link(link));

    super::lock_service(&core.adapter).car_link_ended();
    core.get_ccf_state().unwrap();
    assert!(!super::lock_ccf(&core.ccf).read_on_another_link(link + 1));
    core.survey_vehicle(vehicle()).unwrap();
    assert!(!super::lock_session(&core.session).holds_configuration());
}

/// ADR-0036, amended 2026-12-22: no clear goes out while a routine runs on
/// the car, and a new session stops a routine still running before it drops
/// what the session holds.
#[test]
fn a_clear_waits_for_a_routine_and_a_new_session_stops_one() {
    let core = Arc::new(core_at(library(), vehicle()));
    core.set_service_mode(true).unwrap();
    let read = core
        .read_module(ModuleReadRequest {
            ecu_family: "SYNTHMOD".into(),
            kind: ModuleReadKind::FaultCodes,
            identifier: None,
            context: vehicle(),
        })
        .unwrap();
    assert_eq!(read.state, ModuleReadState::Succeeded);
    let reset = || RoutineRunRequest {
        ecu_family: "SYNTHMOD".into(),
        test_id: String::new(),
        routine: Some("0x0406".into()),
        context: vehicle(),
        link: read.link,
    };
    let running = core.start_routine_run(reset()).unwrap();
    assert_eq!(running.state, RoutineRunState::Running, "{running:?}");

    let refused = core
        .clear_dtcs(DtcClearRequest {
            ecu_family: "SYNTHMOD".into(),
            context: vehicle(),
            link: read.link,
        })
        .unwrap();
    assert_eq!(refused.state, DtcClearState::Failed, "{refused:?}");
    let why = refused
        .error
        .and_then(|error| error.technical_details)
        .unwrap_or_default();
    assert!(why.contains("a routine is running"), "{why}");

    // A clear on its way keeps a routine from starting: `operations.rs`
    // holds one there (the re-audit of 2026-12-22, finding 03).
    core.stop_routine_run().unwrap();
    let running = core.start_routine_run(reset()).unwrap();
    assert_eq!(running.state, RoutineRunState::Running, "{running:?}");
    core.start_new_session();
    assert!(!super::lock_routine_run(&core.routine_run).is_running());
}

/// ADR-0043, amendment of 2026-11-30, decision 12, through the whole stack:
/// the bench does not answer a close, nor the stale close before the next
/// open; the service says the adapter stopped answering, reconnects once,
/// sends the read again, and the module answers it; what was done is on the
/// record the shell takes.
#[test]
fn the_choked_adapter_is_reconnected_once_and_the_read_sent_again() {
    let bench = share_bus(Box::new(EmptyBench));
    let mut adapter =
        AdapterService::new(SystemAdapterBackend::new(bench.clone()).with_bench_faults(
            mongoose_jlr::bench::BenchFaults {
                unanswered_closes: 2,
                ..Default::default()
            },
        ));
    let mut session = SessionService::with_library(library());
    let _ = session.survey(&vehicle());
    let built = BenchBuild(Mutex::new(None));
    assert!(refresh_bench(
        &bench,
        &built,
        &session,
        bench_vehicle::SCENARIO_DEFAULT
    ));
    let connected = adapter.connect_bench(bench_vehicle::SCENARIO_DEFAULT);
    assert_eq!(connected.state, AdapterState::Connected, "{connected:?}");
    let request = ModuleReadRequest {
        ecu_family: "SYNTHMOD".into(),
        kind: ModuleReadKind::FaultCodes,
        identifier: None,
        context: vehicle(),
    };
    let prepared = ModuleReadService::prepare(session.library(), &request).unwrap();
    // The first read answers; its close goes unanswered and is on the trace.
    let first = adapter
        .execute_uds_read(&prepared.transaction, Duration::from_secs(2))
        .expect("the bench is connected")
        .expect("the module answers");
    assert_eq!(first.raw_diagnostic_response[0], 0x59);
    assert!(first.trace.close_error.is_some(), "{:?}", first.trace);
    // The second: the stale close times out too, the service reconnects
    // once, and the read goes out again and is answered.
    let second = adapter
        .execute_uds_read(&prepared.transaction, Duration::from_secs(2))
        .expect("the bench is connected")
        .expect("answered after the reconnect");
    assert_eq!(second.raw_diagnostic_response[0], 0x59);
    let trace = adapter.last_exchange_trace().expect("connected");
    assert!(
        trace
            .recovery
            .iter()
            .any(|line| line.contains("the transport closed and opened again")),
        "{:?}",
        trace.recovery
    );
    assert!(
        trace
            .recovery
            .iter()
            .any(|line| line.contains("sent once more")),
        "{:?}",
        trace.recovery
    );
    assert_eq!(adapter.snapshot().state, AdapterState::Connected);
    // A read after that carries no recovery of its own.
    let third = adapter
        .execute_uds_read(&prepared.transaction, Duration::from_secs(2))
        .expect("the bench is connected")
        .expect("answered");
    assert_eq!(third.raw_diagnostic_response[0], 0x59);
    assert!(adapter.last_exchange_trace().unwrap().recovery.is_empty());
}

/// ADR-0043, decision 17, through the whole stack: the cable is moved to
/// another car, its link dies while the service believes it connected, and
/// the next read takes the cable up again and is answered - or the voltage
/// does, which is asked every few seconds and comes first.
#[test]
fn a_cable_moved_to_another_car_is_taken_up_again_by_the_read_and_by_the_voltage() {
    let bench = share_bus(Box::new(EmptyBench));
    let mut session = SessionService::with_library(library());
    let _ = session.survey(&vehicle());
    let built = BenchBuild(Mutex::new(None));
    assert!(refresh_bench(
        &bench,
        &built,
        &session,
        bench_vehicle::SCENARIO_DEFAULT
    ));
    let prepared = ModuleReadService::prepare(
        session.library(),
        &ModuleReadRequest {
            ecu_family: "SYNTHMOD".into(),
            kind: ModuleReadKind::FaultCodes,
            identifier: None,
            context: vehicle(),
        },
    )
    .unwrap();
    // A service whose first read is answered, and whose link is dead after it.
    let after_the_move = || {
        let mut adapter =
            AdapterService::new(SystemAdapterBackend::new(bench.clone()).with_bench_faults(
                mongoose_jlr::bench::BenchFaults {
                    link_dies_after_closes: 1,
                    ..Default::default()
                },
            ));
        let connected = adapter.connect_bench(bench_vehicle::SCENARIO_DEFAULT);
        assert_eq!(connected.state, AdapterState::Connected, "{connected:?}");
        let read = adapter
            .execute_uds_read(&prepared.transaction, Duration::from_secs(2))
            .expect("the bench is connected")
            .expect("the module answers");
        assert_eq!(read.raw_diagnostic_response[0], 0x59);
        adapter
    };

    let mut adapter = after_the_move();
    let read = adapter
        .execute_uds_read(&prepared.transaction, Duration::from_secs(2))
        .expect("the bench is connected")
        .expect("answered after the cable was taken up again");
    assert_eq!(read.raw_diagnostic_response[0], 0x59);
    let recovery = adapter.last_exchange_trace().expect("connected").recovery;
    assert!(
        recovery.iter().any(|line| line.contains("0x80070016"))
            && recovery.iter().any(|line| line.contains("sent once more")),
        "{recovery:?}"
    );
    assert_eq!(adapter.snapshot().state, AdapterState::Connected);

    let mut adapter = after_the_move();
    let voltage = adapter
        .read_connector_voltage()
        .expect("the bench is connected")
        .expect("the bench measures its voltage")
        .expect("measured after the cable was taken up again");
    assert!(voltage.measured(), "{voltage:?}");
    assert_eq!(adapter.snapshot().state, AdapterState::Connected);
}

/// The same cable gone for good: the read that met the dead link says that the
/// adapter is not there, with what the system said of it, and not that the
/// module's bus could not be opened. The check stops on it.
#[test]
fn a_read_that_left_no_cable_behind_is_the_cables_failure_and_not_the_modules() {
    let dead = || {
        mongoose_jlr::MongooseDiagnosticError::CanConnection(
            mongoose_jlr::ProtocolError::Transport(transport_api::TransportError::Io(
                "The device does not recognize the command. (0x80070016)".into(),
            )),
        )
    };
    let there = crate::name_read_failure(dead(), None, true);
    assert_eq!(
        there.category,
        app_contracts::DiagnosticErrorCategory::CanConnectionFailed
    );
    let gone = crate::name_read_failure(dead(), None, false);
    assert_eq!(
        gone.category,
        app_contracts::DiagnosticErrorCategory::AdapterNotFound
    );
    assert!(gone
        .technical_details
        .is_some_and(|details| details.contains("0x80070016")));
}

#[test]
fn a_scenario_ending_in_nine_reads_a_low_battery_through_the_whole_stack() {
    fn headline_voltage(scenario: u32) -> (String, Option<String>, u32, f64) {
        let bench = share_bus(Box::new(EmptyBench));
        let mut adapter = AdapterService::new(SystemAdapterBackend::new(bench.clone()));
        let mut session = SessionService::with_library(library());
        let survey = session.survey(&vehicle());
        let built = BenchBuild(Mutex::new(None));
        assert!(refresh_bench(&bench, &built, &session, scenario));
        let connected = adapter.connect_bench(scenario);
        assert_eq!(connected.state, AdapterState::Connected, "{connected:?}");
        let info = adapter.connected_adapter().expect("the bench is connected");
        let families: Vec<String> = survey
            .modules
            .iter()
            .map(|module| module.ecu_family.clone())
            .collect();
        let mut battery = BatteryService::new();
        let started = battery.start(session.library(), Some(&info), &vehicle(), &families);
        assert_eq!(started.state, BatteryReadState::Running, "{started:?}");
        while let Some(due) = battery.next_due() {
            let result = adapter
                .execute_uds_read(&due.transaction, BATTERY_READ_TIMEOUT)
                .expect("the bench is connected")
                .map_err(map_live_error);
            battery.record(due.index, result, None);
            battery.mark_synthetic();
        }
        let read = battery.snapshot();
        assert_eq!(read.state, BatteryReadState::Finished);
        let voltage = read
            .readings
            .iter()
            .find(|row| row.role == "VOLTAGE" && row.headline && row.value.is_some())
            .expect("the headline voltage is read");
        assert_eq!(voltage.identifier, "0x402A");
        assert_eq!(voltage.route_validation, "SYNTHETIC");
        // The platform's own row, named in SDD's Russian through the twin
        // the platform adapter records (ADR-0034, amended 2026-10-03).
        assert_eq!(
            voltage.parameter_texts.get("rus").map(String::as_str),
            Some("Напряжение аккумуляторной батареи")
        );
        // The legislated read of the same rail, PID 0x42, through the
        // standard's own service: the interface stands on whichever of the
        // two is fresher, so the bench has to give them one answer.
        let legislated = StandardObdRequest {
            kind: StandardObdReadKind::CurrentData,
            responder: 0,
            items: vec!["0x42".into()],
            context: vehicle(),
        };
        let prepared = StandardObdService::prepare(&legislated).expect("the standard prepares it");
        let result = adapter
            .execute_j1979_read(&prepared.transaction, STANDARD_OBD_TIMEOUT)
            .expect("the bench is connected")
            .map_err(map_live_error);
        let mut standard = StandardObdService::new();
        let rail = standard.finish(
            &legislated,
            Some(&prepared),
            Some(&info),
            Some(session.library()),
            result,
        );
        assert_eq!(rail.state, ModuleReadState::Succeeded, "{rail:?}");
        assert_eq!(rail.values[0].unit, "V", "{:?}", rail.values[0]);
        let over_obd = rail.values[0].number.expect("a number");
        (
            voltage.value.clone().unwrap(),
            voltage.unit.clone(),
            read.sdd_low_voltage_max_mv,
            over_obd,
        )
    }

    // The decoder writes the converter's own step, two decimals for 0.05 V;
    // the number is what matters here.
    let (volts, unit, edge, over_obd) = headline_voltage(9);
    let low: f64 = volts.parse().expect("a number");
    assert!((low - 11.2).abs() < 1e-9, "{volts} V");
    assert_eq!(unit.as_deref(), Some("V"));
    assert_eq!(edge, 11_600, "SDD's own edge travels with the snapshot");
    assert!(
        (over_obd - 11.2).abs() < 1e-9,
        "the legislated read says the same rail: {over_obd} V"
    );
    let (volts, _, _, over_obd) = headline_voltage(bench_vehicle::SCENARIO_DEFAULT);
    let healthy: f64 = volts.parse().expect("a number");
    assert!((healthy - 12.6).abs() < 1e-9, "{volts} V");
    assert!((over_obd - 14.0).abs() < 1e-9, "{over_obd} V");
}

/// A self test SDD runs in the default session is run there (ADR-0036,
/// amendment of 2026-12-19): the default session asked for, the start, no
/// keep-alive and no results. Until that day the bench itself refused every
/// routine outside the extended session, whatever the module's data said.
#[test]
fn a_self_test_sdd_runs_in_the_default_session_runs_there() {
    let of_the_extended_session = "<time>2500</time>\n\t\t\t<session>EXTENDED_LOCKED</session>";
    let results = "<routine_stop_parameters/>\n\t\t<routine_request_results_parameters/>";
    assert!(RUN_PROFILE.contains(of_the_extended_session) && RUN_PROFILE.contains(results));
    let profile = RUN_PROFILE
        .replace(
            of_the_extended_session,
            "<time>2500</time><session>DEFAULT</session>",
        )
        .replace(results, "");

    let bench = share_bus(Box::new(EmptyBench));
    let mut adapter = AdapterService::new(SystemAdapterBackend::new(bench.clone()));
    adapter.connect_bench(bench_vehicle::SCENARIO_DEFAULT);
    let info = adapter.connected_adapter().expect("the bench is connected");
    let mut session = SessionService::with_library(library_run_by(&profile));
    let survey = session.survey(&vehicle());
    let _ = refresh_bench(
        &bench,
        &BenchBuild(Mutex::new(None)),
        &session,
        bench_vehicle::SCENARIO_DEFAULT,
    );
    let synthmod = survey
        .modules
        .iter()
        .find(|module| module.ecu_family == "SYNTHMOD")
        .expect("SYNTHMOD is surveyed");

    let request = RoutineRunRequest {
        ecu_family: "SYNTHMOD".into(),
        test_id: "202".into(),
        routine: None,
        context: vehicle(),
        link: 0,
    };
    let prepared = RoutineRunService::prepare(session.library(), synthmod, &request)
        .expect("the profile runs it in the default session");
    let started = adapter
        .execute_uds_command(adapter.car_link(), &prepared.start, ROUTINE_STEP_TIMEOUT)
        .expect("the bench is connected");
    let mut routine = RoutineRunService::new();
    let running = routine.start(
        &request,
        prepared,
        Some(&info),
        adapter.car_link(),
        None,
        true,
        started,
    );
    assert_eq!(running.state, RoutineRunState::Running, "{running:?}");
    assert_eq!(running.session.as_deref(), Some("0x01"));
    assert_eq!(
        running
            .exchanges
            .iter()
            .map(|(request, answer)| (request.as_str(), answer.as_str()))
            .collect::<Vec<_>>(),
        [
            ("10 01", "50 01 00 32 01 F4"),
            ("31 01 02 02", "71 01 02 02")
        ]
    );
    // Nothing more is asked: the run is over when its time is, and no other
    // session was opened that would have to be left.
    assert_eq!(routine.next_due(), None);
    let done = routine.record_time_over();
    assert_eq!(done.state, RoutineRunState::Completed, "{done:?}");
    assert_eq!(done.verdict, None);
    assert_eq!(done.exchanges.len(), 2);
    assert!(!routine.session_to_leave());
}

/// A newer car gives its whole configuration in one answer, behind a list of
/// its blocks and the largest of them in numbered rows (ADR-0028, amended
/// 2026-12-19). It is planned as one read, comes over the bench's CAN in its
/// hundred and fifty frames, and every parameter is read out of its block.
#[test]
fn a_newer_cars_configuration_comes_in_one_answer_and_is_read_out_of_it() {
    let described = CCF_OF_A_NEWER_CAR
        .replace("GATEMOD", "SYNTHMOD")
        .replace("MY12", "MY10");
    let bench = share_bus(Box::new(EmptyBench));
    let mut adapter = AdapterService::new(SystemAdapterBackend::new(bench.clone()));
    adapter.connect_bench(bench_vehicle::SCENARIO_DEFAULT);
    let info = adapter.connected_adapter().expect("the bench is connected");
    let mut session =
        SessionService::with_library(library_configured(PLATFORM, RUN_PROFILE, "", &described));
    session.survey(&vehicle());
    let _ = refresh_bench(
        &bench,
        &BenchBuild(Mutex::new(None)),
        &session,
        bench_vehicle::SCENARIO_DEFAULT,
    );

    let mut ccf = CcfService::new();
    let started = ccf.start(session.library(), Some(&info), &vehicle());
    assert_eq!(started.state, CcfReadState::Running, "{started:?}");
    assert_eq!(started.scheme.as_deref(), Some("vdf"));
    assert_eq!(started.planned, 1, "one identifier holds both blocks");
    let due = ccf.next_due().expect("the one read");
    let result = adapter
        .execute_uds_read(&due.transaction, CCF_READ_TIMEOUT)
        .expect("the bench is connected")
        .map_err(map_live_error);
    let mut answer = result.clone();
    ccf.record(due.index, result, None);
    ccf.set_routines(None);
    let read = ccf.snapshot();
    assert_eq!(read.state, CcfReadState::Finished);
    assert_eq!(read.reads[0].identifier, "0xEE00");
    assert_eq!(read.reads[0].blocks, ["CCF", "ITP"]);
    assert_eq!(read.reads[0].bytes, Some(1028));
    assert_eq!(read.reads[0].reason, None, "{:?}", read.reads);
    let row = |name: &str| {
        read.readings
            .iter()
            .find(|row| row.parameter == name)
            .unwrap_or_else(|| panic!("{name}: {:?}", read.readings))
            .clone()
    };
    assert_eq!(
        row("PARAM_SYNTH_BRAND").option_name.as_deref(),
        Some("ALPHA")
    );
    assert!(row("PARAM_SYNTH_PLANT").raw.is_some());

    // The same answer with one row of the block numbered as no row is: the
    // block is not read, and the other one of the answer still is.
    let raw = &mut answer.as_mut().unwrap().raw_diagnostic_response;
    let first_row = 3 + 20;
    assert_eq!(raw[first_row], 1, "62 EE 00, the list, the first row");
    raw[first_row] = 0xFE;
    let mut ccf = CcfService::new();
    ccf.start(session.library(), Some(&info), &vehicle());
    let due = ccf.next_due().expect("the one read");
    ccf.record(due.index, answer, None);
    ccf.set_routines(None);
    let read = ccf.snapshot();
    assert_eq!(
        read.reads[0].reason.as_deref(),
        Some("the answer holds 1028 byte(s); CCF has no row 0x01")
    );
    assert_eq!(read.readings.len(), 1, "{:?}", read.readings);
    assert_eq!(read.readings[0].parameter, "PARAM_SYNTH_PLANT");
}

/// A module of a KWP2000 line gives its faults in two blocks, a bit to each,
/// and is read so through the whole stack (ADR-0029, amendment of
/// 2026-12-19); and it is cleared as it was. Until that day it was asked for a
/// list of codes SDD does not ask it for, and the bench knew no module of such
/// a line by its address, so nobody could have seen it.
#[test]
fn a_module_of_a_kwp2000_line_is_read_by_its_two_blocks_and_cleared() {
    let on_the_line = PLATFORM.replace("KW2000STAR", "KW2000").replace(
        "<wakeup type=\"bmw_kw2000_star\"/>",
        "<wakeup type=\"kw2000_fast\"/>\
         <connection><pin type=\"K_LINE\">K_LINE_PIN_7</pin></connection>",
    );
    let mut session = SessionService::with_library(library_of(&on_the_line, RUN_PROFILE));
    let survey = session.survey(&vehicle());
    let module = survey
        .modules
        .iter()
        .find(|module| module.ecu_family == "STARMOD")
        .expect("STARMOD is surveyed");
    assert_eq!(module.protocol.as_deref(), Some("KW2000"));
    assert_eq!(module.dtc_read.status, RouteStatus::Reachable, "{module:?}");

    let request = ModuleReadRequest {
        ecu_family: "STARMOD".into(),
        kind: ModuleReadKind::FaultCodes,
        identifier: None,
        context: vehicle(),
    };
    // A scenario of the bench in which this module holds a fault.
    let (mut adapter, info, read, record) = (1..60)
        .find_map(|scenario| {
            let bench = share_bus(Box::new(EmptyBench));
            let mut adapter = AdapterService::new(SystemAdapterBackend::new(bench.clone()));
            adapter.connect_bench(scenario);
            let info = adapter.connected_adapter().expect("the bench is connected");
            let _ = refresh_bench(&bench, &BenchBuild(Mutex::new(None)), &session, scenario);
            let (read, record) = read_over_the_line(&mut adapter, &info, &session, &request);
            assert_eq!(read.state, ModuleReadState::Succeeded, "{read:?}");
            (!read.dtcs.is_empty()).then_some((adapter, info, read, record))
        })
        .expect("some scenario has a fault in this module");
    assert_eq!(record.protocol, "KW2000");
    let kept = serde_json::to_string(&record).unwrap();
    assert!(
        kept.contains("1 fault(s); DTC_12 in 0x47 and 0x11"),
        "{kept}"
    );
    assert_eq!(read.request_hex, "82 12 F1 21 47 ED");
    let codes: Vec<&str> = read.dtcs.iter().map(|dtc| dtc.code.as_str()).collect();
    assert_eq!(codes, ["DTC_12"]);
    // The module says no more of a fault than that it is there.
    for dtc in &read.dtcs {
        assert_eq!((dtc.present, dtc.status.as_str()), (None, ""));
        assert_eq!((dtc.failure_type.as_str(), &dtc.description), ("", &None));
    }

    let clear = DtcClearRequest {
        ecu_family: "STARMOD".into(),
        context: vehicle(),
        link: 0,
    };
    let prepared = DtcClearService::prepare(session.library(), &clear)
        .expect("the clear takes the plan of the read");
    let PreparedDtcClear::Kline { ref service, .. } = prepared else {
        panic!("STARMOD is on a K-line");
    };
    assert_eq!(
        service.transaction().encoded_payload()[3..6],
        [0x14, 0xFF, 0xFF]
    );
    let result = adapter
        .execute_kline_command(adapter.car_link(), service, DTC_CLEAR_TIMEOUT)
        .expect("the bench is connected");
    let cleared = DtcClearService::new().finish(
        &clear,
        Some(&prepared),
        Some(&info),
        Some(&(read, record)),
        Ok(ClearResult::Kline(result)),
    );
    assert_eq!(cleared.state, DtcClearState::Cleared, "{cleared:?}");
    let (again, _) = read_over_the_line(&mut adapter, &info, &session, &request);
    assert_eq!(again.state, ModuleReadState::Succeeded, "{again:?}");
    assert!(again.dtcs.is_empty(), "{again:?}");
}

/// One read over a serial line of the bench, prepared, sent and finished.
fn read_over_the_line(
    adapter: &mut AdapterService<SystemAdapterBackend>,
    info: &AdapterInfo,
    session: &SessionService,
    request: &ModuleReadRequest,
) -> (
    app_contracts::ModuleReadSnapshot,
    app_contracts::ModuleReadReport,
) {
    let prepared = KlineReadService::prepare(session.library(), request)
        .expect("the module is on a K-line")
        .expect("its read prepares from the library");
    let result = adapter
        .execute_kline_read(&prepared.transaction, Duration::from_secs(2))
        .expect("the bench is connected")
        .map_err(map_live_error);
    KlineReadService::finish(
        request,
        &prepared,
        Some(info),
        Some(session.library()),
        true,
        result,
        None,
    )
}

#[test]
fn the_bench_connects_without_a_port_reads_the_surveyed_vehicle_and_marks_everything_synthetic() {
    let bench = share_bus(Box::new(EmptyBench));
    let mut adapter = AdapterService::new(SystemAdapterBackend::new(bench.clone()));

    // Connect: no port, no discovery, the stand-in adapter's own board info.
    let connected = adapter.connect_bench(bench_vehicle::SCENARIO_DEFAULT);
    assert_eq!(
        connected.state,
        AdapterState::Connected,
        "{:?}",
        connected.error
    );
    assert!(adapter.is_bench());
    let info = adapter.connected_adapter().expect("the bench is connected");
    assert_eq!(info.transport, BENCH_TRANSPORT);
    assert_eq!(info.port, BENCH_PORT);
    assert!(!info.board_info.raw_response_hex.is_empty());
    // A refresh while on the bench leaves it connected: no port to lose.
    assert_eq!(adapter.discover().state, AdapterState::Connected);

    // The session describes SYNTHA; the bench follows the session.
    let mut session = SessionService::with_library(library());
    let survey = session.survey(&vehicle());
    let _ = refresh_bench(
        &bench,
        &BenchBuild(Mutex::new(None)),
        &session,
        bench_vehicle::SCENARIO_DEFAULT,
    );
    assert!(bench.lock().unwrap().describe().contains("SYNTHA"));
    // From here the vehicle keeps a tally of what it was asked for.
    let services = WatchingBench::wrap(&bench);

    // One identifier read through the real stack: prepared from the library,
    // executed over the adapter protocol, decoded, then marked.
    let synthmod = survey
        .modules
        .iter()
        .find(|module| module.ecu_family == "SYNTHMOD")
        .expect("SYNTHMOD is surveyed");
    // What this module declares it will accept, on the bench, in the order
    // and the words the panel shows (`ADR-0035`). Seven rows over the two
    // sections of the index: two identifiers it takes a value for, one output
    // it lets be driven, four routines it runs itself - one of them, 0x0406
    // under the name "Reset All Adaptions", in the reviewed table of
    // ADR-0036 (2026-11-28) and so marked runnable; the others not.
    let accepted = &synthmod.accepted_operations;
    let listed: Vec<(&str, &str, &str)> = accepted
        .iter()
        .map(|operation| {
            (
                operation.kind.as_str(),
                operation.identifier.as_str(),
                operation.safety_class.as_str(),
            )
        })
        .collect();
    assert_eq!(
        listed,
        vec![
            ("CONTROL", "0x0300", "VOLATILE_CONTROL"),
            ("ROUTINE", "0x0202", "SERVICE_ROUTINE"),
            ("ROUTINE", "0x0400", "SERVICE_ROUTINE"),
            ("ROUTINE", "0x0406", "SERVICE_ROUTINE"),
            ("ROUTINE", "0x0500", "SERVICE_ROUTINE"),
            ("WRITE", "0x0200", "PERSISTENT_CHANGE"),
            ("WRITE", "0x0500", "PERSISTENT_CHANGE"),
        ],
        "{accepted:?}"
    );
    // Every one of them costs the extended session, and none is offered in
    // the default one: the first thing stage 2 would have to send is 0x10 03.
    assert!(
        accepted
            .iter()
            .all(|operation| operation.sessions.iter().any(|session| session == "03")),
        "{accepted:?}"
    );
    let control = accepted
        .iter()
        .find(|operation| operation.kind == "CONTROL")
        .expect("the controllable identifier is listed");
    assert_eq!(control.service.as_deref(), Some("0x2F"));
    assert_eq!(control.security.as_deref(), Some("level_1"));
    let clear_adaptions = accepted
        .iter()
        .find(|operation| operation.identifier == "0x0400")
        .expect("the routine is listed");
    assert_eq!(clear_adaptions.service.as_deref(), Some("0x31"));
    assert_eq!(clear_adaptions.max_run_time.as_deref(), Some("30"));
    assert_eq!(clear_adaptions.restart_while_running.as_deref(), Some("no"));
    assert_eq!(
        clear_adaptions.runnable, None,
        "0x0400 'Synthetic clear adaptions' is no line of the reviewed table"
    );
    let reset = accepted
        .iter()
        .find(|operation| operation.identifier == "0x0406")
        .expect("the reset is listed");
    assert_eq!(reset.name.as_deref(), Some("Reset All Adaptions"));
    assert_eq!(reset.runnable.as_deref(), Some("LEARNED_VALUES"));
    assert!(
        accepted
            .iter()
            .filter(|operation| operation.identifier != "0x0406")
            .all(|operation| operation.runnable.is_none()),
        "{accepted:?}"
    );
    // A module that declares none of this is given none of it.
    let othermod = survey
        .modules
        .iter()
        .find(|module| module.ecu_family == "OTHERMOD")
        .expect("OTHERMOD is surveyed");
    assert!(othermod.accepted_operations.is_empty());
    // A module behind a gateway SDD reaches by network address (ADR-0039):
    // surveyed as a hypothesis on its main bus's route, with the gateway
    // named from the data. The bench answers for it below like any module
    // of that bus; its gateway is never spoken to.
    let tvmod = survey
        .modules
        .iter()
        .find(|module| module.ecu_family == "TVMOD")
        .expect("TVMOD is surveyed");
    assert_eq!(
        tvmod.identifier_read.status,
        RouteStatus::Hypothesis,
        "{tvmod:?}"
    );
    assert_eq!(tvmod.backend_route.as_deref(), Some("hs-can"));
    assert_eq!(tvmod.route_validation, "UNVERIFIED");
    let gateway = tvmod.gateway.as_ref().expect("the data names the gateway");
    assert_eq!(gateway.module, "SYNTHMOD_SYSTEM_A");
    assert_eq!(gateway.access_method, "NETWORK_ADDRESSED");

    let identifier = synthmod
        .readable_identifiers
        .first()
        .expect("SYNTHMOD has a readable identifier")
        .identifier
        .clone();
    let live_identifier = identifier.clone();
    let request = ModuleReadRequest {
        ecu_family: "SYNTHMOD".into(),
        kind: ModuleReadKind::Identifier,
        identifier: Some(identifier),
        context: vehicle(),
    };
    let prepared = ModuleReadService::prepare(session.library(), &request)
        .expect("the read prepares from the library");
    let result = adapter
        .execute_uds_read(&prepared.transaction, Duration::from_secs(2))
        .expect("the bench is connected")
        .map_err(map_live_error);
    let mut reads = ModuleReadService::new();
    let read = reads.finish(
        &request,
        Some(&prepared),
        Some(&info),
        Some(session.library()),
        result,
    );
    assert_eq!(read.state, ModuleReadState::Succeeded, "{read:?}");
    // The name in SDD's Russian beside the English (ADR-0034, amended
    // 2026-10-03), from the Russian twin of the catalogue, joined by
    // structure: every decoded parameter carries it, and it is not the
    // English repeated.
    assert!(!read.parameters.is_empty(), "{read:?}");
    for parameter in &read.parameters {
        let russian = parameter
            .name_texts
            .get("rus")
            .unwrap_or_else(|| panic!("no Russian name for {parameter:?} of {live_identifier}"));
        assert_ne!(russian, &parameter.name, "{parameter:?}");
        assert!(
            russian
                .chars()
                .any(|c| ('\u{0400}'..='\u{04FF}').contains(&c)),
            "{russian}"
        );
    }
    assert_ne!(read.route_validation, "SYNTHETIC");
    assert_eq!(reads.mark_synthetic().route_validation, "SYNTHETIC");
    let read_json = reads.report_json().unwrap();
    assert!(read_json.contains("SYNTHETIC"));

    // A module on a K-line, read over the K-line (ADR-0029 slice B): the
    // same stack, a serial line instead of a bus. DS2MOD is on DS2_PIN7 at
    // node 0x72, and the bench answers in DS2's own framing.
    let ds2_request = ModuleReadRequest {
        ecu_family: "DS2MOD".into(),
        kind: ModuleReadKind::Identifier,
        identifier: None,
        context: vehicle(),
    };
    let ds2_prepared = KlineReadService::prepare(session.library(), &ds2_request)
        .expect("DS2MOD is a K-line module")
        .expect("its identification prepares from the library");
    assert_eq!(ds2_prepared.transaction.backend_route(), "k-line-7");
    assert_eq!(ds2_prepared.transaction.node_address(), 0x72);
    assert_eq!(ds2_prepared.transaction.protocol_family(), "DS2");
    let ds2_result = adapter
        .execute_kline_read(&ds2_prepared.transaction, Duration::from_secs(2))
        .expect("the bench is connected")
        .map_err(map_live_error);
    let (ds2_read, ds2_record) = KlineReadService::finish(
        &ds2_request,
        &ds2_prepared,
        Some(&info),
        Some(session.library()),
        true,
        ds2_result,
        None,
    );
    assert_eq!(ds2_read.state, ModuleReadState::Succeeded, "{ds2_read:?}");
    // Every value the bench gives is synthetic and says so (ADR-0020).
    assert_eq!(ds2_read.route_validation, "SYNTHETIC");
    assert_eq!(ds2_record.route_validation, "SYNTHETIC");
    assert_eq!(ds2_record.protocol, "DS2");
    assert_eq!(ds2_record.request_id, "node 0x72");
    let identification = ds2_read
        .parameters
        .first()
        .expect("the module answered its identification");
    let text = identification
        .value
        .as_deref()
        .expect("the identification is text");
    assert!(
        text.starts_with("BN"),
        "the bench's own prefix, which no real part carries: {text}"
    );

    // And its fault memory, in the same shape a CAN module's codes arrive in.
    let ds2_faults = ModuleReadRequest {
        kind: ModuleReadKind::FaultCodes,
        ..ds2_request.clone()
    };
    let faults_prepared = KlineReadService::prepare(session.library(), &ds2_faults)
        .expect("DS2MOD is a K-line module")
        .expect("its fault memory prepares too");
    assert_eq!(
        faults_prepared.transaction.capability_id(),
        "ds2.fault_memory.read_only"
    );
    let faults_result = adapter
        .execute_kline_read(&faults_prepared.transaction, Duration::from_secs(2))
        .expect("the bench is connected")
        .map_err(map_live_error);
    let (faults_read, faults_record) = KlineReadService::finish(
        &ds2_faults,
        &faults_prepared,
        Some(&info),
        Some(session.library()),
        true,
        faults_result,
        None,
    );
    assert_eq!(
        faults_read.state,
        ModuleReadState::Succeeded,
        "{faults_read:?}"
    );
    // The count first, then each by its number; the first is there now and
    // the rest are stored, in the module's own words and not in a status byte
    // it does not have.
    assert!(!faults_read.dtcs.is_empty(), "{faults_read:?}");
    assert_eq!(faults_read.dtcs[0].present, Some(true));
    assert!(faults_read.dtcs[1..]
        .iter()
        .all(|dtc| dtc.present == Some(false)));
    assert!(faults_read.dtcs.iter().all(|dtc| dtc.status.is_empty()));
    assert_eq!(faults_read.request_hex, "72 05 04 00 73");
    let line = faults_record
        .raw_diagnostic_response
        .clone()
        .expect("what the line carried is on the record");
    for number in 0..=faults_read.dtcs.len() {
        assert!(
            line.contains(&format!("72 05 04 {number:02X}")),
            "the echo of request {number} is in {line}"
        );
    }
    // Taken in as the shell's own command takes it in, so the clear below
    // finds what it will have erased.
    let ds2_codes_read = faults_read.dtcs.len();
    reads.adopt(faults_read, faults_record);

    // Fault codes: the bench answers with codes the library describes.
    let request = ModuleReadRequest {
        ecu_family: "SYNTHMOD".into(),
        kind: ModuleReadKind::FaultCodes,
        identifier: None,
        context: vehicle(),
    };
    let prepared = ModuleReadService::prepare(session.library(), &request).unwrap();
    let result = adapter
        .execute_uds_read(&prepared.transaction, Duration::from_secs(2))
        .unwrap()
        .map_err(map_live_error);
    let faults = reads.finish(
        &request,
        Some(&prepared),
        Some(&info),
        Some(session.library()),
        result,
    );
    assert_eq!(faults.state, ModuleReadState::Succeeded, "{faults:?}");

    // The module behind the gateway (ADR-0039), read over the main bus's
    // route like any module of that bus: the request goes to its own
    // identifier and the answer comes back from it; the gateway module is
    // not addressed. The route stays what the survey said it was.
    let tv_request = ModuleReadRequest {
        ecu_family: "TVMOD".into(),
        kind: ModuleReadKind::FaultCodes,
        identifier: None,
        context: vehicle(),
    };
    let tv_prepared = ModuleReadService::prepare(session.library(), &tv_request).unwrap();
    let tv_result = adapter
        .execute_uds_read(&tv_prepared.transaction, Duration::from_secs(2))
        .unwrap()
        .map_err(map_live_error);
    let tv_read = reads.finish(
        &tv_request,
        Some(&tv_prepared),
        Some(&info),
        Some(session.library()),
        tv_result,
    );
    assert_eq!(tv_read.state, ModuleReadState::Succeeded, "{tv_read:?}");
    assert_eq!(tv_read.route_validation, "UNVERIFIED", "{tv_read:?}");

    // The legislated services (ADR-0022, decision 7): prepared from the
    // standard, executed over the adapter protocol, decoded by the codec —
    // engine speed and vehicle speed from the engine controller at 0x7E0 —
    // then marked synthetic like everything the bench answers.
    let legislated = StandardObdRequest {
        kind: StandardObdReadKind::CurrentData,
        responder: 0,
        items: vec!["0x0C".into(), "0x0D".into()],
        context: vehicle(),
    };
    let prepared = StandardObdService::prepare(&legislated).expect("the standard prepares it");
    assert_eq!(prepared.transaction.encoded_payload(), [0x01, 0x0C, 0x0D]);
    let result = adapter
        .execute_j1979_read(&prepared.transaction, STANDARD_OBD_TIMEOUT)
        .expect("the bench is connected")
        .map_err(map_live_error);
    let mut standard = StandardObdService::new();
    let read = standard.finish(
        &legislated,
        Some(&prepared),
        Some(&info),
        Some(session.library()),
        result,
    );
    assert_eq!(read.state, ModuleReadState::Succeeded, "{read:?}");
    assert_eq!(read.responder, "0x7E0 → 0x7E8");
    assert_eq!(read.values[0].name, "engine speed");
    assert_eq!(read.values[0].number, Some(750.0));
    assert_eq!(read.values[0].unit, "rpm");
    assert_eq!(read.values[1].name, "vehicle speed");
    assert_eq!(read.route_validation, "SOURCE_BACKED");
    assert_eq!(standard.mark_synthetic().route_validation, "SYNTHETIC");
    let standard_json = standard.report_json().unwrap();
    assert!(standard_json.contains("\"route_validation\": \"SYNTHETIC\""));
    // The stored codes are the scenario's, worded in the tester's languages.
    let codes = StandardObdRequest {
        kind: StandardObdReadKind::StoredDtcs,
        responder: 0,
        items: Vec::new(),
        context: vehicle(),
    };
    let prepared = StandardObdService::prepare(&codes).unwrap();
    let result = adapter
        .execute_j1979_read(&prepared.transaction, STANDARD_OBD_TIMEOUT)
        .unwrap()
        .map_err(map_live_error);
    let read = standard.finish(
        &codes,
        Some(&prepared),
        Some(&info),
        Some(session.library()),
        result,
    );
    assert_eq!(read.state, ModuleReadState::Succeeded, "{read:?}");
    assert_eq!(read.dtc_kind.as_deref(), Some("stored"));
    assert!(
        !read.dtcs.is_empty(),
        "scenario 1 gives the engine controller codes"
    );

    // Live reading (ADR-0022): a set of two, one of which the library cannot
    // plan; the loop steps, the floor refuses a step that comes too soon, and
    // every sample is the bench's, so synthetic.
    let mut live = LiveReadService::new();
    let live_request = LiveReadRequest {
        entries: vec![
            LiveReadEntryRequest {
                ecu_family: "SYNTHMOD".into(),
                identifier: live_identifier.clone(),
            },
            LiveReadEntryRequest {
                ecu_family: "SYNTHMOD".into(),
                identifier: "0xDEAD".into(),
            },
        ],
        context: vehicle(),
    };
    let started = live.start(session.library(), Some(&info), &live_request);
    assert_eq!(started.state, LiveReadState::Running, "{started:?}");
    assert_eq!(started.entries.len(), 2);
    assert!(
        started.entries[1].dropped && started.entries[1].reason.is_some(),
        "an identifier the library does not list never joins the set: {:?}",
        started.entries[1]
    );
    assert_eq!(started.cadence_floor_ms, 100);

    let step =
        |live: &mut LiveReadService, adapter: &mut AdapterService<SystemAdapterBackend>| match live
            .next_due()
        {
            Some(due) => {
                let result = adapter
                    .execute_uds_read(&due.transaction, LIVE_READ_TIMEOUT)
                    .expect("the bench is connected")
                    .map_err(map_live_error);
                live.record(due.index, result, None);
                live.mark_synthetic()
            }
            None => live.snapshot(),
        };

    let first = step(&mut live, &mut adapter);
    assert_eq!(first.samples, 1, "{first:?}");
    assert_eq!(first.route_validation, "SYNTHETIC");
    assert!(!first.values.is_empty(), "the catalogue decoded the answer");
    let too_soon = step(&mut live, &mut adapter);
    assert_eq!(
        too_soon.samples, 1,
        "a step sooner than the floor allows is refused, not queued"
    );
    std::thread::sleep(super::live_read_service::LIVE_READ_FLOOR);
    let second = step(&mut live, &mut adapter);
    assert_eq!(second.samples, 2, "{second:?}");
    assert!(
        second.rounds >= 1,
        "the one live entry is a round of its own"
    );
    assert_eq!(second.values[0].samples, 2);

    let stopped = live.stop("stopped by the tester");
    assert_eq!(stopped.state, LiveReadState::Stopped);
    assert_eq!(
        stopped.stopped_reason.as_deref(),
        Some("stopped by the tester")
    );
    let live_json = live.report_json().expect("a stopped run is a report");
    assert!(live_json.contains("prowlone.live-read-run"), "{live_json}");
    assert!(live_json.contains("\"safety_class\": \"READ_ONLY\""));
    assert!(live_json.contains("\"route_validation\": \"SYNTHETIC\""));
    assert!(
        live_json.contains("\"at_ms\""),
        "the series carries its clock"
    );
    // The same series as a spreadsheet (ADR-0022 §5, amended): one header,
    // one row per parameter per sample, every row carrying what it is
    // worth. On the bench that is SYNTHETIC, in the file as on the screen.
    let csv = live.samples_csv().expect("a run with samples exports");
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(
        lines[0],
        "at_ms,ecu_family,identifier,parameter,value,unit,state_or_note,response_hex,worth"
    );
    assert!(lines.len() > 1, "{csv}");
    for row in &lines[1..] {
        assert!(
            row.ends_with(",SYNTHETIC"),
            "every exported row says what it is worth: {row}"
        );
        assert!(row.starts_with(char::is_numeric), "the clock leads: {row}");
    }
    assert!(
        csv.contains("SYNTHMOD"),
        "the module the sample came from: {csv}"
    );

    // Handed over once: a second stop cannot record the same run twice.
    assert!(live.take_report_json().is_some());
    assert!(live.take_report_json().is_none());
    // The export is a rendering of the run, not of the report: it survives
    // the bundle taking the report away.
    assert!(live.samples_csv().is_ok());
    // The odometer read from every module (ADR-0024): the catalogue names a
    // distance for SYNTHMOD, and the legislated counter beside it must not be
    // mistaken for one.
    let mut mileage = MileageService::new();
    let started = mileage.start(
        session.library(),
        Some(&info),
        &vehicle(),
        &["SYNTHMOD".to_string()],
    );
    assert_eq!(started.state, MileageSurveyState::Running, "{started:?}");
    assert_eq!(started.planned, 1, "one identifier carries a distance");

    while let Some(due) = mileage.next_due() {
        let result = adapter
            .execute_uds_read(&due.transaction, MILEAGE_READ_TIMEOUT)
            .expect("the bench is connected")
            .map_err(map_live_error);
        mileage.record(due.index, result, None);
        mileage.mark_synthetic();
    }
    let surveyed = mileage.snapshot();
    assert_eq!(surveyed.state, MileageSurveyState::Finished);
    assert_eq!(surveyed.asked, 1);
    assert_eq!(
        surveyed.readings.len(),
        1,
        "only the running total is a mileage; the lamp counter beside it is not: {:?}",
        surveyed.readings
    );
    let row = &surveyed.readings[0];
    assert_eq!(row.parameter, "Total distance");
    // Named in SDD's Russian beside the English (ADR-0034, amended).
    assert_eq!(
        row.parameter_texts.get("rus").map(String::as_str),
        Some("Общий пробег")
    );
    assert_eq!(row.kind, MileageKind::Current);
    assert_eq!(row.unit.as_deref(), Some("km"));
    assert_eq!(row.route_validation, "SYNTHETIC");
    // One reading is its own highest, so the difference from it is zero.
    assert_eq!(row.difference, Some(0.0));
    assert_eq!(surveyed.highest_module.as_deref(), Some("SYNTHMOD"));
    let mileage_json = mileage
        .report_json()
        .expect("a finished survey is a report");
    assert!(mileage_json.contains("prowlone.mileage-survey"));
    assert!(mileage_json.contains("\"safety_class\": \"READ_ONLY\""));
    // Every row of the report says what its value is worth, not only the
    // head (ADR-0020, decision 6): a bench row must never read as real.
    assert!(
        !mileage_json.contains("SOURCE_BACKED"),
        "a bench reading is marked as real inside the report: {mileage_json}"
    );
    assert!(
        mileage_json.matches("\"SYNTHETIC\"").count() >= 2,
        "the head and every row carry the mark"
    );
    // Readings, never a verdict: no word for what a difference might mean.
    for verdict in ["rolled", "tamper", "fraud", "clocked"] {
        assert!(
            !mileage_json.to_lowercase().contains(verdict),
            "the report must not say {verdict}"
        );
    }

    // The module passport (ADR-0027): SYNTHMOD's identification identifiers
    // are the platform's own list for it — the NET set's F1xx members and
    // the PDI set; the two software lists a qualifier this car does not state
    // chooses stay out. The bench answers each with a part-number-shaped text
    // and the VIN identifier with its VIN, every row marked synthetic.
    let mut passport = PassportService::new();
    let started = passport.start(
        session.library(),
        Some(&info),
        &vehicle(),
        &["SYNTHMOD".to_string(), "OTHERMOD".to_string()],
    );
    assert_eq!(started.state, ModulePassportState::Running, "{started:?}");
    assert_eq!(started.planned, 5, "{started:?}");
    assert_eq!(started.modules, 1, "OTHERMOD's route cannot be planned");
    while let Some(due) = passport.next_due() {
        let result = adapter
            .execute_uds_read(&due.transaction, PASSPORT_READ_TIMEOUT)
            .expect("the bench is connected")
            .map_err(map_live_error);
        passport.record(due.index, result, None);
        passport.mark_synthetic();
    }
    let identified = passport.snapshot();
    assert_eq!(identified.state, ModulePassportState::Finished);
    assert_eq!(identified.asked, 5);
    assert_eq!(identified.answered, 5, "{:?}", identified.readings);
    let identifiers: Vec<&str> = identified
        .readings
        .iter()
        .map(|row| row.identifier.as_str())
        .collect();
    assert_eq!(
        identifiers,
        vec!["0xF111", "0xF188", "0xF18C", "0xF190", "0xF1A0"]
    );
    for row in &identified.readings {
        assert_eq!(row.state, ModuleReadState::Succeeded, "{row:?}");
        assert_eq!(row.route_validation, "SYNTHETIC");
        assert_eq!(row.note, None, "the bench answers printable text: {row:?}");
        let value = row.value.as_deref().expect("a text");
        if row.identifier == "0xF190" {
            assert_eq!(
                value.len(),
                17,
                "the VIN identifier answers the VIN: {value}"
            );
        } else {
            assert!(
                value.starts_with("BN"),
                "a bench prefix no real part carries: {value}"
            );
        }
    }
    let core = identified
        .readings
        .iter()
        .find(|row| row.identifier == "0xF111")
        .unwrap();
    assert_eq!(core.parameter, "ECU Core Assembly Number");
    // SDD names the identification identifiers in the platform document, in
    // English only; no Russian is invented for them.
    assert!(
        core.parameter_texts.is_empty(),
        "{:?}",
        core.parameter_texts
    );
    let passport_json = passport.report_json().expect("a finished run is a report");
    assert!(passport_json.contains("prowlone.module-passport"));
    assert!(passport_json.contains("\"safety_class\": \"READ_ONLY\""));
    assert!(
        !passport_json.contains("SOURCE_BACKED"),
        "a bench reading is marked as real inside the report: {passport_json}"
    );
    assert!(passport_json.contains("\"not_planned\""));
    // Read, never judged: no word for what a part number might mean.
    for verdict in ["outdated", "obsolete", "wrong part", "superseded"] {
        assert!(
            !passport_json.to_lowercase().contains(verdict),
            "the report must not say {verdict}"
        );
    }

    // The car configuration file (ADR-0028): SYNTHMOD keeps the master copy
    // and answers 0xF106 with the CCF block and 0xF105 with VB and RES at
    // two offsets; the copy on OTHERMOD cannot be planned and is listed with
    // the reason. The bench's blocks land every parameter on a listed option
    // and every row is synthetic; nothing is judged.
    let mut ccf = CcfService::new();
    let started = ccf.start(session.library(), Some(&info), &vehicle());
    assert_eq!(started.state, CcfReadState::Running, "{started:?}");
    assert_eq!(started.scheme.as_deref(), Some("did"));
    assert_eq!(started.master_module.as_deref(), Some("SYNTHMOD"));
    assert_eq!(
        started.planned, 2,
        "0xF106 and 0xF105 of SYNTHMOD: {started:?}"
    );
    // The copy's holder is named OTHERMOD_SYSTEM_A in the data, as SDD names
    // a holder, and is read as OTHERMOD (ADR-0037): the library answers its
    // sources by module and finds the system's blocks under the module, so
    // the read is planned for OTHERMOD and refused for OTHERMOD's own reason,
    // its route, never for lacking blocks.
    let resolved = diagnostic_session::vehicle_context(&vehicle());
    assert!(
        session
            .library()
            .ccf_sources(&resolved)
            .contains(&("OTHERMOD".to_string(), "copy".to_string())),
        "{:?}",
        session.library().ccf_sources(&resolved)
    );
    assert!(
        !session
            .library()
            .ccf_blocks(&resolved, "OTHERMOD")
            .is_empty(),
        "the blocks scoped to OTHERMOD_SYSTEM_A are OTHERMOD's"
    );
    while let Some(due) = ccf.next_due() {
        let result = adapter
            .execute_uds_read(&due.transaction, CCF_READ_TIMEOUT)
            .expect("the bench is connected")
            .map_err(map_live_error);
        ccf.record(due.index, result, None);
        ccf.mark_synthetic();
    }
    // The end of a read has a second part, the session's: what the
    // configuration changes in the survey (ADR-0036). This test is of the
    // read alone, so that part is closed with nothing to show.
    assert_eq!(ccf.snapshot().state, CcfReadState::Running);
    ccf.set_routines(None);
    let configured = ccf.snapshot();
    assert_eq!(configured.state, CcfReadState::Finished);
    assert_eq!(configured.answered, 2, "{:?}", configured.reads);
    assert_eq!(configured.readings.len(), 8, "{:?}", configured.readings);
    let brand = configured
        .readings
        .iter()
        .find(|row| row.parameter == "PARAM_SYNTH_BRAND")
        .unwrap();
    assert!(brand.option_name.is_some(), "{brand:?}");
    assert_eq!(brand.note, None);
    assert!(brand.display);
    assert_eq!(brand.role, "sync");
    let res = configured
        .readings
        .iter()
        .find(|row| row.parameter == "SYNTH_RES")
        .unwrap();
    assert!(
        res.raw.is_some(),
        "the second block of 0xF105 is sliced at its offset: {res:?}"
    );
    assert_eq!(configured.hidden, 5, "{:?}", configured.readings);
    assert!(configured.differences.is_empty(), "no copy was read");
    for read in &configured.reads {
        assert_eq!(read.route_validation, "SYNTHETIC");
    }
    let ccf_json = ccf.report_json().expect("a finished run is a report");
    assert!(ccf_json.contains("prowlone.ccf-read"));
    assert!(ccf_json.contains("\"safety_class\": \"READ_ONLY\""));
    assert!(
        !ccf_json.contains("SOURCE_BACKED"),
        "a bench reading is marked as real inside the report: {ccf_json}"
    );
    assert!(
        ccf_json.contains("OTHERMOD"),
        "the refused copy is listed: {ccf_json}"
    );
    assert!(
        !ccf_json.contains("_SYSTEM_"),
        "the report names the module and never its system (ADR-0037): {ccf_json}"
    );
    assert!(
        !ccf_json.contains("declares no readable block"),
        "the copy was refused for its route, not for lacking blocks: {ccf_json}"
    );
    for verdict in ["corrupt", "wrong", "should be", "invalid"] {
        assert!(
            !ccf_json.to_lowercase().contains(verdict),
            "the report must not say {verdict}"
        );
    }

    // The battery (ADR-0030): the modules whose sets name the battery
    // monitor answer its identifiers, the card gets a level and a current,
    // and every row of it is synthetic. Nothing in the report judges the
    // battery, and the turbocharger parameter whose name merely contains
    // "charge" is not among the reads.
    let mut battery = BatteryService::new();
    let families: Vec<String> = survey
        .modules
        .iter()
        .map(|module| module.ecu_family.clone())
        .collect();
    let started = battery.start(session.library(), Some(&info), &vehicle(), &families);
    assert_eq!(started.state, BatteryReadState::Running, "{started:?}");
    assert_eq!(
        started.planned, 5,
        "the five battery identifiers SYNTHMOD declares: {started:?}"
    );
    // OTHERMOD declares the same set, so the data says it serves them too;
    // its route cannot be planned, and it is listed with that reason rather
    // than passed over.
    assert!(
        started
            .refused
            .iter()
            .any(|refusal| refusal.ecu_family == "OTHERMOD"),
        "{:?}",
        started.refused
    );
    while let Some(due) = battery.next_due() {
        let result = adapter
            .execute_uds_read(&due.transaction, BATTERY_READ_TIMEOUT)
            .expect("the bench is connected")
            .map_err(map_live_error);
        battery.record(due.index, result, None);
        battery.mark_synthetic();
    }
    let charged = battery.snapshot();
    assert_eq!(charged.state, BatteryReadState::Finished);
    assert_eq!(charged.answered, 5, "{:?}", charged.readings);
    let charge = charged
        .readings
        .iter()
        .find(|row| row.identifier == "0x4028")
        .expect("the state of charge is read");
    assert_eq!(charge.role, "CHARGE");
    assert!(charge.headline);
    assert_eq!(
        charge.value.as_deref(),
        Some("78"),
        "the bench answers a believable state of charge, decoded through the \
         formatting document own scale: {charge:?}"
    );
    assert_eq!(charge.unit.as_deref(), Some("pct"));
    // The ones no document describes are the bytes they are, with the
    // decoder own reason beside them.
    let resets = charged
        .readings
        .iter()
        .find(|row| row.identifier == "0x4020")
        .expect("the monitor resets are read");
    assert!(resets.note.is_some(), "{resets:?}");
    let current = charged
        .readings
        .iter()
        .find(|row| row.identifier == "0x4090")
        .expect("the dedicated battery set is read too");
    assert_eq!(current.role, "CURRENT");
    assert!(
        charged
            .readings
            .iter()
            .all(|row| row.identifier != "0xDE05"),
        "a turbocharger parameter is not the battery: {:?}",
        charged.readings
    );
    for row in &charged.readings {
        assert_eq!(row.route_validation, "SYNTHETIC");
    }
    let battery_json = battery.report_json().expect("a finished run is a report");
    assert!(battery_json.contains("prowlone.battery-state"));
    assert!(battery_json.contains("\"safety_class\": \"READ_ONLY\""));
    assert!(
        !battery_json.contains("SOURCE_BACKED"),
        "a bench reading is marked as real inside the report: {battery_json}"
    );
    for verdict in ["good", "bad", "poor", "healthy", "replace", "failing"] {
        assert!(
            !battery_json.to_lowercase().contains(verdict),
            "the report must not say {verdict}"
        );
    }

    // A listen on the bench hears nothing, and is synthetic all the same.
    let listened = adapter
        .capture_route(VehicleRouteId::HsCan, Duration::from_millis(100))
        .expect("the bench is connected")
        .expect("listening on the bench succeeds");
    let mut capture = CaptureService::new();
    let recorded = capture.record(&listened, Duration::from_millis(100), &vehicle(), &info);
    assert!(!recorded.synthetic);
    assert!(capture.mark_synthetic().synthetic);
    let capture_json = capture.capture_json().unwrap();
    assert!(capture_json.contains("synthetic_bench_capture_not_vehicle_evidence"));
    assert!(capture_json.contains("bench-capture-hs-can-"));

    // Stage 2, step 1 (ADR-0036): the clear of the codes, on the bench - last,
    // because every read above wants the scenario's codes still there. The
    // fault-code read is its precondition and what it will have erased; the bench
    // module clears - half of the bench's modules only after the extended
    // session is opened - and is read again, empty, for the rest of the
    // session.
    let clear_request = DtcClearRequest {
        ecu_family: "SYNTHMOD".into(),
        context: vehicle(),
        link: 0,
    };
    let prepared_clear = DtcClearService::prepare(session.library(), &clear_request)
        .expect("the clear prepares from the same plan as the read");
    let PreparedDtcClear::Uds {
        service: ref clear_service,
        ..
    } = prepared_clear
    else {
        panic!("SYNTHMOD is on CAN");
    };
    assert_eq!(
        clear_service.transaction().encoded_payload(),
        [0x14, 0xFF, 0xFF, 0xFF]
    );
    let before = reads
        .last_fault_codes("SYNTHMOD")
        .cloned()
        .expect("the codes were read in this session");
    assert_eq!(before.0.dtcs.len(), faults.dtcs.len());
    let clear_result = adapter
        .execute_uds_command(adapter.car_link(), clear_service, DTC_CLEAR_TIMEOUT)
        .expect("the bench is connected");
    let mut clears = DtcClearService::new();
    let cleared = clears.finish(
        &clear_request,
        Some(&prepared_clear),
        Some(&info),
        Some(&before),
        Ok(ClearResult::Uds(clear_result)),
    );
    assert_eq!(cleared.state, DtcClearState::Cleared, "{cleared:?}");
    assert_eq!(cleared.operation, "DTC_CLEAR");
    assert_eq!(cleared.safety_class, "SERVICE_ROUTINE");
    assert_eq!(cleared.codes_before.len(), faults.dtcs.len());
    assert!(cleared.session.is_some(), "{cleared:?}");
    assert_ne!(cleared.route_validation, "SYNTHETIC");
    let cleared = clears.mark_synthetic();
    assert_eq!(cleared.route_validation, "SYNTHETIC");
    // Read again: nothing left, and the record says so beside what was there.
    let faults_request = ModuleReadRequest {
        ecu_family: "SYNTHMOD".into(),
        kind: ModuleReadKind::FaultCodes,
        identifier: None,
        context: vehicle(),
    };
    let prepared_again = ModuleReadService::prepare(session.library(), &faults_request).unwrap();
    let again = adapter
        .execute_uds_read(&prepared_again.transaction, Duration::from_secs(2))
        .unwrap()
        .map_err(map_live_error);
    let after = reads.finish(
        &faults_request,
        Some(&prepared_again),
        Some(&info),
        Some(session.library()),
        again,
    );
    assert_eq!(after.state, ModuleReadState::Succeeded, "{after:?}");
    assert!(after.dtcs.is_empty(), "{after:?}");
    let after_record = reads.last_fault_codes("SYNTHMOD").cloned().unwrap();
    let cleared = clears.attach_after(&after_record);
    assert_eq!(cleared.codes_after.as_deref(), Some(&[][..]));
    let clear_json = clears.record_json().unwrap();
    assert!(clear_json.contains("\"schema\": \"prowlone.dtc-clear\""));
    assert!(clear_json.contains("\"route_validation\": \"SYNTHETIC\""));
    assert!(clear_json.contains("\"before\": {"), "{clear_json}");

    // The same step over the K-line (ADR-0036, decision 9): DS2MOD's fault
    // memory was read above over the serial line; the clear-fault-memory
    // command goes down the same line, the bench empties the memory, and
    // the record has the shape the CAN module's has - a serial protocol has
    // no session to open, and the record says none.
    let ds2_clear_request = DtcClearRequest {
        ecu_family: "DS2MOD".into(),
        context: vehicle(),
        link: 0,
    };
    let ds2_prepared_clear = DtcClearService::prepare(session.library(), &ds2_clear_request)
        .expect("the clear prepares on the K-line from the same plan as the read");
    let PreparedDtcClear::Kline {
        service: ref ds2_clear_service,
        ..
    } = ds2_prepared_clear
    else {
        panic!("DS2MOD is on a K-line");
    };
    assert_eq!(ds2_clear_service.transaction().backend_route(), "k-line-7");
    assert_eq!(ds2_clear_service.transaction().protocol_family(), "DS2");
    let ds2_before = reads
        .last_fault_codes("DS2MOD")
        .cloned()
        .expect("DS2MOD's codes were read in this session");
    assert_eq!(ds2_before.0.dtcs.len(), ds2_codes_read);
    let ds2_clear_result = adapter
        .execute_kline_command(adapter.car_link(), ds2_clear_service, DTC_CLEAR_TIMEOUT)
        .expect("the bench is connected");
    let mut ds2_clears = DtcClearService::new();
    let ds2_cleared = ds2_clears.finish(
        &ds2_clear_request,
        Some(&ds2_prepared_clear),
        Some(&info),
        Some(&ds2_before),
        Ok(ClearResult::Kline(ds2_clear_result)),
    );
    assert_eq!(ds2_cleared.state, DtcClearState::Cleared, "{ds2_cleared:?}");
    assert_eq!(ds2_cleared.protocol, "DS2");
    assert_eq!(ds2_cleared.safety_class, "SERVICE_ROUTINE");
    assert!(
        ds2_cleared.session.is_none(),
        "a serial line has no session to open: {ds2_cleared:?}"
    );
    assert_eq!(ds2_cleared.codes_before.len(), ds2_codes_read);
    ds2_clears.mark_synthetic();
    // Read again over the line: the memory is empty for the rest of the session.
    let ds2_again_prepared = KlineReadService::prepare(session.library(), &ds2_faults)
        .expect("DS2MOD is a K-line module")
        .expect("its fault memory prepares again");
    let ds2_again_result = adapter
        .execute_kline_read(&ds2_again_prepared.transaction, Duration::from_secs(2))
        .expect("the bench is connected")
        .map_err(map_live_error);
    let ds2_again = KlineReadService::finish(
        &ds2_faults,
        &ds2_again_prepared,
        Some(&info),
        Some(session.library()),
        true,
        ds2_again_result,
        None,
    );
    assert_eq!(
        ds2_again.0.state,
        ModuleReadState::Succeeded,
        "{:?}",
        ds2_again.0
    );
    assert!(ds2_again.0.dtcs.is_empty(), "{:?}", ds2_again.0);
    let ds2_cleared = ds2_clears.attach_after(&ds2_again);
    assert_eq!(ds2_cleared.codes_after.as_deref(), Some(&[][..]));
    let ds2_clear_json = ds2_clears.record_json().unwrap();
    assert!(
        ds2_clear_json.contains("\"protocol\": \"DS2\""),
        "{ds2_clear_json}"
    );
    assert!(ds2_clear_json.contains("\"route_validation\": \"SYNTHETIC\""));

    // Stage 2, step 2 (ADR-0036, amendment of 2026-09-19): the on-demand self
    // test, run through the whole stack. The survey's entry for SYNTHMOD
    // declares 0x0202 in its index and carries the test's screen from the
    // ODST pack, and the run profile says how it is run (amendment of
    // 2026-12-19): the start opens the extended session and holds it, a
    // keep-alive holds it between steps, the results are asked for until the
    // module has them, the session is left once the run has ended, and the
    // record has every exchange.
    let routine_request = RoutineRunRequest {
        ecu_family: "SYNTHMOD".into(),
        test_id: "202".into(),
        routine: None,
        context: vehicle(),
        link: 0,
    };
    let routine_prepared =
        RoutineRunService::prepare(session.library(), synthmod, &routine_request)
            .expect("the index and the ODST pack agree on the self test");
    assert_eq!(routine_prepared.time_ms, 3_000);
    assert_eq!(routine_prepared.timeout_ms, 5_000);
    assert_eq!(
        routine_prepared.start.transaction().encoded_payload(),
        [0x31, 0x01, 0x02, 0x02]
    );
    let mut routine = RoutineRunService::new();
    let started = adapter
        .execute_uds_command(
            adapter.car_link(),
            &routine_prepared.start,
            ROUTINE_STEP_TIMEOUT,
        )
        .expect("the bench is connected");
    // The codes held before the run are the codes the clear above left:
    // none. What the test logs is set against them.
    let before_test = reads.last_fault_codes("SYNTHMOD").cloned();
    assert!(
        before_test.is_some(),
        "the fault codes were read in this session"
    );
    let running = routine.start(
        &routine_request,
        routine_prepared,
        Some(&info),
        adapter.car_link(),
        before_test.as_ref(),
        true,
        started,
    );
    assert_eq!(
        running.codes_before.as_deref(),
        Some(&[][..]),
        "read, and none: {running:?}"
    );
    assert_eq!(running.codes_after, None);
    assert_eq!(running.state, RoutineRunState::Running, "{running:?}");
    assert_eq!(running.session.as_deref(), Some("0x03"));
    assert_eq!(running.route_validation, "SYNTHETIC");
    assert_eq!(
        running.result_hex, None,
        "the results are still to be asked for"
    );
    // Too soon for anything: no keep-alive is due right after the start.
    assert_eq!(routine.next_due(), None);
    // A keep-alive, as the run would send one: the session holds.
    let kept = adapter
        .execute_uds_keep_alive(
            adapter.car_link(),
            routine.prepared_start().unwrap(),
            ROUTINE_STEP_TIMEOUT,
        )
        .expect("the bench is connected");
    let held = routine.record_keep_alive(kept);
    assert_eq!(held.state, RoutineRunState::Running, "{held:?}");
    assert_eq!(
        held.exchanges.last().map(|(request, _)| request.as_str()),
        Some("3E 00"),
        "the keep-alive is on the record"
    );
    // A second start while this one runs is refused, and the run it was
    // refused for goes on: still running, still holding what stops it and
    // what asks for its results.
    let second = routine.refuse(
        &RoutineRunRequest {
            ecu_family: "OTHERMOD".into(),
            test_id: "202".into(),
            routine: None,
            context: vehicle(),
            link: 0,
        },
        routine_run_service::not_offered("a routine is already running; stop it first"),
    );
    assert_eq!(second.state, RoutineRunState::Failed);
    assert_eq!(second.ecu_family, "OTHERMOD");
    let still = routine.snapshot();
    assert_eq!(still.state, RoutineRunState::Running, "{still:?}");
    assert_eq!(still.ecu_family, "SYNTHMOD");
    assert_eq!(still.exchanges, held.exchanges);
    assert!(routine.prepared_results().is_some());
    // A module too busy with its test to hold the conversation is counted,
    // and the run goes on (ADR-0036, 2026-12-19).
    let silent = routine.record_keep_alive(Err(MongooseDiagnosticError::Timeout));
    assert_eq!(silent.state, RoutineRunState::Running, "{silent:?}");
    assert_eq!(silent.unanswered, 1);
    // Asked too early, the module says it is busy: the run goes on and the
    // results are asked for again, in the same session.
    let ask = |adapter: &mut AdapterService<SystemAdapterBackend>, routine: &RoutineRunService| {
        adapter
            .execute_uds_command(
                adapter.car_link(),
                routine.prepared_results().unwrap(),
                ROUTINE_STEP_TIMEOUT,
            )
            .expect("the bench is connected")
    };
    let early = ask(&mut adapter, &routine);
    let busy = routine.record_results(early);
    assert_eq!(busy.state, RoutineRunState::Running, "{busy:?}");
    assert!(!routine.session_to_leave(), "the test still runs");
    // The result, as the module wrote it: the bench's fixed status record,
    // whose first byte SDD reads as passed.
    let results = ask(&mut adapter, &routine);
    let done = routine.record_results(results);
    assert_eq!(done.state, RoutineRunState::Completed, "{done:?}");
    assert_eq!(done.result_hex.as_deref(), Some("00 A5 5A"));
    assert_eq!(done.verdict, Some(RoutineVerdict::Passed));
    // The way back, and only then the record.
    assert!(routine.session_to_leave());
    assert!(
        routine.take_report_json().is_none(),
        "not before the way back"
    );
    let left = adapter
        .execute_uds_leave(
            adapter.car_link(),
            routine.prepared_start().unwrap(),
            ROUTINE_STEP_TIMEOUT,
        )
        .expect("the bench is connected");
    let done = routine.record_leave(left);
    assert_eq!(done.state, RoutineRunState::Completed, "{done:?}");
    assert!(!routine.session_to_leave());
    let requests: Vec<&str> = done
        .exchanges
        .iter()
        .map(|(request, _)| request.as_str())
        .collect();
    assert_eq!(
        requests,
        [
            "10 03",
            "31 01 02 02",
            "3E 00",
            "31 03 02 02",
            "31 03 02 02",
            "10 01"
        ],
        "the session opened, the start, the keep-alive, the results asked twice, the way back"
    );
    // Read again once the run has ended, as the shell does: what the test
    // logged is a code that is there now and was not before. The bench's
    // module logs none.
    let prepared_after_test =
        ModuleReadService::prepare(session.library(), &faults_request).unwrap();
    let after_test = adapter
        .execute_uds_read(&prepared_after_test.transaction, Duration::from_secs(2))
        .unwrap()
        .map_err(map_live_error);
    let after_test = reads.finish(
        &faults_request,
        Some(&prepared_after_test),
        Some(&info),
        Some(session.library()),
        after_test,
    );
    assert_eq!(
        after_test.state,
        ModuleReadState::Succeeded,
        "{after_test:?}"
    );
    let after_test_record = reads.last_fault_codes("SYNTHMOD").cloned().unwrap();
    let done = routine.attach_after(&after_test_record);
    assert_eq!(done.state, RoutineRunState::Completed, "{done:?}");
    assert_eq!(done.codes_after.as_deref(), Some(&[][..]));
    assert!(done.codes_found.is_empty(), "{:?}", done.codes_found);
    let routine_json = routine
        .take_report_json()
        .expect("a run that ended is a record");
    assert!(routine_json.contains("\"before\": {"), "{routine_json}");
    assert!(routine_json.contains("\"after\": {"), "{routine_json}");
    assert!(
        routine_json.contains("\"codes_found\": []"),
        "{routine_json}"
    );
    assert!(
        routine_json.contains("\"schema\": \"prowlone.routine-run\""),
        "{routine_json}"
    );
    assert!(routine_json.contains("\"safety_class\": \"SERVICE_ROUTINE\""));
    assert!(routine_json.contains("\"route_validation\": \"SYNTHETIC\""));
    assert!(
        routine_json.contains("\"result_hex\": \"00 A5 5A\""),
        "{routine_json}"
    );
    assert!(
        routine_json.contains("\"verdict\": \"PASSED\""),
        "{routine_json}"
    );
    assert!(routine_json.contains("\"unanswered\": 1"), "{routine_json}");
    assert!(
        routine.take_report_json().is_none(),
        "a record is taken once"
    );
    // A module in the default session refuses the start, as a real one does.
    let cold = RoutineRunRequest {
        ecu_family: "SYNTHMOD".into(),
        test_id: "14".into(),
        routine: None,
        context: vehicle(),
        link: 0,
    };
    assert!(
        RoutineRunService::prepare(session.library(), synthmod, &cold).is_err(),
        "only the self test is run through a screen"
    );
    let _ = RoutineDue::KeepAlive;

    // A reset of the reviewed table (ADR-0036, amendment of 2026-11-28):
    // 0x0406 "Reset All Adaptions", declared by SYNTHMOD's index under a name
    // the table covers. The run profile gives it one byte after the number
    // and a second to run in, and asks it for no results (amendment of
    // 2026-12-19): the start's answer is all it says, and the run is over
    // when its time is.
    let reset_request = RoutineRunRequest {
        ecu_family: "SYNTHMOD".into(),
        test_id: String::new(),
        routine: Some("0x0406".into()),
        context: vehicle(),
        link: 0,
    };
    let reset_prepared = RoutineRunService::prepare(session.library(), synthmod, &reset_request)
        .expect("the index declares 0x0406 under a reviewed name");
    assert!(!reset_prepared.screen);
    assert_eq!(
        reset_prepared.routine.kind(),
        uds_execution::RoutineKind::LearnedValues
    );
    assert_eq!(reset_prepared.routine.name(), "Reset All Adaptions");
    assert_eq!(
        reset_prepared.start.transaction().encoded_payload(),
        [0x31, 0x01, 0x04, 0x06, 0x00],
        "the byte the run profile sends after the number"
    );
    assert_eq!(reset_prepared.time_ms, 1_000);
    let mut reset = RoutineRunService::new();
    let started = adapter
        .execute_uds_command(
            adapter.car_link(),
            &reset_prepared.start,
            ROUTINE_STEP_TIMEOUT,
        )
        .expect("the bench is connected");
    let before_reset = reads.last_fault_codes("SYNTHMOD").cloned();
    let running = reset.start(
        &reset_request,
        reset_prepared,
        Some(&info),
        adapter.car_link(),
        before_reset.as_ref(),
        true,
        started,
    );
    assert_eq!(running.state, RoutineRunState::Running, "{running:?}");
    assert_eq!(running.routine, "0x0406");
    assert_eq!(running.kind, "LEARNED_VALUES");
    assert!(!running.screen);
    assert_eq!(
        running.result_hex.as_deref(),
        Some("00"),
        "the start's answer is the result"
    );
    // Nothing to ask it for, and its time still runs.
    assert_eq!(reset.next_due(), None);
    std::thread::sleep(Duration::from_millis(1_050));
    assert_eq!(reset.next_due(), Some(RoutineDue::Finish));
    let over = reset.record_time_over();
    assert_eq!(over.state, RoutineRunState::Completed, "{over:?}");
    assert_eq!(
        over.verdict, None,
        "nothing was asked, so nothing is judged"
    );
    assert!(reset.session_to_leave());
    let left = adapter
        .execute_uds_leave(
            adapter.car_link(),
            reset.prepared_start().unwrap(),
            ROUTINE_STEP_TIMEOUT,
        )
        .expect("the bench is connected");
    let done = reset.record_leave(left);
    assert_eq!(done.state, RoutineRunState::Completed, "{done:?}");
    assert_eq!(done.result_hex.as_deref(), Some("00"));
    assert_eq!(done.refusal, None);
    let requests: Vec<&str> = done
        .exchanges
        .iter()
        .map(|(request, _)| request.as_str())
        .collect();
    assert_eq!(
        requests,
        ["10 03", "31 01 04 06 00", "10 01"],
        "the session opened, the start with its byte, the way back"
    );
    let reset_json = reset
        .take_report_json()
        .expect("the record of a run that ended");
    assert!(
        reset_json.contains("\"kind\": \"LEARNED_VALUES\""),
        "{reset_json}"
    );
    assert!(reset_json.contains("\"screen\": false"), "{reset_json}");
    assert!(
        reset_json.contains("\"test_name\": \"Reset All Adaptions\""),
        "{reset_json}"
    );
    assert!(
        reset_json.contains("\"routine\": \"0x0406\""),
        "{reset_json}"
    );
    // A routine the index declares under a name outside the table is not
    // run, nor is one the index does not declare at all.
    for asked in ["0x0400", "0x4013"] {
        let unlisted = RoutineRunRequest {
            ecu_family: "SYNTHMOD".into(),
            test_id: String::new(),
            routine: Some(asked.into()),
            context: vehicle(),
            link: 0,
        };
        assert!(
            RoutineRunService::prepare(session.library(), synthmod, &unlisted).is_err(),
            "{asked} is not run"
        );
    }
    // A reviewed reset whose number SDD's documents also give another name
    // (ADR-0036, amended 2026-12-15): refused before anything is prepared,
    // and the refusal says which name it was.
    let mut two_meanings = synthmod.clone();
    let row = two_meanings
        .accepted_operations
        .iter_mut()
        .find(|operation| operation.identifier == "0x0406")
        .expect("the reset is listed");
    row.runnable = None;
    row.run = None;
    row.other_names = vec!["Synthetic part replaced".into()];
    let refusal = RoutineRunService::prepare(session.library(), &two_meanings, &reset_request)
        .err()
        .and_then(|error| error.technical_details)
        .expect("a number of two meanings is not run");
    assert!(refusal.contains("Synthetic part replaced"), "{refusal}");
    // Nor is one SDD runs only behind the module's security, and the refusal
    // says so whatever the request asked for (ADR-0036, 2026-12-19).
    let mut behind_security = synthmod.clone();
    let row = behind_security
        .accepted_operations
        .iter_mut()
        .find(|operation| operation.identifier == "0x0406")
        .expect("the reset is listed");
    row.runnable = None;
    row.run = None;
    row.withheld = Some(RoutineWithheld::ProtectedAccess);
    let refusal = RoutineRunService::prepare(session.library(), &behind_security, &reset_request)
        .err()
        .and_then(|error| error.technical_details)
        .expect("a routine behind security is not run");
    assert!(refusal.contains("security"), "{refusal}");

    // The session is a bench session: it says so in the bundle, it refuses a
    // real adapter once it holds records, and the intake refuses the bundle.
    let mut report = SessionReportService::new();
    assert!(report.accepts(SESSION_MODE_BENCH));
    assert!(report.accepts(SESSION_MODE_REAL));
    report.set_mode(SESSION_MODE_BENCH);
    report.set_bench_scenario(bench_vehicle::SCENARIO_DEFAULT);
    assert!(
        report.accepts(SESSION_MODE_REAL),
        "an empty session may still switch"
    );
    report.add_module_read(&read_json).unwrap();
    report.add_capture(&capture_json).unwrap();
    report.add_standard_obd_read(&standard_json).unwrap();
    assert_eq!(report.snapshot().standard_obd_reads, 1);
    report.add_live_read_run(&live_json).unwrap();
    assert_eq!(report.snapshot().live_read_runs, 1);
    report.add_mileage_survey(&mileage_json).unwrap();
    assert_eq!(report.snapshot().mileage_surveys, 1);
    report.add_module_passport(&passport_json).unwrap();
    assert_eq!(report.snapshot().module_passports, 1);
    report.add_ccf_read(&ccf_json).unwrap();
    report.add_battery_read(&battery_json).unwrap();
    assert_eq!(report.snapshot().ccf_reads, 1);
    // The service mode is the session's (ADR-0036): off until switched, and
    // the clear's record joins the bundle like every other record.
    assert!(!report.snapshot().service_mode);
    report.set_service_mode(true);
    assert!(report.snapshot().service_mode);
    report.add_dtc_clear(&clear_json).unwrap();
    assert_eq!(report.snapshot().dtc_clears, 1);
    // The collective clear is a sequence of these (ADR-0036, decision 3):
    // the second module's record joins as the first one did.
    report.add_dtc_clear(&ds2_clear_json).unwrap();
    assert_eq!(report.snapshot().dtc_clears, 2);
    // The routine run's record joins the bundle like every other record.
    report.add_routine_run(&routine_json).unwrap();
    assert_eq!(report.snapshot().routine_runs, 1);
    assert!(report.is_bench());
    assert!(report.accepts(SESSION_MODE_BENCH));
    assert!(!report.accepts(SESSION_MODE_REAL));
    let bundle = report
        .bundle(
            &adapter.snapshot(),
            &session.library_snapshot(),
            session.last_survey().map(|survey| survey.json().unwrap()),
        )
        .unwrap()
        .to_json()
        .unwrap();
    assert!(bundle.contains("\"session_mode\":\"bench\""));
    assert!(bundle.contains("\"dtc_clears\""), "{bundle}");
    assert!(bundle.contains("\"routine_runs\""), "{bundle}");
    // The number that reproduces this session's codes travels with it.
    assert!(bundle.contains("\"bench_scenario\":1"), "{bundle}");
    let refused = report_intake::intake(&bundle, "bench-session.json", session.library())
        .expect_err("the intake refuses a bench session");
    assert!(refused.to_string().contains("bench session"), "{refused}");

    // Refusing the switch keeps the bench connected; a new session clears it.
    let refused = adapter.refuse_session_switch(SESSION_MODE_REAL);
    assert_eq!(
        refused.error.map(|error| error.code),
        Some(AdapterErrorCode::SessionModeMismatch)
    );
    assert!(adapter.is_bench(), "a refusal does not drop the bench");
    adapter.clear_session_error();
    assert!(adapter.snapshot().error.is_none());

    // The run-in itself: a whole session has gone by with the module's
    // writes, controls and routines listed on screen, and this is every
    // service the vehicle was actually asked for.
    let seen = services.lock().unwrap().clone();
    let asked: Vec<String> = seen
        .iter()
        .map(|service| format!("{service:#04X}"))
        .collect();
    // Since ADR-0036 step 1 the clear is among them, with the session opened
    // and left around it; since step 2 the routine control and the
    // keep-alive that holds the session while the self test runs. Nothing
    // else: no security access, no write, no reset, no download.
    let expected: Vec<&str> = vec![
        "0x01", "0x03", "0x10", "0x14", "0x19", "0x22", "0x31", "0x3E",
    ];
    assert_eq!(
        asked, expected,
        "every service the bench vehicle was asked for"
    );
    for (service, what) in [
        (0x11u8, "ECUReset"),
        (0x27, "SecurityAccess"),
        (0x2E, "WriteDataByIdentifier"),
        (0x2F, "InputOutputControlByIdentifier"),
        (0x34, "RequestDownload"),
        (0x36, "TransferData"),
        (0x37, "RequestTransferExit"),
    ] {
        assert!(
            !seen.contains(&service),
            "{what} ({service:#04X}) reached the vehicle; this stage sends none of it: {seen:02X?}"
        );
    }

    // Connecting a real adapter drops the bench link first, whatever the
    // enumeration then finds on this machine.
    adapter.connect(None);
    assert!(!adapter.is_bench());
}

// ---------------------------------------------------------------------------
// The cadence on the bench (ADR-0022, decision 3)
// ---------------------------------------------------------------------------

/// ADR-0044: SDD's generic identifiers - the catalogue's entries qualified to
/// nothing - are offered to every module and read as any identifier is; the
/// bench module holds the lowest of them and answers it, and an identifier
/// the catalogue does not define is still refused before anything is sent.
#[test]
fn a_generic_identifier_is_offered_to_every_module_and_read_as_any_other() {
    let bench = share_bus(Box::new(EmptyBench));
    let mut adapter = AdapterService::new(SystemAdapterBackend::new(bench.clone()));
    assert_eq!(
        adapter.connect_bench(bench_vehicle::SCENARIO_DEFAULT).state,
        AdapterState::Connected
    );
    let mut session = SessionService::with_library(library());
    let _ = session.survey(&vehicle());
    let _ = refresh_bench(
        &bench,
        &BenchBuild(Mutex::new(None)),
        &session,
        bench_vehicle::SCENARIO_DEFAULT,
    );
    // The fixture's catalogue qualifies 0x0301 and 0x0343 to nothing; the
    // library lists them once, marked generic, for every module.
    let generic: Vec<(u16, app_contracts::IdentifierQualification)> = session
        .library()
        .generic_identifiers()
        .iter()
        .map(|entry| {
            (
                entry.identifier,
                diagnostic_session::identifier_summary(entry.clone()).qualification,
            )
        })
        .collect();
    assert_eq!(
        generic,
        vec![
            (0x0301, app_contracts::IdentifierQualification::Generic),
            (0x0343, app_contracts::IdentifierQualification::Generic),
        ]
    );
    // Not in the module's own survey list: offered, not claimed.
    let synthmod = session
        .survey(&vehicle())
        .modules
        .into_iter()
        .find(|module| module.ecu_family == "SYNTHMOD")
        .unwrap();
    assert!(synthmod
        .readable_identifiers
        .iter()
        .all(|entry| entry.identifier != "0x0301"));

    let request = ModuleReadRequest {
        ecu_family: "SYNTHMOD".into(),
        kind: ModuleReadKind::Identifier,
        identifier: Some("0x0301".into()),
        context: vehicle(),
    };
    let prepared = ModuleReadService::prepare(session.library(), &request).unwrap();
    let answer = adapter
        .execute_uds_read(&prepared.transaction, Duration::from_millis(500))
        .expect("the bench is connected")
        .unwrap();
    assert_eq!(&answer.raw_diagnostic_response[..3], &[0x62, 0x03, 0x01]);
    // An identifier the catalogue does not define is still refused.
    let unknown = ModuleReadRequest {
        identifier: Some("0x7777".into()),
        ..request
    };
    assert!(ModuleReadService::prepare(session.library(), &unknown).is_err());
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

/// Rounds over the set for `seconds`, through the very path a live read
/// would take: the prepared transaction executed over the adapter protocol,
/// the answer decoded and marked. Requests made, requests that succeeded,
/// rounds completed, time spent.
fn rounds_for(
    adapter: &mut AdapterService<SystemAdapterBackend>,
    reads: &mut ModuleReadService,
    info: &AdapterInfo,
    library: &KnowledgeLibrary,
    set: &[(ModuleReadRequest, PreparedModuleRead)],
    seconds: u64,
) -> (u64, u64, u32, Duration) {
    let started = std::time::Instant::now();
    let (mut requests, mut succeeded, mut rounds) = (0u64, 0u64, 0u32);
    while started.elapsed() < Duration::from_secs(seconds) {
        for (request, prepared) in set {
            let result = adapter
                .execute_uds_read(&prepared.transaction, Duration::from_secs(2))
                .expect("the bench is connected")
                .map_err(map_live_error);
            let read = reads.finish(request, Some(prepared), Some(info), Some(library), result);
            requests += 1;
            if read.state == ModuleReadState::Succeeded {
                succeeded += 1;
            }
        }
        rounds += 1;
    }
    (requests, succeeded, rounds, started.elapsed())
}

fn report(
    label: &str,
    entries: usize,
    (requests, succeeded, rounds, elapsed): (u64, u64, u32, Duration),
) {
    let seconds = elapsed.as_secs_f64();
    println!(
        "{label}: {entries} entr{} — {requests} requests in {seconds:.1} s, {succeeded} succeeded; \
         {:.1} requests/s, {:.2} ms per request, {rounds} rounds of {:.0} ms",
        if entries == 1 { "y" } else { "ies" },
        requests as f64 / seconds,
        seconds * 1000.0 / requests.max(1) as f64,
        seconds * 1000.0 / rounds.max(1) as f64,
    );
}

/// Not a test but a measurement, run on purpose: how many reads a second the
/// product's own path carries — prepare once, execute over the adapter
/// protocol, decode — with the bench answering. ADR-0022 decides that the
/// cadence is measured before any gauge is drawn; this is the bench half, a
/// ceiling set by the software alone. The hardware half is a live session.
///
///   cargo test -p prowlone-shell cadence_on_the_bench -- --ignored --nocapture
///
/// With `PROWLONE_LIBRARY` naming an issued copy, `PROWLONE_PROGRAM`,
/// `PROWLONE_MODEL_YEAR`, `PROWLONE_POWERTRAIN`, `PROWLONE_VARIANT` and
/// `PROWLONE_BREAKPOINT` describe the car; without them, the SYNTHA fixtures.
#[test]
#[ignore]
fn cadence_on_the_bench() {
    let (library, context) = match std::env::var("PROWLONE_LIBRARY") {
        Ok(directory) => (
            KnowledgeLibrary::load_issued_directory(std::path::Path::new(&directory)),
            VehicleContextInput {
                vehicle_program: env_or("PROWLONE_PROGRAM", "X250"),
                model_year: std::env::var("PROWLONE_MODEL_YEAR")
                    .ok()
                    .and_then(|year| year.parse().ok()),
                powertrain: std::env::var("PROWLONE_POWERTRAIN").ok(),
                variant: std::env::var("PROWLONE_VARIANT").ok(),
                market: None,
                year_breakpoint: std::env::var("PROWLONE_BREAKPOINT").ok(),
            },
        ),
        Err(_) => (library(), vehicle()),
    };
    let loaded = library.snapshot();
    println!(
        "library: {:?}, {} records — {}",
        loaded.state, loaded.records, loaded.message
    );

    let bench = share_bus(Box::new(EmptyBench));
    let mut adapter = AdapterService::new(SystemAdapterBackend::new(bench.clone()));
    let connected = adapter.connect_bench(bench_vehicle::SCENARIO_DEFAULT);
    assert_eq!(
        connected.state,
        AdapterState::Connected,
        "{:?}",
        connected.error
    );
    let info = adapter.connected_adapter().expect("the bench is connected");

    let mut session = SessionService::with_library(library);
    let survey = session.survey(&context);
    let _ = refresh_bench(
        &bench,
        &BenchBuild(Mutex::new(None)),
        &session,
        bench_vehicle::SCENARIO_DEFAULT,
    );
    println!(
        "vehicle: {} {} — {} modules surveyed, {} reachable; bench: {}",
        context.vehicle_program,
        context.year_breakpoint.as_deref().unwrap_or(""),
        survey.modules.len(),
        survey.reachable,
        bench.lock().unwrap().describe()
    );

    // The set the ADR allows at most: one identifier per module first, then
    // a second one per module, until sixteen.
    let mut requests: Vec<ModuleReadRequest> = Vec::new();
    for pass in 0..8 {
        for module in &survey.modules {
            if requests.len() >= 16 {
                break;
            }
            if let Some(entry) = module.readable_identifiers.get(pass) {
                requests.push(ModuleReadRequest {
                    ecu_family: module.ecu_family.clone(),
                    kind: ModuleReadKind::Identifier,
                    identifier: Some(entry.identifier.clone()),
                    context: context.clone(),
                });
            }
        }
    }
    let mut set: Vec<(ModuleReadRequest, PreparedModuleRead)> = Vec::new();
    for request in requests {
        match ModuleReadService::prepare(session.library(), &request) {
            Ok(prepared) => set.push((request, prepared)),
            Err(error) => println!(
                "  not in the set: {} {} — {error:?}",
                request.ecu_family,
                request.identifier.as_deref().unwrap_or("")
            ),
        }
    }
    assert!(!set.is_empty(), "nothing to read");
    for (request, _) in &set {
        println!(
            "  {} {}",
            request.ecu_family,
            request.identifier.as_deref().unwrap_or("")
        );
    }

    let mut reads = ModuleReadService::new();
    // A warm-up round, so the first allocations do not count.
    rounds_for(&mut adapter, &mut reads, &info, session.library(), &set, 1);
    report(
        "full set",
        set.len(),
        rounds_for(&mut adapter, &mut reads, &info, session.library(), &set, 5),
    );
    let one = &set[..1];
    report(
        "one identifier",
        1,
        rounds_for(&mut adapter, &mut reads, &info, session.library(), one, 3),
    );
}

/// A report is never written into the library's folder (2026-11-15): the
/// folder is recognised however its path is spelled, and a folder beside it
/// is not taken for it.
#[test]
fn the_library_folder_is_recognised_however_it_is_spelled() {
    let root = std::env::temp_dir().join(format!("prowlone-same-folder-{}", std::process::id()));
    let library = root.join("library");
    let other = root.join("other");
    std::fs::create_dir_all(&library).unwrap();
    std::fs::create_dir_all(&other).unwrap();
    let spelled = root.join("other").join("..").join("library");
    assert!(super::same_folder(&library, &spelled));
    assert!(!super::same_folder(&library, &other));
    let _ = std::fs::remove_dir_all(&root);
}

/// A check goes on while the session's own copy is written (2026-12-17): when
/// the file's folder is asked for, nothing that the next module's answer needs
/// is held, and a record made meanwhile is not waited for.
#[test]
fn the_sessions_own_copy_is_written_with_nothing_held() {
    let core = AppCore::new();
    {
        let mut report = lock_session_report(&core.session_report);
        report.set_mode(SESSION_MODE_REAL);
        report.add_module_read(r#"{"session":"read-1"}"#).unwrap();
    }
    let base = std::env::temp_dir().join(format!("prowlone-copy-{}", std::process::id()));
    let path = core
        .autosave_session_report(|| {
            assert!(core.adapter.try_lock().is_ok());
            assert!(core.session.try_lock().is_ok());
            assert!(core.module_read.try_lock().is_ok());
            core.session_report
                .try_lock()
                .expect("the report is free while its copy is written")
                .add_module_read(r#"{"session":"read-2"}"#)
                .unwrap();
            Ok(base.clone())
        })
        .unwrap()
        .expect("there was something to write");
    let written: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(written["module_reads"].as_array().unwrap().len(), 1);
    assert_eq!(written["module_reads"][0]["session"], "read-1");
    let _ = std::fs::remove_dir_all(&base);
}

/// The session's file where a person chooses (2026-12-26): the core gives the
/// name and the contents, the shell only asks for the place, with nothing held
/// meanwhile. A choice cancelled writes nothing. The library's own folder is
/// refused; the bench, and a session with nothing in it, are refused before the
/// place is asked for.
#[test]
fn a_sessions_file_is_saved_where_a_person_chooses() {
    let core = AppCore::new();
    let unasked = |_: &str| -> Result<Option<std::path::PathBuf>, String> {
        panic!("no place is asked for where there is nothing to save")
    };
    assert!(core.save_session_report(false, unasked).is_err());
    {
        let mut report = lock_session_report(&core.session_report);
        report.set_mode(SESSION_MODE_REAL);
        report.add_module_read(r#"{"session":"read-1"}"#).unwrap();
    }
    let base = std::env::temp_dir().join(format!("prowlone-saved-{}", std::process::id()));
    let library = base.join("library");
    std::fs::create_dir_all(&library).unwrap();
    assert_eq!(core.save_session_report(false, |_| Ok(None)), Ok(None));

    let saved = core
        .save_session_report(false, |name| {
            assert!(core.adapter.try_lock().is_ok());
            assert!(core.session.try_lock().is_ok());
            core.session_report
                .try_lock()
                .expect("the session goes on while the place is chosen")
                .add_module_read(r#"{"session":"read-2"}"#)
                .unwrap();
            Ok(Some(base.join(name)))
        })
        .unwrap()
        .expect("a place was chosen");
    let written: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&saved).unwrap()).unwrap();
    assert_eq!(written["module_reads"].as_array().unwrap().len(), 1);
    assert_eq!(written["module_reads"][0]["session"], "read-1");
    let started = &written["session_started_unix_ms"];
    assert!(
        saved.ends_with(&format!("prowlone-session-{started}.json")),
        "{saved}"
    );
    // Nothing is left beside it.
    assert_eq!(std::fs::read_dir(&base).unwrap().count(), 2);

    core.load_data_library(library.display().to_string())
        .unwrap();
    assert!(core.is_library_folder(&library));
    let refused = core.save_session_report(false, |name| Ok(Some(library.join(name))));
    assert!(refused.is_err(), "{refused:?}");
    assert_eq!(std::fs::read_dir(&library).unwrap().count(), 0);

    lock_session_report(&core.session_report).set_mode(SESSION_MODE_BENCH);
    assert!(core.save_session_report(false, unasked).is_err());
    std::fs::remove_dir_all(&base).ok();
}

/// A new session forgets every read of the last car, its battery with them:
/// ProwlOne DX's battery page was given the numbers of the car before
/// (2026-12-21).
#[test]
fn a_new_session_forgets_the_last_cars_battery() {
    let core = AppCore::new();
    let families: Vec<String> = SessionService::with_library(library())
        .survey(&vehicle())
        .modules
        .iter()
        .map(|module| module.ecu_family.clone())
        .collect();
    let started = lock_battery(&core.battery).start(&library(), None, &vehicle(), &families);
    assert_ne!(started.state, BatteryReadState::Idle, "{started:?}");
    core.start_new_session();
    let next = lock_battery(&core.battery).snapshot();
    assert_eq!(next.state, BatteryReadState::Idle);
    assert!(next.readings.is_empty() && next.error.is_none());
}

/// A run the core drives by itself, waited for to its end and to the end of
/// the step that ended it, which is when the session has it.
fn to_its_end<T>(core: &AppCore, state: impl Fn() -> T, running: impl Fn(&T) -> bool) -> T {
    loop {
        let seen = state();
        if !running(&seen) {
            drop(core.reads.write().unwrap());
            return seen;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// ADR-0030, amended 2026-12-26: a car whose own configuration says that it
/// has no battery sensor is given no measurement of its battery, though the
/// module answers. The third tester's Discovery 4 was given a drain of 250 mA
/// for a raw zero. The same whichever of the two is read first, in the state
/// and in the session's file; the bytes stay.
#[test]
fn a_car_without_a_battery_sensor_is_given_no_measurement_of_its_battery() {
    let ccf = CCF
        .replace(
            "PARAM_SYNTH_HEATED_SEATS",
            "PARAM_SYNTH_BATTERY_MONITOR_SENSOR",
        )
        .replace("name=\"FALSE\"", "name=\"N_BATTERY_MONITOR_SENSOR\"")
        .replace("name=\"TRUE\"", "name=\"N_BATTERY_MONITOR_SENSOR\"");
    for battery_first in [false, true] {
        let car = library_configured(PLATFORM, RUN_PROFILE, "", &ccf);
        let core = Arc::new(core_at(car, vehicle()));
        let read_battery = || {
            core.start_battery_read(BatteryReadRequest {
                context: vehicle(),
                ecu_families: None,
            })
            .unwrap();
            to_its_end(
                &core,
                || core.get_battery_state().unwrap(),
                |seen| seen.state == BatteryReadState::Running,
            )
        };
        let charge = |seen: &BatteryReadSnapshot| {
            let row = seen.readings.iter().find(|row| row.role == "CHARGE");
            row.expect("SYNTHMOD names its charge").clone()
        };
        if battery_first {
            assert!(charge(&read_battery()).value.is_some());
        }
        core.start_ccf_read(CcfReadRequest { context: vehicle() })
            .unwrap();
        to_its_end(
            &core,
            || core.get_ccf_state().unwrap(),
            |seen| seen.state == CcfReadState::Running,
        );
        if !battery_first {
            read_battery();
        }

        let seen = core.get_battery_state().unwrap();
        assert_eq!(seen.sensor, Some(false), "battery first: {battery_first}");
        let row = charge(&seen);
        assert_eq!(row.value, None, "battery first: {battery_first}: {row:?}");
        assert!(row.raw_response_hex.is_some() && row.note.is_some());
        let session: serde_json::Value =
            serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
        let kept = session["battery_reads"].as_array().unwrap();
        assert_eq!(kept.len(), 1, "battery first: {battery_first}");
        let rows = kept[0]["readings"].as_array().unwrap();
        let row = rows.iter().find(|row| row["role"] == "CHARGE").unwrap();
        assert!(row["value"].is_null(), "{row}");
    }
}

/// 2026-12-26: a module that kept silent to the check is not asked again for
/// its mileage and its passport, and one nobody has asked yet is asked once
/// and not for every identifier it may hold. 323 of the 333 seconds the third
/// tester waited for the passports went on modules that had said nothing. It
/// is still listed among those that gave no mileage.
#[test]
fn a_module_that_kept_silent_is_not_asked_again() {
    // OTHERMOD is said to keep a mileage where SYNTHMOD does.
    let its = "<KeyedData id=\"DID 0xDD01 SYNTHMOD\">";
    let from = DIDS.find(its).unwrap();
    let to = from + DIDS[from..].find("</KeyedData>").unwrap() + "</KeyedData>".len();
    let mileage = &DIDS[from..to];
    let others = mileage.replace("SYNTHMOD", "OTHERMOD");
    let dids = DIDS.replace(mileage, &format!("{mileage}{others}"));
    for checked in [true, false] {
        // The bench is a car on which OTHERMOD has no way to answer; the
        // data in hand then place it on a line that is read.
        let core = Arc::new(core_at(library(), vehicle()));
        let placed = PLATFORM.replace("<network>CAN_MS</network>", "<network>CAN_HS</network>");
        *super::lock_session(&core.session) =
            SessionService::with_library(library_described(&placed, RUN_PROFILE, "", CCF, &dids));
        let reads: &[&str] = if checked {
            &["SYNTHMOD", "OTHERMOD"]
        } else {
            &[]
        };
        for family in reads {
            core.read_module(ModuleReadRequest {
                ecu_family: (*family).into(),
                kind: ModuleReadKind::FaultCodes,
                identifier: None,
                context: vehicle(),
            })
            .unwrap();
        }
        core.start_module_passport(ModulePassportRequest {
            context: vehicle(),
            ecu_families: None,
        })
        .unwrap();
        let passports = to_its_end(
            &core,
            || core.get_passport_state().unwrap(),
            |seen| seen.state == ModulePassportState::Running,
        );
        core.start_mileage_survey(MileageSurveyRequest { context: vehicle() })
            .unwrap();
        let mileage = to_its_end(
            &core,
            || core.get_mileage_state().unwrap(),
            |seen| seen.state == MileageSurveyState::Running,
        );

        let session: serde_json::Value =
            serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
        let asked = |run: &str, family: &str| {
            session[run][0]["reads"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|read| read["ecuFamily"] == family)
                .count()
        };
        assert!(asked("module_passports", "SYNTHMOD") > 1);
        assert_eq!(
            asked("module_passports", "OTHERMOD"),
            usize::from(!checked),
            "checked: {checked}"
        );
        assert_eq!(asked("mileage_surveys", "SYNTHMOD"), 1);
        assert_eq!(asked("mileage_surveys", "OTHERMOD"), 0, "{checked}");
        assert_eq!(passports.asked, passports.planned, "{passports:?}");
        assert_eq!(passports.silent, ["OTHERMOD"]);
        assert_eq!(mileage.asked, mileage.planned, "{mileage:?}");
        let silent = mileage
            .readings
            .iter()
            .find(|row| row.ecu_family == "OTHERMOD")
            .expect("it may keep a mileage, and that is said");
        assert!(silent.value.is_none() && silent.reason.is_some());
    }
}

/// `ADR-0052`: every code the check read is asked about of its module, beside
/// the reading of the mileage; what the module kept is told in the car's
/// kilometres and this computer's time, and is in the session's file with its
/// bytes. A clear takes it away with the codes.
#[test]
fn what_a_module_kept_with_its_codes_is_asked_and_told() {
    // SDD's general readings of a snapshot, beside the module's own distance.
    let general: String = [
        ("0xDD00", 56_576, 4, "Global real time"),
        ("0xDD02", 56_578, 2, "Vehicle battery voltage"),
    ]
    .iter()
    .map(|(identifier, key, size, name)| {
        format!(
            "<KeyedData id=\"DID {identifier}\"><Properties><keySize>{key}</keySize>\
             <dataSize>{size}</dataSize></Properties>\
             <ReadParameter id=\"1\" mask=\"-1\" lsbNumber=\"0\" msbNumber=\"{}\">\
             <Properties><name><![CDATA[{name}]]></name></Properties>\
             <SHORTCUT id=\"CVT_SYNTH_VOLT\" \
             xlink:href=\"../Converters/CVT_SYNTH_VOLT.xml#CVT_SYNTH_VOLT\"/>\
             </ReadParameter></KeyedData>",
            size - 1
        )
    })
    .collect();
    let end = "</KeyedDataRecordContainer>";
    let dids = DIDS.replace(end, &format!("{general}{end}"));
    let car = library_described(PLATFORM, RUN_PROFILE, "", CCF, &dids);
    let core = Arc::new(core_at(car, vehicle()));
    let read = |family: &str| {
        core.read_module(ModuleReadRequest {
            ecu_family: family.into(),
            kind: ModuleReadKind::FaultCodes,
            identifier: None,
            context: vehicle(),
        })
        .unwrap()
    };
    let mood = BenchMood {
        ordinary: true,
        ..BenchMood::default()
    };
    let before = (1..30)
        .find_map(|scenario| {
            core.connect_model(scenario, mood).unwrap();
            Some(read("SYNTHMOD")).filter(|read| !read.dtcs.is_empty())
        })
        .expect("a scenario that gives SYNTHMOD a code");
    let ask = || {
        core.start_fault_records(FaultRecordsRequest {
            context: vehicle(),
            // OTHERMOD's codes were not read: nothing is known to ask about.
            ecu_families: vec!["SYNTHMOD".into(), "OTHERMOD".into()],
        })
        .unwrap();
        core.start_mileage_survey(MileageSurveyRequest { context: vehicle() })
            .unwrap();
        to_its_end(
            &core,
            || core.get_fault_records_state().unwrap(),
            |seen| seen.state == FaultRecordsState::Running,
        )
    };
    let seen = ask();
    assert_eq!(seen.asked, seen.planned, "{seen:?}");
    assert_eq!(seen.asked as usize, 3 + 2 * before.dtcs.len(), "{seen:?}");
    assert_eq!(seen.answered, seen.asked, "{seen:?}");
    let named = |codes: &[FaultRecords]| -> Vec<(String, String)> {
        codes
            .iter()
            .map(|kept| (kept.code.clone(), kept.failure_type.clone()))
            .collect()
    };
    let read_codes: Vec<(String, String)> = before
        .dtcs
        .iter()
        .map(|dtc| (dtc.code.clone(), dtc.failure_type.clone()))
        .collect();
    assert_eq!(named(&seen.codes), read_codes);
    let now = unix_ms();
    for kept in &seen.codes {
        let (first, last) = (kept.first.as_ref().unwrap(), kept.last.as_ref().unwrap());
        for moment in [first, last] {
            let gone = moment.kilometres.unwrap() + moment.kilometres_ago.unwrap();
            assert!((gone - 118_000.0).abs() < 1.0, "{moment:?}");
            let volts = &moment.readings[0];
            assert_eq!(volts.name, "Vehicle battery voltage");
            assert_eq!(volts.unit.as_deref(), Some("V"));
        }
        // By the module's own clock, whose pace was measured.
        assert!(first.at_unix_ms.unwrap() <= last.at_unix_ms.unwrap());
        assert!(last.at_unix_ms.unwrap() < now, "{last:?}");
        assert!(kept.counters.unwrap().occurrences.is_some());
        assert!(kept.event.is_some());
    }
    let session: serde_json::Value =
        serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
    let run = &session["fault_records"][0];
    assert_eq!(run["safety_class"], "READ_ONLY");
    assert_eq!(run["route_validation"], "SYNTHETIC");
    assert_eq!(run["modules"][0]["clock_ticks_a_second"], 10.0);
    assert!(run["kept"][0]["snapshot"].is_string() && run["kept"][0]["counters"].is_string());

    core.set_service_mode(true).unwrap();
    let cleared = core
        .clear_dtcs(DtcClearRequest {
            ecu_family: "SYNTHMOD".into(),
            context: vehicle(),
            link: before.link,
        })
        .unwrap();
    assert_eq!(cleared.state, DtcClearState::Cleared, "{cleared:?}");
    assert_eq!(core.get_fault_records_state().unwrap().codes, []);
    // It holds no code now: there is nothing to ask it.
    assert_eq!(ask().planned, 0);
}

/// 2026-12-26: the record of a read of codes names them, so that the session's
/// printed report does: the third tester's said "1 fault code(s)" and not
/// which. SDD's help on each stays out of the file.
#[test]
fn the_record_of_a_read_of_codes_names_them() {
    let core = core_at(library(), vehicle());
    let read = core
        .read_module(ModuleReadRequest {
            ecu_family: "SYNTHMOD".into(),
            kind: ModuleReadKind::FaultCodes,
            identifier: None,
            context: vehicle(),
        })
        .unwrap();
    assert!(!read.dtcs.is_empty(), "{read:?}");
    let session: serde_json::Value =
        serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
    let kept = &session["module_reads"][0]["faultCodes"];
    let named = kept
        .as_array()
        .unwrap_or_else(|| panic!("no codes: {kept}"));
    assert_eq!(named.len(), read.dtcs.len());
    for (kept, read) in named.iter().zip(&read.dtcs) {
        assert_eq!(kept["code"], read.code.as_str());
        assert_eq!(kept["failureType"], read.failure_type.as_str());
        assert_eq!(kept["description"], serde_json::json!(read.description));
        assert_eq!(kept["help"], serde_json::json!([]));
    }
}

/// Every read of a module says when it was asked for, when its request was
/// ready and when its answer was on the record, so that a tester's file tells
/// a slow window from a slow library and both from a slow cable (2026-12-17).
#[test]
fn a_module_read_says_where_its_time_went() {
    let core = AppCore {
        session: Mutex::new(SessionService::with_library(library())),
        ..AppCore::new()
    };
    core.survey_vehicle(vehicle()).unwrap();
    core.connect_bench(None).unwrap();
    let began = unix_ms();
    // One over CAN, one on the K-line.
    for family in ["SYNTHMOD", "DS2MOD"] {
        let read = core
            .read_module(ModuleReadRequest {
                ecu_family: family.into(),
                kind: ModuleReadKind::FaultCodes,
                identifier: None,
                context: vehicle(),
            })
            .unwrap();
        assert!(read.report_available, "{family}: {:?}", read.error);
    }
    let ended = unix_ms();

    let session: serde_json::Value =
        serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
    let mut moments = vec![began];
    let reads = session["module_reads"].as_array().unwrap();
    assert_eq!(reads.len(), 2);
    for read in reads {
        let timing = &read["timing"];
        moments.push(timing["askedUnixMs"].as_u64().unwrap());
        moments.push(timing["readyUnixMs"].as_u64().unwrap());
        moments.push(read["timestampUnixMs"].as_u64().unwrap());
        moments.push(timing["recordedUnixMs"].as_u64().unwrap());
    }
    moments.push(ended);
    assert!(moments.is_sorted(), "{moments:?}");
}

/// The car of `PLATFORM_ROUTINE_GATEWAY`, as a library.
fn library_with_a_ring() -> KnowledgeLibrary {
    library_of_a_ring(PLATFORM_ROUTINE_GATEWAY, None)
}

/// Such a car by its platform document, and what the catalogue places in the
/// gateway's own identifiers, where it does.
fn library_of_a_ring(platform: &str, catalogue: Option<&str>) -> KnowledgeLibrary {
    let mut timeline = ModelYearTimeline::new();
    timeline.observe("SYNTHG", "MY10").unwrap();
    let mut batches = vec![
        PlatformAdapter::new(synthetic_source("ring-plat", platform))
            .unwrap()
            .with_timeline(timeline.clone())
            .parse(platform)
            .unwrap(),
    ];
    if let Some(catalogue) = catalogue {
        batches.push(
            DidFormattingAdapter::new(
                synthetic_source("ring-did", catalogue),
                ConverterCatalogue::new(),
            )
            .unwrap()
            .with_timeline(timeline)
            .parse(catalogue)
            .unwrap(),
        );
    }
    KnowledgeLibrary::from_manifests([(
        "ring.json",
        serde_json::to_string(&batches).unwrap().as_str(),
    )])
}

/// The record in which a gateway lists its network, as SDD's catalogue has
/// it: one parameter to a node, each a byte.
fn network_snapshot_of(gateway: &str, nodes: usize) -> String {
    let parameters: String = (0..nodes)
        .map(|at| {
            format!(
                "<ReadParameter id=\"{}\" mask=\"255\" lsbNumber=\"{at}\" msbNumber=\"{at}\"><Properties>\
                 <name><![CDATA[Snapshot of the sub-network  -  Address sub node {}]]></name>\
                 </Properties></ReadParameter>",
                at + 1,
                at + 1
            )
        })
        .collect();
    format!(
        "<COMPONENT langcode=\"en\"><KeyedDataRecordContainer id=\"Synthetic DIDs\"><KeyedData id=\"DID 0x4108 {gateway}\">\
         <Properties><enable><STRING-TEST-TACTIC id=\"module\"><Properties><string1 href=\"../snapshot.xml#ModuleId\"/>\
         <string2>{gateway}</string2></Properties></STRING-TEST-TACTIC></enable><keySize>16648</keySize>\
         <dataSize>{nodes}</dataSize></Properties>{parameters}</KeyedData></KeyedDataRecordContainer></COMPONENT>"
    )
}

fn car_with_a_ring() -> VehicleContextInput {
    VehicleContextInput {
        vehicle_program: "SYNTHG".into(),
        model_year: Some(2010),
        powertrain: None,
        variant: None,
        market: None,
        year_breakpoint: Some("MY10".into()),
    }
}

fn the_ring(context: VehicleContextInput) -> SubNetworkReadRequest {
    SubNetworkReadRequest {
        sub_network: "SUB_RING".into(),
        context,
    }
}

fn core_with_a_ring(scenario: u32) -> Arc<AppCore> {
    let core = AppCore {
        session: Mutex::new(SessionService::with_library(library_with_a_ring())),
        ..AppCore::new()
    };
    lock_sub_network(&core.sub_network).without_rest();
    core.survey_vehicle(car_with_a_ring()).unwrap();
    core.connect_bench(Some(scenario)).unwrap();
    Arc::new(core)
}

/// Follow a run the core drives by itself to its end.
fn run_to_its_end(core: &AppCore) -> SubNetworkReadSnapshot {
    let began = std::time::Instant::now();
    loop {
        let seen = core.get_sub_network_state().unwrap();
        // The record joins the session one step after the last module.
        if seen.state == SubNetworkReadState::Finished && !seen.report_available {
            return seen;
        }
        assert!(
            began.elapsed() < Duration::from_secs(20),
            "the run never ended: {seen:?}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// ADR-0036, amendment of 2026-12-17: the modules behind a gateway are
/// surveyed with the gateway and their own address, no check reaches them,
/// and in the service mode each is read through the gateway, told apart from
/// it by its part number, with every exchange on the session's record.
#[test]
fn the_modules_behind_a_gateway_are_read_one_at_a_time_and_the_gateway_is_left() {
    let core = core_with_a_ring(bench_vehicle::SCENARIO_DEFAULT);
    let survey = core.survey_vehicle(car_with_a_ring()).unwrap();
    let amplifier = survey
        .modules
        .iter()
        .find(|module| module.ecu_family == "RINGAMP")
        .expect("surveyed");
    let gateway = amplifier.gateway.as_ref().expect("behind a gateway");
    assert_eq!(gateway.access_method, "ROUTINE_CONTROL");
    assert_eq!(gateway.gateway_family.as_deref(), Some("GATEMOD"));
    assert_eq!(gateway.node_address.as_deref(), Some("0x86"));
    assert_eq!(amplifier.dtc_read.status, RouteStatus::Indeterminate);

    core.set_service_mode(true).unwrap();
    let started = core
        .start_sub_network_read(the_ring(car_with_a_ring()))
        .unwrap();
    assert_eq!(started.state, SubNetworkReadState::Running, "{started:?}");
    assert_eq!(started.planned, 2, "RINGLOST has no one address to ask at");

    let ended = run_to_its_end(&core);
    assert_eq!((ended.asked, ended.answered), (2, 2), "{ended:?}");
    assert_eq!(ended.route_validation, "SYNTHETIC");
    for row in &ended.modules {
        assert_eq!(row.outcome, SubNetworkOutcome::Answered, "{row:?}");
        assert_eq!(row.gateway, "GATEMOD");
        assert!(row.told_apart, "{row:?}");
        assert_ne!(row.part_number, row.gateway_part_number);
        assert_eq!(row.read.state, ModuleReadState::Succeeded);
        assert_eq!(row.read.ecu_family, row.ecu_family);
        assert_eq!(
            row.read.responder.as_deref(),
            Some(row.node_address.as_str())
        );
    }

    let session: serde_json::Value =
        serde_json::from_str(&core.get_session_report_json().unwrap()).unwrap();
    let runs = session["sub_network_reads"].as_array().unwrap();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0]["operation"], "SUB_NETWORK_READ");
    assert_eq!(runs[0]["sub_network"], "SUB_RING");
    assert_eq!(runs[0]["safety_class"], "SERVICE_ROUTINE");
    assert_eq!(runs[0]["not_planned"][0]["ecu_family"], "RINGLOST");
    for module in runs[0]["modules"].as_array().unwrap() {
        let steps: Vec<&str> = module["exchanges"]
            .as_array()
            .unwrap()
            .iter()
            .map(|exchange| exchange["step"].as_str().unwrap())
            .collect();
        assert_eq!(
            steps,
            [
                "GATEWAY_PART_NUMBER",
                "OPEN_SESSION",
                "ENTER",
                "PART_NUMBER",
                "FAULT_CODES",
                "LEAVE",
                "CLOSE_SESSION"
            ]
        );
    }
    assert_eq!(
        runs[0]["modules"][0]["exchanges"][2]["request"],
        "31 01 03 00 00 86"
    );
    assert_eq!(runs[0]["modules"][0]["gateway_left"], true);
    assert!(runs[0]["ended_early"].is_null());
    // That it was begun is on the record by itself.
    let events = session["service_events"].as_array().unwrap();
    assert!(events
        .iter()
        .any(|event| event["event"] == "STARTED" && event["on"] == "SUB_RING"));
    assert!(
        session["module_reads"].as_array().unwrap().is_empty(),
        "what came back with the gateway's identifiers is no read of a module by its own"
    );

    // The gateway answers for itself again: the run left it.
    let itself = core
        .read_module(ModuleReadRequest {
            ecu_family: "GATEMOD".into(),
            kind: ModuleReadKind::Identifier,
            identifier: Some("0xF113".into()),
            context: car_with_a_ring(),
        })
        .unwrap();
    assert_eq!(itself.state, ModuleReadState::Succeeded, "{itself:?}");
    let said = itself.parameters[0].value.clone().unwrap();
    assert_eq!(Some(said), ended.modules[0].gateway_part_number);
}

/// A gateway that lists the modules on its network is asked for the list
/// first, and what it does not name is not asked (ADR-0036, amended
/// 2026-12-20): on an X152 it refused every one of them.
#[test]
fn a_module_its_gateway_does_not_name_is_left_out_and_said_to_be() {
    let at = PLATFORM_ROUTINE_GATEWAY
        .find("RINGNAV_SYSTEM_A")
        .expect("the fixture has RINGNAV");
    let (before, after) = PLATFORM_ROUTINE_GATEWAY.split_at(at);
    let platform = format!(
        "{before}{}",
        after.replacen(
            "<fitment>mandatory</fitment>",
            "<fitment>optional</fitment>",
            1
        )
    );
    let core_on = |scenario: u32| {
        let core = AppCore {
            session: Mutex::new(SessionService::with_library(library_of_a_ring(
                &platform,
                Some(&network_snapshot_of("GATEMOD", 8)),
            ))),
            ..AppCore::new()
        };
        lock_sub_network(&core.sub_network).without_rest();
        core.survey_vehicle(car_with_a_ring()).unwrap();
        core.connect_bench(Some(scenario)).unwrap();
        core.set_service_mode(true).unwrap();
        Arc::new(core)
    };
    // The bench leaves an optional module off the ring on some scenarios.
    let without = (1..60)
        .map(core_on)
        .find(|core| {
            let listed = core
                .read_module(ModuleReadRequest {
                    ecu_family: "GATEMOD".into(),
                    kind: ModuleReadKind::Identifier,
                    identifier: Some("0x4108".into()),
                    context: car_with_a_ring(),
                })
                .unwrap()
                .data_hex
                .expect("the gateway lists its network");
            listed == "6E 86 00 00 00 00 00 00"
        })
        .expect("a scenario without RINGNAV");
    let started = without
        .start_sub_network_read(the_ring(car_with_a_ring()))
        .unwrap();
    assert_eq!(started.planned, 2);
    let ended = run_to_its_end(&without);
    assert_eq!((ended.planned, ended.asked, ended.answered), (1, 1, 1));
    let told: Vec<_> = ended
        .modules
        .iter()
        .map(|row| (row.ecu_family.as_str(), row.outcome))
        .collect();
    assert_eq!(
        told,
        [
            ("RINGNAV", SubNetworkOutcome::NotListed),
            ("RINGAMP", SubNetworkOutcome::Answered)
        ]
    );
    let session: serde_json::Value =
        serde_json::from_str(&without.get_session_report_json().unwrap()).unwrap();
    let run = &session["sub_network_reads"][0];
    assert_eq!(
        run["named_by_the_gateway"]["GATEMOD"],
        serde_json::json!(["0x6E", "0x86"])
    );
    assert_eq!(run["planned"], 2);
    assert_eq!(run["modules"][0]["outcome"], "NOT_LISTED");
    assert_eq!(run["modules"][0]["exchanges"], serde_json::json!([]));

    // With every module on the ring the list leaves nothing out.
    let whole = core_on(bench_vehicle::SCENARIO_HEALTHY);
    whole
        .start_sub_network_read(the_ring(car_with_a_ring()))
        .unwrap();
    let ended = run_to_its_end(&whole);
    assert_eq!((ended.planned, ended.asked, ended.answered), (2, 2, 2));
}

/// A list that names none of the car's modules decides nothing - the ring
/// may be asleep - and neither does an answer to another question.
#[test]
fn a_list_with_none_of_the_cars_modules_leaves_everybody_in() {
    let library = library_of_a_ring(
        PLATFORM_ROUTINE_GATEWAY,
        Some(&network_snapshot_of("GATEMOD", 8)),
    );
    let survey = library.survey(&car_with_a_ring());
    for (identifier, data, planned) in [
        (0x4108, Some("6E 00 00 00 00 00 00 00"), 2),
        (0x4108, Some("FF FF FF FF FF FF FF FF"), 2),
        (0x8334, Some("86"), 2),
        (0x4108, None, 2),
        (0x4108, Some("6E 86 00 00 00 00 00 00"), 1),
    ] {
        let mut service = SubNetworkService::new();
        service
            .start(
                &library,
                &survey,
                None,
                0,
                &the_ring(car_with_a_ring()),
                false,
            )
            .unwrap();
        service.hear_the_gateway("GATEMOD", identifier, data);
        assert_eq!(service.snapshot().planned, planned, "{data:?}");
    }
}

/// Without the service mode nothing is sent, and the session says that it was
/// asked for.
#[test]
fn the_modules_behind_a_gateway_are_read_only_in_the_service_mode() {
    let core = core_with_a_ring(bench_vehicle::SCENARIO_DEFAULT);
    let refused = core
        .start_sub_network_read(the_ring(car_with_a_ring()))
        .unwrap();
    assert_eq!(refused.state, SubNetworkReadState::Idle);
    let why = refused.error.expect("refused").technical_details.unwrap();
    assert!(why.contains("the service mode is off"), "{why}");

    // A car without such a gateway is refused by what its data says.
    let plain = Arc::new(AppCore {
        session: Mutex::new(SessionService::with_library(library())),
        ..AppCore::new()
    });
    plain.survey_vehicle(vehicle()).unwrap();
    plain.connect_bench(None).unwrap();
    plain.set_service_mode(true).unwrap();
    let refused = plain.start_sub_network_read(the_ring(vehicle())).unwrap();
    assert_eq!(refused.state, SubNetworkReadState::Idle);
    assert!(refused.error.is_some());
}

/// The service mode switched off ends the run between two modules.
#[test]
fn the_reading_behind_a_gateway_ends_with_the_service_mode() {
    let core = core_with_a_ring(bench_vehicle::SCENARIO_HEALTHY);
    core.set_service_mode(true).unwrap();
    let started = core
        .start_sub_network_read(the_ring(car_with_a_ring()))
        .unwrap();
    core.set_service_mode(false).unwrap();
    let ended = run_to_its_end(&core);
    assert!(ended.asked < started.planned, "{ended:?}");
}

/// While a gateway is in use nothing else of the service mode starts: what is
/// sent to it may reach a module behind it.
#[test]
fn no_other_service_operation_starts_while_a_gateway_is_in_use() {
    let core = core_with_a_ring(bench_vehicle::SCENARIO_HEALTHY);
    // This once the gateway is given its time, so that the run is still on.
    *lock_sub_network(&core.sub_network) = SubNetworkService::new();
    core.set_service_mode(true).unwrap();
    let read = core
        .read_module(ModuleReadRequest {
            ecu_family: "GATEMOD".into(),
            kind: ModuleReadKind::FaultCodes,
            identifier: None,
            context: car_with_a_ring(),
        })
        .unwrap();
    assert_eq!(read.state, ModuleReadState::Succeeded);
    core.start_sub_network_read(the_ring(car_with_a_ring()))
        .unwrap();

    let refused = core
        .clear_dtcs(DtcClearRequest {
            ecu_family: "GATEMOD".into(),
            context: car_with_a_ring(),
            link: read.link,
        })
        .unwrap();
    assert_eq!(refused.state, DtcClearState::Failed);
    let why = refused.error.and_then(|error| error.technical_details);
    assert!(
        why.as_deref().is_some_and(|why| why.contains("being read")),
        "{why:?}"
    );
    let refused = core
        .start_routine_run(RoutineRunRequest {
            ecu_family: "GATEMOD".into(),
            test_id: String::new(),
            routine: None,
            context: car_with_a_ring(),
            link: read.link,
        })
        .unwrap();
    assert_eq!(refused.state, RoutineRunState::Failed);
    let why = refused.error.and_then(|error| error.technical_details);
    assert!(
        why.as_deref().is_some_and(|why| why.contains("being read")),
        "{why:?}"
    );
    core.finish_sub_network_read().unwrap();

    // Nor does it start for a car described otherwise than the surveyed one.
    let core = core_with_a_ring(bench_vehicle::SCENARIO_HEALTHY);
    core.set_service_mode(true).unwrap();
    let refused = core
        .start_sub_network_read(the_ring(VehicleContextInput {
            powertrain: Some("ANOTHER".into()),
            ..car_with_a_ring()
        }))
        .unwrap();
    assert_eq!(refused.state, SubNetworkReadState::Idle);
    assert!(refused.error.is_some());
}

/// A reading of `RINGAMP` as the gateway and the module answered it, told by
/// the service: what each case says of the module, and what the run does then.
struct ToldCase {
    part_number: Option<&'static [u8]>,
    fault_codes: Option<&'static [u8]>,
    broke_off: bool,
}

fn told_of(case: ToldCase) -> SubNetworkModuleRead {
    let exchange = |step, answer: Option<&[u8]>| SubNetworkExchange {
        step,
        request: Vec::new(),
        answer: answer.map(<[u8]>::to_vec),
        late: Vec::new(),
        failure: None,
    };
    let mut codes = exchange(SubNetworkStep::FaultCodes, case.fault_codes);
    codes.failure = case
        .broke_off
        .then(|| "the answer broke off before its last frame".to_string());
    let (_, snapshot) = recorded(
        SubNetworkService::new(),
        Ok(MongooseSubNetworkResult {
            exchanges: vec![
                exchange(
                    SubNetworkStep::GatewayPartNumber,
                    Some(&[0x62, 0xF1, 0x13, 0x41]),
                ),
                exchange(SubNetworkStep::OpenSession, Some(&[0x50, 0x03])),
                exchange(SubNetworkStep::Enter, Some(&[0x71, 0x01, 0x03, 0x00])),
                exchange(SubNetworkStep::PartNumber, case.part_number),
                codes,
                exchange(SubNetworkStep::Leave, Some(&[0x71, 0x02, 0x03, 0x00])),
                exchange(SubNetworkStep::CloseSession, Some(&[0x50, 0x01])),
            ],
            ..nothing_asked()
        }),
    );
    snapshot.modules[0].clone()
}

fn nothing_asked() -> MongooseSubNetworkResult {
    MongooseSubNetworkResult {
        route: VehicleRouteId::HsCan,
        responder: 0x7AD,
        exchanges: Vec::new(),
        gateway_left: true,
        still_passing_on: false,
        link_lost: false,
        trace: mongoose_jlr::ExchangeTrace::default(),
    }
}

/// The first module of a run planned for the ring, with this result.
fn recorded(
    mut service: SubNetworkService,
    result: Result<MongooseSubNetworkResult, app_contracts::DiagnosticError>,
) -> (SubNetworkService, SubNetworkReadSnapshot) {
    let library = library_with_a_ring();
    let survey = library.survey(&car_with_a_ring());
    service
        .start(
            &library,
            &survey,
            None,
            0,
            &the_ring(car_with_a_ring()),
            false,
        )
        .unwrap();
    let index = loop {
        match service.next_due() {
            Some(SubNetworkDue::Module { index, .. }) => break index,
            Some(_) => {}
            None => panic!("a module is due"),
        }
    };
    let snapshot = service.record(&library, index, result, None);
    (service, snapshot)
}

/// What broke off is not silence, a refusal is the module's only when the
/// module has shown that it is there, and one that gave its part number is
/// not told as missing.
#[test]
fn what_is_said_of_a_module_behind_a_gateway_is_what_is_known_of_it() {
    const OWN: &[u8] = &[0x62, 0xF1, 0x13, 0x42];
    let read = |part_number, fault_codes, broke_off| {
        told_of(ToldCase {
            part_number,
            fault_codes,
            broke_off,
        })
    };
    let category = |row: &SubNetworkModuleRead| row.read.error.as_ref().map(|error| error.category);

    let there = read(Some(OWN), Some(&[0x59, 0x02, 0xFF]), false);
    assert_eq!(there.outcome, SubNetworkOutcome::Answered);
    assert!(there.told_apart);

    let gateway = read(
        Some(&[0x62, 0xF1, 0x13, 0x41]),
        Some(&[0x59, 0x02, 0xFF]),
        false,
    );
    assert_eq!(gateway.outcome, SubNetworkOutcome::GatewayAnswered);

    let silent = read(None, None, false);
    assert_eq!(silent.outcome, SubNetworkOutcome::Silent);
    assert_eq!(
        category(&silent),
        Some(DiagnosticErrorCategory::NoResponseFromEcu)
    );

    let broken = read(None, None, true);
    assert_eq!(broken.outcome, SubNetworkOutcome::Failed);
    assert_eq!(
        category(&broken),
        Some(DiagnosticErrorCategory::MalformedDiagnosticResponse)
    );

    // The gateway's word that nobody is there; and a refusal that may be its
    // own, with no part number to tell.
    let absent = read(Some(&[0x7F, 0x22, 0x25]), Some(&[0x7F, 0x19, 0x25]), false);
    assert_eq!(absent.outcome, SubNetworkOutcome::Silent);
    let refused = read(Some(&[0x7F, 0x22, 0x31]), Some(&[0x7F, 0x19, 0x22]), false);
    assert_eq!(refused.outcome, SubNetworkOutcome::NotPassedOn);
    assert_eq!(refused.refusal.as_deref(), Some("ConditionsNotCorrect"));

    // The same refusal from a module that gave its number is its own.
    let declined = read(Some(OWN), Some(&[0x7F, 0x19, 0x22]), false);
    assert_eq!(declined.outcome, SubNetworkOutcome::Answered);
    assert_eq!(
        declined.read.negative_response.as_deref(),
        Some("ConditionsNotCorrect")
    );

    let half = read(Some(OWN), None, false);
    assert_eq!(half.outcome, SubNetworkOutcome::Answered);
    assert_ne!(
        category(&half),
        Some(DiagnosticErrorCategory::NoResponseFromEcu),
        "a module that gave its part number is fitted"
    );
}

/// The run ends where going on could reach another car or another module, and
/// a gateway that did not confirm the stop is given the time its session
/// lives.
#[test]
fn a_run_behind_a_gateway_ends_where_it_cannot_be_sure() {
    let without_rest = || {
        let mut service = SubNetworkService::new();
        service.without_rest();
        service
    };
    for result in [
        Ok(MongooseSubNetworkResult {
            link_lost: true,
            gateway_left: false,
            ..nothing_asked()
        }),
        Ok(MongooseSubNetworkResult {
            still_passing_on: true,
            ..nothing_asked()
        }),
        Err(map_live_error(
            mongoose_jlr::MongooseDiagnosticError::CanConnection(
                mongoose_jlr::ProtocolError::Transport(transport_api::TransportError::Closed),
            ),
        )),
    ] {
        let (mut service, snapshot) = recorded(without_rest(), result);
        assert!(snapshot.error.is_some(), "{snapshot:?}");
        assert!(service.next_due().is_none(), "nothing more is due");
        let ended = service.snapshot();
        assert_eq!((ended.asked, ended.planned), (1, 2));
        assert_eq!(ended.state, SubNetworkReadState::Finished);
        let (record, bench) = service.take_report_json().unwrap();
        assert!(!bench);
        assert!(record.contains("ended_early") && !record.contains("\"ended_early\":null"));
    }

    // An unconfirmed stop: the run goes on, and later.
    for (gateway_left, rests_s) in [(true, 2.0), (false, 6.0)] {
        let (service, snapshot) = recorded(
            SubNetworkService::new(),
            Ok(MongooseSubNetworkResult {
                gateway_left,
                ..nothing_asked()
            }),
        );
        assert!(snapshot.error.is_none());
        let rest = service.rest_left().as_secs_f64();
        assert!((rests_s - 1.0..=rests_s).contains(&rest), "{rest} s");
    }
}

/// SDD offers a reset by what the car's configuration says of the car
/// (ADR-0036, amendment of 2026-12-19, the second). Before the configuration
/// is read the reset waits for it; the read's end settles it, in the survey
/// the session holds - which is what a run is prepared from - and in what
/// the read's snapshot carries for the screen. Twice: under a condition, and
/// under the same condition turned round, so that whatever the bench's car
/// holds, one of the two is offered and the other is not.
#[test]
fn a_configuration_read_settles_the_resets_sdd_offers_by_the_configuration() {
    let reset = |survey: &app_contracts::VehicleSurveySnapshot| {
        survey
            .modules
            .iter()
            .find(|module| module.ecu_family == "SYNTHMOD")
            .expect("SYNTHMOD is surveyed")
            .accepted_operations
            .iter()
            .find(|operation| operation.identifier == "0x0406")
            .cloned()
            .expect("the reset is listed")
    };
    let mut outcomes = Vec::new();
    for (quals, turned) in [
        (
            "<qual type=\"CM_QUAL_SYNTH_HEATER\" value=\"VAL_SYNTH_HEATER\"/>",
            false,
        ),
        (
            "<qual type=\"CM_QUAL_SYNTH_HEATER\" value=\"VAL_SYNTH_HEATER\" operator=\"NOT\"/>",
            true,
        ),
    ] {
        let bench = share_bus(Box::new(EmptyBench));
        let mut adapter = AdapterService::new(SystemAdapterBackend::new(bench.clone()));
        let connected = adapter.connect_bench(bench_vehicle::SCENARIO_DEFAULT);
        assert_eq!(connected.state, AdapterState::Connected);
        let info = adapter.connected_adapter().expect("the bench is connected");
        let session = Mutex::new(SessionService::with_library(library_offered(
            PLATFORM,
            RUN_PROFILE,
            quals,
        )));
        let survey = session.lock().unwrap().survey(&vehicle());
        let _ = refresh_bench(
            &bench,
            &BenchBuild(Mutex::new(None)),
            &session.lock().unwrap(),
            bench_vehicle::SCENARIO_DEFAULT,
        );
        let waiting = reset(&survey);
        assert_eq!(waiting.runnable, None);
        assert_eq!(
            waiting.withheld,
            Some(app_contracts::RoutineWithheld::ConfigurationNotRead)
        );

        let ccf = Mutex::new(CcfService::new());
        let started =
            ccf.lock()
                .unwrap()
                .start(session.lock().unwrap().library(), Some(&info), &vehicle());
        assert_eq!(started.state, CcfReadState::Running, "{started:?}");
        assert_eq!(started.routines, None);
        loop {
            let due = ccf.lock().unwrap().next_due();
            let Some(due) = due else {
                break;
            };
            let result = adapter
                .execute_uds_read(&due.transaction, CCF_READ_TIMEOUT)
                .expect("the bench is connected")
                .map_err(map_live_error);
            ccf.lock().unwrap().record(due.index, result, None);
        }
        // Every answer is in and the resets are not worked out yet: whoever
        // asks now is told the read still runs, and no rows.
        let between = ccf.lock().unwrap().snapshot();
        assert_eq!(between.state, CcfReadState::Running);
        assert_eq!((between.asked, between.routines), (between.planned, None));
        super::settle_by_configuration(
            &session,
            &ccf,
            &Mutex::new(BatteryService::new()),
            &Mutex::new(SessionReportService::new()),
            (true, 0),
        );

        let read = ccf.lock().unwrap().snapshot();
        assert_eq!(read.state, CcfReadState::Finished);
        let heated = read
            .readings
            .iter()
            .find(|row| row.parameter == "PARAM_SYNTH_HEATED_SEATS")
            .and_then(|row| row.option_name.clone())
            .expect("the bench's configuration holds the parameter");
        let offered = (heated == "TRUE") != turned;
        let routines = read.routines.expect("the read changed the survey");
        assert_eq!(routines.context, vehicle());
        let settled = routines
            .modules
            .iter()
            .find(|module| module.ecu_family == "SYNTHMOD")
            .expect("its reset was settled")
            .accepted_operations
            .iter()
            .find(|operation| operation.identifier == "0x0406")
            .cloned()
            .expect("the reset is listed");
        if offered {
            assert_eq!(settled.runnable.as_deref(), Some("LEARNED_VALUES"));
            assert_eq!(settled.withheld, None);
        } else {
            assert_eq!(settled.runnable, None);
            assert_eq!(
                settled.withheld,
                Some(app_contracts::RoutineWithheld::NotOffered)
            );
        }
        // The survey the session holds says the same, and so does one made
        // again for the same car: the configuration is the car's.
        let kept = session.lock().unwrap().last_survey().expect("kept");
        assert_eq!(reset(&kept), settled);
        // The bench's module is of a car so equipped: it runs the reset that
        // waited, where it is offered, and nothing is prepared where not.
        let module = kept
            .modules
            .iter()
            .find(|module| module.ecu_family == "SYNTHMOD")
            .expect("kept with its reset");
        let request = RoutineRunRequest {
            ecu_family: "SYNTHMOD".into(),
            test_id: String::new(),
            routine: Some("0x0406".into()),
            context: vehicle(),
            link: 0,
        };
        let prepared =
            RoutineRunService::prepare(session.lock().unwrap().library(), module, &request);
        assert_eq!(prepared.is_ok(), offered);
        if let Ok(prepared) = prepared {
            let started = adapter
                .execute_uds_command(adapter.car_link(), &prepared.start, ROUTINE_STEP_TIMEOUT)
                .expect("the bench is connected");
            let mut routine = RoutineRunService::new();
            let running = routine.start(
                &request,
                prepared,
                Some(&info),
                adapter.car_link(),
                None,
                true,
                started,
            );
            assert_eq!(running.state, RoutineRunState::Running, "{running:?}");
        }
        let again = session.lock().unwrap().survey(&vehicle());
        assert_eq!(reset(&again), settled);
        // Given once: nothing is left to settle.
        assert!(ccf.lock().unwrap().configuration_to_settle().is_none());
        outcomes.push(offered);
    }
    assert_eq!(
        outcomes.iter().filter(|offered| **offered).count(),
        1,
        "one of a condition and its turning round is offered: {outcomes:?}"
    );
}

/// A core holding `library`, the car of `described` standing on its bench.
fn core_at(library: KnowledgeLibrary, described: VehicleContextInput) -> AppCore {
    let core = AppCore {
        session: Mutex::new(SessionService::with_library(library)),
        ..AppCore::new()
    };
    core.survey_vehicle(described).unwrap();
    core.connect_bench(None).unwrap();
    core
}

/// 2026-12-22: the session begun for a car that has named itself holds the
/// asking that found its number, so that its own copy says whose it is; a
/// session begun otherwise holds none.
#[test]
fn a_session_begun_for_a_named_car_keeps_the_asking_for_its_number() {
    let core = core_at(library(), vehicle());
    let seen = core.identify_vehicle().unwrap();
    assert!(seen.vin.is_some(), "{seen:?}");
    core.start_new_session_for_the_named_car();
    let kept = lock_session_report(&core.session_report).snapshot();
    assert_eq!(kept.car_identifications, 1, "{kept:?}");
    core.start_new_session();
    let dropped = lock_session_report(&core.session_report).snapshot();
    assert_eq!(dropped.car_identifications, 0, "{dropped:?}");
}

/// ADR-0049: a car nobody has described is asked for its number, one address
/// after another, and the number's own tables say which car of the list it
/// is. The bench's car calls itself by a number those tables read.
#[test]
fn a_car_nobody_described_names_itself_and_is_placed_by_its_number() {
    let core = core_at(library(), vehicle());
    let seen = core.identify_vehicle().unwrap();
    assert_eq!(seen.state, CarIdentificationState::Finished);
    assert_eq!(seen.error, None);
    assert_eq!(seen.planned, 10);
    let asks: Vec<_> = seen
        .asks
        .iter()
        .map(|ask| {
            (
                ask.ecu_family.as_str(),
                ask.request_id.as_str(),
                ask.outcome,
            )
        })
        .collect();
    // The synthetic car has nothing at the first four addresses, and the
    // engine's at the fifth: the search ends there.
    assert_eq!(
        asks,
        [
            ("PBM", "0x7B4", CarNumberOutcome::Silent),
            ("PBM", "0x756", CarNumberOutcome::Silent),
            ("BCM", "0x726", CarNumberOutcome::Silent),
            ("BCM", "0x726", CarNumberOutcome::Silent),
            ("PCM", "0x7E0", CarNumberOutcome::Answered),
        ]
    );
    let vin = seen.vin.clone().expect("the car gave its number");
    assert!(vin.starts_with("SYN") && vin.ends_with("000000"), "{vin}");
    let decoded = seen.decoded.as_ref().unwrap();
    assert_eq!(decoded.program.as_deref(), Some("SYNTHA"));
    assert_eq!(decoded.model_year, Some(2010));
    assert!(seen.synthetic, "a number from the bench says so");
    // The car as the survey takes it. The engine stays unsaid where the
    // number's words fit none of the programme's.
    let car = seen.vehicle.clone().expect("a car of the list");
    assert_eq!(car.vehicle_program, "SYNTHA");
    assert_eq!(car.year_breakpoint.as_deref(), Some("MY10"));
    assert_eq!(car.powertrain, None);
    assert!(!core.survey_vehicle(car).unwrap().modules.is_empty());
    assert_eq!(core.get_identification_state().unwrap(), seen);

    // The session's file says who was asked, the silent ones with the rest.
    let report = core.get_session_report_state().unwrap();
    assert_eq!(report.car_identifications, 1);
    assert!(report.report_available);
}

/// A car on the bench that refuses at the first address, holds no number at
/// the second and gives it at the third, and counts what it was asked.
struct NamedAtTheThird {
    requests: Arc<Mutex<Vec<u32>>>,
}

impl NamedAtTheThird {
    const NUMBER: &'static [u8; 17] = b"SYN0001VAAA000000";

    fn frame(id: u16, data: [u8; 8]) -> CanFrame {
        let id = transport_api::CanId::standard(id).unwrap();
        CanFrame::new(0, BenchRoute::HsCan.as_str(), id, data).unwrap()
    }
}

impl BenchBus for NamedAtTheThird {
    fn on_frame(&mut self, route: BenchRoute, frame: &CanFrame) -> Vec<CanFrame> {
        let id = frame.id.value();
        // The first two addresses, and the third on the high-speed bus.
        let here = route == BenchRoute::HsCan && matches!(id, 0x7B4 | 0x756 | 0x726);
        if !here {
            return Vec::new();
        }
        let number = Self::NUMBER;
        if frame.data[0] & 0xF0 == 0x30 {
            let part = |sequence: u8, from: usize| {
                let mut data = [0u8; 8];
                data[0] = 0x20 | sequence;
                data[1..8].copy_from_slice(&number[from..from + 7]);
                data
            };
            return vec![
                Self::frame(0x72E, part(1, 3)),
                Self::frame(0x72E, part(2, 10)),
            ];
        }
        assert_eq!(frame.data[..4], [0x03, 0x22, 0xF1, 0x90]);
        self.requests.lock().unwrap().push(id);
        vec![match id {
            0x7B4 => Self::frame(0x7BC, [0x03, 0x7F, 0x22, 0x31, 0, 0, 0, 0]),
            0x756 => Self::frame(0x75E, [0x07, 0x62, 0xF1, 0x90, 0xFF, 0xFF, 0xFF, 0xFF]),
            _ => Self::frame(
                0x72E,
                [
                    0x10, 0x14, 0x62, 0xF1, 0x90, number[0], number[1], number[2],
                ],
            ),
        }]
    }

    fn describe(&self) -> String {
        "SYNTHETIC: a car named by its third address".into()
    }
}

/// A refusal and an empty number are no end of the search: the next address
/// is asked. The number is, and nothing is asked after it.
#[test]
fn the_search_goes_on_past_a_refusal_and_ends_at_the_first_number() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let core = AppCore {
        session: Mutex::new(SessionService::with_library(library())),
        ..AppCore::new()
    };
    core.connect_bench(None).unwrap();
    *core.bench.lock().unwrap() = Box::new(NamedAtTheThird {
        requests: requests.clone(),
    });
    let seen = core.identify_vehicle().unwrap();
    let outcomes: Vec<_> = seen.asks.iter().map(|ask| ask.outcome).collect();
    assert_eq!(
        outcomes,
        [
            CarNumberOutcome::Refused,
            CarNumberOutcome::NoNumber,
            CarNumberOutcome::Answered,
        ]
    );
    assert_eq!(seen.vin.as_deref(), Some("SYN0001VAAA000000"));
    assert_eq!(seen.vehicle.unwrap().vehicle_program, "SYNTHA");
    assert_eq!(*requests.lock().unwrap(), [0x7B4, 0x756, 0x726]);
}

/// Nothing is asked without an adapter, nothing is guessed of a car that
/// says nothing, and neither is taken for the other.
#[test]
fn a_car_that_says_nothing_is_left_to_the_person() {
    let core = AppCore {
        session: Mutex::new(SessionService::with_library(library())),
        ..AppCore::new()
    };
    assert_eq!(
        core.get_identification_state().unwrap().state,
        CarIdentificationState::Idle
    );
    let refused = core.identify_vehicle().unwrap();
    assert_eq!(refused.state, CarIdentificationState::Finished);
    assert_eq!(
        refused.error.map(|error| error.category),
        Some(DiagnosticErrorCategory::AdapterNotFound)
    );
    assert_eq!(
        core.get_session_report_state().unwrap().car_identifications,
        0
    );

    // The empty bench: the cable is there, the ignition is off.
    core.connect_bench(None).unwrap();
    let silent = core.identify_vehicle().unwrap();
    assert_eq!(silent.asks.len(), 10);
    assert!(silent
        .asks
        .iter()
        .all(|ask| ask.outcome == CarNumberOutcome::Silent));
    assert_eq!(silent.vin, None);
    assert_eq!(silent.vehicle, None);
    assert_eq!(
        silent.error.map(|error| error.category),
        Some(DiagnosticErrorCategory::NoResponseFromEcu)
    );
    assert_eq!(
        core.get_session_report_state().unwrap().car_identifications,
        1
    );
}

/// The digital model of ProwlOne DX (ADR-0049) is an ordinary car: a few
/// faults and one number of kilometres, where the bench shows all it can.
#[test]
fn the_digital_model_is_an_ordinary_car() {
    let mood = BenchMood {
        ordinary: true,
        ..BenchMood::default()
    };
    let with_faults = |picture: super::BenchPicture| {
        let core = core_at(library(), vehicle());
        core.connect_picture(picture).unwrap();
        ["SYNTHMOD", "OTHERMOD", "FIXEDMOD"]
            .into_iter()
            .filter(|family| {
                let read = core
                    .read_module(ModuleReadRequest {
                        ecu_family: (*family).into(),
                        kind: ModuleReadKind::FaultCodes,
                        identifier: None,
                        context: vehicle(),
                    })
                    .unwrap();
                !read.dtcs.is_empty()
            })
            .count()
    };
    for scenario in [0, 1, 4, 7] {
        let bench = with_faults(scenario.into());
        let model = with_faults(super::BenchPicture { scenario, mood });
        assert!(
            model <= bench && model <= 3,
            "{scenario}: {model} of {bench}"
        );
        assert_eq!(model == 0, bench == 0, "{scenario}: {model} of {bench}");
    }
}

/// An engine's module that says it is still working is waited for, and its
/// codes are read: what the digital model shows on scenario 998 (ADR-0049).
#[test]
fn a_module_that_is_still_working_is_waited_for() {
    let library = library_of(&PLATFORM.replace("SYNTHMOD", "PCM"), RUN_PROFILE);
    let core = core_at(library, vehicle());
    let takes = Duration::from_millis(1_300);
    core.connect_model(
        1,
        BenchMood {
            slow_engine: Some(takes),
            ..BenchMood::default()
        },
    )
    .unwrap();
    let began = std::time::Instant::now();
    let read = core
        .read_module(ModuleReadRequest {
            ecu_family: "PCM".into(),
            kind: ModuleReadKind::FaultCodes,
            identifier: None,
            context: vehicle(),
        })
        .unwrap();
    assert_eq!(read.state, ModuleReadState::Succeeded, "{read:?}");
    assert!(read.pending_responses >= 1, "{read:?}");
    assert!(began.elapsed() >= takes);
}

mod adblue;
mod alarm_memory;
mod beyond;
mod car_past;
mod crash_record;
mod fuel_trim;
mod gearbox;
mod gears;
mod ignition;
mod misfire;
/// The re-audit of 2026-12-22: what changes a car's state, against the link
/// to the car, one another, and a new session.
mod operations;
mod stop_start;
mod terrain_modes;
mod timing_chain;
