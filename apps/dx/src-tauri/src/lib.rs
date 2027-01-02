//! ProwlOne DX's shell: the platform adapter of the application for a car's
//! owner (ADR-0047). The services and their composition are `app-core`'s, the
//! same that ProwlOne holds; each command here answers the window with the
//! core's method of the same name, and the shell keeps what is the platform's
//! own - the two dialogs, the folder of the kept sessions.
//!
//! What it offers the window is what its pages use and no more. Beyond
//! ProwlOne's commands it has those its own pages brought: the connected car
//! is asked for its number (ADR-0049), the data comes part by part (ADR-0050),
//! SDD's service procedures are shown (ADR-0051), the modules are asked when
//! each of their fault codes was set (ADR-0052), what is wrong with the car is
//! set against those codes by SDD's own rules (ADR-0053), and SDD's checks are
//! made: of the engine's own stops and starts (ADR-0055), of the misfires of
//! each cylinder (ADR-0056), of what the automatic gearbox has learned and of
//! whether its gears engage (ADR-0057), of the mixture the engine burns
//! (ADR-0058), of the fluid a diesel's exhaust is cleaned with (ADR-0059) and
//! of its timing chain (ADR-0067). The airbags' module is asked for its
//! records of a crash (ADR-0060), the body's for what set the alarm off
//! (ADR-0065), the one that counts rough ground for how far the car was driven
//! on it (ADR-0068), and all of them for what they remember of the car's past
//! (ADR-0062).

use app_contracts::{
    AdBlueOffer, AdBlueRequest, AdBlueSnapshot, AdapterSnapshot, AdapterVoltageSnapshot,
    AlarmMemoryOffer, AlarmMemoryRequest, AlarmMemorySnapshot, BatteryReadRequest,
    BatteryReadSnapshot, BeyondRequest, BeyondSnapshot, CaptureSnapshot, CarIdentificationSnapshot,
    CarPastRequest, CarPastSnapshot, CauseList, CauseRequest, CcfReadRequest, CcfReadSnapshot,
    ComplaintChoice, CrashRecordOffer, CrashRecordRequest, CrashRecordSnapshot, DtcClearRequest,
    DtcClearSnapshot, FaultCausesList, FaultCausesRequest, FaultRecordsRequest,
    FaultRecordsSnapshot, FuelTrimOffer, FuelTrimSnapshot, GearboxOffer, GearboxRequest,
    GearboxSnapshot, GearsSnapshot, IgnitionSnapshot, LibraryPart, LibrarySnapshot, LiveLists,
    LiveListsRequest, LiveReadRequest, LiveReadSnapshot, MileageSurveyRequest,
    MileageSurveySnapshot, MisfireOffer, MisfireSnapshot, ModulePassportRequest,
    ModulePassportSnapshot, ModuleReadRequest, ModuleReadSnapshot, ReadableIdentifierSummary,
    ServiceProcedureList, SessionReportSnapshot, StopStartOffer, StopStartRequest,
    StopStartSnapshot, SubNetworkReadRequest, SubNetworkReadSnapshot, TerrainModesOffer,
    TerrainModesRequest, TerrainModesSnapshot, TimingChainOffer, TimingChainRequest,
    TimingChainSnapshot, VehicleCatalogueSnapshot, VehicleContextInput, VehicleSurveySnapshot,
    VinDecodeSnapshot,
};
use app_core::{
    AppCore, BenchAdBlue, BenchAlarm, BenchChain, BenchCrashes, BenchEngine, BenchGearbox,
    BenchMixture, BenchMood, BenchPast, BenchTerrain,
};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tauri::State;

/// The numbers under which the digital model shows more than faults: counters of
/// rough ground that were erased and a life spent on it, an engine whose timing
/// chain has stretched, an alarm that a switch of the bonnet sets
/// off and one that howled all night, a car dressed for a sale, its odometer
/// turned back over a crash and its codes erased, a module of the airbags out
/// of another car, two crashes in its memory, one the airbags stayed still in
/// and one they went off in, a gearbox whose fourth gear and fifth do not
/// engage, an engine that warns of its exhaust fluid and a tank of it that is
/// too full, an engine that sucks in air and one short of fuel, a gearbox that
/// is still learning and one that is worn, a cylinder that misfires, an
/// engine's block that takes its time, and a line on which nobody answers.
const ERASED_COUNTERS: u32 = 980;
const ROUGH_GROUND: u32 = 981;
const STRETCHED_CHAIN: u32 = 982;
const BONNET_SWITCH: u32 = 983;
const NIGHT_OF_ALARMS: u32 = 984;
const DRESSED_FOR_A_SALE: u32 = 985;
const ANOTHER_CARS_AIRBAGS: u32 = 986;
const TWO_CRASHES: u32 = 987;
const LIGHT_CRASH: u32 = 988;
const CRASH: u32 = 989;
const SLIPPING_GEARBOX: u32 = 990;
const WARNS_OF_ADBLUE: u32 = 991;
const ADBLUE_OVERFULL: u32 = 992;
const SUCKS_AIR: u32 = 993;
const SHORT_OF_FUEL: u32 = 994;
const YOUNG_GEARBOX: u32 = 995;
const WORN_GEARBOX: u32 = 996;
const MISFIRE: u32 = 997;
const SLOW_ENGINE: u32 = 998;
const SILENT_LINE: u32 = 999;
const SLOW_ANSWER: Duration = Duration::from_secs(12);

/// How the digital model is: an ordinary car, where ProwlOne's bench shows as
/// much as it can at once. Its battery is low by a switch of its own, and
/// never by the scenario's number.
fn mood_of(scenario: u32, low_battery: bool) -> BenchMood {
    BenchMood {
        ordinary: true,
        low_battery,
        silent_ms_can: scenario == SILENT_LINE,
        slow_engine: (scenario == SLOW_ENGINE).then_some(SLOW_ANSWER),
        misfire: scenario == MISFIRE,
        gearbox: match scenario {
            YOUNG_GEARBOX => BenchGearbox::Learning,
            WORN_GEARBOX => BenchGearbox::Worn,
            SLIPPING_GEARBOX => BenchGearbox::Slipping,
            _ => BenchGearbox::Sound,
        },
        mixture: match scenario {
            SUCKS_AIR => BenchMixture::Air,
            SHORT_OF_FUEL => BenchMixture::Starved,
            _ => BenchMixture::Sound,
        },
        chain: match scenario {
            STRETCHED_CHAIN => BenchChain::Stretched,
            _ => BenchChain::Sound,
        },
        adblue: match scenario {
            WARNS_OF_ADBLUE => BenchAdBlue::Warns,
            ADBLUE_OVERFULL => BenchAdBlue::Overfull,
            _ => BenchAdBlue::Sound,
        },
        crashes: match scenario {
            CRASH | DRESSED_FOR_A_SALE => BenchCrashes::Fired,
            LIGHT_CRASH => BenchCrashes::Struck,
            TWO_CRASHES => BenchCrashes::Both,
            ANOTHER_CARS_AIRBAGS => BenchCrashes::AnotherCars,
            _ => BenchCrashes::None,
        },
        alarm: match scenario {
            NIGHT_OF_ALARMS => BenchAlarm::Night,
            BONNET_SWITCH => BenchAlarm::Switch,
            _ => BenchAlarm::None,
        },
        terrain: match scenario {
            ROUGH_GROUND => BenchTerrain::Rough,
            ERASED_COUNTERS => BenchTerrain::Erased,
            _ => BenchTerrain::Roads,
        },
        past: match scenario {
            DRESSED_FOR_A_SALE => BenchPast::Dressed,
            _ => BenchPast::Honest,
        },
        // No number says it: the window does, beside the number.
        engine: None,
    }
}

/// What the core answers, waited for on a thread of its own: its methods wait
/// for the cable, for a file and for each other, and the window has as many
/// threads for its commands as the computer has cores.
async fn at_work<T: Send + 'static>(
    core: &Arc<AppCore>,
    ask: impl FnOnce(&Arc<AppCore>) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let core = Arc::clone(core);
    tauri::async_runtime::spawn_blocking(move || ask(&core))
        .await
        .map_err(|error| error.to_string())?
}

// ---------------------------------------------------------------- the data

#[tauri::command]
async fn get_data_library(core: State<'_, Arc<AppCore>>) -> Result<LibrarySnapshot, String> {
    at_work(&core, move |core| core.get_data_library()).await
}

#[tauri::command]
async fn load_data_library(
    core: State<'_, Arc<AppCore>>,
    directory: String,
) -> Result<LibrarySnapshot, String> {
    at_work(&core, move |core| core.load_data_library(directory)).await
}

/// The person shows where the data file is: the archive as it was sent, or
/// the file out of it. Resolves to the path, or `None` when cancelled.
#[tauri::command]
async fn pick_library(app: tauri::AppHandle, label: String) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let Some(chosen) = app
        .dialog()
        .file()
        .add_filter(label, &["zip", "prowlone"])
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    let path = chosen.into_path().map_err(|error| error.to_string())?;
    Ok(Some(path.display().to_string()))
}

/// Where the copy from the server is kept (ADR-0050): in the application's own
/// folder, beside the sessions.
fn copy_folder(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    use tauri::Manager;
    let own = app.path().app_local_data_dir();
    own.map(|folder| folder.join("data"))
        .map_err(|error| error.to_string())
}

/// The card the server gave for a person's code. Resolves to what the copy it
/// names still waits for, or fails with a word that says why it was not taken.
#[tauri::command]
async fn take_library_card(
    app: tauri::AppHandle,
    core: State<'_, Arc<AppCore>>,
    card: String,
) -> Result<Vec<LibraryPart>, String> {
    let folder = copy_folder(&app)?;
    at_work(&core, move |core| core.take_library_card(&folder, &card)).await
}

/// One thing the server gave, as its bytes: the core knows what it is.
#[tauri::command]
async fn take_library_part(
    app: tauri::AppHandle,
    core: State<'_, Arc<AppCore>>,
    request: tauri::ipc::Request<'_>,
) -> Result<Vec<LibraryPart>, String> {
    let tauri::ipc::InvokeBody::Raw(bytes) = request.body() else {
        return Err("a part comes as its bytes".to_string());
    };
    let (folder, bytes) = (copy_folder(&app)?, bytes.clone());
    at_work(&core, move |core| core.take_library_part(&folder, &bytes)).await
}

#[tauri::command]
async fn open_library_copy(
    app: tauri::AppHandle,
    core: State<'_, Arc<AppCore>>,
) -> Result<LibrarySnapshot, String> {
    let folder = copy_folder(&app)?;
    at_work(&core, move |core| core.open_library_copy(&folder)).await
}

/// The part of the data a car of this model waits for, or nothing.
#[tauri::command]
async fn awaited_library_part(
    core: State<'_, Arc<AppCore>>,
    programme: String,
) -> Result<Option<LibraryPart>, String> {
    at_work(&core, move |core| core.awaited_library_part(programme)).await
}

/// What a car's number says once its model's data have come.
#[tauri::command]
async fn decode_vin(
    core: State<'_, Arc<AppCore>>,
    vin: String,
) -> Result<VinDecodeSnapshot, String> {
    at_work(&core, move |core| core.decode_vin(vin)).await
}

#[tauri::command]
async fn get_vehicle_catalogue(
    core: State<'_, Arc<AppCore>>,
) -> Result<VehicleCatalogueSnapshot, String> {
    at_work(&core, move |core| core.get_vehicle_catalogue()).await
}

// ---------------------------------------------------------------- the cable, and the model in its place

#[tauri::command]
async fn discover_adapters(core: State<'_, Arc<AppCore>>) -> Result<AdapterSnapshot, String> {
    at_work(&core, move |core| core.discover_adapters()).await
}

#[tauri::command]
async fn connect_adapter(
    core: State<'_, Arc<AppCore>>,
    port: Option<String>,
) -> Result<AdapterSnapshot, String> {
    at_work(&core, move |core| core.connect_adapter(port)).await
}

/// The digital model: the bench of ADR-0020 in the words of this application.
/// Its engine is told by JLR's code, as the window's catalogue has it.
#[tauri::command]
async fn connect_model(
    core: State<'_, Arc<AppCore>>,
    scenario: u32,
    low_battery: bool,
    engine: Option<String>,
) -> Result<AdapterSnapshot, String> {
    at_work(&core, move |core| {
        let mood = BenchMood {
            engine: engine.as_deref().and_then(BenchEngine::named),
            ..mood_of(scenario, low_battery)
        };
        core.connect_model(scenario, mood)
    })
    .await
}

#[tauri::command]
async fn disconnect_adapter(core: State<'_, Arc<AppCore>>) -> Result<AdapterSnapshot, String> {
    at_work(&core, move |core| core.disconnect_adapter()).await
}

#[tauri::command]
async fn read_adapter_voltage(
    core: State<'_, Arc<AppCore>>,
) -> Result<AdapterVoltageSnapshot, String> {
    at_work(&core, move |core| core.read_adapter_voltage()).await
}

/// How the car's ignition stands, by its own word (ADR-0063).
#[tauri::command]
async fn read_ignition(
    core: State<'_, Arc<AppCore>>,
    context: VehicleContextInput,
) -> Result<IgnitionSnapshot, String> {
    at_work(&core, move |core| core.read_ignition(context)).await
}

// ---------------------------------------------------------------- the car

/// Ask the car which car it is (ADR-0049).
#[tauri::command]
async fn identify_vehicle(
    core: State<'_, Arc<AppCore>>,
) -> Result<CarIdentificationSnapshot, String> {
    at_work(&core, move |core| core.identify_vehicle()).await
}

#[tauri::command]
async fn survey_vehicle(
    core: State<'_, Arc<AppCore>>,
    context: VehicleContextInput,
) -> Result<VehicleSurveySnapshot, String> {
    at_work(&core, move |core| core.survey_vehicle(context)).await
}

/// SDD's service procedures for the car, step by step (ADR-0051): read out of
/// the data, with nothing asked of the car.
#[tauri::command]
async fn service_procedures(
    core: State<'_, Arc<AppCore>>,
    context: VehicleContextInput,
) -> Result<ServiceProcedureList, String> {
    at_work(&core, move |core| core.service_procedures(context)).await
}

/// What the driver may complain of on this car, from the data and the codes
/// already read (ADR-0053), with nothing asked of the car.
#[tauri::command]
async fn complaints(
    core: State<'_, Arc<AppCore>>,
    request: CauseRequest,
) -> Result<ComplaintChoice, String> {
    at_work(&core, move |core| core.complaints(request)).await
}

/// What to look at first because of it: to be read, and nothing is asked of
/// the car.
#[tauri::command]
async fn causes(core: State<'_, Arc<AppCore>>, request: CauseRequest) -> Result<CauseList, String> {
    at_work(&core, move |core| core.causes(request)).await
}

/// What may be wrong where the car keeps its codes (ADR-0054): read out of
/// the data, with nothing asked of the car.
#[tauri::command]
async fn fault_causes(
    core: State<'_, Arc<AppCore>>,
    request: FaultCausesRequest,
) -> Result<FaultCausesList, String> {
    at_work(&core, move |core| core.fault_causes(request)).await
}

#[tauri::command]
async fn start_ccf_read(
    core: State<'_, Arc<AppCore>>,
    request: CcfReadRequest,
) -> Result<CcfReadSnapshot, String> {
    at_work(&core, move |core| core.start_ccf_read(request)).await
}

#[tauri::command]
async fn get_ccf_state(core: State<'_, Arc<AppCore>>) -> Result<CcfReadSnapshot, String> {
    at_work(&core, move |core| core.get_ccf_state()).await
}

#[tauri::command]
async fn read_module(
    core: State<'_, Arc<AppCore>>,
    request: ModuleReadRequest,
) -> Result<ModuleReadSnapshot, String> {
    at_work(&core, move |core| core.read_module(request)).await
}

/// Listen to a line that stayed silent; nothing is sent.
#[tauri::command]
async fn capture_bus(
    core: State<'_, Arc<AppCore>>,
    route_id: String,
    seconds: u32,
    context: VehicleContextInput,
) -> Result<CaptureSnapshot, String> {
    at_work(&core, move |core| {
        core.capture_bus(route_id, seconds, context)
    })
    .await
}

#[tauri::command]
async fn start_mileage_survey(
    core: State<'_, Arc<AppCore>>,
    request: MileageSurveyRequest,
) -> Result<MileageSurveySnapshot, String> {
    at_work(&core, move |core| core.start_mileage_survey(request)).await
}

#[tauri::command]
async fn get_mileage_state(core: State<'_, Arc<AppCore>>) -> Result<MileageSurveySnapshot, String> {
    at_work(&core, move |core| core.get_mileage_state()).await
}

/// What the modules keep with their fault codes (ADR-0052): when each was set,
/// how often, under which conditions.
#[tauri::command]
async fn start_fault_records(
    core: State<'_, Arc<AppCore>>,
    request: FaultRecordsRequest,
) -> Result<FaultRecordsSnapshot, String> {
    at_work(&core, move |core| core.start_fault_records(request)).await
}

#[tauri::command]
async fn get_fault_records_state(
    core: State<'_, Arc<AppCore>>,
) -> Result<FaultRecordsSnapshot, String> {
    at_work(&core, move |core| core.get_fault_records_state()).await
}

/// What the car's own battery monitor keeps (ADR-0030), for the battery's page:
/// the blocks that answered the check are asked, one read each.
#[tauri::command]
async fn start_battery_read(
    core: State<'_, Arc<AppCore>>,
    request: BatteryReadRequest,
) -> Result<BatteryReadSnapshot, String> {
    at_work(&core, move |core| core.start_battery_read(request)).await
}

#[tauri::command]
async fn get_battery_state(core: State<'_, Arc<AppCore>>) -> Result<BatteryReadSnapshot, String> {
    at_work(&core, move |core| core.get_battery_state()).await
}

/// SDD's check of the engine's own stops and starts (ADR-0055): whether the
/// connected car has one, then the same reads repeated through its four steps.
/// Nothing is written to the car; the core keeps the steps, the pace and the end.
#[tauri::command]
async fn stop_start_offer(
    core: State<'_, Arc<AppCore>>,
    request: StopStartRequest,
) -> Result<StopStartOffer, String> {
    at_work(&core, move |core| core.stop_start_offer(request)).await
}

#[tauri::command]
async fn start_stop_start(
    core: State<'_, Arc<AppCore>>,
    request: StopStartRequest,
) -> Result<StopStartSnapshot, String> {
    at_work(&core, move |core| core.start_stop_start(request)).await
}

#[tauri::command]
async fn get_stop_start_state(core: State<'_, Arc<AppCore>>) -> Result<StopStartSnapshot, String> {
    at_work(&core, move |core| core.get_stop_start_state()).await
}

#[tauri::command]
async fn stop_stop_start(core: State<'_, Arc<AppCore>>) -> Result<StopStartSnapshot, String> {
    at_work(&core, move |core| core.stop_stop_start()).await
}

/// SDD's check for misfires by cylinder (ADR-0056): whether it has one for this
/// engine, then the engine's own counts read again and again until the person
/// ends it. Nothing is written to the car.
#[tauri::command]
async fn misfire_offer(
    core: State<'_, Arc<AppCore>>,
    context: VehicleContextInput,
) -> Result<MisfireOffer, String> {
    at_work(&core, move |core| core.misfire_offer(context)).await
}

#[tauri::command]
async fn start_misfire_check(
    core: State<'_, Arc<AppCore>>,
    context: VehicleContextInput,
) -> Result<MisfireSnapshot, String> {
    at_work(&core, move |core| core.start_misfire_check(context)).await
}

#[tauri::command]
async fn get_misfire_state(core: State<'_, Arc<AppCore>>) -> Result<MisfireSnapshot, String> {
    at_work(&core, move |core| core.get_misfire_state()).await
}

#[tauri::command]
async fn stop_misfire_check(core: State<'_, Arc<AppCore>>) -> Result<MisfireSnapshot, String> {
    at_work(&core, move |core| core.stop_misfire_check()).await
}

/// SDD's check of what the automatic gearbox has learned (ADR-0057): whether it
/// has one for this car, then everything read once, and where a clutch has
/// still to learn, the drive that teaches it. Nothing is written to the car.
#[tauri::command]
async fn gearbox_offer(
    core: State<'_, Arc<AppCore>>,
    request: GearboxRequest,
) -> Result<GearboxOffer, String> {
    at_work(&core, move |core| core.gearbox_offer(request)).await
}

#[tauri::command]
async fn start_gearbox_check(
    core: State<'_, Arc<AppCore>>,
    request: GearboxRequest,
) -> Result<GearboxSnapshot, String> {
    at_work(&core, move |core| core.start_gearbox_check(request)).await
}

#[tauri::command]
async fn get_gearbox_state(core: State<'_, Arc<AppCore>>) -> Result<GearboxSnapshot, String> {
    at_work(&core, move |core| core.get_gearbox_state()).await
}

#[tauri::command]
async fn stop_gearbox_check(core: State<'_, Arc<AppCore>>) -> Result<GearboxSnapshot, String> {
    at_work(&core, move |core| core.stop_gearbox_check()).await
}

/// Its other check, of whether every gear engages and holds (ADR-0057, amended
/// on 2026-12-30): whether this car has it, then the lever's places on the spot
/// and the gears on the road, as the person goes through them. Nothing is
/// written to the car.
#[tauri::command]
async fn gears_offer(
    core: State<'_, Arc<AppCore>>,
    request: GearboxRequest,
) -> Result<bool, String> {
    at_work(&core, move |core| core.gears_offer(request)).await
}

#[tauri::command]
async fn start_gears_check(
    core: State<'_, Arc<AppCore>>,
    request: GearboxRequest,
) -> Result<GearsSnapshot, String> {
    at_work(&core, move |core| core.start_gears_check(request)).await
}

#[tauri::command]
async fn get_gears_state(core: State<'_, Arc<AppCore>>) -> Result<GearsSnapshot, String> {
    at_work(&core, move |core| core.get_gears_state()).await
}

#[tauri::command]
async fn stop_gears_check(core: State<'_, Arc<AppCore>>) -> Result<GearsSnapshot, String> {
    at_work(&core, move |core| core.stop_gears_check()).await
}

/// SDD's check of the mixture an engine burns (ADR-0058): whether it has one
/// for this engine, then what the engine has learned to correct read out of its
/// memory, or measured at idle and at speed. Nothing is written to the car.
#[tauri::command]
async fn fuel_trim_offer(
    core: State<'_, Arc<AppCore>>,
    context: VehicleContextInput,
) -> Result<FuelTrimOffer, String> {
    at_work(&core, move |core| core.fuel_trim_offer(context)).await
}

#[tauri::command]
async fn start_fuel_trim_check(
    core: State<'_, Arc<AppCore>>,
    context: VehicleContextInput,
) -> Result<FuelTrimSnapshot, String> {
    at_work(&core, move |core| core.start_fuel_trim_check(context)).await
}

#[tauri::command]
async fn get_fuel_trim_state(core: State<'_, Arc<AppCore>>) -> Result<FuelTrimSnapshot, String> {
    at_work(&core, move |core| core.get_fuel_trim_state()).await
}

#[tauri::command]
async fn stop_fuel_trim_check(core: State<'_, Arc<AppCore>>) -> Result<FuelTrimSnapshot, String> {
    at_work(&core, move |core| core.stop_fuel_trim_check()).await
}

/// SDD's check of an engine's timing chain (ADR-0067): whether it has one for
/// this engine, then two angles out of the memory of the engine's module, once
/// it is warm and running. Nothing is written to the car.
#[tauri::command]
async fn timing_chain_offer(
    core: State<'_, Arc<AppCore>>,
    request: TimingChainRequest,
) -> Result<TimingChainOffer, String> {
    at_work(&core, move |core| core.timing_chain_offer(request)).await
}

#[tauri::command]
async fn start_timing_chain_check(
    core: State<'_, Arc<AppCore>>,
    request: TimingChainRequest,
) -> Result<TimingChainSnapshot, String> {
    at_work(&core, move |core| core.start_timing_chain_check(request)).await
}

#[tauri::command]
async fn get_timing_chain_state(
    core: State<'_, Arc<AppCore>>,
) -> Result<TimingChainSnapshot, String> {
    at_work(&core, move |core| core.get_timing_chain_state()).await
}

#[tauri::command]
async fn stop_timing_chain_check(
    core: State<'_, Arc<AppCore>>,
) -> Result<TimingChainSnapshot, String> {
    at_work(&core, move |core| core.stop_timing_chain_check()).await
}

/// What a module knows beyond its list (ADR-0064): asked once, when the person
/// asks. Nothing is written to the car.
#[tauri::command]
async fn start_beyond_read(
    core: State<'_, Arc<AppCore>>,
    request: BeyondRequest,
) -> Result<BeyondSnapshot, String> {
    at_work(&core, move |core| core.start_beyond_read(request)).await
}

#[tauri::command]
async fn get_beyond_state(core: State<'_, Arc<AppCore>>) -> Result<BeyondSnapshot, String> {
    at_work(&core, move |core| core.get_beyond_state()).await
}

/// What the airbags' module remembers of a crash (ADR-0060): whether this car
/// has such a record, then its few long answers. Nothing is written to the car.
#[tauri::command]
async fn crash_record_offer(
    core: State<'_, Arc<AppCore>>,
    request: CrashRecordRequest,
) -> Result<CrashRecordOffer, String> {
    at_work(&core, move |core| core.crash_record_offer(request)).await
}

#[tauri::command]
async fn start_crash_record_read(
    core: State<'_, Arc<AppCore>>,
    request: CrashRecordRequest,
) -> Result<CrashRecordSnapshot, String> {
    at_work(&core, move |core| core.start_crash_record_read(request)).await
}

#[tauri::command]
async fn get_crash_record_state(
    core: State<'_, Arc<AppCore>>,
) -> Result<CrashRecordSnapshot, String> {
    at_work(&core, move |core| core.get_crash_record_state()).await
}

/// What set the alarm off (ADR-0065): whether the module of this car's body
/// remembers it, then the last times it does. Nothing is written to the car.
#[tauri::command]
async fn alarm_memory_offer(
    core: State<'_, Arc<AppCore>>,
    request: AlarmMemoryRequest,
) -> Result<AlarmMemoryOffer, String> {
    at_work(&core, move |core| core.alarm_memory_offer(request)).await
}

#[tauri::command]
async fn start_alarm_memory_read(
    core: State<'_, Arc<AppCore>>,
    request: AlarmMemoryRequest,
) -> Result<AlarmMemorySnapshot, String> {
    at_work(&core, move |core| core.start_alarm_memory_read(request)).await
}

#[tauri::command]
async fn get_alarm_memory_state(
    core: State<'_, Arc<AppCore>>,
) -> Result<AlarmMemorySnapshot, String> {
    at_work(&core, move |core| core.get_alarm_memory_state()).await
}

/// How far the car was driven in each of its modes for rough ground (ADR-0068):
/// whether a module of this car counts it, the reading of it, and what it has
/// told so far.
#[tauri::command]
async fn terrain_modes_offer(
    core: State<'_, Arc<AppCore>>,
    request: TerrainModesRequest,
) -> Result<TerrainModesOffer, String> {
    at_work(&core, move |core| core.terrain_modes_offer(request)).await
}

#[tauri::command]
async fn start_terrain_modes_read(
    core: State<'_, Arc<AppCore>>,
    request: TerrainModesRequest,
) -> Result<TerrainModesSnapshot, String> {
    at_work(&core, move |core| core.start_terrain_modes_read(request)).await
}

#[tauri::command]
async fn get_terrain_modes_state(
    core: State<'_, Arc<AppCore>>,
) -> Result<TerrainModesSnapshot, String> {
    at_work(&core, move |core| core.get_terrain_modes_state()).await
}

/// What the car's modules remember of its past, and whose car each says it is
/// of (ADR-0062). Nothing is written to the car.
#[tauri::command]
async fn start_car_past_read(
    core: State<'_, Arc<AppCore>>,
    request: CarPastRequest,
) -> Result<CarPastSnapshot, String> {
    at_work(&core, move |core| core.start_car_past_read(request)).await
}

#[tauri::command]
async fn get_car_past_state(core: State<'_, Arc<AppCore>>) -> Result<CarPastSnapshot, String> {
    at_work(&core, move |core| core.get_car_past_state()).await
}

/// SDD's two checks of the fluid a diesel's exhaust is cleaned with (ADR-0059):
/// whether it has them for this car, then how much is in the tank, and the
/// drive on which the engine tries the catalyst. Nothing is written to the car.
#[tauri::command]
async fn adblue_offer(
    core: State<'_, Arc<AppCore>>,
    request: AdBlueRequest,
) -> Result<AdBlueOffer, String> {
    at_work(&core, move |core| core.adblue_offer(request)).await
}

#[tauri::command]
async fn start_adblue_check(
    core: State<'_, Arc<AppCore>>,
    request: AdBlueRequest,
    drives: bool,
) -> Result<AdBlueSnapshot, String> {
    at_work(&core, move |core| core.start_adblue_check(request, drives)).await
}

#[tauri::command]
async fn get_adblue_state(core: State<'_, Arc<AppCore>>) -> Result<AdBlueSnapshot, String> {
    at_work(&core, move |core| core.get_adblue_state()).await
}

#[tauri::command]
async fn stop_adblue_check(core: State<'_, Arc<AppCore>>) -> Result<AdBlueSnapshot, String> {
    at_work(&core, move |core| core.stop_adblue_check()).await
}

/// The live values (ADR-0022): the same reads, repeated until stopped. The
/// set is blocks and identifiers the data lists; the core keeps the pace,
/// the floor and the ten-minute cap, and the window only looks.
#[tauri::command]
async fn start_live_read(
    core: State<'_, Arc<AppCore>>,
    request: LiveReadRequest,
) -> Result<LiveReadSnapshot, String> {
    at_work(&core, move |core| core.start_live_read(request)).await
}

#[tauri::command]
async fn get_live_read_state(core: State<'_, Arc<AppCore>>) -> Result<LiveReadSnapshot, String> {
    at_work(&core, move |core| core.get_live_read_state()).await
}

#[tauri::command]
async fn stop_live_read(core: State<'_, Arc<AppCore>>) -> Result<LiveReadSnapshot, String> {
    at_work(&core, move |core| core.stop_live_read()).await
}

/// What is drawn live of the car's blocks and what of it goes with each of
/// their codes (ADR-0061): the names, with nothing asked of the car.
#[tauri::command]
async fn live_lists(
    core: State<'_, Arc<AppCore>>,
    request: LiveListsRequest,
) -> Result<LiveLists, String> {
    at_work(&core, move |core| core.live_lists(request)).await
}

/// SDD's general list (ADR-0044), offered behind the search for every block.
#[tauri::command]
async fn get_generic_identifiers(
    core: State<'_, Arc<AppCore>>,
) -> Result<Vec<ReadableIdentifierSummary>, String> {
    at_work(&core, move |core| core.get_generic_identifiers()).await
}

/// The parameters' names in our words (ADR-0025): `ukr` or `rus`.
#[tauri::command]
async fn get_parameter_names(
    core: State<'_, Arc<AppCore>>,
    language: String,
) -> Result<std::collections::BTreeMap<String, String>, String> {
    at_work(&core, move |core| core.get_parameter_names(language)).await
}

/// What each block says it is, set against JLR's catalogue (ADR-0027,
/// ADR-0033), for the configuration's page: read when the page asks.
#[tauri::command]
async fn start_module_passport(
    core: State<'_, Arc<AppCore>>,
    request: ModulePassportRequest,
) -> Result<ModulePassportSnapshot, String> {
    at_work(&core, move |core| core.start_module_passport(request)).await
}

#[tauri::command]
async fn get_passport_state(
    core: State<'_, Arc<AppCore>>,
) -> Result<ModulePassportSnapshot, String> {
    at_work(&core, move |core| core.get_passport_state()).await
}

// ---------------------------------------------------------------- what a person has confirmed

/// The consent of ADR-0036, decision 2. Here it is the confirmation of one
/// operation: the window switches it on when the person has confirmed and off
/// when that operation is over (ADR-0049, decision 5).
#[tauri::command]
async fn set_service_mode(
    core: State<'_, Arc<AppCore>>,
    on: bool,
) -> Result<SessionReportSnapshot, String> {
    at_work(&core, move |core| core.set_service_mode(on)).await
}

#[tauri::command]
async fn clear_dtcs(
    core: State<'_, Arc<AppCore>>,
    request: DtcClearRequest,
) -> Result<DtcClearSnapshot, String> {
    at_work(&core, move |core| core.clear_dtcs(request)).await
}

/// A self test or a reset of the reviewed table (ADR-0036, step 2), run as
/// SDD's own data runs it on this car, under the consent of one operation
/// the person confirmed; the core moves the run, the window looks.
#[tauri::command]
async fn start_routine_run(
    core: State<'_, Arc<AppCore>>,
    request: app_contracts::RoutineRunRequest,
) -> Result<app_contracts::RoutineRunSnapshot, String> {
    at_work(&core, move |core| core.start_routine_run(request)).await
}

#[tauri::command]
async fn get_routine_run_state(
    core: State<'_, Arc<AppCore>>,
) -> Result<app_contracts::RoutineRunSnapshot, String> {
    at_work(&core, move |core| core.get_routine_run_state()).await
}

#[tauri::command]
async fn stop_routine_run(
    core: State<'_, Arc<AppCore>>,
) -> Result<app_contracts::RoutineRunSnapshot, String> {
    at_work(&core, move |core| core.stop_routine_run()).await
}

#[tauri::command]
async fn start_sub_network_read(
    core: State<'_, Arc<AppCore>>,
    request: SubNetworkReadRequest,
) -> Result<SubNetworkReadSnapshot, String> {
    at_work(&core, move |core| core.start_sub_network_read(request)).await
}

#[tauri::command]
async fn get_sub_network_state(
    core: State<'_, Arc<AppCore>>,
) -> Result<SubNetworkReadSnapshot, String> {
    at_work(&core, move |core| core.get_sub_network_state()).await
}

#[tauri::command]
async fn finish_sub_network_read(
    core: State<'_, Arc<AppCore>>,
) -> Result<SubNetworkReadSnapshot, String> {
    at_work(&core, move |core| core.finish_sub_network_read()).await
}

// ---------------------------------------------------------------- the session

/// Another car, or the model instead of one: what was read of the last one
/// goes from the memory, and its own copy stays where it was kept.
#[tauri::command]
async fn begin_session(core: State<'_, Arc<AppCore>>) -> Result<(), String> {
    at_work(&core, move |core| {
        core.start_new_session();
        Ok(())
    })
    .await
}

/// A new session for the car that has just named itself: the asking that found its number opens
/// it, so that its own copy says whose it is.
#[tauri::command]
async fn begin_session_for_named_car(core: State<'_, Arc<AppCore>>) -> Result<(), String> {
    at_work(&core, move |core| {
        core.start_new_session_for_the_named_car();
        Ok(())
    })
    .await
}

/// The session's own copy on this computer, in the application's own folder.
/// Resolves to the path, or `None` where there is nothing to keep: an empty
/// session, or the digital model, which writes nothing (ADR-0020).
#[tauri::command]
async fn autosave_session_report(
    app: tauri::AppHandle,
    core: State<'_, Arc<AppCore>>,
) -> Result<Option<String>, String> {
    use tauri::Manager;
    at_work(&core, move |core| {
        core.autosave_session_report(|| {
            app.path()
                .app_local_data_dir()
                .map_err(|error| format!("no folder to keep the session in: {error}"))
        })
    })
    .await
}

/// The session's file where the person chooses, to be sent to us: the name and
/// what is in it are the core's, and so are its refusals - of the digital
/// model's session, and of the folder the data are in. A crash the airbags'
/// module remembers goes along only `with_crashes`. The dialog opens in
/// Downloads. Resolves to the path, or `None` when the choice was cancelled.
#[tauri::command]
async fn save_session_file(
    app: tauri::AppHandle,
    core: State<'_, Arc<AppCore>>,
    label: String,
    with_crashes: bool,
) -> Result<Option<String>, String> {
    use tauri::Manager;
    use tauri_plugin_dialog::DialogExt;
    at_work(&core, move |core| {
        core.save_session_report(with_crashes, |name| {
            let mut dialog = app
                .dialog()
                .file()
                .set_file_name(name)
                .add_filter(label, &["json"]);
            if let Ok(folder) = app.path().download_dir() {
                dialog = dialog.set_directory(folder);
            }
            dialog
                .blocking_save_file()
                .map(|chosen| chosen.into_path().map_err(|error| error.to_string()))
                .transpose()
        })
    })
    .await
}

/// The car's sessions kept on this computer, in the folder the session's own
/// copy is written to; none for the digital model, which keeps nothing.
#[tauri::command]
async fn get_session_history(
    app: tauri::AppHandle,
    core: State<'_, Arc<AppCore>>,
    vin: Option<String>,
) -> Result<app_contracts::SessionHistorySnapshot, String> {
    at_work(&core, move |core| {
        core.get_session_history(vin, || kept_in(&app))
    })
    .await
}

/// The folder the sessions are kept in.
fn kept_in(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    use tauri::Manager;
    app.path()
        .app_local_data_dir()
        .map_err(|error| format!("no folder the sessions are kept in: {error}"))
}

/// Every car's sessions kept on this computer (Professional, ADR-0049).
#[tauri::command]
async fn get_every_session(
    app: tauri::AppHandle,
    core: State<'_, Arc<AppCore>>,
) -> Result<app_contracts::SessionHistorySnapshot, String> {
    at_work(&core, move |core| core.get_every_session(|| kept_in(&app))).await
}

/// One of them whole, by the moment it began; none where its file is gone.
#[tauri::command]
async fn get_kept_session(
    app: tauri::AppHandle,
    core: State<'_, Arc<AppCore>>,
    started: u64,
) -> Result<Option<app_contracts::KeptSession>, String> {
    at_work(&core, move |core| {
        core.get_kept_session(started, || kept_in(&app))
    })
    .await
}

/// The person shows a session's file, carried here from another computer. The
/// dialog opens in Downloads. Resolves to the path, or `None` when cancelled.
#[tauri::command]
async fn pick_session_file(app: tauri::AppHandle, label: String) -> Result<Option<String>, String> {
    use tauri::Manager;
    use tauri_plugin_dialog::DialogExt;
    let mut dialog = app.dialog().file().add_filter(label, &["json"]);
    if let Ok(folder) = app.path().download_dir() {
        dialog = dialog.set_directory(folder);
    }
    let Some(chosen) = dialog.blocking_pick_file() else {
        return Ok(None);
    };
    let path = chosen.into_path().map_err(|error| error.to_string())?;
    Ok(Some(path.display().to_string()))
}

/// What that file holds: a car's session whole, or what it is instead. Nothing
/// of it is kept here (Professional, ADR-0049).
#[tauri::command]
async fn open_session_file(
    core: State<'_, Arc<AppCore>>,
    path: String,
) -> Result<app_contracts::SessionFileSnapshot, String> {
    at_work(&core, move |core| {
        core.open_session_file(std::path::Path::new(&path))
    })
    .await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Arc::new(AppCore::named("ProwlOne DX")))
        .invoke_handler(tauri::generate_handler![
            get_data_library,
            load_data_library,
            pick_library,
            take_library_card,
            take_library_part,
            open_library_copy,
            awaited_library_part,
            decode_vin,
            get_vehicle_catalogue,
            discover_adapters,
            connect_adapter,
            connect_model,
            disconnect_adapter,
            read_adapter_voltage,
            read_ignition,
            identify_vehicle,
            survey_vehicle,
            service_procedures,
            complaints,
            causes,
            fault_causes,
            start_ccf_read,
            get_ccf_state,
            read_module,
            capture_bus,
            start_mileage_survey,
            get_mileage_state,
            start_fault_records,
            get_fault_records_state,
            start_battery_read,
            get_battery_state,
            stop_start_offer,
            start_stop_start,
            get_stop_start_state,
            stop_stop_start,
            misfire_offer,
            start_misfire_check,
            get_misfire_state,
            stop_misfire_check,
            gearbox_offer,
            start_gearbox_check,
            get_gearbox_state,
            stop_gearbox_check,
            gears_offer,
            start_gears_check,
            get_gears_state,
            stop_gears_check,
            fuel_trim_offer,
            start_fuel_trim_check,
            get_fuel_trim_state,
            stop_fuel_trim_check,
            timing_chain_offer,
            start_timing_chain_check,
            get_timing_chain_state,
            stop_timing_chain_check,
            start_beyond_read,
            get_beyond_state,
            crash_record_offer,
            start_crash_record_read,
            get_crash_record_state,
            alarm_memory_offer,
            start_alarm_memory_read,
            get_alarm_memory_state,
            terrain_modes_offer,
            start_terrain_modes_read,
            get_terrain_modes_state,
            start_car_past_read,
            get_car_past_state,
            adblue_offer,
            start_adblue_check,
            get_adblue_state,
            stop_adblue_check,
            start_live_read,
            get_live_read_state,
            stop_live_read,
            live_lists,
            get_generic_identifiers,
            get_parameter_names,
            start_module_passport,
            get_passport_state,
            set_service_mode,
            clear_dtcs,
            start_routine_run,
            get_routine_run_state,
            stop_routine_run,
            start_sub_network_read,
            get_sub_network_state,
            finish_sub_network_read,
            begin_session,
            begin_session_for_named_car,
            autosave_session_report,
            save_session_file,
            get_session_history,
            get_every_session,
            get_kept_session,
            pick_session_file,
            open_session_file
        ])
        .run(tauri::generate_context!())
        .expect("failed to run ProwlOne DX");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A number of the model's is a set of faults; only the last twenty are
    /// more, and none of them is a low battery.
    #[test]
    fn the_models_numbers_say_what_they_say_and_no_more() {
        let ordinary = BenchMood {
            ordinary: true,
            ..BenchMood::default()
        };
        assert_eq!(mood_of(1, false), ordinary);
        assert_eq!(mood_of(9, false), ordinary);
        assert!(mood_of(0, true).low_battery);
        assert!(mood_of(999, false).silent_ms_can && !mood_of(999, false).low_battery);
        assert_eq!(mood_of(998, false).slow_engine, Some(SLOW_ANSWER));
        assert!(mood_of(997, false).misfire && !mood_of(998, false).misfire);
        assert_eq!(mood_of(996, false).gearbox, BenchGearbox::Worn);
        assert_eq!(mood_of(995, false).gearbox, BenchGearbox::Learning);
        assert_eq!(mood_of(994, false).mixture, BenchMixture::Starved);
        assert_eq!(mood_of(993, false).mixture, BenchMixture::Air);
        assert_eq!(mood_of(992, false).adblue, BenchAdBlue::Overfull);
        assert_eq!(mood_of(991, false).adblue, BenchAdBlue::Warns);
        assert_eq!(mood_of(990, false).gearbox, BenchGearbox::Slipping);
        assert_eq!(mood_of(989, false).crashes, BenchCrashes::Fired);
        assert_eq!(mood_of(988, false).crashes, BenchCrashes::Struck);
        assert_eq!(mood_of(987, false).crashes, BenchCrashes::Both);
        assert_eq!(mood_of(986, false).crashes, BenchCrashes::AnotherCars);
        let dressed = mood_of(985, false);
        assert_eq!(dressed.past, BenchPast::Dressed);
        assert_eq!(dressed.crashes, BenchCrashes::Fired);
        assert_eq!(mood_of(984, false).alarm, BenchAlarm::Night);
        assert_eq!(mood_of(983, false).alarm, BenchAlarm::Switch);
        assert_eq!(mood_of(982, false).chain, BenchChain::Stretched);
        assert_eq!(mood_of(981, false).terrain, BenchTerrain::Rough);
        assert_eq!(mood_of(980, false).terrain, BenchTerrain::Erased);
        assert_eq!(mood_of(979, false), ordinary);
    }

    /// Every engine the window's catalogue offers is one the model can have:
    /// one it did not know would leave its configuration naming any of them.
    #[test]
    fn every_engine_of_the_catalogue_is_known_to_the_model() {
        let catalogue = include_str!("../../frontend/src/engines.json");
        let table: serde_json::Value = serde_json::from_str(catalogue).unwrap();
        let cars = table["cars"].as_object().unwrap().values();
        let codes: std::collections::BTreeSet<&str> = cars
            .flat_map(|engines| engines.as_array().unwrap())
            .map(|engine| engine[0].as_str().unwrap())
            .collect();
        assert!(codes.len() > 30, "{}", codes.len());
        let strange = |code: &&str| BenchEngine::named(code).is_none();
        assert_eq!(
            codes.into_iter().filter(strange).collect::<Vec<_>>(),
            [""; 0]
        );
    }
}
