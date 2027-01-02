import { invoke } from "@tauri-apps/api/core";
import type {
  AdBlueOffer,
  AdBlueRequest,
  AdBlueSnapshot,
  AdapterSnapshot,
  AdapterVoltageSnapshot,
  AlarmMemoryOffer,
  AlarmMemoryRequest,
  AlarmMemorySnapshot,
  BatteryReadSnapshot,
  BeyondRequest,
  BeyondSnapshot,
  CaptureSnapshot,
  CarIdentificationSnapshot,
  CauseList,
  CauseRequest,
  CcfReadSnapshot,
  ComplaintChoice,
  CarPastRequest,
  CarPastSnapshot,
  CrashRecordOffer,
  CrashRecordRequest,
  CrashRecordSnapshot,
  DtcClearSnapshot,
  FaultCausesList,
  FaultCausesRequest,
  FaultRecordsSnapshot,
  FuelTrimOffer,
  FuelTrimSnapshot,
  GearboxOffer,
  GearboxRequest,
  GearboxSnapshot,
  GearsSnapshot,
  IgnitionSnapshot,
  KeptSession,
  LibraryPart,
  LibrarySnapshot,
  LiveLists,
  LiveListsRequest,
  LiveReadEntryRequest,
  LiveReadSnapshot,
  MileageSurveySnapshot,
  MisfireOffer,
  MisfireSnapshot,
  ModulePassportSnapshot,
  ModuleReadSnapshot,
  ReadableIdentifierSummary,
  RoutineRunRequest,
  RoutineRunSnapshot,
  ServiceProcedureList,
  SessionFileSnapshot,
  SessionHistorySnapshot,
  SessionReportSnapshot,
  StopStartOffer,
  StopStartRequest,
  StopStartSnapshot,
  SubNetworkReadSnapshot,
  TerrainModesOffer,
  TerrainModesRequest,
  TerrainModesSnapshot,
  TimingChainOffer,
  TimingChainRequest,
  TimingChainSnapshot,
  VehicleCatalogueSnapshot,
  VehicleContextInput,
  VehicleSurveySnapshot,
  VinDecodeSnapshot,
} from "./contracts.generated";

/** What the window asks of the core (ADR-0047): every call answers with the core's own words. */
export interface Core {
  data(): Promise<LibrarySnapshot>;
  loadData(path: string): Promise<LibrarySnapshot>;
  pickData(label: string): Promise<string | null>;
  cars(): Promise<VehicleCatalogueSnapshot>;

  /** The copy of the data from our server (ADR-0050): its card is taken first, then what the card names, one by one. */
  takeCard(card: string): Promise<LibraryPart[]>;
  /** What is still to be brought; what was brought and is not what was asked for is refused in a word. */
  takePart(bytes: ArrayBuffer): Promise<LibraryPart[]>;
  openCopy(): Promise<LibrarySnapshot>;
  /** The part a model's car waits for; nothing where it is here, or where the data came as one file. */
  awaitedPart(programme: string): Promise<LibraryPart | null>;
  decode(vin: string): Promise<VinDecodeSnapshot>;

  lookForCable(): Promise<AdapterSnapshot>;
  connect(port: string | null): Promise<AdapterSnapshot>;
  /** The digital model; its engine is told by JLR's code for it, as the catalogue has it. */
  connectModel(scenario: number, lowBattery: boolean, engine: string | null): Promise<AdapterSnapshot>;
  disconnect(): Promise<AdapterSnapshot>;
  voltage(): Promise<AdapterVoltageSnapshot>;
  /** How the car's ignition stands, by its own word (ADR-0063). */
  ignition(context: VehicleContextInput): Promise<IgnitionSnapshot>;

  /** Ask the car for its number (ADR-0049). */
  identify(): Promise<CarIdentificationSnapshot>;
  survey(car: VehicleContextInput): Promise<VehicleSurveySnapshot>;
  startConfiguration(car: VehicleContextInput): Promise<CcfReadSnapshot>;
  configuration(): Promise<CcfReadSnapshot>;
  readCodes(block: string, car: VehicleContextInput): Promise<ModuleReadSnapshot>;
  /** Listen to a line and send nothing. */
  listen(line: string, seconds: number, car: VehicleContextInput): Promise<CaptureSnapshot>;
  startMileage(car: VehicleContextInput): Promise<MileageSurveySnapshot>;
  mileage(): Promise<MileageSurveySnapshot>;
  /** What these blocks keep with their codes: when each was set, how often, under which conditions (ADR-0052). */
  startRecords(car: VehicleContextInput, blocks: string[]): Promise<FaultRecordsSnapshot>;
  records(): Promise<FaultRecordsSnapshot>;
  /** What these blocks' battery monitor keeps (ADR-0030). */
  startBattery(car: VehicleContextInput, blocks: string[]): Promise<BatteryReadSnapshot>;
  battery(): Promise<BatteryReadSnapshot>;
  /** SDD's check of the engine's own stops and starts (ADR-0055): whether this car has one, by the data alone. */
  stopStartOffer(request: StopStartRequest): Promise<StopStartOffer>;
  /** The core repeats its reads and leads its steps until it is over or stopped, and the window looks. */
  startStopStart(request: StopStartRequest): Promise<StopStartSnapshot>;
  stopStart(): Promise<StopStartSnapshot>;
  stopStopStart(): Promise<StopStartSnapshot>;
  /** SDD's check for misfires by cylinder (ADR-0056): whether it has one for this engine, by the data alone. */
  misfireOffer(car: VehicleContextInput): Promise<MisfireOffer>;
  /** The core reads the engine's own counts again and again until it is stopped, and the window looks. */
  startMisfire(car: VehicleContextInput): Promise<MisfireSnapshot>;
  misfire(): Promise<MisfireSnapshot>;
  stopMisfire(): Promise<MisfireSnapshot>;
  /** SDD's check of what the automatic gearbox has learned (ADR-0057): whether it has one for this car, and whether its block answers. */
  gearboxOffer(request: GearboxRequest): Promise<GearboxOffer>;
  /** The core reads and judges; where a clutch has still to learn it leads the drive that teaches it, and the window looks. */
  startGearbox(request: GearboxRequest): Promise<GearboxSnapshot>;
  gearbox(): Promise<GearboxSnapshot>;
  stopGearbox(): Promise<GearboxSnapshot>;
  /** Its other check, of whether every gear engages and holds (ADR-0057, 2026-12-30): whether this car has it, by the data alone. */
  gearsOffer(request: GearboxRequest): Promise<boolean>;
  /** The core counts the seconds of each gear and says what comes next, and the window looks. */
  startGears(request: GearboxRequest): Promise<GearsSnapshot>;
  gears(): Promise<GearsSnapshot>;
  stopGears(): Promise<GearsSnapshot>;
  /** SDD's check of the mixture the engine burns (ADR-0058): whether it has one for this engine, by the data alone. */
  fuelTrimOffer(car: VehicleContextInput): Promise<FuelTrimOffer>;
  /** The core reads what the engine has learned, or measures it at idle and then at speed, and the window looks. */
  startFuelTrim(car: VehicleContextInput): Promise<FuelTrimSnapshot>;
  fuelTrim(): Promise<FuelTrimSnapshot>;
  stopFuelTrim(): Promise<FuelTrimSnapshot>;
  /** SDD's checks of the exhaust fluid (ADR-0059): whether it has them for this car, by the data and by what its engine has said. */
  adblueOffer(request: AdBlueRequest): Promise<AdBlueOffer>;
  /** The core measures what is in the tank; or, on the drive, leads the person until the engine has tried its catalyst. */
  startAdBlue(request: AdBlueRequest, drives: boolean): Promise<AdBlueSnapshot>;
  adblue(): Promise<AdBlueSnapshot>;
  stopAdBlue(): Promise<AdBlueSnapshot>;
  /** SDD's check of the engine's timing chain (ADR-0067): whether it has one for this engine, by the data alone. */
  chainOffer(request: TimingChainRequest): Promise<TimingChainOffer>;
  /** The core waits until the engine is warm and runs, reads two angles out of its block's memory, and the window looks. */
  startChain(request: TimingChainRequest): Promise<TimingChainSnapshot>;
  chain(): Promise<TimingChainSnapshot>;
  stopChain(): Promise<TimingChainSnapshot>;
  /** What the airbags' block remembers of crashes (ADR-0060): whether this car has such a record, by the data and by what the block has said. */
  crashOffer(request: CrashRecordRequest): Promise<CrashRecordOffer>;
  /** The core asks the block for its records, one after another, and the window looks. */
  startCrashes(request: CrashRecordRequest): Promise<CrashRecordSnapshot>;
  crashes(): Promise<CrashRecordSnapshot>;
  /** What the body's block remembers of the alarm (ADR-0065): whether this car has such a memory, by the data and by what the block has said. */
  alarmOffer(request: AlarmMemoryRequest): Promise<AlarmMemoryOffer>;
  /** The core asks the block for it, and the window looks. */
  startAlarm(request: AlarmMemoryRequest): Promise<AlarmMemorySnapshot>;
  alarm(): Promise<AlarmMemorySnapshot>;
  /** How far and how long the car was driven in each of its modes for rough ground (ADR-0068): whether a block of this car counts them, by the data and by what it has said. */
  terrainOffer(request: TerrainModesRequest): Promise<TerrainModesOffer>;
  /** The core asks the block for its counters, and the window looks. */
  startTerrain(request: TerrainModesRequest): Promise<TerrainModesSnapshot>;
  terrain(): Promise<TerrainModesSnapshot>;
  /** What the car's blocks remember of its past, and whose car each says it is of (ADR-0062): asked for the report before buying. */
  startPast(request: CarPastRequest): Promise<CarPastSnapshot>;
  past(): Promise<CarPastSnapshot>;
  /** What these blocks say they are, against JLR's catalogue (ADR-0027, ADR-0033). */
  startPassports(car: VehicleContextInput, blocks: string[]): Promise<ModulePassportSnapshot>;
  passports(): Promise<ModulePassportSnapshot>;
  /** The live values (ADR-0022): the core repeats the reads until stopped, and the window looks. */
  startLive(car: VehicleContextInput, entries: LiveReadEntryRequest[]): Promise<LiveReadSnapshot>;
  live(): Promise<LiveReadSnapshot>;
  stopLive(): Promise<LiveReadSnapshot>;
  /** What a block knows beyond its list (ADR-0064): the core asks it once for each number, in turn with the live reading, and the window looks. */
  startBeyond(request: BeyondRequest): Promise<BeyondSnapshot>;
  beyond(): Promise<BeyondSnapshot>;
  /** SDD's general list (ADR-0044), offered behind the search for every block. */
  general(): Promise<ReadableIdentifierSummary[]>;
  /** The parameters' names in our words (ADR-0025). */
  names(language: "ukr" | "rus"): Promise<Record<string, string>>;
  /** The car's sessions this computer kept, by the number the car gave (ADR-0049). */
  history(vin: string | null): Promise<SessionHistorySnapshot>;
  /** Every car's sessions this computer kept, their codes bare; one of them whole, or nothing where its file is gone (Professional). */
  everySession(): Promise<SessionHistorySnapshot>;
  keptSession(started: number): Promise<KeptSession | null>;
  /** The person shows a session's file, carried here from another computer; what it holds, read where it lies and not kept here. */
  pickSession(label: string): Promise<string | null>;
  sessionFile(path: string): Promise<SessionFileSnapshot>;

  /** SDD's service procedures of the car, whole and in words, to be read (ADR-0051): nothing is asked of the car. */
  procedures(car: VehicleContextInput): Promise<ServiceProcedureList>;
  /** What the driver may complain of on this car, and what to look at first because of it (ADR-0053): nothing is asked of the car. */
  complaints(request: CauseRequest): Promise<ComplaintChoice>;
  causes(request: CauseRequest): Promise<CauseList>;
  /** What may be wrong where the car keeps these codes (ADR-0054): nothing is asked of the car. */
  faultCauses(request: FaultCausesRequest): Promise<FaultCausesList>;
  /** What may be read of these blocks on this car, and what of it goes with each of their codes (ADR-0061). Nothing is asked of the car. */
  liveLists(request: LiveListsRequest): Promise<LiveLists>;

  /** The consent of ADR-0036: on for one operation a person has confirmed. */
  consent(given: boolean): Promise<SessionReportSnapshot>;
  /** `link` is the link of the read the person saw: the core sends nothing once the cable is on another (2026-12-22). */
  clearCodes(block: string, car: VehicleContextInput, link: number): Promise<DtcClearSnapshot>;
  /** A self test or a reset (ADR-0036, step 2), under the consent of the operation the person confirmed. */
  startRoutine(request: RoutineRunRequest): Promise<RoutineRunSnapshot>;
  routine(): Promise<RoutineRunSnapshot>;
  stopRoutine(): Promise<RoutineRunSnapshot>;
  startBehindGateway(subNetwork: string, car: VehicleContextInput): Promise<SubNetworkReadSnapshot>;
  behindGateway(): Promise<SubNetworkReadSnapshot>;
  finishBehindGateway(): Promise<SubNetworkReadSnapshot>;

  /** Another car, or the model instead of one: what was read of the last one goes. */
  beginSession(): Promise<void>;
  /** A new session for the car that has just named itself: the asking that found its number opens it. */
  beginSessionForNamedCar(): Promise<void>;
  /** The session's own copy on this computer; nothing for the model. */
  keepSession(): Promise<string | null>;
  /**
   * The session's file where the person chooses, to be sent to us: its path, or nothing where the choice was cancelled. A crash
   * the airbags' block remembers goes along only where the person says so (ADR-0060).
   */
  saveSession(label: string, withCrashes: boolean): Promise<string | null>;
}

export const core: Core = {
  data: () => invoke("get_data_library"),
  loadData: (directory) => invoke("load_data_library", { directory }),
  pickData: (label) => invoke("pick_library", { label }),
  cars: () => invoke("get_vehicle_catalogue"),
  takeCard: (card) => invoke("take_library_card", { card }),
  takePart: (bytes) => invoke("take_library_part", bytes),
  openCopy: () => invoke("open_library_copy"),
  awaitedPart: (programme) => invoke("awaited_library_part", { programme }),
  decode: (vin) => invoke("decode_vin", { vin }),
  lookForCable: () => invoke("discover_adapters"),
  connect: (port) => invoke("connect_adapter", { port }),
  connectModel: (scenario, lowBattery, engine) => invoke("connect_model", { scenario, lowBattery, engine }),
  disconnect: () => invoke("disconnect_adapter"),
  voltage: () => invoke("read_adapter_voltage"),
  ignition: (context) => invoke("read_ignition", { context }),
  identify: () => invoke("identify_vehicle"),
  survey: (context) => invoke("survey_vehicle", { context }),
  startConfiguration: (context) => invoke("start_ccf_read", { request: { context } }),
  configuration: () => invoke("get_ccf_state"),
  readCodes: (ecuFamily, context) =>
    invoke("read_module", { request: { ecuFamily, kind: "FAULT_CODES", identifier: null, context } }),
  listen: (routeId, seconds, context) => invoke("capture_bus", { routeId, seconds, context }),
  startMileage: (context) => invoke("start_mileage_survey", { request: { context } }),
  mileage: () => invoke("get_mileage_state"),
  startRecords: (context, ecuFamilies) => invoke("start_fault_records", { request: { context, ecuFamilies } }),
  records: () => invoke("get_fault_records_state"),
  startBattery: (context, ecuFamilies) => invoke("start_battery_read", { request: { context, ecuFamilies } }),
  battery: () => invoke("get_battery_state"),
  stopStartOffer: (request) => invoke("stop_start_offer", { request }),
  startStopStart: (request) => invoke("start_stop_start", { request }),
  stopStart: () => invoke("get_stop_start_state"),
  stopStopStart: () => invoke("stop_stop_start"),
  misfireOffer: (context) => invoke("misfire_offer", { context }),
  startMisfire: (context) => invoke("start_misfire_check", { context }),
  misfire: () => invoke("get_misfire_state"),
  stopMisfire: () => invoke("stop_misfire_check"),
  gearboxOffer: (request) => invoke("gearbox_offer", { request }),
  startGearbox: (request) => invoke("start_gearbox_check", { request }),
  gearbox: () => invoke("get_gearbox_state"),
  stopGearbox: () => invoke("stop_gearbox_check"),
  gearsOffer: (request) => invoke("gears_offer", { request }),
  startGears: (request) => invoke("start_gears_check", { request }),
  gears: () => invoke("get_gears_state"),
  stopGears: () => invoke("stop_gears_check"),
  fuelTrimOffer: (context) => invoke("fuel_trim_offer", { context }),
  startFuelTrim: (context) => invoke("start_fuel_trim_check", { context }),
  fuelTrim: () => invoke("get_fuel_trim_state"),
  stopFuelTrim: () => invoke("stop_fuel_trim_check"),
  adblueOffer: (request) => invoke("adblue_offer", { request }),
  startAdBlue: (request, drives) => invoke("start_adblue_check", { request, drives }),
  adblue: () => invoke("get_adblue_state"),
  stopAdBlue: () => invoke("stop_adblue_check"),
  chainOffer: (request) => invoke("timing_chain_offer", { request }),
  startChain: (request) => invoke("start_timing_chain_check", { request }),
  chain: () => invoke("get_timing_chain_state"),
  stopChain: () => invoke("stop_timing_chain_check"),
  crashOffer: (request) => invoke("crash_record_offer", { request }),
  startCrashes: (request) => invoke("start_crash_record_read", { request }),
  crashes: () => invoke("get_crash_record_state"),
  alarmOffer: (request) => invoke("alarm_memory_offer", { request }),
  startAlarm: (request) => invoke("start_alarm_memory_read", { request }),
  alarm: () => invoke("get_alarm_memory_state"),
  terrainOffer: (request) => invoke("terrain_modes_offer", { request }),
  startTerrain: (request) => invoke("start_terrain_modes_read", { request }),
  terrain: () => invoke("get_terrain_modes_state"),
  startPast: (request) => invoke("start_car_past_read", { request }),
  past: () => invoke("get_car_past_state"),
  startPassports: (context, ecuFamilies) => invoke("start_module_passport", { request: { context, ecuFamilies } }),
  passports: () => invoke("get_passport_state"),
  startLive: (context, entries) => invoke("start_live_read", { request: { entries, context } }),
  live: () => invoke("get_live_read_state"),
  stopLive: () => invoke("stop_live_read"),
  startBeyond: (request) => invoke("start_beyond_read", { request }),
  beyond: () => invoke("get_beyond_state"),
  general: () => invoke("get_generic_identifiers"),
  names: (language) => invoke("get_parameter_names", { language }),
  history: (vin) => invoke("get_session_history", { vin }),
  everySession: () => invoke("get_every_session"),
  keptSession: (started) => invoke("get_kept_session", { started }),
  pickSession: (label) => invoke("pick_session_file", { label }),
  sessionFile: (path) => invoke("open_session_file", { path }),
  procedures: (context) => invoke("service_procedures", { context }),
  complaints: (request) => invoke("complaints", { request }),
  causes: (request) => invoke("causes", { request }),
  faultCauses: (request) => invoke("fault_causes", { request }),
  liveLists: (request) => invoke("live_lists", { request }),
  consent: (on) => invoke("set_service_mode", { on }),
  clearCodes: (ecuFamily, context, link) => invoke("clear_dtcs", { request: { ecuFamily, context, link } }),
  startRoutine: (request) => invoke("start_routine_run", { request }),
  routine: () => invoke("get_routine_run_state"),
  stopRoutine: () => invoke("stop_routine_run"),
  startBehindGateway: (subNetwork, context) => invoke("start_sub_network_read", { request: { subNetwork, context } }),
  behindGateway: () => invoke("get_sub_network_state"),
  finishBehindGateway: () => invoke("finish_sub_network_read"),
  beginSession: () => invoke("begin_session"),
  beginSessionForNamedCar: () => invoke("begin_session_for_named_car"),
  keepSession: () => invoke("autosave_session_report"),
  saveSession: (label, withCrashes) => invoke("save_session_file", { label, withCrashes }),
};
