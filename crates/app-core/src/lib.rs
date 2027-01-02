//! The application core both applications compose (ADR-0047): every service ProwlOne's shell held, and
//! their composition - the service-mode gate, the codes read before a clear, the recording into the session
//! report, the bench beside the adapter, the run loops - with no Tauri dependency. A shell holds one
//! `AppCore` and answers its interface's commands with the methods of the same names.

mod adapter_service;
mod adblue_service;
mod alarm_memory_service;
mod battery_service;
mod beyond_service;
mod both_ways;
mod capture_service;
mod car_past_service;
mod ccf_service;
mod crash_record_service;
mod diagnostic_service;
mod dtc_clear_service;
mod fault_record_service;
mod fuel_trim_finding;
mod fuel_trim_service;
mod gearbox_service;
mod gears_service;
mod identification_service;
mod ignition_service;
mod kline_read_service;
mod live_read_service;
mod mileage_service;
mod misfire_service;
mod module_read_service;
mod passport_service;
mod read_record;
mod routine_run_service;
mod run_driver;
mod session_history;
mod session_report_service;
mod session_service;
mod standard_obd_service;
mod stop_start_service;
mod sub_network_service;
mod terrain_modes_service;
mod timing_chain_service;

use adapter_service::{
    lock_service, shared_service, AdapterService, NotSent, SharedAdapterService,
    SystemAdapterBackend, CONNECTOR_VOLTAGE_UNSUPPORTED, NO_BATTERY_BELOW_MILLIVOLTS,
};
use adblue_service::{AdBlueService, AdBlueStep, ADBLUE_TIMEOUT};
use alarm_memory_service::{AlarmMemoryService, ALARM_MEMORY_TIMEOUT};
use app_contracts::{
    AdBlueOffer, AdBlueRequest, AdBlueSnapshot, AdBlueState, AdBlueVerdict, AdapterSnapshot,
    AdapterState, AdapterVoltageSnapshot, AdapterVoltageState, AlarmMemoryOffer,
    AlarmMemoryRequest, AlarmMemorySnapshot, AlarmMemoryState, BatteryReadRequest,
    BatteryReadSnapshot, BatteryReadState, BeyondEnd, BeyondRequest, BeyondSnapshot, BeyondState,
    CaptureSnapshot, CarIdentificationSnapshot, CarPastRequest, CarPastSnapshot, CarPastState,
    CauseList, CauseRequest, CcfReadRequest, CcfReadSnapshot, CcfReadState, ComplaintChoice,
    CrashRecordOffer, CrashRecordRequest, CrashRecordSnapshot, CrashRecordState, DiagnosticError,
    DiagnosticSnapshot, DtcClearRequest, DtcClearSnapshot, DtcClearState, DtcHelpRequest,
    DtcHelpSnapshot, FaultCausesList, FaultCausesRequest, FaultRecordsRequest,
    FaultRecordsSnapshot, FaultRecordsState, FuelTrimOffer, FuelTrimSnapshot, FuelTrimState,
    FuelTrimVerdict, GearboxOffer, GearboxRequest, GearboxSnapshot, GearboxState, GearboxVerdict,
    GearsSnapshot, GearsState, GearsVerdict, IgnitionSnapshot, IgnitionState, LibraryPart,
    LibrarySnapshot, LiveLists, LiveListsRequest, LiveReadRequest, LiveReadSnapshot, LiveReadState,
    MileageSurveyRequest, MileageSurveySnapshot, MileageSurveyState, MisfireOffer, MisfireSnapshot,
    MisfireState, MisfireVerdict, ModulePassportRequest, ModulePassportSnapshot,
    ModulePassportState, ModuleReadKind, ModuleReadReport, ModuleReadRequest, ModuleReadSnapshot,
    ModuleReadState, ReadTiming, RoutineRunRequest, RoutineRunSnapshot, RoutineRunState,
    ServiceProcedureList, SessionReportSnapshot, StandardObdRequest, StandardObdSnapshot,
    StopStartOffer, StopStartRequest, StopStartSnapshot, StopStartState, StopStartVerdict,
    SubNetworkReadRequest, SubNetworkReadSnapshot, SubNetworkReadState, TerrainModesOffer,
    TerrainModesRequest, TerrainModesSnapshot, TerrainModesState, TimingChainOffer,
    TimingChainRequest, TimingChainSnapshot, TimingChainState, TimingChainVerdict,
    VehicleCatalogueSnapshot, VehicleContextInput, VehicleSurveySnapshot, VinDecodeSnapshot,
};
use battery_service::{BatteryService, BATTERY_READ_TIMEOUT};
use bench_vehicle::BenchVehicle;
pub use bench_vehicle::{
    BenchAdBlue, BenchAlarm, BenchChain, BenchCrashes, BenchEngine, BenchGearbox, BenchMixture,
    BenchMood, BenchPast, BenchTerrain,
};
use beyond_service::{BeyondService, BEYOND_TIMEOUT};
use both_ways::{EitherRequest, EitherResult};
use capture_service::CaptureService;
use car_past_service::{CarPastService, CAR_PAST_TIMEOUT};
use ccf_service::{CcfService, CCF_READ_TIMEOUT};
use crash_record_service::CrashRecordService;
use diagnostic_execution::PreparedDiagnosticTransaction;
use diagnostic_service::DiagnosticService;
use diagnostic_session::adblue::AdBlueOffer as CarAdBlueOffer;
use diagnostic_session::alarm_memory::AlarmMemoryOffer as CarAlarmMemoryOffer;
use diagnostic_session::crash_record::CrashRecordOffer as CarCrashRecordOffer;
use diagnostic_session::fuel_trim::FuelTrimOffer as CarFuelTrimOffer;
use diagnostic_session::gearbox::GearboxOffer as CarGearboxOffer;
use diagnostic_session::misfire::CylinderOffer;
use diagnostic_session::server_copy::ServerCopy;
use diagnostic_session::stop_start::CheckOffer;
use diagnostic_session::terrain_modes::TerrainModesOffer as CarTerrainModesOffer;
use diagnostic_session::timing_chain::TimingChainOffer as CarTimingChainOffer;
use diagnostic_session::{issue, parameter_text};
use dtc_clear_service::{
    not_offered, ClearResult, DtcClearService, PreparedDtcClear, DTC_CLEAR_TIMEOUT,
};
use fault_record_service::{FaultRecordService, FaultRecordStep, FAULT_RECORDS_TIMEOUT};
use fuel_trim_service::{FuelTrimService, FuelTrimStep, FUEL_TRIM_TIMEOUT};
use gearbox_service::{GearboxService, GearboxStep, GEARBOX_TIMEOUT};
use gears_service::{GearsService, GearsStep, GEARS_TIMEOUT};
use identification_service::{IdentificationService, CAR_NUMBER_TIMEOUT};
use ignition_service::{IgnitionService, IGNITION_TIMEOUT};
use kline_read_service::{KlineReadService, PreparedKlineRead, KLINE_READ_TIMEOUT};
use live_read_service::{LiveReadService, LIVE_READ_TIMEOUT};
use mileage_service::{MileageService, MILEAGE_READ_TIMEOUT};
use misfire_service::{MisfireService, MisfireStep, MISFIRE_TIMEOUT};
use module_read_service::{
    adapter_unavailable, map_live_error, map_live_error_with_trace, ModuleReadService,
};
use mongoose_jlr::bench::{share_bus, SharedBenchBus};
use mongoose_jlr::{
    status_name, ExchangeTrace, MongooseDiagnosticError, MongooseJ1979ReadResult,
    MongooseUdsReadResult, VehicleRouteId,
};
use passport_service::{PassportService, PASSPORT_READ_TIMEOUT};
use routine_run_service::{RoutineDue, RoutineRunService, ROUTINE_STEP_TIMEOUT};
use run_driver::{
    RunDrivers, RunKind, LIST_READ_STEP_EVERY, LIVE_READ_STEP_EVERY, ROUTINE_STEP_EVERY,
    SUB_NETWORK_STEP_EVERY,
};
use session_report_service::SessionReportService;
use session_report_service::{SESSION_MODE_BENCH, SESSION_MODE_REAL};
use session_service::SessionService;
use standard_obd_service::{StandardObdService, STANDARD_OBD_TIMEOUT};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;
use std::sync::{Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use stop_start_service::{StopStartService, StopStartStep, STOP_START_TIMEOUT};
use sub_network_service::{SubNetworkDue, SubNetworkService, SUB_NETWORK_STEP_TIMEOUT};
use terrain_modes_service::{TerrainModesService, TERRAIN_MODES_TIMEOUT};
use timing_chain_service::{TimingChainService, TimingChainStep, TIMING_CHAIN_TIMEOUT};
use transport_api::{BenchBus, EmptyBench};
use uds_execution::PreparedUdsTransaction;

/// A test's hold on an operation at a named point (2026-12-22): the
/// interleavings of the re-audit - a second clear, a routine, a new session,
/// the link to the car moved - are put there, between an operation's gate
/// and what it sends. Nothing outside a test ever holds there.
#[cfg(test)]
pub(crate) type Pause = Arc<dyn Fn(&'static str) + Send + Sync>;

#[cfg(test)]
fn pause_at(pause: Option<Pause>, point: &'static str) {
    if let Some(pause) = pause {
        pause(point);
    }
}

type SharedDiagnosticService = Mutex<DiagnosticService>;

type SharedSessionService = Mutex<SessionService>;

type SharedCaptureService = Mutex<CaptureService>;

type SharedModuleReadService = Mutex<ModuleReadService>;

type SharedStandardObdService = Mutex<StandardObdService>;

type SharedLiveReadService = Mutex<LiveReadService>;

type SharedMileageService = Mutex<MileageService>;

type SharedFaultRecordService = Mutex<FaultRecordService>;

type SharedStopStartService = Mutex<StopStartService>;
type SharedIgnitionService = Mutex<IgnitionService>;
type SharedMisfireService = Mutex<MisfireService>;
type SharedGearboxService = Mutex<GearboxService>;
type SharedGearsService = Mutex<GearsService>;
type SharedFuelTrimService = Mutex<FuelTrimService>;
type SharedTimingChainService = Mutex<TimingChainService>;
type SharedAdBlueService = Mutex<AdBlueService>;
type SharedCrashRecordService = Mutex<CrashRecordService>;
type SharedAlarmMemoryService = Mutex<AlarmMemoryService>;
type SharedTerrainModesService = Mutex<TerrainModesService>;
type SharedBeyondService = Mutex<BeyondService>;
type SharedCarPastService = Mutex<CarPastService>;

type SharedPassportService = Mutex<PassportService>;

type SharedCcfService = Mutex<CcfService>;

type SharedBatteryService = Mutex<BatteryService>;

type SharedIdentificationService = Mutex<IdentificationService>;

type SharedDtcClearService = Mutex<DtcClearService>;

type SharedRoutineRunService = Mutex<RoutineRunService>;

type SharedSubNetworkService = Mutex<SubNetworkService>;

fn lock_battery<'a>(state: &'a SharedBatteryService) -> MutexGuard<'a, BatteryService> {
    state
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn lock_identification<'a>(
    state: &'a SharedIdentificationService,
) -> MutexGuard<'a, IdentificationService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_ccf<'a>(state: &'a SharedCcfService) -> MutexGuard<'a, CcfService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_mileage<'a>(state: &'a SharedMileageService) -> MutexGuard<'a, MileageService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_fault_records<'a>(
    state: &'a SharedFaultRecordService,
) -> MutexGuard<'a, FaultRecordService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_misfire<'a>(state: &'a SharedMisfireService) -> MutexGuard<'a, MisfireService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_gearbox<'a>(state: &'a SharedGearboxService) -> MutexGuard<'a, GearboxService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_gears<'a>(state: &'a SharedGearsService) -> MutexGuard<'a, GearsService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_fuel_trim<'a>(state: &'a SharedFuelTrimService) -> MutexGuard<'a, FuelTrimService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_timing_chain<'a>(
    state: &'a SharedTimingChainService,
) -> MutexGuard<'a, TimingChainService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_adblue<'a>(state: &'a SharedAdBlueService) -> MutexGuard<'a, AdBlueService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_beyond<'a>(state: &'a SharedBeyondService) -> MutexGuard<'a, BeyondService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_crash_record<'a>(
    state: &'a SharedCrashRecordService,
) -> MutexGuard<'a, CrashRecordService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_alarm_memory<'a>(
    state: &'a SharedAlarmMemoryService,
) -> MutexGuard<'a, AlarmMemoryService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_terrain_modes<'a>(
    state: &'a SharedTerrainModesService,
) -> MutexGuard<'a, TerrainModesService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_car_past<'a>(state: &'a SharedCarPastService) -> MutexGuard<'a, CarPastService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_stop_start<'a>(state: &'a SharedStopStartService) -> MutexGuard<'a, StopStartService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_ignition<'a>(state: &'a SharedIgnitionService) -> MutexGuard<'a, IgnitionService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_passport<'a>(state: &'a SharedPassportService) -> MutexGuard<'a, PassportService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_live_read<'a>(state: &'a SharedLiveReadService) -> MutexGuard<'a, LiveReadService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_standard_obd<'a>(
    state: &'a SharedStandardObdService,
) -> MutexGuard<'a, StandardObdService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

type SharedSessionReportService = Mutex<SessionReportService>;

/// The vehicle on the bench (ADR-0020), shared between the bench transport
/// and the session that describes it.
type SharedBench = SharedBenchBus;

/// The scenario the bench answers on (ADR-0020). It outlives any one
/// connection, because the bench is rebuilt whenever the session describes a
/// vehicle and has to keep painting the picture the tester asked for.
struct BenchScenario(Mutex<BenchPicture>);

/// What the bench's car shows: the faults of a scenario, and the battery, the
/// lines and the engine that go with its number or are chosen beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BenchPicture {
    scenario: u32,
    mood: BenchMood,
}

impl From<u32> for BenchPicture {
    fn from(scenario: u32) -> Self {
        Self {
            scenario,
            mood: BenchMood::of(scenario),
        }
    }
}

/// What the bench now in memory was built from: the vehicle the session had
/// described and the scenario in force, or `None` for the empty bench.
///
/// Building a virtual vehicle reads the whole library once per module of the
/// survey, which on a full car is minutes rather than seconds. It was being
/// done again on every connection of the bench, over a vehicle the survey had
/// already built — so switching the bench off and on after a survey stood for
/// minutes with nothing on screen but the adapter card (the owner,
/// 2026-09-18). The build is now done when what it is built from changes, and
/// not otherwise.
struct BenchBuild(Mutex<Option<BuiltBench>>);

struct BuiltBench {
    of: (VehicleContextInput, BenchPicture),
    /// How the car that stands there is equipped, by its own configuration.
    equipped: Option<BTreeMap<String, String>>,
}

impl BenchBuild {
    fn equipped(&self) -> Option<BTreeMap<String, String>> {
        let built = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        built.as_ref().and_then(|built| built.equipped.clone())
    }
}

fn bench_scenario(state: &BenchScenario) -> BenchPicture {
    *state
        .0
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Put the vehicle the session last described on the bench, or nothing.
///
/// Answers whether it built anything, which is what the test of the skip
/// reads: the cost of a build is time, and time is not visible in a snapshot.
fn refresh_bench(
    bench: &SharedBench,
    built: &BenchBuild,
    session: &SessionService,
    picture: impl Into<BenchPicture>,
) -> bool {
    let picture = picture.into();
    let wanted = session.last_context().map(|context| (context, picture));
    let mut built = built
        .0
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    // The bench already standing is the bench being asked for: rebuilding it
    // would read the library again for the same answers.
    if built.as_ref().map(|built| &built.of) == wanted.as_ref() {
        return false;
    }
    let mut equipped = None;
    let vehicle: Box<dyn BenchBus> = match wanted.as_ref() {
        // The car calls itself by a number its own tables read (ADR-0049);
        // where they hold none for it, by the bench's own.
        Some((context, picture)) => {
            let vehicle = BenchVehicle::in_a_mood(
                session.library(),
                context,
                session.library().example_number(context).as_deref(),
                picture.scenario,
                picture.mood,
            );
            equipped = vehicle.equipped().cloned();
            Box::new(vehicle)
        }
        None => Box::new(EmptyBench),
    };
    *bench
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = vehicle;
    *built = wanted.map(|of| BuiltBench { of, equipped });
    true
}

fn lock_dtc_clear<'a>(state: &'a SharedDtcClearService) -> MutexGuard<'a, DtcClearService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_routine_run<'a>(state: &'a SharedRoutineRunService) -> MutexGuard<'a, RoutineRunService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_sub_network<'a>(state: &'a SharedSubNetworkService) -> MutexGuard<'a, SubNetworkService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_module_read<'a>(state: &'a SharedModuleReadService) -> MutexGuard<'a, ModuleReadService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_capture<'a>(state: &'a SharedCaptureService) -> MutexGuard<'a, CaptureService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_session_report<'a>(
    state: &'a SharedSessionReportService,
) -> MutexGuard<'a, SessionReportService> {
    state
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn lock_session<'a>(state: &'a SharedSessionService) -> MutexGuard<'a, SessionService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_diagnostic<'a>(state: &'a SharedDiagnosticService) -> MutexGuard<'a, DiagnosticService> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn discover_adapters_now(state: &SharedAdapterService) -> AdapterSnapshot {
    lock_service(state).discover()
}

fn connect_adapter_now(
    state: &SharedAdapterService,
    report_state: &SharedSessionReportService,
    port: Option<String>,
) -> AdapterSnapshot {
    let mut service = lock_service(state);
    if !lock_session_report(report_state).accepts(SESSION_MODE_REAL) {
        return service.refuse_session_switch(SESSION_MODE_REAL);
    }
    let snapshot = service.connect(port);
    if snapshot.state == AdapterState::Connected {
        lock_session_report(report_state).set_mode(SESSION_MODE_REAL);
    }
    snapshot
}

/// Connect the bench (ADR-0020): the vehicle the session describes, behind
/// a stand-in adapter. A session that already holds real records refuses.
fn connect_bench_now(
    state: &SharedAdapterService,
    session_state: &SharedSessionService,
    report_state: &SharedSessionReportService,
    bench: &SharedBench,
    build_state: &BenchBuild,
    scenario_state: &BenchScenario,
    picture: BenchPicture,
) -> AdapterSnapshot {
    let mut service = lock_service(state);
    if !lock_session_report(report_state).accepts(SESSION_MODE_BENCH) {
        return service.refuse_session_switch(SESSION_MODE_BENCH);
    }
    let scenario = picture.scenario;
    /*
     * The bench answers for the vehicle the session describes, so building
     * it needs the session — and the module survey holds the session for as
     * long as it runs. Waiting for it here held the adapter service with it,
     * which is the lock every poll of the panel takes, so the whole
     * connection card stood on its empty state for the length of the survey
     * (the owner, 2026-09-18: "це миттєво перетворюється на хвилини коли
     * модулі оглядаються"). A survey in flight is now answered at once, with
     * the reason, and the adapter is let go.
     */
    let mut session = match session_state.try_lock() {
        Ok(session) => session,
        Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
        Err(TryLockError::WouldBlock) => return service.refuse_bench_while_busy(),
    };
    *scenario_state
        .0
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = picture;
    let _ = refresh_bench(bench, build_state, &session, picture);
    let snapshot = service.connect_bench(scenario);
    if snapshot.state == AdapterState::Connected {
        session.model_is_equipped(build_state.equipped(), service.car_link());
    }
    drop(session);
    if snapshot.state == AdapterState::Connected {
        let mut report = lock_session_report(report_state);
        report.set_mode(SESSION_MODE_BENCH);
        report.set_bench_scenario(scenario);
    }
    snapshot
}

fn disconnect_adapter_now(state: &SharedAdapterService) -> AdapterSnapshot {
    lock_service(state).disconnect()
}

fn read_calibration_identification_now(
    adapter_state: &SharedAdapterService,
    diagnostic_state: &SharedDiagnosticService,
    report_state: &SharedSessionReportService,
) -> DiagnosticSnapshot {
    let transaction = {
        let mut diagnostic = lock_diagnostic(diagnostic_state);
        diagnostic.begin();
        diagnostic.transaction()
    };

    let (adapter, result, bench) = {
        let mut service = lock_service(adapter_state);
        let Some(adapter) = service.connected_adapter() else {
            return lock_diagnostic(diagnostic_state).finish_adapter_unavailable();
        };
        let Some(result) =
            service.execute_calibration_identification(&transaction, Duration::from_secs(3))
        else {
            return lock_diagnostic(diagnostic_state).finish_adapter_unavailable();
        };
        (adapter, result, service.is_bench())
    };

    let (snapshot, report) = {
        let mut diagnostic = lock_diagnostic(diagnostic_state);
        let snapshot = if bench {
            diagnostic.finish_bench(&adapter, result)
        } else {
            diagnostic.finish_live(&adapter, result)
        };
        (snapshot, diagnostic.report_json())
    };
    if let Ok(json) = report {
        let mut session_report = lock_session_report(report_state);
        session_report.set_mode(if bench {
            SESSION_MODE_BENCH
        } else {
            SESSION_MODE_REAL
        });
        let _ = session_report.add_calibration_read(&json);
    }
    snapshot
}

fn load_data_library_now(
    state: &SharedSessionService,
    bench: &SharedBench,
    build_state: &BenchBuild,
    scenario_state: &BenchScenario,
    directory: String,
) -> LibrarySnapshot {
    let mut session = lock_session(state);
    let snapshot = session.load_directory(&directory);
    // A new library means no surveyed vehicle: the bench empties with it.
    let _ = refresh_bench(bench, build_state, &session, bench_scenario(scenario_state));
    snapshot
}

fn survey_vehicle_now(
    state: &SharedSessionService,
    model: Option<(&SharedBench, &BenchBuild, &BenchScenario)>,
    context: VehicleContextInput,
    link: u64,
) -> VehicleSurveySnapshot {
    let mut session = lock_session(state);
    // A configuration read of a car the cable has left is not this car's.
    session.forget_configuration_unless_on(link);
    let survey = session.survey(&context);
    // The bench follows the session: it answers for the vehicle just described.
    if let Some((bench, build_state, scenario_state)) = model {
        let _ = refresh_bench(bench, build_state, &session, bench_scenario(scenario_state));
    }
    survey
}

/// Longest listen the UI may ask for. The adapter service is held for the
/// whole capture, so other adapter commands wait; keep it short.
const CAPTURE_MAX_SECONDS: u32 = 15;

fn capture_bus_now(
    adapter_state: &SharedAdapterService,
    capture_state: &SharedCaptureService,
    report_state: &SharedSessionReportService,
    route_id: String,
    seconds: u32,
    context: VehicleContextInput,
) -> CaptureSnapshot {
    let route = match route_id.parse::<VehicleRouteId>() {
        Ok(route) => route,
        Err(error) => return lock_capture(capture_state).record_failure(&route_id, error),
    };
    let duration = Duration::from_secs(u64::from(seconds.clamp(1, CAPTURE_MAX_SECONDS)));

    let (adapter, result, bench) = {
        let mut service = lock_service(adapter_state);
        let Some(adapter) = service.connected_adapter() else {
            return lock_capture(capture_state).record_failure(
                route.as_str(),
                "Connect and verify the adapter before listening.".into(),
            );
        };
        let Some(result) = service.capture_route(route, duration) else {
            return lock_capture(capture_state).record_failure(
                route.as_str(),
                "Connect and verify the adapter before listening.".into(),
            );
        };
        (adapter, result, service.is_bench())
    };

    let (snapshot, json) = {
        let mut capture = lock_capture(capture_state);
        let mut snapshot = match result {
            Ok(captured) => capture.record(&captured, duration, &context, &adapter),
            Err(error) => capture.record_failure(route.as_str(), error.to_string()),
        };
        if bench {
            snapshot = capture.mark_synthetic();
        }
        (snapshot, capture.capture_json())
    };
    if let Ok(json) = json {
        let mut session_report = lock_session_report(report_state);
        session_report.set_mode(if bench {
            SESSION_MODE_BENCH
        } else {
            SESSION_MODE_REAL
        });
        let _ = session_report.add_capture(&json);
    }
    snapshot
}

/// Longest wait for one module answer, before ResponsePending extends it.
const MODULE_READ_TIMEOUT: Duration = Duration::from_secs(2);

/// When a module read was asked for, and when its request was ready.
struct ReadClock {
    asked_unix_ms: u64,
    ready_unix_ms: u64,
}

fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

/// One module read on the session's record, with where its time went.
fn record_module_read(
    report_state: &SharedSessionReportService,
    bench: bool,
    mut record: ModuleReadReport,
    clock: &ReadClock,
) {
    let mut session_report = lock_session_report(report_state);
    session_report.set_mode(if bench {
        SESSION_MODE_BENCH
    } else {
        SESSION_MODE_REAL
    });
    record.timing = Some(ReadTiming {
        asked_unix_ms: clock.asked_unix_ms,
        ready_unix_ms: clock.ready_unix_ms,
        recorded_unix_ms: unix_ms(),
    });
    if let Ok(json) = serde_json::to_string(&record) {
        let _ = session_report.add_module_read(&json);
    }
}

/// One read on a serial line, from the plan to the record (`ADR-0029`
/// slice B). The shape is the CAN read's: refuse without an adapter, execute
/// once, record whatever came back, hand the record to the session bundle.
#[allow(clippy::too_many_arguments)]
fn read_kline_module_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    report_state: &SharedSessionReportService,
    request: ModuleReadRequest,
    over: Option<u64>,
    prepared: Result<PreparedKlineRead, DiagnosticError>,
    clock: &ReadClock,
) -> ModuleReadSnapshot {
    let prepared = match prepared {
        Ok(prepared) => prepared,
        Err(error) => {
            return lock_module_read(module_read_state).finish(
                &request,
                None,
                None,
                None,
                Err(error),
            )
        }
    };

    let (adapter, result, trace, bench) = {
        let mut service = lock_service(adapter_state);
        let adapter = service.connected_adapter();
        let bench = (service.is_bench(), service.car_link());
        let transaction = &prepared.transaction;
        let sent = match over {
            None => service
                .execute_kline_read(transaction, KLINE_READ_TIMEOUT)
                .ok_or(NotSent::NoAdapter),
            Some(link) => service.execute_kline_read_over(link, transaction, KLINE_READ_TIMEOUT),
        };
        if matches!(sent, Err(NotSent::LinkMoved)) {
            return lock_module_read(module_read_state).finish(
                &request,
                None,
                None,
                None,
                Err(routine_run_service::link_moved()),
            );
        }
        let result = sent.ok();
        let trace = service.last_exchange_trace();
        let there = service.connected_adapter().is_some();
        match (adapter, result) {
            (Some(adapter), Some(result)) => (
                Some(adapter),
                result.map_err(|error| name_read_failure(error, trace.as_ref(), there)),
                trace,
                bench,
            ),
            _ => (None, Err(adapter_unavailable()), None, bench),
        }
    };
    let (bench, link) = bench;

    let (snapshot, record) = {
        let session = lock_session(session_state);
        KlineReadService::finish(
            &request,
            &prepared,
            adapter.as_ref(),
            Some(session.library()),
            bench,
            result,
            trace.as_ref(),
        )
    };
    let snapshot = {
        let mut reads = lock_module_read(module_read_state);
        reads.on_link(link);
        reads.adopt(snapshot, record.clone())
    };
    record_module_read(report_state, bench, record, clock);
    snapshot
}

/// A failed read, named for what failed: when the adapter is not there after
/// it - the link died and the same cable could not be taken up again - the
/// failure is the cable's and not the module's, and a check knows to stop
/// (ADR-0043, decision 17).
fn name_read_failure(
    error: MongooseDiagnosticError,
    trace: Option<&ExchangeTrace>,
    adapter_is_there: bool,
) -> DiagnosticError {
    let named = map_live_error_with_trace(error, trace);
    if adapter_is_there {
        return named;
    }
    DiagnosticError {
        technical_details: named.technical_details,
        ..adapter_unavailable()
    }
}

/// Ask the car for its number (ADR-0049): one module after another in the
/// library's order, until one gives it or the list is over. Read-only, and
/// the one read made with no car described.
fn identify_vehicle_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    identification_state: &SharedIdentificationService,
    report_state: &SharedSessionReportService,
) -> CarIdentificationSnapshot {
    let adapter = { lock_service(adapter_state).connected_adapter() };
    let Some(adapter) = adapter else {
        return lock_identification(identification_state).refuse(adapter_unavailable());
    };
    {
        let session = lock_session(session_state);
        let mut identification = lock_identification(identification_state);
        if let Err(error) = identification.start(session.library(), &adapter) {
            return identification.refuse(error);
        }
    }
    let mut bench = false;
    loop {
        let due = { lock_identification(identification_state).next_due() };
        let Some(due) = due else {
            break;
        };
        let (result, trace, there) = {
            let mut service = lock_service(adapter_state);
            bench = service.is_bench();
            let result = service.execute_uds_read(&due.transaction, CAR_NUMBER_TIMEOUT);
            let trace = service.last_exchange_trace();
            (result, trace, service.connected_adapter().is_some())
        };
        let mut identification = lock_identification(identification_state);
        if let Some(result) = result {
            identification.record(due.index, result, trace.as_ref(), bench);
        }
        if !there {
            identification.give_up(adapter_unavailable());
            break;
        }
    }
    // The car's own part of the library is read in with the session held, and
    // the identification let go: its state can be asked meanwhile.
    let vin = { lock_identification(identification_state).vin() };
    let car = vin.map(|vin| lock_session(session_state).car_of(&vin));
    let (snapshot, report) = {
        let mut identification = lock_identification(identification_state);
        (identification.finish(car), identification.report_json())
    };
    if let Some(report) = report {
        let mut session_report = lock_session_report(report_state);
        session_report.set_mode(if bench {
            SESSION_MODE_BENCH
        } else {
            SESSION_MODE_REAL
        });
        let _ = session_report.add_car_identification(&report);
    }
    snapshot
}

/// One read of a module, from the plan to the record. `over` names the one link
/// to the car it may go over, for a read that belongs to what was done on that
/// link - the look at a module after a clear or a routine, a gateway's own words
/// during its run: over another it is not sent, and nothing is recorded (the
/// third review, finding 02). A read a person asks for names none.
fn read_module_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    report_state: &SharedSessionReportService,
    request: ModuleReadRequest,
    over: Option<u64>,
) -> ModuleReadSnapshot {
    let asked_unix_ms = unix_ms();
    // A module on a K-line is read over the K-line (`ADR-0029` slice B);
    // every other module is read the way it always was.
    let kline = {
        let mut session = lock_session(session_state);
        KlineReadService::prepare(session.library_for(&request.context), &request)
    };
    if let Some(kline) = kline {
        return read_kline_module_now(
            adapter_state,
            session_state,
            module_read_state,
            report_state,
            request,
            over,
            kline,
            &ReadClock {
                asked_unix_ms,
                ready_unix_ms: unix_ms(),
            },
        );
    }

    let prepared = {
        let mut session = lock_session(session_state);
        ModuleReadService::prepare(session.library_for(&request.context), &request)
    };
    let prepared = match prepared {
        Ok(prepared) => prepared,
        Err(error) => {
            return lock_module_read(module_read_state).finish(
                &request,
                None,
                None,
                None,
                Err(error),
            )
        }
    };
    let clock = ReadClock {
        asked_unix_ms,
        ready_unix_ms: unix_ms(),
    };

    let (adapter, result, trace, bench) = {
        let mut service = lock_service(adapter_state);
        let transaction = &prepared.transaction;
        let sent = match (service.connected_adapter(), over) {
            (None, _) => Err(NotSent::NoAdapter),
            (Some(adapter), None) => service
                .execute_uds_read(transaction, MODULE_READ_TIMEOUT)
                .map(|result| (adapter, result))
                .ok_or(NotSent::NoAdapter),
            (Some(adapter), Some(link)) => service
                .execute_uds_read_over(link, transaction, MODULE_READ_TIMEOUT)
                .map(|result| (adapter, result)),
        };
        let (adapter, result) = match sent {
            Ok(sent) => sent,
            Err(not_sent) => {
                return lock_module_read(module_read_state).finish(
                    &request,
                    Some(&prepared),
                    None,
                    None,
                    Err(match not_sent {
                        NotSent::NoAdapter => adapter_unavailable(),
                        NotSent::LinkMoved => routine_run_service::link_moved(),
                    }),
                )
            }
        };
        // What the adapter did around the read, for the record (ADR-0042).
        let trace = service.last_exchange_trace();
        let there = service.connected_adapter().is_some();
        (
            adapter,
            result.map_err(|error| name_read_failure(error, trace.as_ref(), there)),
            trace,
            (service.is_bench(), service.car_link()),
        )
    };
    let (bench, link) = bench;

    let (snapshot, record) = {
        let session = lock_session(session_state);
        let mut reads = lock_module_read(module_read_state);
        reads.on_link(link);
        let mut snapshot = reads.finish_with_trace(
            &request,
            Some(&prepared),
            Some(&adapter),
            Some(session.library()),
            result,
            trace,
        );
        if bench {
            snapshot = reads.mark_synthetic();
        }
        (snapshot, reads.last_record())
    };
    if let Some(record) = record {
        record_module_read(report_state, bench, record, &clock);
    }
    snapshot
}

/// A clear refused before anything was sent goes on the session's record
/// with its reason. Every other lock is let go before the report's is taken,
/// here and below: `autosave_session_report` takes the others under it.
fn note_refused_clear(
    report_state: &SharedSessionReportService,
    refused: DtcClearSnapshot,
) -> DtcClearSnapshot {
    note_refusal(
        report_state,
        "CLEAR_FAULT_CODES",
        &refused.ecu_family,
        refused.error.as_ref(),
    );
    refused
}

/// A routine's start refused before anything was sent, on the record alike.
fn refuse_routine(
    routine_state: &SharedRoutineRunService,
    report_state: &SharedSessionReportService,
    request: &RoutineRunRequest,
    error: DiagnosticError,
) -> RoutineRunSnapshot {
    let refused = lock_routine_run(routine_state).refuse(request, error);
    note_routine_refusal(report_state, request, &refused);
    refused
}

fn note_routine_refusal(
    report_state: &SharedSessionReportService,
    request: &RoutineRunRequest,
    refused: &RoutineRunSnapshot,
) {
    let operation = match &request.routine {
        Some(routine) => format!("ROUTINE {routine}"),
        None => format!("SELF_TEST {}", request.test_id),
    };
    note_refusal(
        report_state,
        &operation,
        &refused.ecu_family,
        refused.error.as_ref(),
    );
}

fn note_refusal(
    report_state: &SharedSessionReportService,
    operation: &str,
    ecu_family: &str,
    error: Option<&DiagnosticError>,
) {
    let reason = error
        .map(|error| {
            error
                .technical_details
                .clone()
                .unwrap_or_else(|| error.message.clone())
        })
        .unwrap_or_default();
    lock_session_report(report_state).add_service_refusal(operation, ecu_family, &reason);
}

/// Why no other operation of the service mode starts while the modules behind
/// a gateway are read: what is sent to the gateway in that time may reach a
/// module behind it, and a routine's keep-alive would wait for the adapter.
const GATEWAY_IN_USE: &str =
    "the modules behind a gateway are being read; wait for the end or stop it first";

/// What changes a car's state, or the session it is recorded in, goes one at a
/// time (the re-audit of 2026-12-22, finding 03): a clear, a routine's start
/// and every later step of it, the reading behind a gateway and every module
/// of it, a new session. A start that finds another under way is refused; a
/// step of a run under way, a stop and a new session wait for it, and the
/// longest of what they wait for is bounded by the exchange's own limit.
#[derive(Default)]
struct Operations {
    under_way: Mutex<Option<&'static str>>,
    ended: std::sync::Condvar,
}

/// The one operation under way, until it is dropped, whatever way it ends.
struct UnderWay<'a>(&'a Operations);

impl Operations {
    /// Begin `what`, or say which other start, clear or new session is under
    /// way instead. The step of a run under way is short and is waited for,
    /// so that a start refused for the run says the run's own reason - it is
    /// still on - and not that one of its steps was being sent just then.
    fn begin(&self, what: &'static str) -> Result<UnderWay<'_>, &'static str> {
        let mut under_way = self
            .under_way
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        while let Some(other) = *under_way {
            if !STEPS.contains(&other) {
                return Err(other);
            }
            under_way = self
                .ended
                .wait(under_way)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        *under_way = Some(what);
        Ok(UnderWay(self))
    }

    /// Begin `what` once nothing else is under way.
    fn wait_and_begin(&self, what: &'static str) -> UnderWay<'_> {
        let mut under_way = self
            .under_way
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        while under_way.is_some() {
            under_way = self
                .ended
                .wait(under_way)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        *under_way = Some(what);
        UnderWay(self)
    }
}

impl Drop for UnderWay<'_> {
    fn drop(&mut self) {
        *self
            .0
            .under_way
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        self.0.ended.notify_all();
    }
}

/// What a start says when it finds another operation under way.
fn another_under_way(other: &str) -> String {
    format!("{other} is under way on the car; wait for its end")
}

const CLEAR: &str = "a clear of fault codes";
const ROUTINE_START: &str = "the start of a routine";
const ROUTINE_STEP: &str = "a routine";
const GATEWAY_START: &str = "the start of the reading behind a gateway";
const GATEWAY_STEP: &str = "the reading behind a gateway";
const NEW_SESSION: &str = "a new session";
/// The steps of a run under way: each is short, and waited for.
const STEPS: [&str; 2] = [ROUTINE_STEP, GATEWAY_STEP];

/// Why an operation confirmed on one link is not sent over another (the
/// re-audit of 2026-12-22, finding 01).
const LINK_MOVED: &str = "the cable was taken off this car, or taken up again, since the person confirmed this on what was read of it: nothing was sent; read the module again and confirm again";

#[allow(clippy::too_many_arguments)]
fn clear_dtcs_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    clear_state: &SharedDtcClearService,
    sub_network_state: &SharedSubNetworkService,
    routine_state: &SharedRoutineRunService,
    report_state: &SharedSessionReportService,
    request: DtcClearRequest,
) -> DtcClearSnapshot {
    // The two preconditions, checked before the plan is even resolved.
    if !lock_session_report(report_state).service_mode() {
        let refused = lock_dtc_clear(clear_state).finish(
            &request,
            None,
            None,
            None,
            Err(not_offered("the service mode is off for this session")),
        );
        return note_refused_clear(report_state, refused);
    }
    if lock_sub_network(sub_network_state).is_running() {
        let refused = lock_dtc_clear(clear_state).finish(
            &request,
            None,
            None,
            None,
            Err(not_offered(GATEWAY_IN_USE)),
        );
        return note_refused_clear(report_state, refused);
    }
    // A routine running on the car is not cut across by a clear (ADR-0036,
    // amended 2026-12-22): what it logs is what it reports.
    if lock_routine_run(routine_state).is_running() {
        let refused = lock_dtc_clear(clear_state).finish(
            &request,
            None,
            None,
            None,
            Err(not_offered(
                "a routine is running on the car; wait for its end or stop it first",
            )),
        );
        return note_refused_clear(report_state, refused);
    }
    // What is erased is what was read of the car the person confirmed the
    // clear on: the link of the read they saw is the link the clear goes over
    // (the re-audit of 2026-12-22, finding 01), and the read is one that
    // brought the codes, not a refusal.
    let link = request.link;
    if lock_service(adapter_state).car_link() != link {
        let refused = lock_dtc_clear(clear_state).finish(
            &request,
            None,
            None,
            None,
            Err(not_offered(LINK_MOVED)),
        );
        return note_refused_clear(report_state, refused);
    }
    let before = lock_module_read(module_read_state)
        .last_fault_codes_on(&request.ecu_family, link)
        .cloned();
    let Some(before) = before else {
        let refused = lock_dtc_clear(clear_state).finish(
            &request,
            None,
            None,
            None,
            Err(not_offered(
                "this module's fault codes have not been read since the cable was last put to this car, or since the last clear or routine of it; read them first, so the record keeps what the clear erases",
            )),
        );
        return note_refused_clear(report_state, refused);
    };

    let prepared = {
        let mut session = lock_session(session_state);
        DtcClearService::prepare(session.library_for(&request.context), &request)
    };
    let prepared = match prepared {
        Ok(prepared) => prepared,
        Err(error) => {
            let refused =
                lock_dtc_clear(clear_state).finish(&request, None, None, Some(&before), Err(error));
            return note_refused_clear(report_state, refused);
        }
    };

    #[cfg(test)]
    {
        let pause = lock_dtc_clear(clear_state).pause.clone();
        pause_at(pause, "clear: before the send");
    }
    let (adapter, result, bench) = {
        let mut service = lock_service(adapter_state);
        let Some(adapter) = service.connected_adapter() else {
            drop(service);
            let refused = lock_dtc_clear(clear_state).finish(
                &request,
                Some(&prepared),
                None,
                Some(&before),
                Err(adapter_unavailable()),
            );
            return note_refused_clear(report_state, refused);
        };
        // Over the link it was confirmed on - compared here, under the lock
        // it is sent under - and once: never again over a link taken up
        // under it.
        let sent = match &prepared {
            PreparedDtcClear::Uds {
                service: prepared_service,
                ..
            } => service
                .execute_uds_command(link, prepared_service, DTC_CLEAR_TIMEOUT)
                .map(ClearResult::Uds),
            PreparedDtcClear::Kline {
                service: prepared_service,
                ..
            } => service
                .execute_kline_command(link, prepared_service, DTC_CLEAR_TIMEOUT)
                .map(ClearResult::Kline),
        };
        let result = match sent {
            Ok(result) => result,
            Err(not_sent) => {
                drop(service);
                let error = match not_sent {
                    NotSent::LinkMoved => not_offered(LINK_MOVED),
                    NotSent::NoAdapter => adapter_unavailable(),
                };
                let refused = lock_dtc_clear(clear_state).finish(
                    &request,
                    Some(&prepared),
                    None,
                    Some(&before),
                    Err(error),
                );
                return note_refused_clear(report_state, refused);
            }
        };
        (adapter, result, service.is_bench())
    };
    #[cfg(test)]
    {
        let pause = lock_dtc_clear(clear_state).pause.clone();
        pause_at(pause, "clear: after the send");
    }

    let mut snapshot = {
        let mut clears = lock_dtc_clear(clear_state);
        let mut snapshot = clears.finish(
            &request,
            Some(&prepared),
            Some(&adapter),
            Some(&before),
            Ok(result),
        );
        if bench {
            snapshot = clears.mark_synthetic();
        }
        snapshot
    };

    // A module that accepted the clear, or may have, is read again at once:
    // what it answers now is a fault that is present, not one that was
    // missed - and, where no answer to the clear came, whether it cleared.
    // Only a read over the same link says either of this car. What was read
    // before the clear is not what the module holds now: where the look
    // brings no codes, no other clear is grounded (the third review, 03).
    if matches!(
        snapshot.state,
        DtcClearState::Cleared | DtcClearState::Unknown
    ) {
        lock_module_read(module_read_state).forget_fault_codes(&request.ecu_family);
        let reread = read_module_now(
            adapter_state,
            session_state,
            module_read_state,
            report_state,
            ModuleReadRequest {
                ecu_family: request.ecu_family.clone(),
                kind: ModuleReadKind::FaultCodes,
                identifier: None,
                context: request.context.clone(),
            },
            Some(link),
        );
        // Only a read that brought the codes says what is there now; a
        // refusal or a silence leaves it unknown.
        if reread.state == ModuleReadState::Succeeded && reread.negative_response.is_none() {
            let after = lock_module_read(module_read_state)
                .last_fault_codes_on(&request.ecu_family, link)
                .cloned();
            if let Some(after) = after {
                snapshot = lock_dtc_clear(clear_state).attach_after(&after);
            }
        }
    }

    let record = lock_dtc_clear(clear_state).record_json();
    if let Ok(json) = record {
        let mut session_report = lock_session_report(report_state);
        session_report.set_mode(if bench {
            SESSION_MODE_BENCH
        } else {
            SESSION_MODE_REAL
        });
        let _ = session_report.add_dtc_clear(&json);
    }
    snapshot
}

// ---------------------------------------------------------------------------
// The legislated OBD-II services (ADR-0022, decision 7)
// ---------------------------------------------------------------------------

/// One legislated read: prepared from the standard alone, executed over the
/// adapter, decoded by the codec, worded from the library, recorded in the
/// session bundle. The shape of a module read, without the resolver.
fn read_standard_obd_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    standard_obd_state: &SharedStandardObdService,
    report_state: &SharedSessionReportService,
    request: StandardObdRequest,
) -> StandardObdSnapshot {
    let prepared = match StandardObdService::prepare(&request) {
        Ok(prepared) => prepared,
        Err(error) => {
            return lock_standard_obd(standard_obd_state).finish(
                &request,
                None,
                None,
                None,
                Err(error),
            )
        }
    };

    let (adapter, result, trace, bench) = {
        let mut service = lock_service(adapter_state);
        let Some(adapter) = service.connected_adapter() else {
            return lock_standard_obd(standard_obd_state).finish(
                &request,
                Some(&prepared),
                None,
                None,
                Err(adapter_unavailable()),
            );
        };
        let Some(result) = service.execute_j1979_read(&prepared.transaction, STANDARD_OBD_TIMEOUT)
        else {
            return lock_standard_obd(standard_obd_state).finish(
                &request,
                Some(&prepared),
                None,
                None,
                Err(adapter_unavailable()),
            );
        };
        let trace = service.last_exchange_trace();
        (
            adapter,
            result.map_err(|error| map_live_error_with_trace(error, trace.as_ref())),
            trace,
            service.is_bench(),
        )
    };

    let (snapshot, report) = {
        let session = lock_session(session_state);
        let mut reads = lock_standard_obd(standard_obd_state);
        let mut snapshot = reads.finish_with_trace(
            &request,
            Some(&prepared),
            Some(&adapter),
            Some(session.library()),
            result,
            trace,
        );
        if bench {
            snapshot = reads.mark_synthetic();
        }
        (snapshot, reads.report_json())
    };
    if let Ok(json) = report {
        let mut session_report = lock_session_report(report_state);
        session_report.set_mode(if bench {
            SESSION_MODE_BENCH
        } else {
            SESSION_MODE_REAL
        });
        let _ = session_report.add_standard_obd_read(&json);
    }
    snapshot
}

/// A stopped run joins the session bundle once; the service forgets it as it
/// hands it over, so a second stop cannot record the same run twice.
fn record_live_run(
    live_state: &SharedLiveReadService,
    report_state: &SharedSessionReportService,
    bench: bool,
) {
    let json = { lock_live_read(live_state).take_report_json() };
    if let Some(json) = json {
        let mut session_report = lock_session_report(report_state);
        session_report.set_mode(if bench {
            SESSION_MODE_BENCH
        } else {
            SESSION_MODE_REAL
        });
        let _ = session_report.add_live_read_run(&json);
    }
}

/// A routine run's record joins the session bundle once the run has ended
/// (`ADR-0036`, step 2, decision 5).
fn record_routine_run(
    routine_state: &SharedRoutineRunService,
    report_state: &SharedSessionReportService,
    bench: bool,
) {
    let json = { lock_routine_run(routine_state).take_report_json() };
    if let Some(json) = json {
        let mut session_report = lock_session_report(report_state);
        session_report.set_mode(if bench {
            SESSION_MODE_BENCH
        } else {
            SESSION_MODE_REAL
        });
        let _ = session_report.add_routine_run(&json);
    }
}

/// The module is read again once a run has ended (ADR-0036, step 2,
/// amended the same night): what the test logged is a code that is there
/// now and was not in the last read before it. Once per run, before the
/// record is taken; a refusal at the start reads nothing. Over the link the
/// run went over and no other: a read over another would say what another car
/// holds (the re-audit of 2026-12-22). What was read before the run is not what
/// the module holds after it, read again or not (the third review, 03).
fn reread_after_routine(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    routine_state: &SharedRoutineRunService,
    report_state: &SharedSessionReportService,
) {
    let (request, link) = {
        let routine = lock_routine_run(routine_state);
        if !routine.has_ended() || !routine.record_pending() {
            return;
        }
        (routine.request().cloned(), routine.link())
    };
    let Some(request) = request else {
        return;
    };
    lock_module_read(module_read_state).forget_fault_codes(&request.ecu_family);
    let reread = read_module_now(
        adapter_state,
        session_state,
        module_read_state,
        report_state,
        ModuleReadRequest {
            ecu_family: request.ecu_family.clone(),
            kind: ModuleReadKind::FaultCodes,
            identifier: None,
            context: request.context.clone(),
        },
        Some(link),
    );
    if reread.state == ModuleReadState::Succeeded && reread.negative_response.is_none() {
        let after = lock_module_read(module_read_state)
            .last_fault_codes_on(&request.ecu_family, link)
            .cloned();
        if let Some(after) = after {
            lock_routine_run(routine_state).attach_after(&after);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn start_routine_run_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    routine_state: &SharedRoutineRunService,
    sub_network_state: &SharedSubNetworkService,
    report_state: &SharedSessionReportService,
    request: RoutineRunRequest,
) -> RoutineRunSnapshot {
    if !lock_session_report(report_state).service_mode() {
        return refuse_routine(
            routine_state,
            report_state,
            &request,
            routine_run_service::not_offered("the service mode is off for this session"),
        );
    }
    if lock_sub_network(sub_network_state).is_running() {
        return refuse_routine(
            routine_state,
            report_state,
            &request,
            routine_run_service::not_offered(GATEWAY_IN_USE),
        );
    }
    if lock_routine_run(routine_state).is_running() {
        return refuse_routine(
            routine_state,
            report_state,
            &request,
            routine_run_service::not_offered("a routine is already running; stop it first"),
        );
    }
    // The routine goes over the link of the read the person confirmed it on,
    // and what the module held before it is what was read over that link, if
    // its codes were (the re-audit of 2026-12-22): taken before the start, so
    // that what the start brings is not set against another car's codes.
    let link = request.link;
    if lock_service(adapter_state).car_link() != link {
        return refuse_routine(
            routine_state,
            report_state,
            &request,
            routine_run_service::not_offered(LINK_MOVED),
        );
    }
    let before = lock_module_read(module_read_state)
        .last_fault_codes_on(&request.ecu_family, link)
        .cloned();
    let prepared = {
        let mut session = lock_session(session_state);
        let module = session.last_survey().and_then(|survey| {
            survey
                .modules
                .iter()
                .find(|module| module.ecu_family == request.ecu_family)
                .cloned()
        });
        match module {
            Some(module) => {
                RoutineRunService::prepare(session.library_for(&request.context), &module, &request)
            }
            None => Err(routine_run_service::not_offered(
                "this module is not in the survey of this session; survey the vehicle first",
            )),
        }
    };
    let prepared = match prepared {
        Ok(prepared) => prepared,
        Err(error) => return refuse_routine(routine_state, report_state, &request, error),
    };

    #[cfg(test)]
    {
        let pause = lock_routine_run(routine_state).pause.clone();
        pause_at(pause, "routine: before the send");
    }
    let (adapter, result, bench) = {
        let mut service = lock_service(adapter_state);
        let Some(adapter) = service.connected_adapter() else {
            drop(service);
            return refuse_routine(routine_state, report_state, &request, adapter_unavailable());
        };
        // The start may hold the module's "wait" for as long as the routine
        // runs: it is given the routine's own time (2026-12-22).
        let start_wait =
            ROUTINE_STEP_TIMEOUT.max(Duration::from_millis(u64::from(prepared.time_ms)));
        let result = match service.execute_uds_command(link, &prepared.start, start_wait) {
            Ok(result) => result,
            Err(not_sent) => {
                drop(service);
                let error = match not_sent {
                    NotSent::LinkMoved => routine_run_service::not_offered(LINK_MOVED),
                    NotSent::NoAdapter => adapter_unavailable(),
                };
                return refuse_routine(routine_state, report_state, &request, error);
            }
        };
        (adapter, result, service.is_bench())
    };
    {
        let mut service = lock_service(adapter_state);
        let mut routine = lock_routine_run(routine_state);
        routine.start(
            &request,
            prepared,
            Some(&adapter),
            link,
            before.as_ref(),
            bench,
            result,
        );
        leave_the_session(&mut service, &mut routine);
    }
    // A start that may have reached the module, and was not answered so, has
    // ended the run at once: the module is read again to see what it holds.
    reread_after_routine(
        adapter_state,
        session_state,
        module_read_state,
        routine_state,
        report_state,
    );
    record_routine_run(routine_state, report_state, bench);
    lock_routine_run(routine_state).snapshot()
}

/// The way back to the default session once a run has ended, whatever ended
/// it (`ADR-0036`, decision 4): asked for once, and on the run's record. Over
/// the run's own link, or not at all.
fn leave_the_session(
    service: &mut AdapterService<SystemAdapterBackend>,
    routine: &mut RoutineRunService,
) {
    if !routine.session_to_leave() {
        return;
    }
    let link = routine.link();
    let sent = routine
        .prepared_start()
        .map(|start| service.execute_uds_leave(link, start, ROUTINE_STEP_TIMEOUT));
    let result = match sent {
        Some(Ok(result)) => result,
        Some(Err(NotSent::LinkMoved)) => Err(LINK_MOVED_UNDER_THE_RUN),
        Some(Err(NotSent::NoAdapter)) | None => Err(ADAPTER_GONE),
    };
    routine.record_leave(result);
}

/// The adapter was taken away under a run.
const ADAPTER_GONE: MongooseDiagnosticError =
    MongooseDiagnosticError::UnsupportedTransaction("the adapter is no longer connected");

/// The link to the car moved under a run, and this was not sent over the new one.
const LINK_MOVED_UNDER_THE_RUN: MongooseDiagnosticError =
    MongooseDiagnosticError::UnsupportedTransaction(
        "not sent: the link to the car moved under the run",
    );

fn routine_run_step_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    routine_state: &SharedRoutineRunService,
    report_state: &SharedSessionReportService,
) -> RoutineRunSnapshot {
    let due = { lock_routine_run(routine_state).next_due() };
    let Some(due) = due else {
        return lock_routine_run(routine_state).snapshot();
    };
    let bench = {
        // The adapter first, then the run: the order every routine command
        // keeps, so two of them cannot wait on each other.
        let mut service = lock_service(adapter_state);
        let bench = service.is_bench();
        let mut routine = lock_routine_run(routine_state);
        let link = routine.link();
        match due {
            RoutineDue::KeepAlive => {
                let sent = routine
                    .prepared_start()
                    .map(|start| service.execute_uds_keep_alive(link, start, ROUTINE_STEP_TIMEOUT));
                match sent {
                    Some(Ok(result)) => {
                        routine.record_keep_alive(result);
                    }
                    Some(Err(NotSent::LinkMoved)) => {
                        routine.record_link_moved();
                    }
                    Some(Err(NotSent::NoAdapter)) | None => {
                        routine.record_keep_alive(Err(ADAPTER_GONE));
                    }
                }
            }
            RoutineDue::RequestResults => {
                let sent = routine.prepared_results().map(|results| {
                    service.execute_uds_command(link, results, ROUTINE_STEP_TIMEOUT)
                });
                match sent {
                    Some(Ok(result)) => {
                        routine.record_results(result);
                    }
                    Some(Err(NotSent::LinkMoved)) => {
                        routine.record_link_moved();
                    }
                    Some(Err(NotSent::NoAdapter)) | None => {
                        routine.record_results(Err(ADAPTER_GONE));
                    }
                }
            }
            RoutineDue::Finish => {
                routine.record_time_over();
            }
        }
        leave_the_session(&mut service, &mut routine);
        bench
    };
    reread_after_routine(
        adapter_state,
        session_state,
        module_read_state,
        routine_state,
        report_state,
    );
    record_routine_run(routine_state, report_state, bench);
    lock_routine_run(routine_state).snapshot()
}

fn stop_routine_run_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    routine_state: &SharedRoutineRunService,
    report_state: &SharedSessionReportService,
) -> RoutineRunSnapshot {
    let bench = {
        let mut service = lock_service(adapter_state);
        let bench = service.is_bench();
        let mut routine = lock_routine_run(routine_state);
        if routine.is_running() {
            let link = routine.link();
            let sent = routine
                .prepared_stop()
                .map(|stop| service.execute_uds_command(link, stop, ROUTINE_STEP_TIMEOUT));
            match sent {
                Some(Ok(result)) => {
                    routine.record_stop(result.map_err(map_live_error));
                }
                Some(Err(NotSent::LinkMoved)) => {
                    routine.record_link_moved();
                }
                Some(Err(NotSent::NoAdapter)) | None => {
                    routine.record_stop(Err(adapter_unavailable()));
                }
            }
            leave_the_session(&mut service, &mut routine);
        }
        bench
    };
    reread_after_routine(
        adapter_state,
        session_state,
        module_read_state,
        routine_state,
        report_state,
    );
    record_routine_run(routine_state, report_state, bench);
    lock_routine_run(routine_state).snapshot()
}

/// The modules behind a gateway (`ADR-0036`, amendment of 2026-12-17):
/// planned from the survey of this session, only while the service mode is
/// on. A refusal sends nothing and is on the session's record.
fn start_sub_network_read_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    routine_state: &SharedRoutineRunService,
    sub_network_state: &SharedSubNetworkService,
    report_state: &SharedSessionReportService,
    request: SubNetworkReadRequest,
) -> SubNetworkReadSnapshot {
    let refuse = |error: DiagnosticError| {
        let refused = lock_sub_network(sub_network_state).refuse(&request.sub_network, error);
        note_refusal(
            report_state,
            uds_execution::SUB_NETWORK_READ_OPERATION,
            "",
            refused.error.as_ref(),
        );
        refused
    };
    if !lock_session_report(report_state).service_mode() {
        return refuse(sub_network_service::not_offered(
            "the service mode is off for this session",
        ));
    }
    if lock_sub_network(sub_network_state).is_running() {
        return refuse(sub_network_service::not_offered(
            "the modules behind the gateway are already being read",
        ));
    }
    // A routine holds its module's session by keep-alives, and the gateway
    // may be that module.
    if lock_routine_run(routine_state).is_running() {
        return refuse(sub_network_service::not_offered(
            "a routine is running; stop it first",
        ));
    }
    // The run goes over the link it was started on, and no other (the
    // re-audit of 2026-12-22).
    let (adapter, bench, link) = {
        let service = lock_service(adapter_state);
        (
            service.connected_adapter(),
            service.is_bench(),
            service.car_link(),
        )
    };
    let Some(adapter) = adapter else {
        return refuse(adapter_unavailable());
    };
    #[cfg(test)]
    {
        let pause = lock_sub_network(sub_network_state).pause.clone();
        pause_at(pause, "gateway: before the start");
    }
    let started = {
        let mut session = lock_session(session_state);
        // The gateway and the addresses are the surveyed car's, so it has to
        // be the car that was described.
        let surveyed = session
            .last_survey()
            .filter(|_| session.last_context().as_ref() == Some(&request.context));
        match surveyed {
            Some(survey) => lock_sub_network(sub_network_state).start(
                session.library_for(&request.context),
                &survey,
                Some(&adapter),
                link,
                &request,
                bench,
            ),
            None => Err(sub_network_service::not_offered(
                "survey the vehicle as it is described now: the modules come from the survey",
            )),
        }
    };
    if started.is_ok() {
        // On the record before anything is sent: the run's own record joins
        // the session when it ends.
        lock_session_report(report_state).add_service_start(
            uds_execution::SUB_NETWORK_READ_OPERATION,
            &request.sub_network,
        );
    }
    started.unwrap_or_else(refuse)
}

/// One step of the run: an ordinary read of the gateway, or one module
/// behind it, from the gateway told to pass requests on to the gateway told
/// to stop, all under the adapter's lock.
fn sub_network_step_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    sub_network_state: &SharedSubNetworkService,
    report_state: &SharedSessionReportService,
) -> SubNetworkReadSnapshot {
    // The mode switched off ends the run as its own stop does: after the
    // module in flight, with the gateway left.
    if !lock_session_report(report_state).service_mode() {
        lock_sub_network(sub_network_state).finish();
    }
    let due = { lock_sub_network(sub_network_state).next_due() };
    // Every step goes over the run's own link: what the cable is in after
    // the link moved is not known to be this car (the re-audit of 2026-12-22).
    let link = { lock_sub_network(sub_network_state).link() };
    match due {
        Some(SubNetworkDue::Rest) => {}
        Some(SubNetworkDue::Gateway { .. })
            if link != Some(lock_service(adapter_state).car_link()) =>
        {
            lock_sub_network(sub_network_state).interrupt(routine_run_service::link_moved());
        }
        Some(SubNetworkDue::Gateway {
            ecu_family,
            identifier,
        }) => {
            let context = { lock_sub_network(sub_network_state).context() };
            if let Some(context) = context {
                let said = read_module_now(
                    adapter_state,
                    session_state,
                    module_read_state,
                    report_state,
                    ModuleReadRequest {
                        ecu_family: ecu_family.clone(),
                        kind: ModuleReadKind::Identifier,
                        identifier: Some(format!("0x{identifier:04X}")),
                        context,
                    },
                    link,
                );
                lock_sub_network(sub_network_state).hear_the_gateway(
                    &ecu_family,
                    identifier,
                    said.data_hex.as_deref(),
                );
            }
        }
        Some(SubNetworkDue::Module { index, read }) => {
            let (result, trace) = {
                let mut service = lock_service(adapter_state);
                let sent = match link {
                    Some(link) => {
                        service.execute_sub_network_read(link, &read, SUB_NETWORK_STEP_TIMEOUT)
                    }
                    None => Err(NotSent::LinkMoved),
                };
                let trace = service.last_exchange_trace();
                let there = service.connected_adapter().is_some();
                let result = match sent {
                    Ok(result) => {
                        result.map_err(|error| name_read_failure(error, trace.as_ref(), there))
                    }
                    Err(NotSent::LinkMoved) => Err(routine_run_service::link_moved()),
                    Err(NotSent::NoAdapter) => Err(adapter_unavailable()),
                };
                (result, trace)
            };
            let session = lock_session(session_state);
            lock_sub_network(sub_network_state).record(session.library(), index, result, trace);
        }
        None => {
            // Taken and added in one: whoever sees that the run has nothing
            // left to hand over finds its record in the session.
            let mut run = lock_sub_network(sub_network_state);
            if let Some((json, bench)) = run.take_report_json() {
                let mut session_report = lock_session_report(report_state);
                session_report.set_mode(if bench {
                    SESSION_MODE_BENCH
                } else {
                    SESSION_MODE_REAL
                });
                let _ = session_report.add_sub_network_read(&json);
            }
        }
    }
    lock_sub_network(sub_network_state).snapshot()
}

fn start_live_read_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    live_state: &SharedLiveReadService,
    report_state: &SharedSessionReportService,
    request: LiveReadRequest,
) -> LiveReadSnapshot {
    let (adapter, bench) = {
        let service = lock_service(adapter_state);
        (service.connected_adapter(), service.is_bench())
    };
    let Some(adapter) = adapter else {
        return lock_live_read(live_state).refuse(adapter_unavailable());
    };
    // A run still going is stopped and recorded before another begins.
    if lock_live_read(live_state).is_running() {
        lock_live_read(live_state).stop("a new run replaced this one");
        record_live_run(live_state, report_state, bench);
    }
    let mut session = lock_session(session_state);
    let mut live = lock_live_read(live_state);
    live.start(
        session.library_for(&request.context),
        Some(&adapter),
        &request,
    )
}

fn live_read_step_now(
    adapter_state: &SharedAdapterService,
    live_state: &SharedLiveReadService,
    report_state: &SharedSessionReportService,
) -> LiveReadSnapshot {
    let due = { lock_live_read(live_state).next_due() };
    let Some(due) = due else {
        // Not running, too soon for the floor, or the run has just stopped
        // itself at the cap or with an empty set.
        let bench = lock_service(adapter_state).is_bench();
        record_live_run(live_state, report_state, bench);
        return lock_live_read(live_state).snapshot();
    };

    let (result, trace, bench) = {
        let mut service = lock_service(adapter_state);
        let bench = service.is_bench();
        let result = service.execute_uds_read(&due.transaction, LIVE_READ_TIMEOUT);
        let trace = service.last_exchange_trace();
        let result = result
            .map(|result| result.map_err(|error| map_live_error_with_trace(error, trace.as_ref())));
        (result, trace, bench)
    };
    let connected = result.is_some();
    let outcome = result.unwrap_or_else(|| Err(adapter_unavailable()));

    {
        let mut live = lock_live_read(live_state);
        live.record(due.index, outcome, trace);
        if bench {
            live.mark_synthetic();
        }
        if !connected {
            live.stop("the adapter is no longer connected");
        }
    }
    record_live_run(live_state, report_state, bench);
    lock_live_read(live_state).snapshot()
}

fn stop_live_read_now(
    adapter_state: &SharedAdapterService,
    live_state: &SharedLiveReadService,
    report_state: &SharedSessionReportService,
) -> LiveReadSnapshot {
    let bench = lock_service(adapter_state).is_bench();
    lock_live_read(live_state).stop("stopped by the tester");
    record_live_run(live_state, report_state, bench);
    lock_live_read(live_state).snapshot()
}

/// What came of one read of a run over many modules.
struct Asked {
    outcome: Result<MongooseUdsReadResult, DiagnosticError>,
    trace: Option<ExchangeTrace>,
    bench: bool,
    /// The link to the car it went over.
    link: u64,
    /// False where the adapter is gone: it will not come back for the next read.
    connected: bool,
}

/// One read of a run over many modules, and what it told of its module being
/// there: one that keeps silent is not asked for the rest (2026-12-26).
fn ask_in_a_run(
    adapter_state: &SharedAdapterService,
    module_read_state: &SharedModuleReadService,
    ecu_family: &str,
    transaction: &PreparedUdsTransaction,
    timeout: Duration,
) -> Asked {
    let (result, trace, bench, link) = {
        let mut service = lock_service(adapter_state);
        let bench = service.is_bench();
        let result = service.execute_uds_read(transaction, timeout);
        let trace = service.last_exchange_trace();
        let result = result
            .map(|result| result.map_err(|error| map_live_error_with_trace(error, trace.as_ref())));
        (result, trace, bench, service.car_link())
    };
    let connected = result.is_some();
    let outcome = result.unwrap_or_else(|| Err(adapter_unavailable()));
    lock_module_read(module_read_state).hear(ecu_family, link, false, outcome.as_ref().err());
    Asked {
        outcome,
        trace,
        bench,
        link,
        connected,
    }
}

/// The modules that kept silent on the link in hand.
fn silent_now(
    adapter_state: &SharedAdapterService,
    module_read_state: &SharedModuleReadService,
) -> BTreeSet<String> {
    let link = { lock_service(adapter_state).car_link() };
    lock_module_read(module_read_state).silent_on(link)
}

/// A finished survey joins the session bundle once.
fn record_mileage_survey(
    mileage_state: &SharedMileageService,
    report_state: &SharedSessionReportService,
    bench: bool,
) {
    let json = { lock_mileage(mileage_state).take_report_json() };
    if let Some(json) = json {
        let mut session_report = lock_session_report(report_state);
        session_report.set_mode(if bench {
            SESSION_MODE_BENCH
        } else {
            SESSION_MODE_REAL
        });
        let _ = session_report.add_mileage_survey(&json);
    }
}

fn start_mileage_survey_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    mileage_state: &SharedMileageService,
    request: MileageSurveyRequest,
) -> MileageSurveySnapshot {
    let (adapter, link) = {
        let service = lock_service(adapter_state);
        (service.connected_adapter(), service.car_link())
    };
    // Without an adapter the honest answer is that, not that the data
    // names no mileage.
    let Some(adapter) = adapter else {
        return lock_mileage(mileage_state).refuse(adapter_unavailable());
    };
    lock_module_read(module_read_state).forget_a_silent_car(link);
    let mut session = lock_session(session_state);
    session.forget_configuration_unless_on(link);
    // Every module the survey reaches is asked; the point is breadth.
    let families: Vec<String> = session
        .survey(&request.context)
        .modules
        .iter()
        .map(|module| module.ecu_family.clone())
        .collect();
    let mut mileage = lock_mileage(mileage_state);
    mileage.start(
        session.library(),
        Some(&adapter),
        &request.context,
        &families,
    )
}

fn mileage_survey_step_now(
    adapter_state: &SharedAdapterService,
    module_read_state: &SharedModuleReadService,
    mileage_state: &SharedMileageService,
    report_state: &SharedSessionReportService,
) -> MileageSurveySnapshot {
    let silent = silent_now(adapter_state, module_read_state);
    let due = {
        let mut mileage = lock_mileage(mileage_state);
        mileage.pass_over(&silent);
        mileage.next_due()
    };
    let Some(due) = due else {
        let bench = lock_service(adapter_state).is_bench();
        record_mileage_survey(mileage_state, report_state, bench);
        return lock_mileage(mileage_state).snapshot();
    };

    let asked = ask_in_a_run(
        adapter_state,
        module_read_state,
        &due.ecu_family,
        &due.transaction,
        MILEAGE_READ_TIMEOUT,
    );
    {
        let mut mileage = lock_mileage(mileage_state);
        mileage.record(due.index, asked.outcome, asked.trace);
        if asked.bench {
            mileage.mark_synthetic();
        }
        // An adapter that is gone will not come back for the next module;
        // what was read stays, as the live read does.
        if !asked.connected {
            mileage.finish();
        }
    }
    record_mileage_survey(mileage_state, report_state, asked.bench);
    lock_mileage(mileage_state).snapshot()
}

/// A finished asking joins the session bundle once.
fn record_fault_records(
    records_state: &SharedFaultRecordService,
    report_state: &SharedSessionReportService,
) {
    let report = { lock_fault_records(records_state).take_report_json() };
    if let Some((json, bench)) = report {
        let mut session_report = lock_session_report(report_state);
        session_report.set_mode(if bench {
            SESSION_MODE_BENCH
        } else {
            SESSION_MODE_REAL
        });
        let _ = session_report.add_fault_records(&json);
    }
}

fn start_fault_records_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    records_state: &SharedFaultRecordService,
    request: FaultRecordsRequest,
) -> FaultRecordsSnapshot {
    let (adapter, link) = {
        let service = lock_service(adapter_state);
        (service.connected_adapter(), service.car_link())
    };
    let Some(adapter) = adapter else {
        return lock_fault_records(records_state).refuse(adapter_unavailable());
    };
    // Only what was read of this car: the codes of another connection are
    // not this one's to be asked about.
    let codes = {
        let reads = lock_module_read(module_read_state);
        request
            .ecu_families
            .iter()
            .map(|family| (family.clone(), reads.uds_codes_on(family, link)))
            .collect()
    };
    let mut session = lock_session(session_state);
    let library = session.library_for(&request.context);
    lock_fault_records(records_state).start(library, Some(&adapter), &request.context, codes)
}

fn fault_records_step_now(
    adapter_state: &SharedAdapterService,
    module_read_state: &SharedModuleReadService,
    mileage_state: &SharedMileageService,
    records_state: &SharedFaultRecordService,
    report_state: &SharedSessionReportService,
) -> FaultRecordsState {
    let silent = silent_now(adapter_state, module_read_state);
    let gone = { lock_mileage(mileage_state).highest_kilometres() };
    let step = {
        let mut records = lock_fault_records(records_state);
        records.pass_over(&silent);
        records.car_has_gone(gone);
        records.next_step(Instant::now())
    };
    match step {
        FaultRecordStep::Rest => return FaultRecordsState::Running,
        FaultRecordStep::Ended => {
            record_fault_records(records_state, report_state);
            return FaultRecordsState::Finished;
        }
        FaultRecordStep::Ask(due) => {
            let asked = ask_in_a_run(
                adapter_state,
                module_read_state,
                &due.ecu_family,
                &due.transaction,
                FAULT_RECORDS_TIMEOUT,
            );
            let mut records = lock_fault_records(records_state);
            records.record(
                due.index,
                asked.outcome,
                asked.trace,
                asked.bench,
                Instant::now(),
            );
            // An adapter that is gone will not come back for the next code;
            // what was read stays, as in the other runs.
            if asked.connected {
                return FaultRecordsState::Running;
            }
            records.finish();
        }
    }
    record_fault_records(records_state, report_state);
    FaultRecordsState::Finished
}

/// A check that is over joins the session bundle once: its report, and whether
/// the bench answered it.
fn record_check(
    report: Option<(String, bool)>,
    report_state: &SharedSessionReportService,
    add: fn(&mut SessionReportService, &str) -> Result<(), String>,
) {
    if let Some((json, bench)) = report {
        let mut session_report = lock_session_report(report_state);
        session_report.set_mode(if bench {
            SESSION_MODE_BENCH
        } else {
            SESSION_MODE_REAL
        });
        let _ = add(&mut session_report, &json);
    }
}

fn record_stop_start(
    check_state: &SharedStopStartService,
    report_state: &SharedSessionReportService,
) {
    let report = { lock_stop_start(check_state).take_report_json() };
    record_check(
        report,
        report_state,
        SessionReportService::add_stop_start_check,
    );
}

fn record_misfire(check_state: &SharedMisfireService, report_state: &SharedSessionReportService) {
    let report = { lock_misfire(check_state).take_report_json() };
    record_check(
        report,
        report_state,
        SessionReportService::add_misfire_check,
    );
}

fn record_gearbox(check_state: &SharedGearboxService, report_state: &SharedSessionReportService) {
    let report = { lock_gearbox(check_state).take_report_json() };
    record_check(
        report,
        report_state,
        SessionReportService::add_gearbox_check,
    );
}

fn record_gears(check_state: &SharedGearsService, report_state: &SharedSessionReportService) {
    let report = { lock_gears(check_state).take_report_json() };
    record_check(report, report_state, SessionReportService::add_gears_check);
}

fn record_fuel_trim(
    check_state: &SharedFuelTrimService,
    report_state: &SharedSessionReportService,
) {
    let report = { lock_fuel_trim(check_state).take_report_json() };
    record_check(
        report,
        report_state,
        SessionReportService::add_fuel_trim_check,
    );
}

fn record_timing_chain(
    check_state: &SharedTimingChainService,
    report_state: &SharedSessionReportService,
) {
    let report = { lock_timing_chain(check_state).take_report_json() };
    record_check(
        report,
        report_state,
        SessionReportService::add_timing_chain_check,
    );
}

fn record_adblue(check_state: &SharedAdBlueService, report_state: &SharedSessionReportService) {
    let report = { lock_adblue(check_state).take_report_json() };
    record_check(report, report_state, SessionReportService::add_adblue_check);
}

fn record_car_past(past_state: &SharedCarPastService, report_state: &SharedSessionReportService) {
    let report = { lock_car_past(past_state).take_report() };
    if let Some(report) = report {
        let mut session_report = lock_session_report(report_state);
        session_report.set_mode(if report.synthetic {
            SESSION_MODE_BENCH
        } else {
            SESSION_MODE_REAL
        });
        let _ = session_report.add_car_past(&report.whole, &report.without_crashes);
    }
}

fn record_beyond(beyond_state: &SharedBeyondService, report_state: &SharedSessionReportService) {
    let report = { lock_beyond(beyond_state).take_report_json() };
    record_check(report, report_state, SessionReportService::add_beyond_read);
}

fn record_crash_record(
    record_state: &SharedCrashRecordService,
    report_state: &SharedSessionReportService,
) {
    let report = { lock_crash_record(record_state).take_report_json() };
    record_check(report, report_state, SessionReportService::add_crash_record);
}

fn record_alarm_memory(
    memory_state: &SharedAlarmMemoryService,
    report_state: &SharedSessionReportService,
) {
    let report = { lock_alarm_memory(memory_state).take_report_json() };
    record_check(report, report_state, SessionReportService::add_alarm_memory);
}

fn record_terrain_modes(
    modes_state: &SharedTerrainModesService,
    report_state: &SharedSessionReportService,
) {
    let report = { lock_terrain_modes(modes_state).take_report_json() };
    record_check(
        report,
        report_state,
        SessionReportService::add_terrain_modes,
    );
}

/// The reads that repeat themselves: one of them at a time has the cable. And
/// what a module is being asked beside one of them.
struct Repeated<'a> {
    live: &'a SharedLiveReadService,
    beyond: &'a SharedBeyondService,
    stop_start: &'a SharedStopStartService,
    misfire: &'a SharedMisfireService,
    gearbox: &'a SharedGearboxService,
    gears: &'a SharedGearsService,
    fuel_trim: &'a SharedFuelTrimService,
    timing_chain: &'a SharedTimingChainService,
    adblue: &'a SharedAdBlueService,
    report: &'a SharedSessionReportService,
}

impl Repeated<'_> {
    /// Whichever of them goes on ends and is kept before a check begins: a
    /// check goes by the second.
    fn give_way(&self, bench: bool) {
        lock_stop_start(self.stop_start).finish(StopStartVerdict::Ended, Instant::now());
        record_stop_start(self.stop_start, self.report);
        lock_misfire(self.misfire).finish(MisfireVerdict::Ended);
        record_misfire(self.misfire, self.report);
        lock_gearbox(self.gearbox).finish(GearboxVerdict::Ended);
        record_gearbox(self.gearbox, self.report);
        lock_gears(self.gears).finish(GearsVerdict::Ended);
        record_gears(self.gears, self.report);
        lock_fuel_trim(self.fuel_trim).finish(FuelTrimVerdict::Ended);
        record_fuel_trim(self.fuel_trim, self.report);
        lock_timing_chain(self.timing_chain).finish(TimingChainVerdict::Ended);
        record_timing_chain(self.timing_chain, self.report);
        lock_adblue(self.adblue).finish(AdBlueVerdict::Ended, Instant::now());
        record_adblue(self.adblue, self.report);
        if lock_live_read(self.live).is_running() {
            lock_live_read(self.live).stop("a check of the car took its place");
            record_live_run(self.live, self.report, bench);
        }
        lock_beyond(self.beyond).finish(BeyondEnd::GaveWay);
        record_beyond(self.beyond, self.report);
    }
}

/// One read by the standard's own protocol: no result where the adapter is
/// gone. With it the exchange as it was, and whether the bench answered.
#[allow(clippy::type_complexity)]
fn ask_by_the_standard(
    adapter_state: &SharedAdapterService,
    transaction: &PreparedDiagnosticTransaction,
    timeout: Duration,
) -> (
    Option<Result<MongooseJ1979ReadResult, DiagnosticError>>,
    Option<ExchangeTrace>,
    bool,
) {
    let mut service = lock_service(adapter_state);
    let result = service.execute_j1979_read(transaction, timeout);
    let trace = service.last_exchange_trace();
    let result = result
        .map(|result| result.map_err(|error| map_live_error_with_trace(error, trace.as_ref())));
    (result, trace, service.is_bench())
}

/// What came of a request made in either of the two ways.
struct AskedEitherWay {
    result: EitherResult,
    trace: Option<ExchangeTrace>,
    bench: bool,
    /// False where the adapter is gone: it will not come back for the next.
    connected: bool,
}

/// One request of a run that asks by a module's own protocol and by the
/// standard's.
fn ask_either_way(
    adapter_state: &SharedAdapterService,
    module_read_state: &SharedModuleReadService,
    ecu_family: &str,
    request: &EitherRequest,
    timeout: Duration,
) -> AskedEitherWay {
    match request {
        EitherRequest::Module(transaction) => {
            let asked = ask_in_a_run(
                adapter_state,
                module_read_state,
                ecu_family,
                transaction,
                timeout,
            );
            AskedEitherWay {
                result: EitherResult::Module(asked.outcome),
                trace: asked.trace,
                bench: asked.bench,
                connected: asked.connected,
            }
        }
        EitherRequest::Standard(transaction) => {
            let (result, trace, bench) = ask_by_the_standard(adapter_state, transaction, timeout);
            let connected = result.is_some();
            let result = result.unwrap_or_else(|| Err(adapter_unavailable()));
            AskedEitherWay {
                result: EitherResult::Standard(result),
                trace,
                bench,
                connected,
            }
        }
    }
}

fn start_misfire_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    repeated: &Repeated<'_>,
    context: &VehicleContextInput,
) -> MisfireSnapshot {
    let (adapter, bench) = {
        let service = lock_service(adapter_state);
        (service.connected_adapter(), service.is_bench())
    };
    let Some(adapter) = adapter else {
        return lock_misfire(repeated.misfire).refuse(adapter_unavailable());
    };
    repeated.give_way(bench);
    let engine = lock_session(session_state).cylinders(context);
    lock_misfire(repeated.misfire).start(Some(&adapter), context, engine, Instant::now())
}

fn misfire_step_now(
    adapter_state: &SharedAdapterService,
    check_state: &SharedMisfireService,
    report_state: &SharedSessionReportService,
) -> bool {
    let step = { lock_misfire(check_state).next_step(Instant::now()) };
    if let MisfireStep::Ask(due) = step {
        let asked = ask_by_the_standard(adapter_state, &due.transaction, MISFIRE_TIMEOUT);
        let (result, trace, bench) = asked;
        let is_connected = result.is_some();
        let result = result.unwrap_or_else(|| Err(adapter_unavailable()));
        let mut check = lock_misfire(check_state);
        check.record(due.index, result, trace, bench, Instant::now());
        if !is_connected {
            check.finish(MisfireVerdict::NoAnswer);
        }
    }
    let is_running = { lock_misfire(check_state).is_running() };
    if !is_running {
        record_misfire(check_state, report_state);
    }
    is_running
}

fn start_gearbox_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    repeated: &Repeated<'_>,
    request: &GearboxRequest,
) -> GearboxSnapshot {
    let check_state = repeated.gearbox;
    let (adapter, bench, link) = {
        let service = lock_service(adapter_state);
        (
            service.connected_adapter(),
            service.is_bench(),
            service.car_link(),
        )
    };
    let Some(adapter) = adapter else {
        return lock_gearbox(check_state).refuse(adapter_unavailable());
    };
    repeated.give_way(bench);
    let silent = {
        let mut module_read = lock_module_read(module_read_state);
        module_read.forget_a_silent_car(link);
        module_read.silent_on(link)
    };
    let mut session = lock_session(session_state);
    session.forget_configuration_unless_on(link);
    let offer = session.gearbox(request);
    let mut check = lock_gearbox(check_state);
    let reason = match offer {
        CarGearboxOffer::Ready(its) if silent.contains(&its.ecu_family) => {
            "the gearbox's module kept silent when it was asked before"
        }
        CarGearboxOffer::Ready(its) => {
            let library = session.library();
            return check.start(library, Some(&adapter), request, *its, Instant::now());
        }
        CarGearboxOffer::NoCheck => "the loaded data has no such check for this car",
        CarGearboxOffer::NotInData => "the loaded data are older than the check",
        CarGearboxOffer::EngineNotStated => "which engine the car has is not stated",
    };
    check.refuse(gearbox_service::not_offered(reason))
}

fn gearbox_step_now(
    adapter_state: &SharedAdapterService,
    module_read_state: &SharedModuleReadService,
    check_state: &SharedGearboxService,
    report_state: &SharedSessionReportService,
) -> bool {
    let step = { lock_gearbox(check_state).next_step(Instant::now()) };
    if let GearboxStep::Ask(due) = step {
        let asked = ask_in_a_run(
            adapter_state,
            module_read_state,
            &due.ecu_family,
            &due.transaction,
            GEARBOX_TIMEOUT,
        );
        let mut check = lock_gearbox(check_state);
        let now = Instant::now();
        check.record(due.index, asked.outcome, asked.trace, asked.bench, now);
        if !asked.connected {
            check.finish(GearboxVerdict::NoAnswer);
        }
    }
    let is_running = { lock_gearbox(check_state).is_running() };
    if !is_running {
        record_gearbox(check_state, report_state);
    }
    is_running
}

fn start_gears_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    repeated: &Repeated<'_>,
    request: &GearboxRequest,
) -> GearsSnapshot {
    let check_state = repeated.gears;
    let (adapter, bench, link) = {
        let service = lock_service(adapter_state);
        (
            service.connected_adapter(),
            service.is_bench(),
            service.car_link(),
        )
    };
    let Some(adapter) = adapter else {
        return lock_gears(check_state).refuse(adapter_unavailable());
    };
    repeated.give_way(bench);
    let silent = {
        let mut module_read = lock_module_read(module_read_state);
        module_read.forget_a_silent_car(link);
        module_read.silent_on(link)
    };
    let mut session = lock_session(session_state);
    session.forget_configuration_unless_on(link);
    let its = session.gears(request);
    let mut check = lock_gears(check_state);
    let reason = match its {
        Some(its) if silent.contains(&its.ecu_family) => {
            "the gearbox's module kept silent when it was asked before"
        }
        Some(its) => {
            let (library, context) = (session.library(), &request.context);
            return check.start(library, Some(&adapter), context, its, Instant::now());
        }
        None => "the loaded data has no such check for this car",
    };
    check.refuse(gears_service::not_offered(reason))
}

fn gears_step_now(
    adapter_state: &SharedAdapterService,
    module_read_state: &SharedModuleReadService,
    check_state: &SharedGearsService,
    report_state: &SharedSessionReportService,
) -> bool {
    let step = { lock_gears(check_state).next_step(Instant::now()) };
    if let GearsStep::Ask(due) = step {
        let asked = ask_in_a_run(
            adapter_state,
            module_read_state,
            &due.ecu_family,
            &due.transaction,
            GEARS_TIMEOUT,
        );
        let mut check = lock_gears(check_state);
        let now = Instant::now();
        check.record(due.index, asked.outcome, asked.trace, asked.bench, now);
        if !asked.connected {
            check.finish(GearsVerdict::NoAnswer);
        }
    }
    let is_running = { lock_gears(check_state).is_running() };
    if !is_running {
        record_gears(check_state, report_state);
    }
    is_running
}

fn start_fuel_trim_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    repeated: &Repeated<'_>,
    context: &VehicleContextInput,
) -> FuelTrimSnapshot {
    let check_state = repeated.fuel_trim;
    let (adapter, bench) = {
        let service = lock_service(adapter_state);
        (service.connected_adapter(), service.is_bench())
    };
    let Some(adapter) = adapter else {
        return lock_fuel_trim(check_state).refuse(adapter_unavailable());
    };
    repeated.give_way(bench);
    let mut session = lock_session(session_state);
    let offer = session.fuel_trim(context);
    let mut check = lock_fuel_trim(check_state);
    let reason = match offer {
        CarFuelTrimOffer::Ready(car) => {
            let cylinders = match session.cylinders(context) {
                CylinderOffer::Ready(cylinders) => Some(cylinders),
                _ => None,
            };
            let library = session.library();
            let now = Instant::now();
            return check.start(library, Some(&adapter), context, *car, cylinders, now);
        }
        CarFuelTrimOffer::NoCheck => "the loaded data has no such check for this engine",
        CarFuelTrimOffer::NotInData => "the loaded data are older than the check",
        CarFuelTrimOffer::EngineNotStated => "which engine the car has is not stated",
    };
    check.refuse(fuel_trim_service::not_offered(reason))
}

fn fuel_trim_step_now(
    adapter_state: &SharedAdapterService,
    module_read_state: &SharedModuleReadService,
    check_state: &SharedFuelTrimService,
    report_state: &SharedSessionReportService,
) -> bool {
    let step = { lock_fuel_trim(check_state).next_step(Instant::now()) };
    if let FuelTrimStep::Ask(due) = step {
        let asked = ask_in_a_run(
            adapter_state,
            module_read_state,
            &due.ecu_family,
            &due.transaction,
            FUEL_TRIM_TIMEOUT,
        );
        let mut check = lock_fuel_trim(check_state);
        let now = Instant::now();
        check.record(due.index, asked.outcome, asked.trace, asked.bench, now);
        if !asked.connected {
            check.finish(FuelTrimVerdict::NoAnswer);
        }
    }
    let is_running = { lock_fuel_trim(check_state).is_running() };
    if !is_running {
        record_fuel_trim(check_state, report_state);
    }
    is_running
}

fn start_timing_chain_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    repeated: &Repeated<'_>,
    request: &TimingChainRequest,
) -> TimingChainSnapshot {
    let check_state = repeated.timing_chain;
    let (adapter, bench, link) = {
        let service = lock_service(adapter_state);
        (
            service.connected_adapter(),
            service.is_bench(),
            service.car_link(),
        )
    };
    let Some(adapter) = adapter else {
        return lock_timing_chain(check_state).refuse(adapter_unavailable());
    };
    repeated.give_way(bench);
    lock_module_read(module_read_state).forget_a_silent_car(link);
    let mut session = lock_session(session_state);
    session.forget_configuration_unless_on(link);
    let offer = session.timing_chain(request);
    let mut check = lock_timing_chain(check_state);
    let reason = match offer {
        CarTimingChainOffer::Ready(its) => {
            let library = session.library();
            let now = Instant::now();
            return check.start(library, Some(&adapter), &request.context, *its, now);
        }
        CarTimingChainOffer::NoCheck => "the loaded data has no such check for this engine",
        CarTimingChainOffer::NotInData => "the loaded data are older than the check",
        CarTimingChainOffer::EngineNotStated => "which engine the car has is not stated",
    };
    check.refuse(timing_chain_service::not_offered(reason))
}

fn timing_chain_step_now(
    adapter_state: &SharedAdapterService,
    module_read_state: &SharedModuleReadService,
    check_state: &SharedTimingChainService,
    report_state: &SharedSessionReportService,
) -> bool {
    let step = { lock_timing_chain(check_state).next_step(Instant::now()) };
    match step {
        TimingChainStep::Ask(due) => {
            let asked = ask_in_a_run(
                adapter_state,
                module_read_state,
                &due.ecu_family,
                &due.transaction,
                TIMING_CHAIN_TIMEOUT,
            );
            let mut check = lock_timing_chain(check_state);
            let (trace, now) = (asked.trace, Instant::now());
            check.record(
                due.index,
                asked.outcome,
                trace,
                asked.bench,
                asked.link,
                now,
            );
            if !asked.connected {
                check.finish(TimingChainVerdict::NoAnswer);
            }
        }
        TimingChainStep::Measure(due) => {
            let (sent, trace, bench) = {
                let mut service = lock_service(adapter_state);
                let sent = service.execute_memory_read(due.link, &due.read, TIMING_CHAIN_TIMEOUT);
                let trace = service.last_exchange_trace();
                (sent, trace, service.is_bench())
            };
            let mut check = lock_timing_chain(check_state);
            match sent {
                Ok(result) => {
                    let result =
                        result.map_err(|error| map_live_error_with_trace(error, trace.as_ref()));
                    check.measure(result, trace, bench, Instant::now());
                }
                Err(NotSent::LinkMoved) => check.ask_anew(),
                Err(NotSent::NoAdapter) => check.finish(TimingChainVerdict::NoAnswer),
            }
        }
        TimingChainStep::Rest | TimingChainStep::Ended => {}
    }
    let is_running = { lock_timing_chain(check_state).is_running() };
    if !is_running {
        record_timing_chain(check_state, report_state);
    }
    is_running
}

fn start_adblue_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    repeated: &Repeated<'_>,
    request: &AdBlueRequest,
    drives: bool,
) -> AdBlueSnapshot {
    let check_state = repeated.adblue;
    let (adapter, bench, link) = {
        let service = lock_service(adapter_state);
        (
            service.connected_adapter(),
            service.is_bench(),
            service.car_link(),
        )
    };
    let Some(adapter) = adapter else {
        return lock_adblue(check_state).refuse(adapter_unavailable());
    };
    repeated.give_way(bench);
    let silent = {
        let mut module_read = lock_module_read(module_read_state);
        module_read.forget_a_silent_car(link);
        module_read.silent_on(link)
    };
    let mut session = lock_session(session_state);
    session.forget_configuration_unless_on(link);
    let offer = session.adblue(request);
    let mut check = lock_adblue(check_state);
    let reason = match offer {
        CarAdBlueOffer::Ready(its) if silent.contains(&its.ecu_family) => {
            "the engine's module kept silent when it was asked before"
        }
        CarAdBlueOffer::Ready(its) if drives && !its.has_drive => {
            "the loaded data has no such drive for this car"
        }
        CarAdBlueOffer::Ready(its) => {
            let library = session.library();
            let now = Instant::now();
            return check.start(library, Some(&adapter), request, *its, drives, now);
        }
        CarAdBlueOffer::NoCheck => "the loaded data has no such check for this car",
        CarAdBlueOffer::NotInData => "the loaded data are older than the check",
        CarAdBlueOffer::EngineNotStated => "which engine the car has is not stated",
    };
    check.refuse(adblue_service::not_offered(reason))
}

fn start_beyond_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    beyond_state: &SharedBeyondService,
    report_state: &SharedSessionReportService,
    request: &BeyondRequest,
) -> BeyondSnapshot {
    let adapter = { lock_service(adapter_state).connected_adapter() };
    let Some(adapter) = adapter else {
        return lock_beyond(beyond_state).refuse(adapter_unavailable());
    };
    // One module at a time: what the one before has answered is kept.
    lock_beyond(beyond_state).finish(BeyondEnd::GaveWay);
    record_beyond(beyond_state, report_state);
    let mut session = lock_session(session_state);
    let mut beyond = lock_beyond(beyond_state);
    beyond.start(session.library_for(&request.context), &adapter, request)
}

fn beyond_step_now(
    adapter_state: &SharedAdapterService,
    module_read_state: &SharedModuleReadService,
    beyond_state: &SharedBeyondService,
    report_state: &SharedSessionReportService,
) -> bool {
    let due = { lock_beyond(beyond_state).next_due() };
    if let Some(due) = due {
        let asked = ask_in_a_run(
            adapter_state,
            module_read_state,
            &due.ecu_family,
            &due.transaction,
            BEYOND_TIMEOUT,
        );
        let mut beyond = lock_beyond(beyond_state);
        beyond.record(due.index, asked.outcome, asked.trace, asked.bench);
        // An adapter that is gone will not come back for the next of them.
        if !asked.connected {
            beyond.finish(BeyondEnd::Lost);
        }
    }
    let is_running = { lock_beyond(beyond_state).is_running() };
    if !is_running {
        record_beyond(beyond_state, report_state);
    }
    is_running
}

fn start_crash_record_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    record_state: &SharedCrashRecordService,
    repeated: &Repeated<'_>,
    request: &CrashRecordRequest,
) -> CrashRecordSnapshot {
    let (adapter, bench, link) = {
        let service = lock_service(adapter_state);
        (
            service.connected_adapter(),
            service.is_bench(),
            service.car_link(),
        )
    };
    let Some(adapter) = adapter else {
        return lock_crash_record(record_state).refuse(adapter_unavailable());
    };
    // One of its answers may have the cable for seconds.
    repeated.give_way(bench);
    lock_module_read(module_read_state).forget_a_silent_car(link);
    let mut session = lock_session(session_state);
    session.forget_configuration_unless_on(link);
    let offer = session.crash_record(request);
    let mut record = lock_crash_record(record_state);
    let reason = match offer {
        CarCrashRecordOffer::Ready(its) => {
            return record.start(session.library(), Some(&adapter), request, *its);
        }
        CarCrashRecordOffer::NoCheck => "the loaded data has no such record for this car",
        CarCrashRecordOffer::NotInData => "the loaded data are older than the reading of it",
    };
    record.refuse(crash_record_service::not_offered(reason))
}

fn crash_record_step_now(
    adapter_state: &SharedAdapterService,
    module_read_state: &SharedModuleReadService,
    record_state: &SharedCrashRecordService,
    report_state: &SharedSessionReportService,
) -> bool {
    let due = { lock_crash_record(record_state).next_due() };
    if let Some(due) = due {
        let asked = ask_in_a_run(
            adapter_state,
            module_read_state,
            &due.ecu_family,
            &due.transaction,
            due.timeout,
        );
        let mut record = lock_crash_record(record_state);
        record.record(due.index, asked.outcome, asked.trace, asked.bench);
        // An adapter that is gone will not come back for the next of them.
        if asked.connected {
            return true;
        }
        record.finish();
    }
    record_crash_record(record_state, report_state);
    false
}

fn start_alarm_memory_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    memory_state: &SharedAlarmMemoryService,
    repeated: &Repeated<'_>,
    request: &AlarmMemoryRequest,
) -> AlarmMemorySnapshot {
    let (adapter, bench, link) = {
        let service = lock_service(adapter_state);
        (
            service.connected_adapter(),
            service.is_bench(),
            service.car_link(),
        )
    };
    let Some(adapter) = adapter else {
        return lock_alarm_memory(memory_state).refuse(adapter_unavailable());
    };
    repeated.give_way(bench);
    lock_module_read(module_read_state).forget_a_silent_car(link);
    let mut session = lock_session(session_state);
    session.forget_configuration_unless_on(link);
    let offer = session.alarm_memory(request);
    let mut memory = lock_alarm_memory(memory_state);
    let reason = match offer {
        CarAlarmMemoryOffer::Ready(its) => {
            return memory.start(session.library(), Some(&adapter), request, *its);
        }
        CarAlarmMemoryOffer::NoCheck => "the loaded data has no such memory for this car",
        CarAlarmMemoryOffer::NotInData => "the loaded data are older than the reading of it",
    };
    memory.refuse(alarm_memory_service::not_offered(reason))
}

fn alarm_memory_step_now(
    adapter_state: &SharedAdapterService,
    module_read_state: &SharedModuleReadService,
    memory_state: &SharedAlarmMemoryService,
    report_state: &SharedSessionReportService,
) -> bool {
    let due = { lock_alarm_memory(memory_state).next_due() };
    if let Some(due) = due {
        let asked = ask_in_a_run(
            adapter_state,
            module_read_state,
            &due.ecu_family,
            &due.transaction,
            ALARM_MEMORY_TIMEOUT,
        );
        let mut memory = lock_alarm_memory(memory_state);
        memory.record(due.index, asked.outcome, asked.trace, asked.bench);
        // An adapter that is gone will not come back for the next of them.
        if asked.connected {
            return true;
        }
        memory.finish();
    }
    record_alarm_memory(memory_state, report_state);
    false
}

fn start_terrain_modes_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    modes_state: &SharedTerrainModesService,
    repeated: &Repeated<'_>,
    request: &TerrainModesRequest,
) -> TerrainModesSnapshot {
    let (adapter, bench, link) = {
        let service = lock_service(adapter_state);
        (
            service.connected_adapter(),
            service.is_bench(),
            service.car_link(),
        )
    };
    let Some(adapter) = adapter else {
        return lock_terrain_modes(modes_state).refuse(adapter_unavailable());
    };
    repeated.give_way(bench);
    lock_module_read(module_read_state).forget_a_silent_car(link);
    let mut session = lock_session(session_state);
    session.forget_configuration_unless_on(link);
    let offer = session.terrain_modes(request);
    let mut modes = lock_terrain_modes(modes_state);
    let reason = match offer {
        CarTerrainModesOffer::Ready(its) => {
            return modes.start(session.library(), Some(&adapter), request, *its);
        }
        CarTerrainModesOffer::NoCheck => "the loaded data has no such numbers for this car",
        CarTerrainModesOffer::NotInData => "the loaded data are older than the reading of them",
    };
    modes.refuse(terrain_modes_service::not_offered(reason))
}

fn terrain_modes_step_now(
    adapter_state: &SharedAdapterService,
    module_read_state: &SharedModuleReadService,
    modes_state: &SharedTerrainModesService,
    report_state: &SharedSessionReportService,
) -> bool {
    let due = { lock_terrain_modes(modes_state).next_due() };
    if let Some(due) = due {
        let asked = ask_in_a_run(
            adapter_state,
            module_read_state,
            &due.ecu_family,
            &due.transaction,
            TERRAIN_MODES_TIMEOUT,
        );
        let mut modes = lock_terrain_modes(modes_state);
        modes.record(due.index, asked.outcome, asked.trace, asked.bench);
        // An adapter that is gone will not come back for the next of them.
        if asked.connected {
            return true;
        }
        modes.finish();
    }
    record_terrain_modes(modes_state, report_state);
    false
}

fn start_car_past_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    past_state: &SharedCarPastService,
    repeated: &Repeated<'_>,
    request: &CarPastRequest,
) -> CarPastSnapshot {
    let (adapter, bench, link) = {
        let service = lock_service(adapter_state);
        (
            service.connected_adapter(),
            service.is_bench(),
            service.car_link(),
        )
    };
    let Some(adapter) = adapter else {
        return lock_car_past(past_state).refuse(adapter_unavailable());
    };
    repeated.give_way(bench);
    lock_module_read(module_read_state).forget_a_silent_car(link);
    let mut session = lock_session(session_state);
    session.forget_configuration_unless_on(link);
    let survey = session.survey(&request.context);
    let families = survey.modules.iter().map(|one| one.ecu_family.clone());
    let families: Vec<String> = families.collect();
    lock_car_past(past_state).start(session.library(), Some(&adapter), request, &families)
}

fn car_past_step_now(
    adapter_state: &SharedAdapterService,
    module_read_state: &SharedModuleReadService,
    past_state: &SharedCarPastService,
    report_state: &SharedSessionReportService,
) -> bool {
    let silent = silent_now(adapter_state, module_read_state);
    let due = {
        let mut past = lock_car_past(past_state);
        past.pass_over(&silent);
        past.next_due()
    };
    if let Some(due) = due {
        let asked = ask_either_way(
            adapter_state,
            module_read_state,
            &due.ecu_family,
            &due.request,
            CAR_PAST_TIMEOUT,
        );
        let mut past = lock_car_past(past_state);
        past.record(due.index, asked.result, asked.trace.as_ref(), asked.bench);
        if asked.connected {
            return true;
        }
        past.finish();
    }
    record_car_past(past_state, report_state);
    false
}

fn adblue_step_now(
    adapter_state: &SharedAdapterService,
    module_read_state: &SharedModuleReadService,
    check_state: &SharedAdBlueService,
    report_state: &SharedSessionReportService,
) -> bool {
    let step = { lock_adblue(check_state).next_step(Instant::now()) };
    if let AdBlueStep::Ask(due) = step {
        let asked = ask_either_way(
            adapter_state,
            module_read_state,
            &due.ecu_family,
            &due.transaction,
            ADBLUE_TIMEOUT,
        );
        let mut check = lock_adblue(check_state);
        let now = Instant::now();
        check.record(due.index, asked.result, asked.trace, asked.bench, now);
        if !asked.connected {
            check.finish(AdBlueVerdict::NoAnswer, now);
        }
    }
    let is_running = { lock_adblue(check_state).is_running() };
    if !is_running {
        record_adblue(check_state, report_state);
    }
    is_running
}

fn start_stop_start_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    repeated: &Repeated<'_>,
    request: StopStartRequest,
) -> StopStartSnapshot {
    let check_state = repeated.stop_start;
    let (adapter, bench, link) = {
        let service = lock_service(adapter_state);
        (
            service.connected_adapter(),
            service.is_bench(),
            service.car_link(),
        )
    };
    let Some(adapter) = adapter else {
        return lock_stop_start(check_state).refuse(adapter_unavailable());
    };
    repeated.give_way(bench);
    lock_module_read(module_read_state).forget_a_silent_car(link);
    let mut session = lock_session(session_state);
    session.forget_configuration_unless_on(link);
    let offer = session.stop_start(&request);
    let mut check = lock_stop_start(check_state);
    match offer {
        CheckOffer::Ready(plan) => check.start(
            session.library(),
            Some(&adapter),
            &request.context,
            *plan,
            Instant::now(),
        ),
        CheckOffer::NoCheck => check.refuse(stop_start_service::not_offered(
            "the loaded data has no such check for this car",
        )),
        CheckOffer::NotInData => check.refuse(stop_start_service::not_offered(
            "the loaded data are older than the check",
        )),
        CheckOffer::EngineNotStated => check.refuse(stop_start_service::not_offered(
            "which engine the car has is not stated",
        )),
        CheckOffer::GearboxNotStated => check.refuse(stop_start_service::not_offered(
            "whether the gearbox is an automatic one is not stated",
        )),
    }
}

fn stop_start_step_now(
    adapter_state: &SharedAdapterService,
    module_read_state: &SharedModuleReadService,
    check_state: &SharedStopStartService,
    report_state: &SharedSessionReportService,
) -> bool {
    let silent = silent_now(adapter_state, module_read_state);
    let step = {
        let mut check = lock_stop_start(check_state);
        check.pass_over(&silent);
        check.next_step(Instant::now())
    };
    if let StopStartStep::Ask(due) = step {
        let asked = ask_in_a_run(
            adapter_state,
            module_read_state,
            &due.ecu_family,
            &due.transaction,
            STOP_START_TIMEOUT,
        );
        let mut check = lock_stop_start(check_state);
        let now = Instant::now();
        check.record(due.index, asked.outcome, asked.trace, asked.bench, now);
        if !asked.connected {
            check.finish(StopStartVerdict::NoAnswer, now);
        }
    }
    let is_running = { lock_stop_start(check_state).is_running() };
    if !is_running {
        record_stop_start(check_state, report_state);
    }
    is_running
}

/// A finished run joins the session bundle once.
fn record_module_passport(
    passport_state: &SharedPassportService,
    report_state: &SharedSessionReportService,
    bench: bool,
) {
    let json = { lock_passport(passport_state).take_report_json() };
    if let Some(json) = json {
        let mut session_report = lock_session_report(report_state);
        session_report.set_mode(if bench {
            SESSION_MODE_BENCH
        } else {
            SESSION_MODE_REAL
        });
        let _ = session_report.add_module_passport(&json);
    }
}

fn start_module_passport_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    passport_state: &SharedPassportService,
    request: ModulePassportRequest,
) -> ModulePassportSnapshot {
    let (adapter, link) = {
        let service = lock_service(adapter_state);
        (service.connected_adapter(), service.car_link())
    };
    // Without an adapter the honest answer is that, not that the data
    // names no identification.
    let Some(adapter) = adapter else {
        return lock_passport(passport_state).refuse(adapter_unavailable());
    };
    lock_module_read(module_read_state).forget_a_silent_car(link);
    let mut session = lock_session(session_state);
    session.forget_configuration_unless_on(link);
    // The chosen modules, or every module the survey reaches.
    let families: Vec<String> = session
        .survey(&request.context)
        .modules
        .iter()
        .map(|module| module.ecu_family.clone())
        .filter(|family| match &request.ecu_families {
            Some(chosen) => chosen.iter().any(|wanted| wanted == family),
            None => true,
        })
        .collect();
    let mut passport = lock_passport(passport_state);
    passport.start(
        session.library(),
        Some(&adapter),
        &request.context,
        &families,
    )
}

fn module_passport_step_now(
    adapter_state: &SharedAdapterService,
    module_read_state: &SharedModuleReadService,
    passport_state: &SharedPassportService,
    report_state: &SharedSessionReportService,
) -> ModulePassportSnapshot {
    let silent = silent_now(adapter_state, module_read_state);
    let due = {
        let mut passport = lock_passport(passport_state);
        passport.pass_over(&silent);
        passport.next_due()
    };
    let Some(due) = due else {
        let bench = lock_service(adapter_state).is_bench();
        record_module_passport(passport_state, report_state, bench);
        return lock_passport(passport_state).snapshot();
    };

    let asked = ask_in_a_run(
        adapter_state,
        module_read_state,
        &due.ecu_family,
        &due.transaction,
        PASSPORT_READ_TIMEOUT,
    );
    {
        let mut passport = lock_passport(passport_state);
        passport.record(due.index, asked.outcome, asked.trace);
        if asked.bench {
            passport.mark_synthetic();
        }
        // An adapter that is gone will not come back for the next read;
        // what was read stays, as the mileage survey does.
        if !asked.connected {
            passport.finish();
        }
    }
    record_module_passport(passport_state, report_state, asked.bench);
    lock_passport(passport_state).snapshot()
}

/// A finished run joins the session bundle once.
fn record_ccf_read(
    ccf_state: &SharedCcfService,
    report_state: &SharedSessionReportService,
    bench: bool,
) {
    let json = { lock_ccf(ccf_state).take_report_json() };
    if let Some(json) = json {
        let mut session_report = lock_session_report(report_state);
        session_report.set_mode(if bench {
            SESSION_MODE_BENCH
        } else {
            SESSION_MODE_REAL
        });
        let _ = session_report.add_ccf_read(&json);
    }
}

fn start_ccf_read_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    ccf_state: &SharedCcfService,
    request: CcfReadRequest,
) -> CcfReadSnapshot {
    let (adapter, link) = {
        let service = lock_service(adapter_state);
        (service.connected_adapter(), service.car_link())
    };
    // Without an adapter the honest answer is that, not that the data
    // describes no configuration.
    let Some(adapter) = adapter else {
        return lock_ccf(ccf_state).refuse(adapter_unavailable());
    };
    let mut session = lock_session(session_state);
    let mut ccf = lock_ccf(ccf_state);
    ccf.on_link(link);
    ccf.start(
        session.library_for(&request.context),
        Some(&adapter),
        &request.context,
    )
}

/// A configuration read that ended is the car's own word on what SDD
/// offers it (ADR-0036, amendment of 2026-12-19, the second): the session
/// keeps it, makes its survey of the car again with it, and the read's
/// snapshot carries what that changed. One lock at a time, in the order the
/// start of a read takes them.
fn settle_by_configuration(
    session_state: &SharedSessionService,
    ccf_state: &SharedCcfService,
    battery_state: &SharedBatteryService,
    report_state: &SharedSessionReportService,
    (bench, link): (bool, u64),
) {
    let read = {
        let mut ccf = lock_ccf(ccf_state);
        // A read that began on another link is no read of the car on this
        // one: nothing of it is settled (the re-audit of 2026-12-22, finding 06).
        if ccf.read_on_another_link(link) {
            ccf.interrupt(ccf_service::link_moved());
            return;
        }
        ccf.configuration_to_settle()
    };
    let Some((context, options)) = read else {
        return;
    };
    let (routines, sensor) = {
        let mut session = lock_session(session_state);
        let routines = session.settle_by_configuration(&context, options, link);
        (routines, session.battery_sensor(&context))
    };
    // A battery read before its car's configuration is said anew by it
    // (ADR-0030, amended 2026-12-26), before this read is said to be over.
    lock_battery(battery_state).car_says_of_its_sensor(link, sensor);
    record_battery_read(battery_state, report_state, bench);
    lock_ccf(ccf_state).set_routines(routines);
}

fn ccf_read_step_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    ccf_state: &SharedCcfService,
    battery_state: &SharedBatteryService,
    report_state: &SharedSessionReportService,
) -> CcfReadSnapshot {
    // The link moved since the read began: nothing more is read of the car on
    // the new one, and the read ends saying why (finding 06).
    let (bench_now, link_now) = {
        let service = lock_service(adapter_state);
        (service.is_bench(), service.car_link())
    };
    if lock_ccf(ccf_state).read_on_another_link(link_now) {
        lock_ccf(ccf_state).interrupt(ccf_service::link_moved());
        record_ccf_read(ccf_state, report_state, bench_now);
        return lock_ccf(ccf_state).snapshot();
    }
    let due = { lock_ccf(ccf_state).next_due() };
    let Some(due) = due else {
        settle_by_configuration(
            session_state,
            ccf_state,
            battery_state,
            report_state,
            (bench_now, link_now),
        );
        record_ccf_read(ccf_state, report_state, bench_now);
        return lock_ccf(ccf_state).snapshot();
    };

    let (result, trace, bench, link) = {
        let mut service = lock_service(adapter_state);
        let bench = service.is_bench();
        let result = service.execute_uds_read(&due.transaction, CCF_READ_TIMEOUT);
        let trace = service.last_exchange_trace();
        let result = result
            .map(|result| result.map_err(|error| map_live_error_with_trace(error, trace.as_ref())));
        (result, trace, bench, service.car_link())
    };
    let connected = result.is_some();
    let outcome = result.unwrap_or_else(|| Err(adapter_unavailable()));

    {
        let mut ccf = lock_ccf(ccf_state);
        ccf.record(due.index, outcome, trace);
        if bench {
            ccf.mark_synthetic();
        }
        // An adapter that is gone will not come back for the next read;
        // what was read stays.
        if !connected {
            ccf.finish();
        }
    }
    settle_by_configuration(
        session_state,
        ccf_state,
        battery_state,
        report_state,
        (bench, link),
    );
    record_ccf_read(ccf_state, report_state, bench);
    lock_ccf(ccf_state).snapshot()
}

/// Ask the car how its ignition stands (`ADR-0063`): one module after another
/// of those known to tell it, until one does. It waits for no other operation
/// and opens no link of its own: nobody is at the keys when it asks.
fn read_ignition_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    ignition_state: &SharedIgnitionService,
    report_state: &SharedSessionReportService,
    context: &VehicleContextInput,
) -> IgnitionSnapshot {
    let busy = || IgnitionSnapshot {
        state: IgnitionState::Busy,
        ..IgnitionSnapshot::default()
    };
    let free = || match adapter_state.try_lock() {
        Ok(service) => Some(service),
        Err(std::sync::TryLockError::WouldBlock) => None,
        Err(std::sync::TryLockError::Poisoned(poisoned)) => Some(poisoned.into_inner()),
    };
    let (adapter, link, bench) = {
        let Some(service) = free() else { return busy() };
        let Some(adapter) = service.connected_adapter() else {
            return IgnitionSnapshot::default();
        };
        (adapter, service.car_link(), service.is_bench())
    };
    if !lock_ignition(ignition_state).is_of(context, link) {
        let mut session = lock_session(session_state);
        let library = session.library_for(context);
        lock_ignition(ignition_state).plan(library, context, link);
    }
    let silent = { lock_module_read(module_read_state).silent_on(link) };
    lock_ignition(ignition_state).begin(silent);
    loop {
        let due = { lock_ignition(ignition_state).next_due() };
        let Some(due) = due else {
            return ignition_service::not_told(link, bench);
        };
        let (result, trace) = {
            let Some(mut service) = free() else {
                return busy();
            };
            let sent = service.execute_uds_read_over(link, &due.transaction, IGNITION_TIMEOUT);
            let trace = service.last_exchange_trace();
            let Ok(result) = sent else {
                return IgnitionSnapshot::default();
            };
            (result, trace)
        };
        let result = result.map_err(|error| map_live_error_with_trace(error, trace.as_ref()));
        let told = lock_ignition(ignition_state).record(
            due.index,
            result,
            trace.as_ref(),
            Some(&adapter),
            bench,
        );
        if let Some((snapshot, report)) = told {
            if let Some(report) = report {
                let _ = lock_session_report(report_state).add_ignition_read(&report);
            }
            return snapshot;
        }
    }
}

fn read_adapter_voltage_now(adapter: &SharedAdapterService) -> AdapterVoltageSnapshot {
    let mut service = match adapter.try_lock() {
        Ok(service) => service,
        Err(std::sync::TryLockError::WouldBlock) => {
            return AdapterVoltageSnapshot {
                state: AdapterVoltageState::Busy,
                ..AdapterVoltageSnapshot::default()
            }
        }
        Err(std::sync::TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
    };
    if service.connected_adapter().is_none() {
        return AdapterVoltageSnapshot::default();
    }
    let synthetic = service.is_bench();
    let read_unix_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0);
    let words = |status: u32| {
        (
            format!("0x{status:08X}"),
            status_name(status).map(str::to_string),
        )
    };
    let mut snapshot = match service.read_connector_voltage() {
        None => AdapterVoltageSnapshot::default(),
        // Said not supported earlier on this connection: nothing asked.
        Some(None) => AdapterVoltageSnapshot {
            state: AdapterVoltageState::Unsupported,
            synthetic,
            ..AdapterVoltageSnapshot::default()
        },
        Some(Some(Ok(voltage))) => {
            let (status, status_name) = words(voltage.status);
            let off_scale = voltage.millivolts.filter(|_| voltage.off_scale());
            // Less than a battery gives: the cable is in no car.
            let no_battery = voltage
                .millivolts
                .filter(|value| voltage.measured() && *value < NO_BATTERY_BELOW_MILLIVOLTS);
            if no_battery.is_some() {
                // The cable is in no car: whatever car was read is not there
                // now, and its codes are no ground for a clear (ADR-0036).
                service.car_link_ended();
            }
            let state = if off_scale.is_some() {
                AdapterVoltageState::OffScale
            } else if no_battery.is_some() {
                AdapterVoltageState::NoBattery
            } else if voltage.measured() {
                AdapterVoltageState::Measured
            } else if voltage.status == CONNECTOR_VOLTAGE_UNSUPPORTED {
                AdapterVoltageState::Unsupported
            } else {
                AdapterVoltageState::Refused
            };
            AdapterVoltageSnapshot {
                state,
                // The end of the scale and a reading under a battery's are
                // said in words only: whoever takes the number without its
                // state must not take either for the battery's.
                millivolts: voltage
                    .millivolts
                    .filter(|_| off_scale.is_none() && no_battery.is_none()),
                status: Some(status),
                status_name,
                message: match (off_scale, no_battery) {
                    (Some(value), _) => Some(format!(
                        "{value} mV, the end of the adapter's scale: not a measurement"
                    )),
                    (None, Some(value)) => Some(format!(
                        "{value} mV, less than a car's battery gives: the cable is not in a car, or its battery is flat"
                    )),
                    (None, None) => (!voltage.message.is_empty()).then_some(voltage.message),
                },
                word: voltage.word.map(|word| format!("0x{word:08X}")),
                read_unix_ms,
                synthetic,
                // Taken below, once the reading is in.
                link: 0,
            }
        }
        Some(Some(Err(error))) => AdapterVoltageSnapshot {
            state: AdapterVoltageState::Failed,
            message: Some(error.to_string()),
            read_unix_ms,
            synthetic,
            ..AdapterVoltageSnapshot::default()
        },
    };
    // The link the core holds after this reading - a reading under a battery's
    // has ended the one before, and a reading may have taken the cable up again
    // (the re-audit of 2026-12-22, finding 12).
    snapshot.link = service.car_link();
    snapshot
}

/// A finished run joins the session bundle once.
fn record_battery_read(
    battery_state: &SharedBatteryService,
    report_state: &SharedSessionReportService,
    bench: bool,
) {
    let json = { lock_battery(battery_state).take_report_json() };
    if let Some(json) = json {
        let mut session_report = lock_session_report(report_state);
        session_report.set_mode(if bench {
            SESSION_MODE_BENCH
        } else {
            SESSION_MODE_REAL
        });
        let _ = session_report.add_battery_read(&json);
    }
}

fn start_battery_read_now(
    adapter_state: &SharedAdapterService,
    session_state: &SharedSessionService,
    module_read_state: &SharedModuleReadService,
    battery_state: &SharedBatteryService,
    request: BatteryReadRequest,
) -> BatteryReadSnapshot {
    let (adapter, link) = {
        let service = lock_service(adapter_state);
        (service.connected_adapter(), service.car_link())
    };
    // Without an adapter the honest answer is that, not that the data
    // names no battery parameter.
    let Some(adapter) = adapter else {
        return lock_battery(battery_state).refuse(adapter_unavailable());
    };
    lock_module_read(module_read_state).forget_a_silent_car(link);
    let mut session = lock_session(session_state);
    session.forget_configuration_unless_on(link);
    // The chosen modules, or every module the survey reaches.
    let families: Vec<String> = session
        .survey(&request.context)
        .modules
        .iter()
        .map(|module| module.ecu_family.clone())
        .filter(|family| match &request.ecu_families {
            Some(chosen) => chosen.iter().any(|wanted| wanted == family),
            None => true,
        })
        .collect();
    let sensor = session.battery_sensor(&request.context);
    let mut battery = lock_battery(battery_state);
    battery.start(
        session.library(),
        Some(&adapter),
        &request.context,
        &families,
    );
    battery.made_on(link, sensor)
}

fn battery_read_step_now(
    adapter_state: &SharedAdapterService,
    module_read_state: &SharedModuleReadService,
    battery_state: &SharedBatteryService,
    report_state: &SharedSessionReportService,
) -> BatteryReadSnapshot {
    let silent = silent_now(adapter_state, module_read_state);
    let due = {
        let mut battery = lock_battery(battery_state);
        battery.pass_over(&silent);
        battery.next_due()
    };
    let Some(due) = due else {
        let bench = lock_service(adapter_state).is_bench();
        record_battery_read(battery_state, report_state, bench);
        return lock_battery(battery_state).snapshot();
    };

    let asked = ask_in_a_run(
        adapter_state,
        module_read_state,
        &due.ecu_family,
        &due.transaction,
        BATTERY_READ_TIMEOUT,
    );
    {
        let mut battery = lock_battery(battery_state);
        battery.record(due.index, asked.outcome, asked.trace);
        if asked.bench {
            battery.mark_synthetic();
        }
        // An adapter that is gone will not come back for the next read;
        // what was read stays.
        if !asked.connected {
            battery.finish();
        }
    }
    record_battery_read(battery_state, report_state, asked.bench);
    lock_battery(battery_state).snapshot()
}

fn same_folder(left: &std::path::Path, right: &std::path::Path) -> bool {
    match (std::fs::canonicalize(left), std::fs::canonicalize(right)) {
        (Ok(left), Ok(right)) => left == right,
        _ => left == right,
    }
}

/// Every service of a session and the state between them, as one value a shell holds.
pub struct AppCore {
    adapter: SharedAdapterService,
    diagnostic: SharedDiagnosticService,
    session: SharedSessionService,
    capture: SharedCaptureService,
    module_read: SharedModuleReadService,
    standard_obd: SharedStandardObdService,
    live_read: SharedLiveReadService,
    beyond: SharedBeyondService,
    mileage: SharedMileageService,
    fault_records: SharedFaultRecordService,
    stop_start: SharedStopStartService,
    misfire: SharedMisfireService,
    gearbox: SharedGearboxService,
    gears: SharedGearsService,
    fuel_trim: SharedFuelTrimService,
    timing_chain: SharedTimingChainService,
    adblue: SharedAdBlueService,
    crash_record: SharedCrashRecordService,
    alarm_memory: SharedAlarmMemoryService,
    terrain_modes: SharedTerrainModesService,
    car_past: SharedCarPastService,
    passport: SharedPassportService,
    ccf: SharedCcfService,
    battery: SharedBatteryService,
    identification: SharedIdentificationService,
    ignition: SharedIgnitionService,
    dtc_clear: SharedDtcClearService,
    routine_run: SharedRoutineRunService,
    sub_network: SharedSubNetworkService,
    session_report: SharedSessionReportService,
    /// Held while the session's own copy is written: one at a time, so that
    /// the one put in place last is the newest.
    copying: Mutex<()>,
    bench: SharedBench,
    bench_build: BenchBuild,
    bench_scenario: BenchScenario,
    drivers: RunDrivers,
    /// What changes the car's state, one at a time (the re-audit of
    /// 2026-12-22, finding 03).
    operations: Operations,
    /// Shared by the reads under way, and taken whole by a new session: see
    /// `reading`.
    reads: std::sync::RwLock<()>,
    /// The application that holds this core, as its sessions' files name it.
    application: &'static str,
}

impl Default for AppCore {
    fn default() -> Self {
        Self::new()
    }
}

impl AppCore {
    /// The services as an application starts with them: no adapter, the built-in data, the empty
    /// bench on its default scenario.
    pub fn new() -> Self {
        Self::named("ProwlOne")
    }

    /// The same, for the application so named.
    pub fn named(application: &'static str) -> Self {
        let bench: SharedBench = share_bus(Box::new(EmptyBench));
        Self {
            application,
            adapter: shared_service(bench.clone()),
            diagnostic: Mutex::new(DiagnosticService::new()),
            session: Mutex::new(SessionService::new()),
            capture: Mutex::new(CaptureService::new()),
            module_read: Mutex::new(ModuleReadService::new()),
            standard_obd: Mutex::new(StandardObdService::new()),
            live_read: Mutex::new(LiveReadService::new()),
            beyond: Mutex::new(BeyondService::new()),
            mileage: Mutex::new(MileageService::new()),
            fault_records: Mutex::new(FaultRecordService::new()),
            stop_start: Mutex::new(StopStartService::new()),
            misfire: Mutex::new(MisfireService::new()),
            gearbox: Mutex::new(GearboxService::new()),
            gears: Mutex::new(GearsService::new()),
            fuel_trim: Mutex::new(FuelTrimService::new()),
            timing_chain: Mutex::new(TimingChainService::new()),
            adblue: Mutex::new(AdBlueService::new()),
            crash_record: Mutex::new(CrashRecordService::new()),
            alarm_memory: Mutex::new(AlarmMemoryService::new()),
            terrain_modes: Mutex::new(TerrainModesService::new()),
            car_past: Mutex::new(CarPastService::new()),
            passport: Mutex::new(PassportService::new()),
            ccf: Mutex::new(CcfService::new()),
            battery: Mutex::new(BatteryService::new()),
            identification: Mutex::new(IdentificationService::new()),
            ignition: Mutex::new(IgnitionService::new()),
            dtc_clear: Mutex::new(DtcClearService::new()),
            routine_run: Mutex::new(RoutineRunService::new()),
            sub_network: Mutex::new(SubNetworkService::new()),
            session_report: Mutex::new(SessionReportService::of(application)),
            copying: Mutex::new(()),
            bench,
            bench_build: BenchBuild(Mutex::new(None)),
            bench_scenario: BenchScenario(Mutex::new(bench_vehicle::SCENARIO_DEFAULT.into())),
            drivers: RunDrivers::default(),
            operations: Operations::default(),
            reads: std::sync::RwLock::new(()),
        }
    }

    /// Held by a read of the car from its request to its record, and by each
    /// step of the longer ones: a new session waits for it, so that what a read
    /// brings ends in the session it was begun in, and never shows in the next
    /// one nor grounds a clear there (the third review, finding 02). Not held
    /// by what `operations` holds already.
    fn reading(&self) -> std::sync::RwLockReadGuard<'_, ()> {
        self.reads
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub fn get_adapter_state(&self) -> Result<AdapterSnapshot, String> {
        let state = &self.adapter;

        Ok(lock_service(state).snapshot())
    }

    pub fn get_diagnostic_state(&self) -> Result<DiagnosticSnapshot, String> {
        let adapter_state = &self.adapter;
        let diagnostic_state = &self.diagnostic;

        let adapter_ready = lock_service(adapter_state).connected_adapter().is_some();
        Ok(lock_diagnostic(diagnostic_state).snapshot(adapter_ready))
    }

    pub fn get_diagnostic_report_json(&self) -> Result<String, String> {
        let diagnostic_state = &self.diagnostic;

        lock_diagnostic(diagnostic_state).report_json()
    }
    // The parameter names in the interface's language (`ADR-0025`). A dictionary,
    // not knowledge: it claims nothing about any car, reaches no transport, and
    // the English name it is keyed by stays the identity every report carries.
    pub fn get_parameter_names(
        &self,
        language: String,
    ) -> Result<BTreeMap<String, String>, String> {
        Ok(parameter_text::parameter_names(&language))
    }
    // F10 composition root: the data library and the vehicle survey. These read
    // knowledge and compute plans; they open no transport and transmit nothing.
    pub fn get_data_library(&self) -> Result<LibrarySnapshot, String> {
        let state = &self.session;

        Ok(lock_session(state).library_snapshot())
    }

    pub fn get_vehicle_catalogue(&self) -> Result<VehicleCatalogueSnapshot, String> {
        let state = &self.session;

        Ok(lock_session(state).catalogue())
    }
    /// SDD's generic identifiers (ADR-0044): the catalogue's entries qualified
    /// to no module and no car, offered to every module as SDD offers them.
    /// Knowledge, not a claim: the module declines what it does not hold.
    pub fn get_generic_identifiers(
        &self,
    ) -> Result<Vec<app_contracts::ReadableIdentifierSummary>, String> {
        let state = &self.session;

        Ok(lock_session(state)
            .library()
            .generic_identifiers()
            .iter()
            .cloned()
            .map(diagnostic_session::identifier_summary)
            .collect())
    }

    pub fn decode_vin(&self, vin: String) -> Result<VinDecodeSnapshot, String> {
        let state = &self.session;

        Ok(lock_session(state).decode_vin(&vin))
    }

    /// Ask the connected car which car it is (ADR-0049). It answers when the
    /// search is over; how far it has got is the state's to say.
    pub fn identify_vehicle(&self) -> Result<CarIdentificationSnapshot, String> {
        let _reading = self.reading();
        Ok(identify_vehicle_now(
            &self.adapter,
            &self.session,
            &self.identification,
            &self.session_report,
        ))
    }

    pub fn get_identification_state(&self) -> Result<CarIdentificationSnapshot, String> {
        Ok(lock_identification(&self.identification).snapshot())
    }
    // Listen-only capture: opens a route with the listen-only flag, records what
    // the vehicle broadcasts, and never transmits. The saved artifact is a
    // `captured` replay fixture with its provenance.
    pub fn get_capture_state(&self) -> Result<CaptureSnapshot, String> {
        let state = &self.capture;

        Ok(lock_capture(state).snapshot())
    }

    pub fn get_capture_json(&self) -> Result<String, String> {
        let state = &self.capture;

        lock_capture(state).capture_json()
    }
    // Module read (ADR-0015): resolve from the loaded library, prepare the typed
    // read-only transaction, execute it live, decode, report.
    pub fn get_module_read_state(&self) -> Result<ModuleReadSnapshot, String> {
        let state = &self.module_read;

        Ok(lock_module_read(state).snapshot())
    }

    pub fn get_module_read_report_json(&self) -> Result<String, String> {
        let state = &self.module_read;

        lock_module_read(state).report_json()
    }
    // F11 M1: one report for the session. Bundles what the other services
    // recorded; interprets nothing.
    pub fn get_session_report_state(&self) -> Result<SessionReportSnapshot, String> {
        let state = &self.session_report;

        Ok(lock_session_report(state).snapshot())
    }

    pub fn get_session_report_json(&self) -> Result<String, String> {
        let (adapter, library, survey) = self.around_the_report()?;
        let bundle =
            lock_session_report(&self.session_report).bundle(&adapter, &library, survey)?;
        // Written out with the session let go.
        bundle.to_json()
    }

    /// What goes into the session's file beside its records. Each holder is
    /// asked with nothing else held: during a check the adapter is busy with
    /// the next module, and a report held until it is free kept that module's
    /// answer waiting to be recorded.
    fn around_the_report(
        &self,
    ) -> Result<(AdapterSnapshot, LibrarySnapshot, Option<Arc<str>>), String> {
        let adapter = lock_service(&self.adapter).snapshot();
        let (library, survey) = {
            let session = lock_session(&self.session);
            (session.library_snapshot(), session.last_survey())
        };
        let survey = survey.map(|survey| survey.json()).transpose()?;
        Ok((adapter, library, survey))
    }
    // ---------------------------------------------------------------------------
    // The slow commands, off the window's thread
    //
    // Tauri runs a synchronous command on the thread that owns the window, so the
    // window answers nothing while one works: macOS draws its spinning wheel, and
    // Windows says "not responding". A 177 MB library takes seconds even on a
    // fast machine and tens of seconds on an old one, and a bus listen holds the
    // thread for up to fifteen. Each of these is `async`, which makes Tauri spawn
    // it on the runtime instead; the body itself still blocks, on a runtime
    // worker rather than on the window. An async command that borrows state has
    // to return a `Result`, so these return one and never fail.
    // ---------------------------------------------------------------------------
    pub fn discover_adapters(&self) -> Result<AdapterSnapshot, String> {
        let state = &self.adapter;

        Ok(discover_adapters_now(state))
    }

    pub fn connect_adapter(&self, port: Option<String>) -> Result<AdapterSnapshot, String> {
        let state = &self.adapter;
        let report_state = &self.session_report;

        Ok(connect_adapter_now(state, report_state, port))
    }

    pub fn connect_bench(&self, scenario: Option<u32>) -> Result<AdapterSnapshot, String> {
        self.connect_picture(scenario.unwrap_or(bench_vehicle::SCENARIO_DEFAULT).into())
    }

    /// The bench as ProwlOne DX's digital model (ADR-0049): the faults are the
    /// scenario's, and the battery, the lines and the engine are as `mood`
    /// says and not as the number would.
    pub fn connect_model(&self, scenario: u32, mood: BenchMood) -> Result<AdapterSnapshot, String> {
        self.connect_picture(BenchPicture { scenario, mood })
    }

    fn connect_picture(&self, picture: BenchPicture) -> Result<AdapterSnapshot, String> {
        Ok(connect_bench_now(
            &self.adapter,
            &self.session,
            &self.session_report,
            &self.bench,
            &self.bench_build,
            &self.bench_scenario,
            picture,
        ))
    }

    pub fn disconnect_adapter(&self) -> Result<AdapterSnapshot, String> {
        let state = &self.adapter;

        Ok(disconnect_adapter_now(state))
    }

    pub fn read_calibration_identification(&self) -> Result<DiagnosticSnapshot, String> {
        let _reading = self.reading();
        let adapter_state = &self.adapter;
        let diagnostic_state = &self.diagnostic;
        let report_state = &self.session_report;

        Ok(read_calibration_identification_now(
            adapter_state,
            diagnostic_state,
            report_state,
        ))
    }

    pub fn load_data_library(&self, directory: String) -> Result<LibrarySnapshot, String> {
        let state = &self.session;
        let bench = &self.bench;
        let build_state = &self.bench_build;
        let scenario_state = &self.bench_scenario;

        Ok(load_data_library_now(
            state,
            bench,
            build_state,
            scenario_state,
            directory,
        ))
    }

    // The copy from the owner's server (ADR-0050). The window carries the card
    // and the parts; what they are is judged here, and an error is one word of
    // `NotTaken`, which the window says in its own language.

    /// Take the card given for a code: what is still to be brought for it.
    pub fn take_library_card(&self, folder: &Path, card: &str) -> Result<Vec<LibraryPart>, String> {
        ServerCopy::at(folder)
            .take_card(card, issue::TRUSTED_ISSUER_KEYS, &issue::today_utc())
            .map_err(|why| why.word().to_string())
    }

    /// Take one thing that was brought: what is still to be.
    pub fn take_library_part(
        &self,
        folder: &Path,
        bytes: &[u8],
    ) -> Result<Vec<LibraryPart>, String> {
        ServerCopy::at(folder)
            .take_part(bytes)
            .map_err(|why| why.word().to_string())
    }

    /// Open the copy in `folder`: a newer edition that has come whole takes
    /// its place first.
    pub fn open_library_copy(&self, folder: &Path) -> Result<LibrarySnapshot, String> {
        ServerCopy::at(folder).settle();
        self.load_data_library(folder.display().to_string())
    }

    /// The part a car of `programme` waits for; nothing where it is here, or
    /// where the library is not one that comes in parts.
    pub fn awaited_library_part(&self, programme: String) -> Result<Option<LibraryPart>, String> {
        Ok(lock_session(&self.session)
            .library()
            .awaited_part(&programme))
    }

    pub fn survey_vehicle(
        &self,
        context: VehicleContextInput,
    ) -> Result<VehicleSurveySnapshot, String> {
        // With a cable in nobody asks the digital model: it is built when it
        // is put on, and the car on the cable does not wait for it.
        let (link, is_on_a_cable) = {
            let service = lock_service(&self.adapter);
            let is_connected = service.connected_adapter().is_some();
            (service.car_link(), is_connected && !service.is_bench())
        };
        let model = (&self.bench, &self.bench_build, &self.bench_scenario);
        Ok(survey_vehicle_now(
            &self.session,
            (!is_on_a_cable).then_some(model),
            context,
            link,
        ))
    }

    /// SDD's service procedures for the car described (ADR-0051): something
    /// to read, from the data alone. Nothing is asked of the car.
    pub fn service_procedures(
        &self,
        context: VehicleContextInput,
    ) -> Result<ServiceProcedureList, String> {
        Ok(lock_session(&self.session).service_procedures(&context))
    }

    /// The complaints to choose from on the car described (ADR-0053), from
    /// the data and the codes its check found. Nothing is asked of the car.
    pub fn complaints(&self, request: CauseRequest) -> Result<ComplaintChoice, String> {
        Ok(lock_session(&self.session).complaints(&request))
    }

    /// What to look at first because of them (ADR-0053): something to read,
    /// from the same data.
    pub fn causes(&self, request: CauseRequest) -> Result<CauseList, String> {
        Ok(lock_session(&self.session).causes(&request))
    }

    /// What may be wrong where the car keeps these codes (ADR-0054), a list
    /// for each: something to read, from the data alone.
    pub fn fault_causes(&self, request: FaultCausesRequest) -> Result<FaultCausesList, String> {
        Ok(lock_session(&self.session).fault_causes(&request))
    }

    /// What is drawn live of the car's modules and what of it goes with each
    /// of their fault codes (ADR-0061): the names, out of the data alone. A
    /// value is read by the live read, and by nothing here.
    pub fn live_lists(&self, request: LiveListsRequest) -> Result<LiveLists, String> {
        Ok(lock_session(&self.session).live_lists(&request))
    }

    pub fn capture_bus(
        &self,
        route_id: String,
        seconds: u32,
        context: VehicleContextInput,
    ) -> Result<CaptureSnapshot, String> {
        let _reading = self.reading();
        let adapter_state = &self.adapter;
        let capture_state = &self.capture;
        let report_state = &self.session_report;

        Ok(capture_bus_now(
            adapter_state,
            capture_state,
            report_state,
            route_id,
            seconds,
            context,
        ))
    }

    pub fn read_module(&self, request: ModuleReadRequest) -> Result<ModuleReadSnapshot, String> {
        let adapter_state = &self.adapter;
        let session_state = &self.session;
        let module_read_state = &self.module_read;
        let report_state = &self.session_report;

        let _reading = self.reading();
        Ok(read_module_now(
            adapter_state,
            session_state,
            module_read_state,
            report_state,
            request,
            None,
        ))
    }

    /// SDD's help for one code, when a person opens it (`ADR-0048`, amended
    /// 2026-12-16). From a library file it is read here and now, and on an old
    /// computer that takes its time: the session is let go first, so that a
    /// check under way goes on beside it.
    pub fn get_dtc_help(&self, request: DtcHelpRequest) -> Result<DtcHelpSnapshot, String> {
        let context = diagnostic_session::vehicle_context(&request.context);
        let failure_type = u8::from_str_radix(&request.failure_type, 16).unwrap_or(0);
        let (code, module) = (&request.code, &request.ecu_family);
        let help = {
            let session = lock_session(&self.session);
            match session.library().help_shelf() {
                Some(shelf) => {
                    drop(session);
                    shelf.help_for(code, failure_type, module, &context)?
                }
                None => session
                    .library()
                    .help_in_memory(code, failure_type, module, &context),
            }
        };
        Ok(DtcHelpSnapshot {
            help: help.lines,
            help_texts: help.texts,
            help_note: help.note,
        })
    }
    // ---------------------------------------------------------------------------
    // Stage 2, step 1: the service mode and the clear of the codes (ADR-0036)
    // ---------------------------------------------------------------------------
    /// Switch the service mode for this session (`ADR-0036`, decision 2). The
    /// interface asks the person's consent before it calls this with `true`;
    /// the shell keeps the state and offers the operations of stage 2 only
    /// while it is on. A new session turns it off.
    pub fn set_service_mode(&self, on: bool) -> Result<SessionReportSnapshot, String> {
        let report_state = &self.session_report;

        let mut session_report = lock_session_report(report_state);
        session_report.set_service_mode(on);
        Ok(session_report.snapshot())
    }

    pub fn get_dtc_clear_state(&self) -> Result<DtcClearSnapshot, String> {
        let clear_state = &self.dtc_clear;

        Ok(lock_dtc_clear(clear_state).snapshot())
    }
    /// Clear one module's fault codes (`ADR-0036`, decision 9). Refused before
    /// anything is sent unless the service mode is on and the module's codes
    /// were read in this session; after a positive answer the codes are read
    /// again, so what returned at once is seen for what it is.
    pub fn clear_dtcs(&self, request: DtcClearRequest) -> Result<DtcClearSnapshot, String> {
        // One operation on the car at a time (the re-audit of 2026-12-22,
        // finding 03): a clear that finds another under way is refused, and
        // the one under way keeps its own record.
        let under_way = match self.operations.begin(CLEAR) {
            Ok(under_way) => under_way,
            Err(other) => {
                let refused =
                    DtcClearService::refusal(&request, not_offered(&another_under_way(other)));
                return Ok(note_refused_clear(&self.session_report, refused));
            }
        };
        let snapshot = clear_dtcs_now(
            &self.adapter,
            &self.session,
            &self.module_read,
            &self.dtc_clear,
            &self.sub_network,
            &self.routine_run,
            &self.session_report,
            request,
        );
        if matches!(
            snapshot.state,
            DtcClearState::Cleared | DtcClearState::Unknown
        ) {
            lock_fault_records(&self.fault_records).forget(&snapshot.ecu_family);
        }
        drop(under_way);
        Ok(snapshot)
    }

    pub fn get_standard_obd_state(&self) -> Result<StandardObdSnapshot, String> {
        let state = &self.standard_obd;

        Ok(lock_standard_obd(state).snapshot())
    }

    pub fn read_standard_obd(
        &self,
        request: StandardObdRequest,
    ) -> Result<StandardObdSnapshot, String> {
        let _reading = self.reading();
        let adapter_state = &self.adapter;
        let session_state = &self.session;
        let standard_obd_state = &self.standard_obd;
        let report_state = &self.session_report;

        Ok(read_standard_obd_now(
            adapter_state,
            session_state,
            standard_obd_state,
            report_state,
            request,
        ))
    }
    // ---------------------------------------------------------------------------
    // Live reading (ADR-0022): the same read-only reads, repeated at a stated
    // cadence. The service owns the rules, the interface owns the timer, and the
    // adapter is taken for one request at a time and released.
    // ---------------------------------------------------------------------------
    /// The live series as a spreadsheet (ADR-0022 §5, amended): a rendering of
    /// what the session bundle already holds, for the person with a
    /// spreadsheet. The bundle stays the evidence.
    pub fn live_read_csv(&self) -> Result<String, String> {
        let state = &self.live_read;

        lock_live_read(state).samples_csv()
    }

    pub fn get_live_read_state(&self) -> Result<LiveReadSnapshot, String> {
        let state = &self.live_read;

        Ok(lock_live_read(state).snapshot())
    }

    pub fn get_routine_run_state(&self) -> Result<RoutineRunSnapshot, String> {
        let routine_state = &self.routine_run;

        Ok(lock_routine_run(routine_state).snapshot())
    }
    /// Start the on-demand self test of a module (`ADR-0036`, step 2). Refused
    /// before anything is sent unless the service mode is on, the module is in
    /// this session's survey, and its index and the ODST pack agree on the
    /// test; the shell steps the run afterwards, by itself, to its end - the
    /// keep-alive and the way back to the default session do not wait on the
    /// window (`run_driver`).
    pub fn start_routine_run(
        self: &Arc<Self>,
        request: RoutineRunRequest,
    ) -> Result<RoutineRunSnapshot, String> {
        let snapshot = {
            // One operation on the car at a time (the re-audit of 2026-12-22,
            // finding 03).
            let _under_way = match self.operations.begin(ROUTINE_START) {
                Ok(under_way) => under_way,
                Err(other) => {
                    let refused = RoutineRunService::refusal(
                        &request,
                        routine_run_service::not_offered(&another_under_way(other)),
                    );
                    note_routine_refusal(&self.session_report, &request, &refused);
                    return Ok(refused);
                }
            };
            start_routine_run_now(
                &self.adapter,
                &self.session,
                &self.module_read,
                &self.routine_run,
                &self.sub_network,
                &self.session_report,
                request,
            )
        };
        // The core drives the run from here; the interface reads its state.
        // Each step waits for whatever else is under way on the car.
        if snapshot.state == RoutineRunState::Running {
            let core = Arc::clone(self);
            self.drivers
                .drive(RunKind::Routine, ROUTINE_STEP_EVERY, move || {
                    let _under_way = core.operations.wait_and_begin(ROUTINE_STEP);
                    routine_run_step_now(
                        &core.adapter,
                        &core.session,
                        &core.module_read,
                        &core.routine_run,
                        &core.session_report,
                    )
                    .state
                        == RoutineRunState::Running
                });
        }
        Ok(snapshot)
    }

    pub fn stop_routine_run(&self) -> Result<RoutineRunSnapshot, String> {
        let _under_way = self.operations.wait_and_begin(ROUTINE_STEP);
        Ok(stop_routine_run_now(
            &self.adapter,
            &self.session,
            &self.module_read,
            &self.routine_run,
            &self.session_report,
        ))
    }

    // ---------------------------------------------------------------------------
    // The modules behind a gateway (ADR-0036, amendment of 2026-12-17): one at a
    // time, the gateway told to pass the requests on and told to stop around each.
    // ---------------------------------------------------------------------------
    pub fn get_sub_network_state(&self) -> Result<SubNetworkReadSnapshot, String> {
        Ok(lock_sub_network(&self.sub_network).snapshot())
    }

    pub fn start_sub_network_read(
        self: &Arc<Self>,
        request: SubNetworkReadRequest,
    ) -> Result<SubNetworkReadSnapshot, String> {
        let snapshot = {
            // One operation on the car at a time (the re-audit of 2026-12-22,
            // finding 03).
            let _under_way = match self.operations.begin(GATEWAY_START) {
                Ok(under_way) => under_way,
                Err(other) => {
                    let refused = lock_sub_network(&self.sub_network).refuse(
                        &request.sub_network,
                        sub_network_service::not_offered(&another_under_way(other)),
                    );
                    note_refusal(
                        &self.session_report,
                        uds_execution::SUB_NETWORK_READ_OPERATION,
                        "",
                        refused.error.as_ref(),
                    );
                    return Ok(refused);
                }
            };
            start_sub_network_read_now(
                &self.adapter,
                &self.session,
                &self.routine_run,
                &self.sub_network,
                &self.session_report,
                request,
            )
        };
        // The core drives the run from here; the interface reads its state.
        // Each module waits for whatever else is under way on the car.
        if snapshot.state == SubNetworkReadState::Running && snapshot.error.is_none() {
            let core = Arc::clone(self);
            self.drivers
                .drive(RunKind::SubNetwork, SUB_NETWORK_STEP_EVERY, move || {
                    let _under_way = core.operations.wait_and_begin(GATEWAY_STEP);
                    sub_network_step_now(
                        &core.adapter,
                        &core.session,
                        &core.module_read,
                        &core.sub_network,
                        &core.session_report,
                    )
                    .state
                        == SubNetworkReadState::Running
                });
        }
        Ok(snapshot)
    }

    /// Stop after the module being read: its gateway is told to stop first,
    /// as after any module.
    pub fn finish_sub_network_read(&self) -> Result<SubNetworkReadSnapshot, String> {
        Ok(lock_sub_network(&self.sub_network).finish())
    }

    pub fn start_live_read(
        self: &Arc<Self>,
        request: LiveReadRequest,
    ) -> Result<LiveReadSnapshot, String> {
        let snapshot = start_live_read_now(
            &self.adapter,
            &self.session,
            &self.live_read,
            &self.session_report,
            request,
        );
        // The core drives the run from here; the interface reads its state.
        if snapshot.state == LiveReadState::Running {
            let core = Arc::clone(self);
            self.drivers
                .drive(RunKind::LiveRead, LIVE_READ_STEP_EVERY, move || {
                    let _reading = core.reading();
                    let live =
                        live_read_step_now(&core.adapter, &core.live_read, &core.session_report);
                    let is_running = live.state == LiveReadState::Running;
                    // A module being asked what else it knows has every second
                    // turn: the reading leaves the cable for no longer than it
                    // takes to ask again, and nobody else would come to it.
                    if is_running {
                        core.beyond_step();
                    }
                    is_running
                });
        }
        Ok(snapshot)
    }

    pub fn stop_live_read(&self) -> Result<LiveReadSnapshot, String> {
        let _reading = self.reading();
        let adapter_state = &self.adapter;
        let live_state = &self.live_read;
        let report_state = &self.session_report;

        Ok(stop_live_read_now(adapter_state, live_state, report_state))
    }
    // ---------------------------------------------------------------------------
    // What a module knows beyond its list (ADR-0064): asked once, when the person
    // asks, while a live reading may go on. Read only.
    // ---------------------------------------------------------------------------
    pub fn get_beyond_state(&self) -> Result<BeyondSnapshot, String> {
        Ok(lock_beyond(&self.beyond).snapshot())
    }

    pub fn start_beyond_read(
        self: &Arc<Self>,
        request: BeyondRequest,
    ) -> Result<BeyondSnapshot, String> {
        let snapshot = start_beyond_now(
            &self.adapter,
            &self.session,
            &self.beyond,
            &self.session_report,
            &request,
        );
        if snapshot.state == BeyondState::Running {
            let core = Arc::clone(self);
            self.drivers
                .drive(RunKind::Beyond, LIST_READ_STEP_EVERY, move || {
                    let _reading = core.reading();
                    // A live reading asks in turn with it: see `start_live_read`.
                    if lock_live_read(&core.live_read).is_running() {
                        return lock_beyond(&core.beyond).is_running();
                    }
                    core.beyond_step()
                });
        }
        Ok(snapshot)
    }

    fn beyond_step(&self) -> bool {
        beyond_step_now(
            &self.adapter,
            &self.module_read,
            &self.beyond,
            &self.session_report,
        )
    }

    // ---------------------------------------------------------------------------
    // The odometer read from every module (ADR-0024). One request per module,
    // once; readings side by side with the arithmetic done; no verdict drawn.
    // ---------------------------------------------------------------------------
    pub fn get_mileage_state(&self) -> Result<MileageSurveySnapshot, String> {
        let state = &self.mileage;

        Ok(lock_mileage(state).snapshot())
    }

    pub fn start_mileage_survey(
        self: &Arc<Self>,
        request: MileageSurveyRequest,
    ) -> Result<MileageSurveySnapshot, String> {
        let snapshot = start_mileage_survey_now(
            &self.adapter,
            &self.session,
            &self.module_read,
            &self.mileage,
            request,
        );
        // The core drives the run from here; the interface reads its state.
        if snapshot.state == MileageSurveyState::Running {
            let core = Arc::clone(self);
            self.drivers
                .drive(RunKind::Mileage, LIST_READ_STEP_EVERY, move || {
                    let _reading = core.reading();
                    mileage_survey_step_now(
                        &core.adapter,
                        &core.module_read,
                        &core.mileage,
                        &core.session_report,
                    )
                    .state
                        == MileageSurveyState::Running
                });
        }
        Ok(snapshot)
    }

    pub fn finish_mileage_survey(&self) -> Result<MileageSurveySnapshot, String> {
        let _reading = self.reading();
        let adapter_state = &self.adapter;
        let mileage_state = &self.mileage;
        let report_state = &self.session_report;

        let bench = lock_service(adapter_state).is_bench();
        lock_mileage(mileage_state).finish();
        record_mileage_survey(mileage_state, report_state, bench);
        Ok(lock_mileage(mileage_state).snapshot())
    }
    // ---------------------------------------------------------------------------
    // What the modules keep with their fault codes (ADR-0052): when each was set,
    // under which conditions, how often. Asked only of the codes the check read
    // on this connection.
    // ---------------------------------------------------------------------------
    pub fn get_fault_records_state(&self) -> Result<FaultRecordsSnapshot, String> {
        Ok(lock_fault_records(&self.fault_records).snapshot())
    }

    pub fn start_fault_records(
        self: &Arc<Self>,
        request: FaultRecordsRequest,
    ) -> Result<FaultRecordsSnapshot, String> {
        let snapshot = start_fault_records_now(
            &self.adapter,
            &self.session,
            &self.module_read,
            &self.fault_records,
            request,
        );
        if snapshot.state == FaultRecordsState::Running {
            let core = Arc::clone(self);
            self.drivers
                .drive(RunKind::FaultRecords, LIST_READ_STEP_EVERY, move || {
                    let _reading = core.reading();
                    fault_records_step_now(
                        &core.adapter,
                        &core.module_read,
                        &core.mileage,
                        &core.fault_records,
                        &core.session_report,
                    ) == FaultRecordsState::Running
                });
        }
        Ok(snapshot)
    }
    // ---------------------------------------------------------------------------
    // SDD's check of the stop-start system (ADR-0055): what keeps the engine
    // running, and a short drive that shows whether it stops by itself. Read
    // only, one request at a time.
    // ---------------------------------------------------------------------------
    /// Whether SDD has the check for the car described, from the data alone.
    pub fn stop_start_offer(&self, request: StopStartRequest) -> Result<StopStartOffer, String> {
        Ok(match lock_session(&self.session).stop_start(&request) {
            CheckOffer::Ready(_) => StopStartOffer::Ready,
            CheckOffer::NoCheck => StopStartOffer::NoCheck,
            CheckOffer::NotInData => StopStartOffer::NotInData,
            CheckOffer::EngineNotStated => StopStartOffer::EngineNotStated,
            CheckOffer::GearboxNotStated => StopStartOffer::GearboxNotStated,
        })
    }

    pub fn get_stop_start_state(&self) -> Result<StopStartSnapshot, String> {
        Ok(lock_stop_start(&self.stop_start).snapshot(Instant::now()))
    }

    pub fn start_stop_start(
        self: &Arc<Self>,
        request: StopStartRequest,
    ) -> Result<StopStartSnapshot, String> {
        let snapshot = start_stop_start_now(
            &self.adapter,
            &self.session,
            &self.module_read,
            &self.repeated(),
            request,
        );
        if snapshot.state == StopStartState::Running {
            let core = Arc::clone(self);
            self.drivers
                .drive(RunKind::StopStart, LIVE_READ_STEP_EVERY, move || {
                    let _reading = core.reading();
                    stop_start_step_now(
                        &core.adapter,
                        &core.module_read,
                        &core.stop_start,
                        &core.session_report,
                    )
                });
        }
        Ok(snapshot)
    }

    fn repeated(&self) -> Repeated<'_> {
        Repeated {
            live: &self.live_read,
            beyond: &self.beyond,
            stop_start: &self.stop_start,
            misfire: &self.misfire,
            gearbox: &self.gearbox,
            gears: &self.gears,
            fuel_trim: &self.fuel_trim,
            timing_chain: &self.timing_chain,
            adblue: &self.adblue,
            report: &self.session_report,
        }
    }

    // ---------------------------------------------------------------------------
    // SDD's check for misfires by cylinder (ADR-0056): the engine's own module
    // counts them, and this asks for the counts again and again. Read only.
    // ---------------------------------------------------------------------------
    /// Whether the engine described has the check, SDD's or by its own word,
    /// from the data alone.
    pub fn misfire_offer(&self, context: VehicleContextInput) -> Result<MisfireOffer, String> {
        Ok(match lock_session(&self.session).cylinders(&context) {
            CylinderOffer::Ready(_) | CylinderOffer::AskTheEngine(_) => MisfireOffer::Ready,
            CylinderOffer::NoCheck => MisfireOffer::NoCheck,
            CylinderOffer::NotInData => MisfireOffer::NotInData,
            CylinderOffer::EngineNotStated => MisfireOffer::EngineNotStated,
        })
    }

    pub fn get_misfire_state(&self) -> Result<MisfireSnapshot, String> {
        Ok(lock_misfire(&self.misfire).snapshot())
    }

    pub fn start_misfire_check(
        self: &Arc<Self>,
        context: VehicleContextInput,
    ) -> Result<MisfireSnapshot, String> {
        let snapshot = start_misfire_now(&self.adapter, &self.session, &self.repeated(), &context);
        if snapshot.state == MisfireState::Running {
            let core = Arc::clone(self);
            self.drivers
                .drive(RunKind::Misfire, LIVE_READ_STEP_EVERY, move || {
                    let _reading = core.reading();
                    misfire_step_now(&core.adapter, &core.misfire, &core.session_report)
                });
        }
        Ok(snapshot)
    }

    /// The person ends the check: what was counted stays, and joins the session.
    pub fn stop_misfire_check(&self) -> Result<MisfireSnapshot, String> {
        lock_misfire(&self.misfire).finish(MisfireVerdict::Ended);
        record_misfire(&self.misfire, &self.session_report);
        self.get_misfire_state()
    }

    // ---------------------------------------------------------------------------
    // SDD's check of what the automatic gearbox has learned (ADR-0057), and the
    // drive that teaches a clutch that has learned too few times. Read only, one
    // request at a time.
    // ---------------------------------------------------------------------------
    /// Whether SDD has the check for the car described, and whether its gearbox
    /// answers.
    pub fn gearbox_offer(&self, request: GearboxRequest) -> Result<GearboxOffer, String> {
        let silent = silent_now(&self.adapter, &self.module_read);
        Ok(match lock_session(&self.session).gearbox(&request) {
            CarGearboxOffer::Ready(its) if silent.contains(&its.ecu_family) => {
                GearboxOffer::NoAnswer
            }
            CarGearboxOffer::Ready(_) => GearboxOffer::Ready,
            CarGearboxOffer::NoCheck => GearboxOffer::NoCheck,
            CarGearboxOffer::NotInData => GearboxOffer::NotInData,
            CarGearboxOffer::EngineNotStated => GearboxOffer::EngineNotStated,
        })
    }

    pub fn get_gearbox_state(&self) -> Result<GearboxSnapshot, String> {
        Ok(lock_gearbox(&self.gearbox).snapshot())
    }

    pub fn start_gearbox_check(
        self: &Arc<Self>,
        request: GearboxRequest,
    ) -> Result<GearboxSnapshot, String> {
        let snapshot = start_gearbox_now(
            &self.adapter,
            &self.session,
            &self.module_read,
            &self.repeated(),
            &request,
        );
        if snapshot.state == GearboxState::Running {
            let core = Arc::clone(self);
            self.drivers
                .drive(RunKind::Gearbox, LIVE_READ_STEP_EVERY, move || {
                    let _reading = core.reading();
                    gearbox_step_now(
                        &core.adapter,
                        &core.module_read,
                        &core.gearbox,
                        &core.session_report,
                    )
                });
        }
        Ok(snapshot)
    }

    /// The person ends the check: what was read stays, and joins the session.
    pub fn stop_gearbox_check(&self) -> Result<GearboxSnapshot, String> {
        lock_gearbox(&self.gearbox).finish(GearboxVerdict::Ended);
        record_gearbox(&self.gearbox, &self.session_report);
        self.get_gearbox_state()
    }

    // ---------------------------------------------------------------------------
    // SDD's check of whether every gear of the automatic gearbox engages and
    // holds (ADR-0057): the person moves the lever and drives, and this asks for
    // the gear again and again. Read only, one request at a time.
    // ---------------------------------------------------------------------------
    /// Whether SDD has this check too for the car described. Whether its gearbox
    /// answers the offer of the other says.
    pub fn gears_offer(&self, request: GearboxRequest) -> Result<bool, String> {
        Ok(lock_session(&self.session).gears(&request).is_some())
    }

    pub fn get_gears_state(&self) -> Result<GearsSnapshot, String> {
        Ok(lock_gears(&self.gears).snapshot())
    }

    pub fn start_gears_check(
        self: &Arc<Self>,
        request: GearboxRequest,
    ) -> Result<GearsSnapshot, String> {
        let snapshot = start_gears_now(
            &self.adapter,
            &self.session,
            &self.module_read,
            &self.repeated(),
            &request,
        );
        if snapshot.state == GearsState::Running {
            let core = Arc::clone(self);
            self.drivers
                .drive(RunKind::Gears, LIVE_READ_STEP_EVERY, move || {
                    let _reading = core.reading();
                    gears_step_now(
                        &core.adapter,
                        &core.module_read,
                        &core.gears,
                        &core.session_report,
                    )
                });
        }
        Ok(snapshot)
    }

    /// The person ends the check: what had stayed in by then, and what had not
    /// engaged, stays, and joins the session.
    pub fn stop_gears_check(&self) -> Result<GearsSnapshot, String> {
        lock_gears(&self.gears).finish(GearsVerdict::Ended);
        record_gears(&self.gears, &self.session_report);
        self.get_gears_state()
    }

    // ---------------------------------------------------------------------------
    // SDD's check of the mixture an engine burns (ADR-0058): what its module adds
    // to the fuel or takes away, out of its memory or while it runs. Read only,
    // one request at a time.
    // ---------------------------------------------------------------------------
    /// Whether SDD has the check for the engine described, from the data alone.
    pub fn fuel_trim_offer(&self, context: VehicleContextInput) -> Result<FuelTrimOffer, String> {
        Ok(match lock_session(&self.session).fuel_trim(&context) {
            CarFuelTrimOffer::Ready(_) => FuelTrimOffer::Ready,
            CarFuelTrimOffer::NoCheck => FuelTrimOffer::NoCheck,
            CarFuelTrimOffer::NotInData => FuelTrimOffer::NotInData,
            CarFuelTrimOffer::EngineNotStated => FuelTrimOffer::EngineNotStated,
        })
    }

    pub fn get_fuel_trim_state(&self) -> Result<FuelTrimSnapshot, String> {
        Ok(lock_fuel_trim(&self.fuel_trim).snapshot())
    }

    pub fn start_fuel_trim_check(
        self: &Arc<Self>,
        context: VehicleContextInput,
    ) -> Result<FuelTrimSnapshot, String> {
        let snapshot =
            start_fuel_trim_now(&self.adapter, &self.session, &self.repeated(), &context);
        if snapshot.state == FuelTrimState::Running {
            let core = Arc::clone(self);
            self.drivers
                .drive(RunKind::FuelTrim, LIVE_READ_STEP_EVERY, move || {
                    let _reading = core.reading();
                    fuel_trim_step_now(
                        &core.adapter,
                        &core.module_read,
                        &core.fuel_trim,
                        &core.session_report,
                    )
                });
        }
        Ok(snapshot)
    }

    /// The person ends the check: what was measured stays, and joins the
    /// session.
    pub fn stop_fuel_trim_check(&self) -> Result<FuelTrimSnapshot, String> {
        lock_fuel_trim(&self.fuel_trim).finish(FuelTrimVerdict::Ended);
        record_fuel_trim(&self.fuel_trim, &self.session_report);
        self.get_fuel_trim_state()
    }

    // ---------------------------------------------------------------------------
    // SDD's check of an engine's timing chain (ADR-0067): two angles out of the
    // memory of the engine's module, once it is warm and running. Read only.
    // ---------------------------------------------------------------------------
    /// Whether SDD has the check for the engine described, from the data alone.
    pub fn timing_chain_offer(
        &self,
        request: TimingChainRequest,
    ) -> Result<TimingChainOffer, String> {
        let link = { lock_service(&self.adapter).car_link() };
        let mut session = lock_session(&self.session);
        session.forget_configuration_unless_on(link);
        Ok(match session.timing_chain(&request) {
            CarTimingChainOffer::Ready(_) => TimingChainOffer::Ready,
            CarTimingChainOffer::NoCheck => TimingChainOffer::NoCheck,
            CarTimingChainOffer::NotInData => TimingChainOffer::NotInData,
            CarTimingChainOffer::EngineNotStated => TimingChainOffer::EngineNotStated,
        })
    }

    pub fn get_timing_chain_state(&self) -> Result<TimingChainSnapshot, String> {
        Ok(lock_timing_chain(&self.timing_chain).snapshot())
    }

    pub fn start_timing_chain_check(
        self: &Arc<Self>,
        request: TimingChainRequest,
    ) -> Result<TimingChainSnapshot, String> {
        let snapshot = start_timing_chain_now(
            &self.adapter,
            &self.session,
            &self.module_read,
            &self.repeated(),
            &request,
        );
        if snapshot.state == TimingChainState::Running {
            let core = Arc::clone(self);
            self.drivers
                .drive(RunKind::TimingChain, LIVE_READ_STEP_EVERY, move || {
                    let _reading = core.reading();
                    timing_chain_step_now(
                        &core.adapter,
                        &core.module_read,
                        &core.timing_chain,
                        &core.session_report,
                    )
                });
        }
        Ok(snapshot)
    }

    /// The person ends the check.
    pub fn stop_timing_chain_check(&self) -> Result<TimingChainSnapshot, String> {
        lock_timing_chain(&self.timing_chain).finish(TimingChainVerdict::Ended);
        record_timing_chain(&self.timing_chain, &self.session_report);
        self.get_timing_chain_state()
    }

    // ---------------------------------------------------------------------------
    // What the airbags' module remembers of a crash (ADR-0060). SDD reads the record
    // out for the maker; here the person is told what it says. Read only.
    // ---------------------------------------------------------------------------
    /// Whether the module of the car described keeps such a record, by the data and
    /// by what it has said itself.
    pub fn crash_record_offer(
        &self,
        request: CrashRecordRequest,
    ) -> Result<CrashRecordOffer, String> {
        let link = { lock_service(&self.adapter).car_link() };
        let has_none = { lock_crash_record(&self.crash_record).has_said_none(&request.context) };
        let mut session = lock_session(&self.session);
        session.forget_configuration_unless_on(link);
        Ok(match session.crash_record(&request) {
            CarCrashRecordOffer::Ready(_) if has_none => CrashRecordOffer::NotKept,
            CarCrashRecordOffer::Ready(_) => CrashRecordOffer::Ready,
            CarCrashRecordOffer::NoCheck => CrashRecordOffer::NoCheck,
            CarCrashRecordOffer::NotInData => CrashRecordOffer::NotInData,
        })
    }

    pub fn get_crash_record_state(&self) -> Result<CrashRecordSnapshot, String> {
        Ok(lock_crash_record(&self.crash_record).snapshot())
    }

    pub fn start_crash_record_read(
        self: &Arc<Self>,
        request: CrashRecordRequest,
    ) -> Result<CrashRecordSnapshot, String> {
        let snapshot = start_crash_record_now(
            &self.adapter,
            &self.session,
            &self.module_read,
            &self.crash_record,
            &self.repeated(),
            &request,
        );
        if snapshot.state == CrashRecordState::Running {
            let core = Arc::clone(self);
            self.drivers
                .drive(RunKind::CrashRecord, LIST_READ_STEP_EVERY, move || {
                    let _reading = core.reading();
                    crash_record_step_now(
                        &core.adapter,
                        &core.module_read,
                        &core.crash_record,
                        &core.session_report,
                    )
                });
        }
        Ok(snapshot)
    }

    // ---------------------------------------------------------------------------
    // What set the alarm off (ADR-0065): the last times the module of the car's body
    // remembers, with the day and the hour. Read only: it is never erased from here.
    // ---------------------------------------------------------------------------
    /// Whether the module of the car described keeps such a memory, by the data and
    /// by what it has said itself.
    pub fn alarm_memory_offer(
        &self,
        request: AlarmMemoryRequest,
    ) -> Result<AlarmMemoryOffer, String> {
        let link = { lock_service(&self.adapter).car_link() };
        let has_none = { lock_alarm_memory(&self.alarm_memory).has_said_none(&request.context) };
        let mut session = lock_session(&self.session);
        session.forget_configuration_unless_on(link);
        Ok(match session.alarm_memory(&request) {
            CarAlarmMemoryOffer::Ready(_) if has_none => AlarmMemoryOffer::NotKept,
            CarAlarmMemoryOffer::Ready(_) => AlarmMemoryOffer::Ready,
            CarAlarmMemoryOffer::NoCheck => AlarmMemoryOffer::NoCheck,
            CarAlarmMemoryOffer::NotInData => AlarmMemoryOffer::NotInData,
        })
    }

    pub fn get_alarm_memory_state(&self) -> Result<AlarmMemorySnapshot, String> {
        Ok(lock_alarm_memory(&self.alarm_memory).snapshot())
    }

    pub fn start_alarm_memory_read(
        self: &Arc<Self>,
        request: AlarmMemoryRequest,
    ) -> Result<AlarmMemorySnapshot, String> {
        let snapshot = start_alarm_memory_now(
            &self.adapter,
            &self.session,
            &self.module_read,
            &self.alarm_memory,
            &self.repeated(),
            &request,
        );
        if snapshot.state == AlarmMemoryState::Running {
            let core = Arc::clone(self);
            self.drivers
                .drive(RunKind::AlarmMemory, LIST_READ_STEP_EVERY, move || {
                    let _reading = core.reading();
                    alarm_memory_step_now(
                        &core.adapter,
                        &core.module_read,
                        &core.alarm_memory,
                        &core.session_report,
                    )
                });
        }
        Ok(snapshot)
    }

    // ---------------------------------------------------------------------------
    // How far and how long the car was driven in each of its modes for rough ground
    // (ADR-0068), by the module that counts it. Read only: it is never erased from here.
    // ---------------------------------------------------------------------------
    /// Whether a module of the car described counts them, by the data and by what it
    /// has said itself.
    pub fn terrain_modes_offer(
        &self,
        request: TerrainModesRequest,
    ) -> Result<TerrainModesOffer, String> {
        let link = { lock_service(&self.adapter).car_link() };
        let has_none = { lock_terrain_modes(&self.terrain_modes).has_said_none(&request.context) };
        let mut session = lock_session(&self.session);
        session.forget_configuration_unless_on(link);
        Ok(match session.terrain_modes(&request) {
            CarTerrainModesOffer::Ready(_) if has_none => TerrainModesOffer::NotKept,
            CarTerrainModesOffer::Ready(_) => TerrainModesOffer::Ready,
            CarTerrainModesOffer::NoCheck => TerrainModesOffer::NoCheck,
            CarTerrainModesOffer::NotInData => TerrainModesOffer::NotInData,
        })
    }

    pub fn get_terrain_modes_state(&self) -> Result<TerrainModesSnapshot, String> {
        Ok(lock_terrain_modes(&self.terrain_modes).snapshot())
    }

    pub fn start_terrain_modes_read(
        self: &Arc<Self>,
        request: TerrainModesRequest,
    ) -> Result<TerrainModesSnapshot, String> {
        let snapshot = start_terrain_modes_now(
            &self.adapter,
            &self.session,
            &self.module_read,
            &self.terrain_modes,
            &self.repeated(),
            &request,
        );
        if snapshot.state == TerrainModesState::Running {
            let core = Arc::clone(self);
            self.drivers
                .drive(RunKind::TerrainModes, LIST_READ_STEP_EVERY, move || {
                    let _reading = core.reading();
                    terrain_modes_step_now(
                        &core.adapter,
                        &core.module_read,
                        &core.terrain_modes,
                        &core.session_report,
                    )
                });
        }
        Ok(snapshot)
    }

    // ---------------------------------------------------------------------------
    // What the car remembers of its past (ADR-0062), for the report a person takes
    // along before buying it: the few numbers SDD lists of it, and whose car every
    // module says it is of. Read only.
    // ---------------------------------------------------------------------------
    pub fn get_car_past_state(&self) -> Result<CarPastSnapshot, String> {
        Ok(lock_car_past(&self.car_past).snapshot())
    }

    pub fn start_car_past_read(
        self: &Arc<Self>,
        request: CarPastRequest,
    ) -> Result<CarPastSnapshot, String> {
        let snapshot = start_car_past_now(
            &self.adapter,
            &self.session,
            &self.module_read,
            &self.car_past,
            &self.repeated(),
            &request,
        );
        if snapshot.state == CarPastState::Running {
            let core = Arc::clone(self);
            self.drivers
                .drive(RunKind::CarPast, LIST_READ_STEP_EVERY, move || {
                    let _reading = core.reading();
                    car_past_step_now(
                        &core.adapter,
                        &core.module_read,
                        &core.car_past,
                        &core.session_report,
                    )
                });
        }
        Ok(snapshot)
    }

    // ---------------------------------------------------------------------------
    // SDD's two checks of the fluid a diesel's exhaust is cleaned with (ADR-0059):
    // how much is in the tank, and the drive on which the engine tries the
    // catalyst. Read only, one request at a time.
    // ---------------------------------------------------------------------------
    /// Whether SDD has the check of the level for the car described, from the
    /// data and, where it was read, the car's configuration.
    pub fn adblue_offer(&self, request: AdBlueRequest) -> Result<AdBlueOffer, String> {
        let link = { lock_service(&self.adapter).car_link() };
        let has_none = { lock_adblue(&self.adblue).has_said_none(&request.context) };
        let mut session = lock_session(&self.session);
        session.forget_configuration_unless_on(link);
        Ok(match session.adblue(&request) {
            CarAdBlueOffer::Ready(_) if has_none => AdBlueOffer::NotFitted,
            CarAdBlueOffer::Ready(_) => AdBlueOffer::Ready,
            CarAdBlueOffer::NoCheck => AdBlueOffer::NoCheck,
            CarAdBlueOffer::NotInData => AdBlueOffer::NotInData,
            CarAdBlueOffer::EngineNotStated => AdBlueOffer::EngineNotStated,
        })
    }

    pub fn get_adblue_state(&self) -> Result<AdBlueSnapshot, String> {
        Ok(lock_adblue(&self.adblue).snapshot(Instant::now()))
    }

    /// Standing, or the drive after it.
    pub fn start_adblue_check(
        self: &Arc<Self>,
        request: AdBlueRequest,
        drives: bool,
    ) -> Result<AdBlueSnapshot, String> {
        let snapshot = start_adblue_now(
            &self.adapter,
            &self.session,
            &self.module_read,
            &self.repeated(),
            &request,
            drives,
        );
        if snapshot.state == AdBlueState::Running {
            let core = Arc::clone(self);
            self.drivers
                .drive(RunKind::AdBlue, LIVE_READ_STEP_EVERY, move || {
                    let _reading = core.reading();
                    adblue_step_now(
                        &core.adapter,
                        &core.module_read,
                        &core.adblue,
                        &core.session_report,
                    )
                });
        }
        Ok(snapshot)
    }

    /// The person ends the check or the drive: what was measured stays, and
    /// joins the session.
    pub fn stop_adblue_check(&self) -> Result<AdBlueSnapshot, String> {
        lock_adblue(&self.adblue).finish(AdBlueVerdict::Ended, Instant::now());
        record_adblue(&self.adblue, &self.session_report);
        self.get_adblue_state()
    }

    /// The person ends the check: what was read stays, and joins the session.
    pub fn stop_stop_start(&self) -> Result<StopStartSnapshot, String> {
        lock_stop_start(&self.stop_start).finish(StopStartVerdict::Ended, Instant::now());
        record_stop_start(&self.stop_start, &self.session_report);
        self.get_stop_start_state()
    }

    // ---------------------------------------------------------------------------
    // The module passport (ADR-0027): part numbers, serial, hardware and software
    // levels, over the identification identifiers SDD declares for each module.
    // One request per module and identifier, once; the text shown as it is.
    // ---------------------------------------------------------------------------
    pub fn get_passport_state(&self) -> Result<ModulePassportSnapshot, String> {
        let state = &self.passport;

        Ok(lock_passport(state).snapshot())
    }

    pub fn start_module_passport(
        self: &Arc<Self>,
        request: ModulePassportRequest,
    ) -> Result<ModulePassportSnapshot, String> {
        let snapshot = start_module_passport_now(
            &self.adapter,
            &self.session,
            &self.module_read,
            &self.passport,
            request,
        );
        // The core drives the run from here; the interface reads its state.
        if snapshot.state == ModulePassportState::Running {
            let core = Arc::clone(self);
            self.drivers
                .drive(RunKind::Passport, LIST_READ_STEP_EVERY, move || {
                    let _reading = core.reading();
                    module_passport_step_now(
                        &core.adapter,
                        &core.module_read,
                        &core.passport,
                        &core.session_report,
                    )
                    .state
                        == ModulePassportState::Running
                });
        }
        Ok(snapshot)
    }

    pub fn finish_module_passport(&self) -> Result<ModulePassportSnapshot, String> {
        let _reading = self.reading();
        let adapter_state = &self.adapter;
        let passport_state = &self.passport;
        let report_state = &self.session_report;

        let bench = lock_service(adapter_state).is_bench();
        lock_passport(passport_state).finish();
        record_module_passport(passport_state, report_state, bench);
        Ok(lock_passport(passport_state).snapshot())
    }
    // ---------------------------------------------------------------------------
    // The car configuration file (ADR-0028): read block by block from the module
    // SDD names as its keeper and from the modules holding copies, decoded with
    // SDD's own layout. Every value is what its type says; nothing is judged.
    // ---------------------------------------------------------------------------
    pub fn get_ccf_state(&self) -> Result<CcfReadSnapshot, String> {
        // A read of a car the cable has left since is no longer shown as the
        // car's (2026-12-22). Asked between operations only: a busy adapter
        // leaves the read as it is.
        let link = self
            .adapter
            .try_lock()
            .ok()
            .map(|service| service.car_link());
        let mut ccf = lock_ccf(&self.ccf);
        if link.is_some_and(|link| ccf.read_on_another_link(link)) {
            *ccf = CcfService::new();
        }
        Ok(ccf.snapshot())
    }

    pub fn start_ccf_read(
        self: &Arc<Self>,
        request: CcfReadRequest,
    ) -> Result<CcfReadSnapshot, String> {
        let snapshot = start_ccf_read_now(&self.adapter, &self.session, &self.ccf, request);
        // The core drives the run from here; the interface reads its state.
        if snapshot.state == CcfReadState::Running {
            let core = Arc::clone(self);
            self.drivers
                .drive(RunKind::Ccf, LIST_READ_STEP_EVERY, move || {
                    let _reading = core.reading();
                    ccf_read_step_now(
                        &core.adapter,
                        &core.session,
                        &core.ccf,
                        &core.battery,
                        &core.session_report,
                    )
                    .state
                        == CcfReadState::Running
                });
        }
        Ok(snapshot)
    }

    pub fn finish_ccf_read(&self) -> Result<CcfReadSnapshot, String> {
        let _reading = self.reading();
        let adapter_state = &self.adapter;
        let ccf_state = &self.ccf;
        let report_state = &self.session_report;

        let (bench, link) = {
            let service = lock_service(adapter_state);
            (service.is_bench(), service.car_link())
        };
        lock_ccf(ccf_state).finish();
        settle_by_configuration(
            &self.session,
            ccf_state,
            &self.battery,
            report_state,
            (bench, link),
        );
        record_ccf_read(ccf_state, report_state, bench);
        Ok(lock_ccf(ccf_state).snapshot())
    }
    // ---------------------------------------------------------------------------
    // The battery (ADR-0030): what the battery monitor holds, read from the
    // modules the loaded data names, shown as a card of its own. Nothing is
    // judged, and nothing is written.
    // ---------------------------------------------------------------------------
    /// The battery voltage at the connector, as the adapter measures it
    /// (ADR-0030, amended 2026-11-15). Between operations by construction: an
    /// operation holds the adapter's lock for its whole length, and this asks
    /// only when the lock is free, answering `BUSY` otherwise rather than
    /// waiting. Every answer the adapter gave joins the session bundle.
    pub fn read_adapter_voltage(&self) -> Result<AdapterVoltageSnapshot, String> {
        let adapter_state = &self.adapter;
        let report_state = &self.session_report;

        let snapshot = read_adapter_voltage_now(adapter_state);
        if matches!(
            snapshot.state,
            AdapterVoltageState::Measured
                | AdapterVoltageState::OffScale
                | AdapterVoltageState::NoBattery
                | AdapterVoltageState::Refused
                | AdapterVoltageState::Unsupported
                | AdapterVoltageState::Failed
        ) && snapshot.read_unix_ms > 0
        {
            if let Ok(json) = serde_json::to_string(&snapshot) {
                let _ = lock_session_report(report_state).add_adapter_voltage_read(&json);
            }
        }
        Ok(snapshot)
    }

    /// How the ignition stands, by the car's own word (`ADR-0063`). Between
    /// operations, as the voltage is read, and never in their way.
    pub fn read_ignition(&self, context: VehicleContextInput) -> Result<IgnitionSnapshot, String> {
        let _reading = self.reading();
        Ok(read_ignition_now(
            &self.adapter,
            &self.session,
            &self.module_read,
            &self.ignition,
            &self.session_report,
            &context,
        ))
    }

    pub fn get_battery_state(&self) -> Result<BatteryReadSnapshot, String> {
        let state = &self.battery;

        Ok(lock_battery(state).snapshot())
    }

    pub fn start_battery_read(
        self: &Arc<Self>,
        request: BatteryReadRequest,
    ) -> Result<BatteryReadSnapshot, String> {
        let snapshot = start_battery_read_now(
            &self.adapter,
            &self.session,
            &self.module_read,
            &self.battery,
            request,
        );
        // The core drives the run from here; the interface reads its state.
        if snapshot.state == BatteryReadState::Running {
            let core = Arc::clone(self);
            self.drivers
                .drive(RunKind::Battery, LIST_READ_STEP_EVERY, move || {
                    let _reading = core.reading();
                    battery_read_step_now(
                        &core.adapter,
                        &core.module_read,
                        &core.battery,
                        &core.session_report,
                    )
                    .state
                        == BatteryReadState::Running
                });
        }
        Ok(snapshot)
    }

    pub fn finish_battery_read(&self) -> Result<BatteryReadSnapshot, String> {
        let _reading = self.reading();
        let adapter_state = &self.adapter;
        let battery_state = &self.battery;
        let report_state = &self.session_report;

        let bench = lock_service(adapter_state).is_bench();
        lock_battery(battery_state).finish();
        record_battery_read(battery_state, report_state, bench);
        Ok(lock_battery(battery_state).snapshot())
    }
    /// The session's own copy of its report (the shell's `autosave_session_report`): written once
    /// there is something to write, into the folder `folder` names - asked only then. `None` for an
    /// empty session, or the bench, which writes nothing to disk (ADR-0020).
    pub fn autosave_session_report(
        &self,
        folder: impl FnOnce() -> Result<std::path::PathBuf, String>,
    ) -> Result<Option<String>, String> {
        let nothing_to_write = |report: &SessionReportService| {
            report.is_bench() || !report.snapshot().report_available
        };
        if nothing_to_write(&lock_session_report(&self.session_report)) {
            return Ok(None);
        }
        let _copying = self
            .copying
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (adapter, library, survey) = self.around_the_report()?;
        let bundle = {
            let report = lock_session_report(&self.session_report);
            if nothing_to_write(&report) {
                return Ok(None);
            }
            report.bundle(&adapter, &library, survey)?
        };
        // Nothing is held from here on but the copy itself.
        let base = folder()?;
        session_report_service::write_autosave(&base, &bundle)
            .map(|path| Some(path.display().to_string()))
    }

    /// The session's file where a person chooses, to be sent (ProwlOne DX, `ADR-0049`): `choose` is
    /// given the name the file goes by and asks for its place, with nothing held meanwhile; what is
    /// written is the session as it stood when it was asked for. What the airbags' module remembers of
    /// a crash tells how somebody drove: it is left out, and said to be, unless the person has asked
    /// for it to go along (`with_crashes`, `ADR-0060`). `None` where the choice was
    /// cancelled. Refused before the place is asked for where there is nothing to write - an empty
    /// session, or the bench, which writes nothing to disk (ADR-0020) - and after it in the library's
    /// own folder, where a file more stops the library loading.
    pub fn save_session_report(
        &self,
        with_crashes: bool,
        choose: impl FnOnce(&str) -> Result<Option<std::path::PathBuf>, String>,
    ) -> Result<Option<String>, String> {
        if self.is_bench_session() {
            return Err("bench session: nothing is written to disk".into());
        }
        let (adapter, library, survey) = self.around_the_report()?;
        let bundle = {
            let report = lock_session_report(&self.session_report);
            let whole = report.bundle(&adapter, &library, survey)?;
            match with_crashes {
                true => whole,
                false => report.without_crashes(whole)?,
            }
        };
        let Some(path) = choose(&bundle.file_name())? else {
            return Ok(None);
        };
        if path
            .parent()
            .is_some_and(|folder| self.is_library_folder(folder))
        {
            return Err(format!(
                "not saved: {} is in the library's folder, and a file more there stops the library loading",
                path.display()
            ));
        }
        session_report_service::write_whole(&path, &bundle)?;
        Ok(Some(path.display().to_string()))
    }

    /// The car's sessions kept on this computer (the history of ProwlOne DX, `ADR-0049`), newest
    /// first, the one under way left out; `folder` names where they are kept, asked only when there
    /// are any to look for. The car's number is the history's key: `vin` is the one the car gave, or
    /// none. The digital model's sessions are not kept (`ADR-0020`).
    pub fn get_session_history(
        &self,
        vin: Option<String>,
        folder: impl FnOnce() -> Result<std::path::PathBuf, String>,
    ) -> Result<app_contracts::SessionHistorySnapshot, String> {
        let (from_report, under_way) = {
            let report = lock_session_report(&self.session_report);
            (report.is_bench(), report.started_unix_ms())
        };
        let bench = from_report || lock_service(&self.adapter).is_bench();
        let car = lock_session(&self.session).last_context();
        let Some(car) = car.filter(|_| !bench) else {
            return Ok(app_contracts::SessionHistorySnapshot {
                kept: !bench,
                sessions: Vec::new(),
                unreadable: 0,
            });
        };
        let base = folder()?;
        // The files are read with nothing held; the library only for the codes' words.
        let (raw, unreadable) =
            session_history::kept_sessions(&base, vin.as_deref(), &car, under_way)?;
        let mut session = lock_session(&self.session);
        let library = session.library_for(&car);
        Ok(session_history::worded(raw, library, &car, unreadable))
    }

    /// Every car's sessions kept on this computer, newest first, the one under way left out
    /// (Professional; ADR-0049, amended 2026-12-31), whatever is on the cable. Their codes are bare:
    /// `get_kept_session` has the words of the one that is opened.
    pub fn get_every_session(
        &self,
        folder: impl FnOnce() -> Result<std::path::PathBuf, String>,
    ) -> Result<app_contracts::SessionHistorySnapshot, String> {
        let under_way = lock_session_report(&self.session_report).started_unix_ms();
        let (raw, unreadable) = session_history::every_session(&folder()?, under_way)?;
        let session = lock_session(&self.session);
        Ok(session_history::listed(raw, session.library(), unreadable))
    }

    /// One of them whole, its codes in the words of its own car's data; none where its file is gone.
    pub fn get_kept_session(
        &self,
        started_unix_ms: u64,
        folder: impl FnOnce() -> Result<std::path::PathBuf, String>,
    ) -> Result<Option<app_contracts::KeptSession>, String> {
        let raw = session_history::one_session(&folder()?, started_unix_ms);
        Ok(raw.map(|raw| self.told_whole(raw)))
    }

    /// A session's file the person opens, carried here from another computer (ADR-0049, 2027-01-01): whole, its codes
    /// in the words of its own car's data, whatever is on the cable; or what the file is instead. It is read where it
    /// lies and nothing of it is written to this computer's history.
    pub fn open_session_file(
        &self,
        file: &std::path::Path,
    ) -> Result<app_contracts::SessionFileSnapshot, String> {
        Ok(match session_history::session_in(file) {
            Ok(raw) => app_contracts::SessionFileSnapshot {
                state: app_contracts::SessionFileState::Opened,
                session: Some(self.told_whole(raw)),
            },
            Err(state) => app_contracts::SessionFileSnapshot {
                state,
                session: None,
            },
        })
    }

    /// A session of any car with its codes in the words of that car's data, which are read in for it.
    fn told_whole(&self, raw: session_history::RawSession) -> app_contracts::KeptSession {
        let mut session = lock_session(&self.session);
        let library = match raw.vehicle() {
            Some(car) => session.library_beside(car),
            None => session.library(),
        };
        session_history::whole(raw, library)
    }

    /// Whether this session is the bench's (ADR-0020): nothing is written to disk then.
    pub fn is_bench_session(&self) -> bool {
        lock_session_report(&self.session_report).is_bench()
    }

    /// Whether `folder` is the one the loaded library was read from, however its path is spelled:
    /// nothing an application writes may land there - every JSON file in it is read as a
    /// manifest, and a stamped copy accepts no file it was not issued with.
    pub fn is_library_folder(&self, folder: &std::path::Path) -> bool {
        let library_folder = lock_session(&self.session)
            .library()
            .snapshot()
            .directory
            .clone();
        library_folder.is_some_and(|library| same_folder(std::path::Path::new(&library), folder))
    }

    /// A new session for the car that has just named itself (ADR-0049): the asking that found its
    /// number opens it, so that the session's own copy says whose it is and the history finds it by
    /// that number (2026-12-22). A new session dropped it before, every time.
    pub fn start_new_session_for_the_named_car(&self) {
        let asked = {
            let identification = lock_identification(&self.identification);
            identification
                .report_json()
                .map(|report| (report, identification.snapshot().synthetic))
        };
        self.start_new_session();
        if let Some((report, synthetic)) = asked {
            let mut session_report = lock_session_report(&self.session_report);
            session_report.set_mode(if synthetic {
                SESSION_MODE_BENCH
            } else {
                SESSION_MODE_REAL
            });
            let _ = session_report.add_car_identification(&report);
        }
    }

    /// A new session, once the person has confirmed it in the shell's dialog: the report, the survey
    /// and every capture and read of the session before are dropped; the adapter connection and the
    /// loaded library stay.
    pub fn start_new_session(&self) {
        // Nothing that changes the car is under way while the session is
        // renewed, and nothing of the session before lands in the new one (the
        // re-audit of 2026-12-22, finding 03): a clear or a start under way is
        // waited for - each is bounded by the exchange's own limit - and kept
        // in the session it was confirmed in.
        let _under_way = self.operations.wait_and_begin(NEW_SESSION);
        // The reads under way end in the session before, and none begins until
        // the new one is there.
        let _no_read = self
            .reads
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // A routine still running is stopped first, as the person's own stop
        // does, so that its module is not left in it with nobody to end it
        // (ADR-0036, amended 2026-12-22).
        if lock_routine_run(&self.routine_run).is_running() {
            let _ = stop_routine_run_now(
                &self.adapter,
                &self.session,
                &self.module_read,
                &self.routine_run,
                &self.session_report,
            );
        }
        // The reading behind a gateway ends between two modules, its record in
        // the session it was confirmed in.
        let gateway = {
            let mut run = lock_sub_network(&self.sub_network);
            run.end_now();
            run.take_report_json()
        };
        if let Some((json, bench)) = gateway {
            let mut session_report = lock_session_report(&self.session_report);
            session_report.set_mode(if bench {
                SESSION_MODE_BENCH
            } else {
                SESSION_MODE_REAL
            });
            let _ = session_report.add_sub_network_read(&json);
        }
        fn replace<T>(state: &Mutex<T>, value: T) {
            *state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = value;
        }
        replace(
            &self.session_report,
            SessionReportService::of(self.application),
        );
        replace(&self.capture, CaptureService::new());
        replace(&self.module_read, ModuleReadService::new());
        replace(&self.diagnostic, DiagnosticService::new());
        replace(&self.standard_obd, StandardObdService::new());
        // A live read never survives a new session (ADR-0022, decision 4).
        replace(&self.live_read, LiveReadService::new());
        replace(&self.beyond, BeyondService::new());
        replace(&self.mileage, MileageService::new());
        replace(&self.fault_records, FaultRecordService::new());
        replace(&self.stop_start, StopStartService::new());
        replace(&self.misfire, MisfireService::new());
        replace(&self.gearbox, GearboxService::new());
        replace(&self.gears, GearsService::new());
        replace(&self.fuel_trim, FuelTrimService::new());
        replace(&self.timing_chain, TimingChainService::new());
        replace(&self.adblue, AdBlueService::new());
        replace(&self.crash_record, CrashRecordService::new());
        replace(&self.alarm_memory, AlarmMemoryService::new());
        replace(&self.terrain_modes, TerrainModesService::new());
        replace(&self.car_past, CarPastService::new());
        replace(&self.passport, PassportService::new());
        replace(&self.ccf, CcfService::new());
        // The battery read belongs to the car it was made of: the next car's
        // page was given the numbers of the car before (2026-12-21).
        replace(&self.battery, BatteryService::new());
        // The next car is asked anew (ADR-0049).
        replace(&self.identification, IdentificationService::new());
        replace(&self.ignition, IgnitionService::new());
        // A clear belongs to the session it was made in; the service mode is
        // off in the new one until the person turns it on again (ADR-0036).
        replace(&self.dtc_clear, DtcClearService::new());
        replace(&self.routine_run, RoutineRunService::new());
        replace(&self.sub_network, SubNetworkService::new());
        lock_session(&self.session).clear_session();
        // A refused bench/adapter switch was about the old session.
        lock_service(&self.adapter).clear_session_error();
    }
}

#[cfg(test)]
mod bench_e2e;
