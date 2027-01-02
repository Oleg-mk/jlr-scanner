import type {
  AdBlueOffer,
  AdBlueRequest,
  AdBlueRoad,
  AdBlueSnapshot,
  AcceptedOperationSummary,
  AdapterErrorCode,
  AdapterSnapshot,
  AdapterVoltageSnapshot,
  AlarmCause,
  AlarmEvent,
  AlarmMemory,
  AlarmMemoryOffer,
  AlarmMemoryRequest,
  AlarmMemorySnapshot,
  BatteryReadSnapshot,
  BeyondSnapshot,
  BatteryReading,
  CarIdentificationSnapshot,
  CatalogueComparison,
  CauseAdvice,
  CauseList,
  CauseRequest,
  CcfReadSnapshot,
  CcfReading,
  ComplaintChoice,
  ComplaintSummary,
  ConfigurationPresence,
  CarPastRequest,
  CarPastSnapshot,
  Crash,
  CrashRecordOffer,
  CrashRecordRequest,
  CrashRecords,
  CrashRecordSnapshot,
  CylinderReading,
  DtcClearSnapshot,
  DtcSummary,
  FaultCausesList,
  FaultCausesRequest,
  FaultMoment,
  FaultRecords,
  FaultRecordsSnapshot,
  FuelTrimLimits,
  FuelTrimMark,
  FuelTrimOffer,
  FuelTrimRow,
  FuelTrimSnapshot,
  FuelTrimValue,
  GearboxClutch,
  GearboxOffer,
  CheckReading,
  GearboxRequest,
  GearboxSnapshot,
  GearboxValue,
  GearsPlace,
  GearsSnapshot,
  IgnitionPosition,
  KeptSession,
  LibraryEdition,
  LibraryPart,
  LibrarySnapshot,
  LiveLists,
  LiveListsRequest,
  LiveReadEntryRequest,
  LiveReadSnapshot,
  LiveReadState,
  LiveReadValue,
  MileageSurveySnapshot,
  MisfireOffer,
  MisfireSnapshot,
  ModulePassportSnapshot,
  ModuleReadSnapshot,
  ModuleSurveyEntry,
  PassportReading,
  ProcedureStepBy,
  ProcedureStepKind,
  ProcedureStepSummary,
  ProcedureWording,
  ReadableIdentifierSummary,
  RouteSummary,
  RoutineRunPlan,
  RoutineRunRequest,
  RoutineRunSnapshot,
  ServiceProcedureList,
  ServiceProcedureSummary,
  SessionFileSnapshot,
  SessionHistorySnapshot,
  StopStartLine,
  StopStartOffer,
  StopStartReading,
  StopStartRequest,
  StopStartSnapshot,
  SubNetworkModuleRead,
  SubNetworkReadSnapshot,
  TerrainMode,
  TerrainModeDriven,
  TerrainModes,
  TerrainModesOffer,
  TerrainModesRequest,
  TerrainModesSnapshot,
  TimingChainOffer,
  TimingChainRequest,
  TimingChainSnapshot,
  VehicleContextInput,
  VinDecodeSnapshot,
} from "../contracts.generated";
import { Refused, type Cloud, type Refusal } from "../cloud";
import type { Core } from "../core";

/** A core for the tests: a Discovery 4 of five blocks, a telephone behind a gateway, and a person's hands on all of it. */

export const VIN = "SALLAAA43AA000000";
/** Another car of the same model: its own number. */
export const OTHER = "SALLAAA43AA000009";

const reached: RouteSummary = { status: "REACHABLE", reasons: [] };
const away: RouteSummary = { status: "NOT_APPLICABLE", reasons: [] };

export function block(id: string, more: Partial<ModuleSurveyEntry> = {}): ModuleSurveyEntry {
  return {
    ecuFamily: id,
    name: id,
    names: {},
    applicability: "APPLICABLE",
    logicalNetwork: "CAN_HS",
    requestId: "0x700",
    responseId: "0x708",
    backendRoute: "hs-can",
    pins: "6/14",
    bitrateBps: 500_000,
    protocol: "ISO14229",
    routeValidation: "SOURCE_BACKED",
    identifierRead: reached,
    dtcRead: reached,
    readableIdentifiers: [],
    selfTests: [],
    fitment: "mandatory",
    ...more,
  };
}

export const code = (name: string, status = "09", more: Partial<DtcSummary> = {}): DtcSummary => ({
  code: name.split("-")[0],
  failureType: name.split("-")[1] ?? "00",
  status,
  description: `${name} in English`,
  descriptionScope: null,
  failureTypeText: null,
  failureTypeTexts: {},
  descriptionTexts: {},
  descriptionDataTexts: {},
  help: [],
  helpTexts: {},
  helpNote: null,
  helpPending: false,
  ...more,
});

/** What a block kept with a code: its first and its last time, so many kilometres ago on a car of 150 134. */
export const kept = (ecuFamily: string, name: string, firstAgo: number | null, lastAgo: number | null, more: Partial<FaultRecords> = {}): FaultRecords => {
  const moment = (ago: number | null): FaultMoment | null =>
    ago === null ? null : { kilometres: 150_134 - ago, kilometresAgo: ago, atUnixMs: null, readings: [] };
  return {
    ecuFamily,
    code: name.split("-")[0],
    failureType: name.split("-")[1] ?? "00",
    first: moment(firstAgo),
    last: moment(lastAgo),
    counters: null,
    event: null,
    ...more,
  };
};

/** A session with the words its codes have in its own car's data. */
const worded = (one: KeptSession): KeptSession => ({ ...one, codes: one.codes.map((its) => ({ ...its, dtc: { ...its.dtc, description: `The words of ${its.dtc.code}` } })) });

/** A session this computer kept of a car, as the list of every car's has it: whose it is, and its codes bare. */
export const keptOf = (began: Date, vin: string | null, marker: string, codes: Array<[block: string, code: string]>, more: Partial<KeptSession> = {}): KeptSession => ({
  startedUnixMs: began.getTime(),
  car: {
    vin,
    modelYear: vin === null ? null : 2000 + Number(marker.slice(2)),
    vehicle: { vehicleProgram: "L319", modelYear: 2000 + Number(marker.slice(2)), powertrain: "V6DIESEL", variant: "3L", market: null, yearBreakpoint: marker },
  },
  answered: ["ABS", "PCM"],
  silent: [],
  untold: [],
  behindGateway: [],
  notRead: [],
  codes: codes.map(([ecuFamily, name]) => ({ ecuFamily, dtc: code(name, "09", { description: null }), late: false, kept: null })),
  cleared: [],
  unansweredClears: [],
  checkMillivolts: 12_400,
  runningMillivolts: null,
  mileage: kilometres({ ABS: 149_000, PCM: 149_000 }).readings,
  gateways: [],
  liveRead: false,
  mayBeGateway: [],
  stopStart: null, misfire: null, gearbox: null, gears: null, fuelTrim: null, adblue: null, timingChain: null, crashRecords: null, alarmMemory: null, terrainModes: null,
  writtenBy: "ProwlOne DX 2.2.10",
  ...more,
});

export const read = (id: string, more: Partial<ModuleReadSnapshot> = {}): ModuleReadSnapshot => ({
  // The link the read was made over: the test car's cable has the one link.
  link: 1,
  state: "SUCCEEDED",
  ecuFamily: id,
  operation: "Read fault codes",
  routeId: "hs-can",
  routeValidation: "SOURCE_BACKED",
  requestHex: "19 02 FF",
  responder: "0x708",
  rawResponseHex: "59 02 FF",
  dataHex: null,
  parameters: [],
  dtcs: [],
  negativeResponse: null,
  pendingResponses: 0,
  requestReachedBus: true,
  error: null,
  reportAvailable: true,
  ...more,
});

const failed = (category: "NO_RESPONSE_FROM_ECU" | "ADAPTER_NOT_FOUND" | "INTERNAL_FAILURE") => ({
  category,
  message: category,
  technicalDetails: null,
  stage: "COMPLETED" as const,
});
export const silent = (id: string): ModuleReadSnapshot =>
  read(id, { state: "FAILED", responder: null, rawResponseHex: null, error: failed("NO_RESPONSE_FROM_ECU") });
export const gone = (id: string): ModuleReadSnapshot =>
  read(id, { state: "FAILED", responder: null, rawResponseHex: null, error: failed("ADAPTER_NOT_FOUND") });
export const broken = (id: string): ModuleReadSnapshot =>
  read(id, { state: "FAILED", responder: null, rawResponseHex: null, error: failed("INTERNAL_FAILURE") });

const adapter = (state: AdapterSnapshot["state"], trouble?: AdapterErrorCode): AdapterSnapshot => ({
  state,
  // As the core: a cable that was pulled out is found no more, and where the look itself failed the last one found is kept.
  adapters: state === "NO_ADAPTER" || trouble === "ADAPTER_DISCONNECTED" ? [] : [{ port: "COM7" } as AdapterSnapshot["adapters"][number]],
  selectedAdapterPort: state === "NO_ADAPTER" ? null : "COM7",
  adapter: null,
  boardCommunication: "PENDING",
  capabilities: [],
  selectionRequired: false,
  error: trouble === undefined ? null : { code: trouble, message: trouble, technicalDetails: null },
  vehicleMessage: "",
});

const library = (state: LibrarySnapshot["state"], directory: string | null, edition: LibraryEdition): LibrarySnapshot => ({
  state,
  directory,
  manifestsLoaded: 1,
  manifestsFailed: 0,
  sources: 1,
  records: 1,
  failures: [],
  message: state,
  issue:
    state === "LOADED"
      ? { issuedTo: "T", issuedOn: "2026-12-25", issueCode: "0000-0000", validUntil: "2027-01-25", daysLeft: 30, issuer: "ProwlOne", edition, integrity: "MATCHES" }
      : null,
});

export const CONFIGURATION: CcfReadSnapshot = {
  state: "FINISHED",
  scheme: "did",
  masterModule: "BCM",
  reads: [
    {
      ecuFamily: "BCM",
      role: "sync",
      identifier: "0xEE00",
      blocks: ["CCF"],
      state: "SUCCEEDED",
      bytes: 22,
      routeValidation: "SOURCE_BACKED",
      rawResponseHex: null,
      negativeResponse: null,
      reason: null,
    },
  ],
  readings: [],
  differences: [],
  presence: [],
  planned: 1,
  asked: 1,
  answered: 1,
  hidden: 0,
  routeValidation: "SOURCE_BACKED",
  error: null,
  reportAvailable: true,
};

/** One parameter of the configuration as the core gives it: SDD's English and Russian texts. */
export const setting = (parameter: string, title: [string, string], value: [string, string] | null, more: Partial<CcfReading> = {}): CcfReading => ({
  ecuFamily: "BCM",
  role: "sync",
  block: "CCF_DATA_1",
  parameter,
  group: "AUDIO",
  groupTitleEn: "Audio player",
  groupTitleRu: "Проигрыватель",
  titleEn: title[0],
  titleRu: title[1],
  kind: "ENUM",
  display: true,
  scope: "",
  valueEn: value?.[0] ?? null,
  valueRu: value?.[1] ?? null,
  optionName: value === null ? null : parameter + "_OPTION",
  optionCode: null,
  raw: 1,
  hex: "01",
  note: null,
  ...more,
});

const MILEAGE: MileageSurveySnapshot = {
  state: "FINISHED",
  readings: [],
  planned: 0,
  asked: 0,
  answered: 0,
  highest: null,
  highestModule: null,
  unit: null,
  routeValidation: "SOURCE_BACKED",
  error: null,
  reportAvailable: false,
};

export const kilometres = (held: Record<string, number>): MileageSurveySnapshot => ({
  ...MILEAGE,
  readings: Object.entries(held).map(([ecuFamily, number]) => ({
    ecuFamily,
    identifier: "0xDD01",
    parameter: "Total distance",
    kind: "CURRENT",
    state: "SUCCEEDED",
    value: String(number),
    unit: "km",
    number,
    raw: number,
    difference: 0,
    routeId: "hs-can",
    routeValidation: "SOURCE_BACKED",
    rawResponseHex: null,
    negativeResponse: null,
    note: null,
    reason: null,
  })),
});

/** One value of the battery monitor, as the core gives it. */
export const charge = (ecuFamily: string, identifier: string, value: string | null, more: Partial<BatteryReading> = {}): BatteryReading => ({
  ecuFamily,
  identifier,
  parameter: "Vehicle battery state of charge - Estimated",
  role: "CHARGE",
  headline: true,
  state: "SUCCEEDED",
  value,
  unit: "pct",
  routeId: "hs-can",
  routeValidation: "SOURCE_BACKED",
  rawResponseHex: null,
  negativeResponse: null,
  note: null,
  reason: null,
  ...more,
});

/** What one block says it is on one identifier, as the core gives it. */
export const part = (ecuFamily: string, identifier: string, value: string | null, more: Partial<PassportReading> = {}): PassportReading => ({
  ecuFamily,
  identifier,
  parameter: identifier === "0xF188" ? "Software part number" : "Assembly part number",
  state: "SUCCEEDED",
  value,
  routeId: "hs-can",
  routeValidation: "SOURCE_BACKED",
  rawResponseHex: null,
  negativeResponse: null,
  note: null,
  reason: null,
  catalogue: null,
  ...more,
});

export const compared = (state: string, expected: string, partType: string): CatalogueComparison => ({
  state,
  expected,
  partType,
  assembly: null,
  dated: "2016-01-01",
});

export const passportRead = (readings: PassportReading[], assemblies: Record<string, string[]> = {}): ModulePassportSnapshot => ({
  state: "FINISHED",
  readings,
  assemblies,
  planned: readings.length,
  asked: readings.length,
  answered: readings.length,
  modules: 2,
  routeValidation: "SOURCE_BACKED",
  error: null,
  reportAvailable: true,
});

export const batteryRead = (readings: BatteryReading[]): BatteryReadSnapshot => ({
  state: "FINISHED",
  readings,
  planned: readings.length,
  asked: readings.length,
  answered: readings.length,
  modules: 1,
  routeValidation: "SOURCE_BACKED",
  readUnixMs: 0,
  sddLowVoltageMaxMv: 0,
  refused: [],
  error: null,
  reportAvailable: true,
});

export const named = (vin: string | null, vehicle: VehicleContextInput | null): CarIdentificationSnapshot => ({
  state: "FINISHED",
  planned: 10,
  asks: [],
  vin,
  decoded:
    vin === null
      ? null
      : {
          vin,
          valid: true,
          message: "",
          decodeModel: 1,
          candidates: [1],
          program: vehicle?.vehicleProgram ?? null,
          modelYear: vehicle === null ? null : 2011,
          attributes: [{ name: "Engine", value: "508PN - V8 5.0 NA Petrol" }],
          tableVersion: null,
          suggestedPowertrain: "V8NA",
          suggestedVariant: null,
        },
  vehicle,
  synthetic: false,
  error: vin === null ? failed("NO_RESPONSE_FROM_ECU") : null,
});

export const DISCOVERY: VehicleContextInput = {
  vehicleProgram: "L319",
  modelYear: 2010,
  powertrain: "V8NA",
  variant: null,
  market: null,
  yearBreakpoint: "MY10",
};

export const BLOCKS: ModuleSurveyEntry[] = [
  block("TEL", {
    logicalNetwork: "SUB_MOST",
    backendRoute: null,
    dtcRead: away,
    fitment: "optional",
    gateway: {
      mainNet: "CAN_MS",
      subNet: "SUB_MOST",
      module: "FCDIM",
      accessMethod: "ROUTINE_CONTROL",
      layout: null,
      gatewayFamily: "FCDIM",
      nodeAddress: "0x0181",
    },
  }),
  block("ABS"),
  // The block that keeps the battery's values, as the data name them; what it measures, and what it is;
  // its self test, the oil's counter, a learned value of Pro, and one engine's reset.
  block("PCM", {
    selfTests: [
      {
        testId: "202",
        name: "On-demand self test",
        timeMs: 30_000,
        timeoutMs: 60_000,
        description: [],
        descriptionTexts: {},
        modelYears: [],
        run: plan(),
        withheld: null,
        safetyClass: "SERVICE_ROUTINE",
      },
    ],
    acceptedOperations: [
      routineOf("0x4013", "Oil change reset", "COUNTER", plan({ before: ["IGNITION_ON"], after: ["IGNITION_OFF", "WAIT_TEN_SECONDS", "IGNITION_ON", "READ_CODES"], occasions: ["OIL_CHANGED"] })),
      routineOf("0x0402", "Clear Adaptations", "LEARNED_VALUES", plan()),
      routineOf("0x400D", "Reset DPF pressure sensor adaptation value", "LEARNED_VALUES", null, "ENGINE_NOT_STATED"),
      routineOf("0x4024", "Reset injector pilot correction learning", "LEARNED_VALUES", null, "PROTECTED_ACCESS"),
      routineOf("0x4064", "Service interval reset", "COUNTER", null, "PROTECTED_ACCESS"),
    ],
    readableIdentifiers: [
      { identifier: "0x4028", parameters: ["Vehicle battery state of charge - Estimated"], units: ["pct"] },
      { identifier: "0xDD01", parameters: ["Total distance"], units: ["km"], qualification: "vehicle" },
      { identifier: "0x1E1C", parameters: ["Engine control module voltage"], units: ["V"] },
      { identifier: "0xF111", parameters: ["Part number"], passport: true },
    ],
  }),
  block("RLM", { fitment: "optional" }),
  block("VIM", { wake: { module: "BCM", method: "VIM_CONNECT_01" } }),
];

/** How SDD runs a routine, as the core hands it over. */
export function plan(more: Partial<RoutineRunPlan> = {}): RoutineRunPlan {
  return { session: "03", timeMs: 5_000, startOption: null, results: null, before: [], after: [], occasions: [], ...more };
}

function routineOf(identifier: string, name: string, line: string, run: RoutineRunPlan | null, withheld: AcceptedOperationSummary["withheld"] = null): AcceptedOperationSummary {
  return {
    kind: "ROUTINE",
    identifier,
    name,
    service: "0x31",
    sessions: ["03"],
    security: null,
    runnable: run === null ? null : line,
    lineKind: line,
    otherNames: [],
    run,
    withheld,
    maxRunTime: null,
    restartWhileRunning: null,
    safetyClass: "SERVICE_ROUTINE",
  };
}

/** SDD's general list: the standard engine parameters, and one more. */
export const GENERAL: ReadableIdentifierSummary[] = [
  { identifier: "0xF40C", parameters: ["Engine speed"], units: ["rpm"], qualification: "generic" },
  { identifier: "0xF40D", parameters: ["Vehicle speed"], units: ["kph"], qualification: "generic" },
  { identifier: "0xF405", parameters: ["Engine coolant temperature"], units: ["degC"], qualification: "generic" },
  { identifier: "0xF404", parameters: ["Calculated load value"], units: ["pct"], qualification: "generic" },
  { identifier: "0x0301", parameters: ["Ambient air temperature"], units: ["degC"], qualification: "generic" },
];

/** What a block answers an identifier with, by step: a number that moves, or a state. */
export interface Reading {
  name: string;
  unit: string | null;
  value: (step: number) => string;
  state?: string;
}
export const READINGS: Record<string, Reading[]> = {
  "0xF40C": [{ name: "Engine speed", unit: "rpm", value: (step) => String(750 + step * 10) }],
  "0xF40D": [{ name: "Vehicle speed", unit: "kph", value: (step) => String(step) }],
  "0xF405": [{ name: "Engine coolant temperature", unit: "degC", value: (step) => (89 + step / 2).toFixed(1) }],
  "0xF404": [{ name: "Calculated load value", unit: "pct", value: () => "21" }],
  "0x4028": [{ name: "Vehicle battery state of charge - Estimated", unit: "pct", value: () => "81" }],
  "0xDD01": [{ name: "Total distance", unit: "km", value: () => "150134" }],
  "0x1E1C": [{ name: "Engine control module voltage", unit: "V", value: () => "13.90" }],
  "0x0301": [{ name: "Ambient air temperature", unit: "degC", value: () => "1", state: "On" }],
  // Made up here: a pressure, and the inputs of a switch in one answer.
  "0x0A01": [{ name: "Rail pressure", unit: "kPa", value: (step) => (182 + step / 10).toFixed(1) }],
  "0x0A02": ["Apply", "Release", "Hold"].map((name, at) => ({ name: `Switch inputs  -  ${name}`, unit: null, value: () => String(at === 0 ? 1 : 0), state: at === 0 ? "Yes" : "No" })),
};

export const behind = (ecuFamily: string, outcome: SubNetworkModuleRead["outcome"], dtcs: DtcSummary[] = []): SubNetworkModuleRead => ({
  ecuFamily,
  gateway: "FCDIM",
  nodeAddress: "0x0181",
  outcome,
  refusal: null,
  // As the core tells them apart: the block's own part number and the gateway's, different.
  partNumber: `${ecuFamily}-PART`,
  gatewayPartNumber: "FCDIM-PART",
  toldApart: true,
  read: read(ecuFamily, { dtcs }),
});

const through = (state: SubNetworkReadSnapshot["state"], modules: SubNetworkModuleRead[]): SubNetworkReadSnapshot => ({
  state,
  subNetwork: "SUB_MOST",
  operation: "SUB_NETWORK_READ",
  safetyClass: "SERVICE_ROUTINE",
  routeValidation: "SOURCE_BACKED",
  planned: 1,
  asked: modules.length,
  answered: modules.length,
  current: null,
  modules,
  error: null,
  reportAvailable: true,
});

/** Our server for the tests: one code, what it opens, and what was asked. */
export const CODE = "K7QF-9M2T-XR4D-80HV";
export interface Sky {
  /** Nothing answers, or the code's time is over: whatever is asked, this is why it does not come. */
  refuses?: Refusal;
  models: string[] | null;
}
export function sky(more: Partial<Sky> = {}): { cloud: Cloud; asked: string[]; set: (more: Partial<Sky>) => void } {
  let now: Sky = { models: ["L319"], ...more };
  const asked: string[] = [];
  const answer = <T,>(what: string, give: () => T): Promise<T> => {
    asked.push(what);
    return Promise.resolve().then(() => {
      if (now.refuses !== undefined) throw new Refused(now.refuses, now.refuses === "model" ? now.models : null);
      return give();
    });
  };
  return {
    asked,
    cloud: {
      card: (code) => answer(`card ${code}`, () => ({ card: "{}", models: now.models })),
      part: (_, sha256) => answer(`part ${sha256}`, () => new TextEncoder().encode(sha256).buffer as ArrayBuffer),
    },
    set: (next) => {
      now = { ...now, ...next };
    },
  };
}

/** A sentence of a service procedure, made up here, in the three languages. */
export const line = (ukr: string, eng: string, rus: string): ProcedureWording => ({ ukr, eng, rus });

/** One step of a service procedure, made up here. */
export const step = (by: ProcedureStepBy, kind: ProcedureStepKind, more: Partial<ProcedureStepSummary> = {}): ProcedureStepSummary => ({
  by,
  kind,
  ecuFamily: null,
  seconds: null,
  volts: null,
  protected: false,
  routine: null,
  text: [],
  options: [],
  ...more,
});

/** A service procedure, made up here. */
export const whole = (id: string, title: ProcedureWording, more: Partial<ServiceProcedureSummary> = {}): ServiceProcedureSummary => ({
  id,
  title,
  group: line("Гальма", "Brakes", "Тормоза"),
  ecuFamilies: ["ABS"],
  length: 1,
  why: [],
  steps: [step("YOU", "IGNITION_ON")],
  fails: [],
  manyFails: false,
  ...more,
});

const presence = (ecuFamily: string, verdict: ConfigurationPresence["verdict"]): ConfigurationPresence => ({
  ecuFamily,
  verdict,
  causes: [],
});

/** One complaint of the list, with the car's codes that concern it by their places. */
export const complaint = (id: string, phrase: ProcedureWording, codes: number[] = [], byCode = codes.length > 0): ComplaintSummary => ({ id, phrase, codes, byCode });

/** One thing to look at. */
export const advice = (kind: CauseAdvice["kind"], turn: CauseAdvice["turn"], more: Partial<CauseAdvice> = {}): CauseAdvice => ({
  kind,
  turn,
  title: null,
  number: null,
  codes: [],
  procedure: null,
  selfTest: null,
  page: null,
  protected: false,
  ...more,
});

export const causes = (list: CauseAdvice[], more: Partial<CauseList> = {}): CauseList => ({
  codes: [],
  advice: list,
  notDone: [],
  waitingForEngine: 0,
  byConfiguration: false,
  ...more,
});

/** A condition of the stop-start check, and a switch or a system that may ask for the engine to run. */
export const condition = (id: string, name: ProcedureWording, value: number | null, unit: string, min: number, max: number, more: Partial<StopStartReading> = {}): StopStartReading => ({
  id,
  name,
  value,
  unit,
  min,
  max,
  need: "WITHIN",
  mark: "GOOD",
  ...more,
});
export const lamp = (id: string, byDriver: boolean, name: ProcedureWording, says: ProcedureWording, more: Partial<StopStartLine> = {}): StopStartLine => ({
  id,
  byDriver,
  name,
  says: [says],
  mark: "GOOD",
  ...more,
});
export const FREE = line("не заважає", "not in the way", "не мешает");
/** The check as it stands at one look: an automatic car stands with its engine running, and nothing is in the way. */
export const trial = (more: Partial<StopStartSnapshot> = {}): StopStartSnapshot => ({
  state: "RUNNING",
  stage: "STANDING",
  verdict: null,
  automatic: true,
  readings: [
    condition("1", line("Надворі", "Outside", "Снаружи"), 21, "degC", 0, 40),
    condition("4", line("Оберти", "Engine speed", "Обороты"), 640, "rpm", 550, 1900),
    condition("6", line("Швидкість", "Road speed", "Скорость"), 0, "kph", 16, 80, { need: "ABOVE", mark: "WAITING" }),
    condition("16", line("Заряд батареї", "Battery charge", "Заряд батареи"), 72, "pct", 59, 100),
  ],
  lines: [
    lamp("button", true, line("Кнопка стоп-старт", "Stop-start button", "Кнопка стоп-старт"), line("увімкнено", "on", "включено")),
    lamp("climate", true, line("Клімат-контроль", "Climate control", "Климат-контроль"), FREE),
    lamp("supply", false, line("Живлення", "Power supply", "Питание"), FREE),
  ],
  hindrances: [],
  inTheWay: 0,
  speedNeeded: 16,
  topSpeed: null,
  standLimitMs: 10_000,
  stoodMs: null,
  stoppedAfterMs: null,
  restedMs: null,
  routeValidation: "SOURCE_BACKED",
  error: null,
  reportAvailable: false,
  ...more,
});

/** One cylinder as its engine's block counts it, and the check for misfires at one look: an eight, its engine running, none of them misfiring. */
export const cylinder = (number: number, count: number | null = 0, average: number | null = 0, more: Partial<CylinderReading> = {}): CylinderReading => ({
  number,
  mark: count === null ? "WAITING" : count >= 5 || (average ?? 0) > 0 ? "BAD" : "GOOD",
  count,
  average,
  grown: 0,
  ...more,
});
export const eight = (...odd: CylinderReading[]): CylinderReading[] =>
  [1, 2, 3, 4, 5, 6, 7, 8].map((number) => odd.find((one) => one.number === number) ?? cylinder(number));
export const misfires = (more: Partial<MisfireSnapshot> = {}): MisfireSnapshot => ({
  state: "RUNNING",
  verdict: null,
  cylinders: eight(),
  rows: [
    [4, 8],
    [3, 7],
    [2, 6],
    [1, 5],
  ],
  engineSpeed: 712,
  coolant: 88,
  roadSpeed: 0,
  load: 24,
  watchComplete: true,
  refusesForNow: false,
  routeValidation: "SOURCE_BACKED",
  error: null,
  reportAvailable: false,
  ...more,
});

/** One correction the gearbox's block has made of a clutch: within these limits, past them, not learned often enough, or judged by none. */
const correction = ([value, learned]: readonly [number, number], limits: readonly [number, number] | null): GearboxValue => ({
  mark: limits === null ? "NOT_JUDGED" : learned < 3 ? "LEARNING" : value < limits[0] || value > limits[1] ? "BAD" : "GOOD",
  value,
  learned,
});
/** A clutch by its letter: its filling time and how often it was learned, its pressure and how often that was. */
export const clutch = (
  name: string,
  time: readonly [number, number],
  pressure: readonly [number, number],
  hasPressureLimits = true,
): GearboxClutch => {
  const both = [correction(time, [-30, 100]), correction(pressure, hasPressureLimits ? [-400, 400] : null)] as const;
  const mark = (["BAD", "LEARNING", "GOOD"] as const).find((of) => both.some((one) => one.mark === of)) ?? "NOT_JUDGED";
  return { name, mark, time: both[0], pressure: both[1], engages: null };
};
/** The five of an eight-speed gearbox, all of them in order, with these in place of those of their letters. */
export const five = (...odd: GearboxClutch[]): GearboxClutch[] =>
  [clutch("A", [12, 9], [-60, 7]), clutch("B", [-4, 11], [35, 9]), clutch("C", [18, 8], [-120, 12]), clutch("D", [7, 10], [20, 8]), clutch("E", [61, 12], [145, 10])].map(
    (one) => odd.find((other) => other.name === one.name) ?? one,
  );
/** A number of this moment that nothing is asked of, or that is to be within these. */
export const now = (value: number | null, min: number | null = null, max: number | null = null): CheckReading => ({
  value,
  min,
  max,
  fits: value === null || min === null || max === null ? null : value >= min && value <= max,
});
/** The check of the gearbox at one look: an eight-speed one, over, and in order. */
export const gearboxCheck = (more: Partial<GearboxSnapshot> = {}): GearboxSnapshot => ({
  state: "FINISHED",
  verdict: "DONE",
  finding: "GOOD",
  clutches: five(),
  learnedFrom: 3,
  time: { unit: "ms", from: -50, to: 150, min: -30, max: 100 },
  pressure: { unit: "mbar", from: -450, to: 700, min: -400, max: 400 },
  moment: { gear: "P", gearFits: null, revs: now(712), oil: now(82), torque: now(18) },
  lesson: null,
  wear: null,
  nearest: { clutch: "E", measure: "TIME", value: 61, limit: 100 },
  outside: [],
  carNumber: "SAME",
  codes: 0,
  wearCodes: [],
  leverAfter: false,
  routeValidation: "SOURCE_BACKED",
  error: null,
  reportAvailable: true,
  ...more,
});
/** The five of an older gearbox: the pressure of each and how often it was learned, in the order of their letters. E is judged. */
type Pressures = ReadonlyArray<readonly [value: number, times: number]>;
const olderFive = (pressures: Pressures): GearboxClutch[] =>
  (["A", "B", "C", "D", "E"] as const).map((name, at) => {
    const [value, learned] = pressures[at];
    const mark = learned < 3 ? "LEARNING" : name !== "E" ? "NOT_JUDGED" : value < 450 ? "GOOD" : "BAD";
    const from = [5, 2, 1, 5, 3][at];
    return { name, mark, time: null, pressure: { mark, value, learned }, engages: { from, to: [4, 3, 2, null, 4][at] } };
  });
/** The check of an older gearbox for the wear of its clutch E (ADR-0057), over; without one word more there is none. */
export const wearCheck = (
  pressures: Pressures = [[-35, 148], [60, 212], [-110, 305], [25, 97], [145, 176]],
  more: Partial<GearboxSnapshot> = {},
): GearboxSnapshot => {
  const clutches = olderFive(pressures);
  const [value] = pressures[4];
  const point = { clutch: "E", measure: "PRESSURE", value, limit: 450 } as const;
  const finding = clutches[4].mark === "BAD" ? "OUTSIDE" : clutches.some((one) => one.mark === "LEARNING") ? "LEARNING" : "GOOD";
  return gearboxCheck({
    clutches,
    finding,
    time: null,
    pressure: { unit: "mbar", from: -450, to: 700, min: null, max: null },
    wear: { clutch: "E", from: 450 },
    moment: { gear: "P", gearFits: null, revs: now(0), oil: now(31), torque: now(0) },
    nearest: finding === "GOOD" ? point : null,
    outside: finding === "OUTSIDE" ? [point] : [],
    carNumber: "UNTOLD",
    ...more,
  });
};

/** The places of the lever of a nine-speed gearbox and its lower gears, in the order they are gone through, with the clutches of each. */
const PLACES: ReadonlyArray<readonly [name: string, clutches: string]> = [["P", ""], ["N", ""], ["R", "BD"], ["1", "D"], ["2", "C"], ["3", "B"], ["4", "E"], ["5", "BE"]];
/** Each of them in for its ten seconds, but for those named here. */
export const gearsOf = (...odd: Array<Partial<GearsPlace> & { name: string }>): GearsPlace[] =>
  PLACES.map(([name, clutches]) => ({
    name,
    onTheRoad: /\d/.test(name),
    mark: "HELD",
    seconds: 10,
    inVain: null,
    stayed: null,
    clutches: [...clutches],
    ...odd.find((one) => one.name === name),
  }));
/** Not come to yet. */
export const waiting = (...names: string[]): Array<Partial<GearsPlace> & { name: string }> => names.map((name) => ({ name, mark: "WAITING", seconds: 0 }));
/** The check of its gears at one look (ADR-0057): over, and every one of them engages. */
export const gearsCheck = (more: Partial<GearsSnapshot> = {}): GearsSnapshot => ({
  state: "FINISHED",
  verdict: "DONE",
  finding: "GOOD",
  gears: gearsOf(),
  heldFor: 10,
  moment: { engaged: "5", asked: "5", revs: now(1720, 1000, 3000), oil: now(82, 50, 110), sport: true },
  now: null,
  gearboxCodes: [],
  engineCodes: [],
  routeValidation: "SOURCE_BACKED",
  error: null,
  reportAvailable: true,
  ...more,
});

/** What an engine measured while it runs may have learned, and what its memory may hold (ADR-0058). */
const MEASURED: FuelTrimLimits = { min: -13, max: 9, repair: null };
const KEPT: FuelTrimLimits = { min: -8.5, max: 8.5, repair: 15 };
/** One number of the mixture: learned, and what is done beside it now; nothing where it is not known yet. */
export const learned = (value: number | null, beside: number | null = null, mark?: FuelTrimMark): FuelTrimValue => {
  const { min, max, repair } = beside === null ? KEPT : MEASURED;
  const isIn = value === null || (value >= min && value <= max);
  return { mark: mark ?? (value === null ? "WAITING" : isIn ? "GOOD" : repair === null || Math.abs(value) >= repair ? "BAD" : "ATTENTION"), learned: value, now: beside };
};
/** Every row of cylinders, by its numbers. */
export const rowsOfCylinders = (...rows: FuelTrimValue[][]): FuelTrimRow[] => rows.map((values) => ({ cylinders: [], values }));
/** The check of an engine measured at idle and at speed, at one look: two rows of cylinders, over, and in order. */
export const mixture = (more: Partial<FuelTrimSnapshot> = {}): FuelTrimSnapshot => ({
  state: "FINISHED",
  verdict: "DONE",
  finding: "GOOD",
  isKept: false,
  loads: 1,
  speeds: [{ from: 300, to: 1100 }, { from: 1750, to: 2250 }],
  rows: rowsOfCylinders([learned(3.1, 0.8), learned(2.3, -0.8)], [learned(4.7, 1.6), learned(3.9, 0.4)]),
  inLine: null,
  limits: MEASURED,
  counts: false,
  off: null,
  apart: { mark: "GOOD", value: 1.6, usual: 3, row: null },
  after: null,
  causes: [],
  moment: { revs: now(704), coolant: now(92, 75), fuel: now(46, 5), inHand: true },
  lead: null,
  routeValidation: "SOURCE_BACKED",
  error: null,
  reportAvailable: true,
  ...more,
});
/** The same out of the memory of an engine that keeps it by five loads. */
export const memory = (more: Partial<FuelTrimSnapshot> = {}): FuelTrimSnapshot =>
  mixture({
    isKept: true,
    loads: 5,
    speeds: [],
    rows: rowsOfCylinders([1.6, 0.8, 1.2, 2.0, 2.7].map((one) => learned(one)), [2.3, 3.1, 2.4, 2.5, 3.4].map((one) => learned(one))),
    limits: KEPT,
    counts: true,
    apart: { mark: "GOOD", value: 2.3, usual: 3, row: null },
    after: { mark: "GOOD", value: 0.2, usual: 1, row: 1 },
    moment: { revs: now(0), coolant: now(24), fuel: now(null), inHand: null },
    ...more,
  });

/** The check of the timing chain at one look: over, and both its angles in order (ADR-0067). */
export const chained = (more: Partial<TimingChainSnapshot> = {}): TimingChainSnapshot => ({
  state: "FINISHED",
  verdict: "DONE",
  finding: "GOOD",
  stretch: now(3.4, -1, 7),
  shift: now(4.1, -6, 10),
  software: "TEST-14C204-AA",
  isKnown: true,
  moment: { revs: now(791), coolant: now(74, 60) },
  hint: null,
  routeValidation: "SOURCE_BACKED",
  error: null,
  reportAvailable: true,
  ...more,
});

/** The check of the exhaust fluid at one look: standing, over, with room in the tank and nothing to warn of (ADR-0059). */
export const exhaust = (more: Partial<AdBlueSnapshot> = {}): AdBlueSnapshot => ({
  state: "FINISHED",
  verdict: "DONE",
  finding: "MAY_ADD",
  level: { litres: 11.4, full: 18.2, orFull: null, room: 6.8, settlesIn: 0, isFromBefore: false },
  faults: [],
  catalyst: "TRIED",
  moment: {
    fluid: now(14),
    catalyst: { ...now(21, 205, 300), fits: null },
    ammonia: { ...now(3.1, 3.3, 4), fits: null },
    engineRuns: false,
    pressure: false,
    sensors: false,
    ordinary: false,
    storing: false,
  },
  zone: [
    { from: 205, to: 215, min: 2.9, max: 4 },
    { from: 215, to: 250, min: 2.2, max: 4 },
    { from: 250, to: 280, min: 1.9, max: 3 },
    { from: 280, to: 300, min: 1.5, max: 3 },
  ],
  hasDrive: true,
  road: null,
  routeValidation: "SOURCE_BACKED",
  error: null,
  reportAvailable: true,
  ...more,
});
/** The same on the drive, with everything as it should be; `road` is what of it is otherwise. */
export const driving = (road: Partial<AdBlueRoad> = {}, more: Partial<AdBlueSnapshot> = {}): AdBlueSnapshot =>
  exhaust({
    state: "RUNNING",
    verdict: null,
    finding: null,
    level: { litres: 15.2, full: 16, orFull: null, room: 0.8, settlesIn: 0, isFromBefore: true },
    faults: [{ code: "P2BAF", says: "WARNING", inForce: true }],
    catalyst: "NOT_TRIED",
    moment: { fluid: now(18), catalyst: now(238, 205, 300), ammonia: now(2.6, 2.2, 4), engineRuns: true, pressure: true, sensors: true, ordinary: true, storing: false },
    road: {
      seconds: 760,
      rightSeconds: 250,
      minutes: 7,
      storingSeconds: null,
      hint: "HOLD",
      tellsTheEnd: true,
      trail: [{ catalyst: 42, ammonia: 3.4 }, { catalyst: 168, ammonia: 3.2 }, { catalyst: 238, ammonia: 2.6 }],
      ...road,
    },
    ...more,
  });

/** A hit from the front left at 54 km/h in which the airbags went off, as its block wrote it down (ADR-0060). */
export const crashed = (more: Partial<Crash> = {}): Crash => ({
  isComplete: true,
  outcome: "AIRBAGS",
  from: "FRONT_LEFT",
  rolledOver: false,
  change: 31,
  within: 120,
  moments: [72, 72, 73, 72, 72, 71, 71, 70, 66, 60, 54].map((speed, at) => ({ before: 5 - at / 2, speed, pedal: at < 7 ? 18 : 0, brake: at > 7 })),
  fired: [
    { part: "DRIVER_BELT", after: 14 },
    { part: "PASSENGER_BELT", after: 14 },
    { part: "DRIVER_AIRBAG", after: 18 },
    { part: "DRIVER_KNEE_AIRBAG", after: 22 },
    { part: "LEFT_CURTAIN", after: 26 },
  ],
  belts: [
    { seat: "DRIVER", isOn: true },
    { seat: "PASSENGER", isOn: true },
    { seat: "REAR_LEFT", isOn: false },
  ],
  ignitions: 412,
  odometer: null,
  ...more,
});
/** Another, from behind while the car stood on its brake: the airbags were not needed. */
export const struck = (more: Partial<Crash> = {}): Crash =>
  crashed({
    outcome: "NOTHING",
    from: "REAR",
    change: 11,
    within: 90,
    moments: [14, 11, 7, 3, 0, 0, 0, 0, 0, 0, 0].map((speed, at) => ({ before: 5 - at / 2, speed, pedal: 0, brake: true })),
    fired: [],
    belts: [
      { seat: "DRIVER", isOn: true },
      { seat: "PASSENGER", isOn: false },
    ],
    ignitions: 1206,
    ...more,
  });
/** One time the alarm was set off: `"2026-12-21 05:47"`, or the hour alone where the day is not kept (ADR-0065). */
export const setOff = (cause: AlarmCause | null, when: string, more: Partial<AlarmEvent> = {}): AlarmEvent => {
  const [time, day = null] = when.split(" ").reverse();
  return { cause, number: cause === null ? 24 : 1, day, time: `${time}:12`, halfDay: false, ...more };
};
/** What the body's block has told: the alarm was never set off, unless a test says otherwise. */
export const alarmTold = (told: Partial<AlarmMemory> = {}, more: Partial<AlarmMemorySnapshot> = {}): AlarmMemorySnapshot => ({
  state: "FINISHED",
  told: { read: "READ", events: [], remembers: 8, hasDays: true, faults: 0, driver: "LEFT", ...told },
  switches: [],
  routeValidation: "SOURCE_BACKED",
  error: null,
  reportAvailable: true,
  ...more,
});
/** So many kilometres and hours in a mode (ADR-0068). */
export const driven = (mode: TerrainMode, km: number, hours: number | null): TerrainModeDriven => ({ mode, km, seconds: hours === null ? null : Math.round(hours * 3600) });
/** What the block that counts the modes has told: a car of 118 000 km driven on roads alone, unless a test says otherwise. */
export const terrainTold = (told: Partial<TerrainModes> = {}, more: Partial<TerrainModesSnapshot> = {}): TerrainModesSnapshot => ({
  state: "FINISHED",
  told: {
    read: "READ",
    modes: [driven("STANDARD", 117_660, 2868), ...(["GRASS_GRAVEL_SNOW", "MUD_RUTS", "SAND", "ROCK_CRAWL"] as const).map((mode) => driven(mode, 0, 0))],
    faults: 0,
    ...told,
  },
  routeValidation: "SOURCE_BACKED",
  error: null,
  reportAvailable: true,
  ...more,
});
/** What the airbags' block has told: nothing of a crash, unless a test says otherwise. */
export const crashesTold = (told: Partial<CrashRecords> = {}, more: Partial<CrashRecordSnapshot> = {}): CrashRecordSnapshot => ({
  state: "FINISHED",
  told: { records: ["NOTHING", "NOTHING"], crashes: [], oneTrip: false, carNumber: "SAME", faults: 0, driver: "LEFT", ...told },
  routeValidation: "SOURCE_BACKED",
  error: null,
  reportAvailable: true,
  ...more,
});

/** What the blocks remember of the car's past (ADR-0062): nothing to ask about, unless a test says otherwise. */
export const pastTold = (more: Partial<CarPastSnapshot> = {}): CarPastSnapshot => ({
  state: "FINISHED",
  asked: 4,
  planned: 4,
  readings: [
    { ecuFamily: "PCM", kind: "ERASED_KILOMETRES", read: "TOLD", number: 21_460 },
    { ecuFamily: "PCM", kind: "ERASED_WARM_UPS", read: "TOLD", number: 255 },
    { ecuFamily: "PCM", kind: "OIL_KILOMETRES", read: "TOLD", number: 8_420 },
    { ecuFamily: "PCM", kind: "SERVICE_KILOMETRES", read: "TOLD", number: 17_580 },
  ],
  numbers: [
    { ecuFamily: "PCM", carNumber: "SAME", other: null },
    { ecuFamily: "ABS", carNumber: "SAME", other: null },
  ],
  ownTests: null,
  routeValidation: "SOURCE_BACKED",
  error: null,
  reportAvailable: true,
  ...more,
});

/** A block asked to the end for what it knows beyond its list, which has answered nothing unless a test says what. */
export const beyond = (more: Partial<BeyondSnapshot> = {}): BeyondSnapshot => ({
  state: "FINISHED",
  ecuFamily: "PCM",
  startedUnixMs: new Date(2027, 0, 1, 10, 42).getTime(),
  planned: 44,
  asked: 44,
  answers: [],
  refused: 0,
  notNow: 0,
  otherwise: 0,
  unanswered: 0,
  ended: null,
  routeValidation: "SOURCE_BACKED",
  error: null,
  ...more,
});

/** What the fake car is, and what was asked of it. */
export interface Fake {
  core: Core;
  asked: string[];
  /** How many times its ignition was asked for: that goes at a pace of its own, so it stands in no order among the rest. */
  ignitions: () => number;
  /** What the window asked the core to do to the car, with the link it named (2026-12-22). */
  requests: { clears: Array<{ ecuFamily: string; link: number }>; routines: RoutineRunRequest[]; trials: StopStartRequest[]; gearboxes: GearboxRequest[]; pasts: CarPastRequest[] };
  set: (more: Partial<Car>) => void;
}

interface Car {
  data: LibrarySnapshot["state"];
  /** What the card of the data opens beside them: what is free, unless a test says more. */
  edition: LibraryEdition;
  cable: AdapterSnapshot["state"];
  /** What the core says is wrong with the cable, where its state is "ERROR". */
  trouble?: AdapterErrorCode;
  identity: () => CarIdentificationSnapshot;
  blocks: ModuleSurveyEntry[];
  configuration: CcfReadSnapshot;
  answers: Record<string, ModuleReadSnapshot>;
  /** What its blocks keep with their codes. */
  records: FaultRecords[];
  mileage: MileageSurveySnapshot;
  battery: BatteryReadSnapshot;
  passports: ModulePassportSnapshot;
  millivolts: number;
  /** The core's link to the car (2026-12-22): it moves when the cable is put to the car again, and with every reading under a battery's. */
  link: number;
  /** What the cable says of its voltage where it does not measure it. */
  voltageState?: AdapterVoltageSnapshot["state"];
  /** What its blocks say of its ignition; nothing where none of them tells. */
  ignition: IgnitionPosition | null;
  clear: (id: string) => Partial<DtcClearSnapshot>;
  behind: SubNetworkModuleRead[];
  /** The identifiers a block refuses when they are read again and again. */
  refused: string[];
  /** SDD's service procedures of the car as it is described; nothing where they cannot be read. */
  procedures: (context: VehicleContextInput) => ServiceProcedureList | null;
  /** What the driver may complain of on it, and what comes of that; nothing where it cannot be read. */
  complaints: (request: CauseRequest) => ComplaintChoice | null;
  causes: (request: CauseRequest) => CauseList | null;
  /** What may be wrong where it keeps these codes. */
  faultCauses: (request: FaultCausesRequest) => FaultCausesList;
  /** What SDD's live list adds to what may be read of its blocks, and what goes with their codes; nothing where a test does not say. */
  liveLists: (request: LiveListsRequest) => LiveLists;
  /** What the next look at a block asked for what else it knows shows. */
  beyond: BeyondSnapshot;
  /** Whether it has SDD's check of the engine's own stops and starts, and what the next look at that check shows. */
  stopStartOffer: (request: StopStartRequest) => StopStartOffer;
  stopStart: StopStartSnapshot;
  /** The same of its check for misfires by cylinder. */
  misfireOffer: (context: VehicleContextInput) => MisfireOffer;
  misfire: MisfireSnapshot;
  /** And of its check of the automatic gearbox. */
  gearboxOffer: (request: GearboxRequest) => GearboxOffer;
  gearbox: GearboxSnapshot;
  gearsOffer: (request: GearboxRequest) => boolean;
  gears: GearsSnapshot;
  /** And of its check of the mixture. */
  fuelTrimOffer: (context: VehicleContextInput) => FuelTrimOffer;
  fuelTrim: FuelTrimSnapshot;
  /** And of its check of the timing chain: a diesel has it, and an engine with the checks above has none unless a test says so. */
  chainOffer: (request: TimingChainRequest) => TimingChainOffer;
  chain: TimingChainSnapshot;
  /** And of its checks of the exhaust fluid. */
  adblueOffer: (request: AdBlueRequest) => AdBlueOffer;
  adblue: AdBlueSnapshot;
  /** What the airbags' block remembers of crashes (ADR-0060): a car without such a record, unless a test gives it one. */
  crashOffer: (request: CrashRecordRequest) => CrashRecordOffer;
  crashes: CrashRecordSnapshot;
  /** What the body's block remembers of the alarm (ADR-0065). */
  alarmOffer: (request: AlarmMemoryRequest) => AlarmMemoryOffer;
  alarm: AlarmMemorySnapshot;
  /** And of the modes for rough ground (ADR-0068): the cars of these tests have none unless one says so. */
  terrainOffer: (request: TerrainModesRequest) => TerrainModesOffer;
  terrain: TerrainModesSnapshot;
  /** What its blocks remember of its past. */
  past: CarPastSnapshot;
  /** The car's sessions this computer kept. */
  history: SessionHistorySnapshot;
  /** Every car's sessions it kept, their codes bare; the one that is opened has words for them. */
  every: KeptSession[];
  /** What the file holds that the person opens as a session's, its codes bare; nothing where the choice is cancelled. */
  file: SessionFileSnapshot | null;
  /** Reading them fails, or writing the session's own copy does. */
  historyFails?: boolean;
  keepFails?: boolean;
  /** The parts of a copy from our server this computer has, by their names; a whole file where it is not said. */
  copy?: string[];
  /** The edition our server has, where it is newer than the one of this computer: the names of its parts begin with it. */
  newer?: string;
  /** Where the person puts the session's file; nothing where the choice is cancelled. */
  savedAt?: string | null;
  saveFails?: boolean;
}

export function fake(more: Partial<Car> = {}): Fake {
  let car: Car = {
    data: "LOADED",
    edition: "FREE",
    cable: "NO_ADAPTER",
    identity: () => named(VIN, DISCOVERY),
    blocks: BLOCKS,
    configuration: { ...CONFIGURATION, presence: [presence("RLM", "FITTED")] },
    answers: { PCM: read("PCM", { dtcs: [code("P0171-00")] }) },
    records: [],
    mileage: kilometres({ ABS: 150_134, PCM: 150_134 }),
    battery: batteryRead([
      charge("PCM", "0x4028", "81"),
      charge("PCM", "0x4025", "-14.0", { parameter: "Battery Quiesent Current - Low Range", role: "DRAIN", unit: "mA" }),
      charge("PCM", "0x4027", "900", { parameter: "Vehicle battery - Time in service", role: "HISTORY", unit: "Day" }),
      charge("PCM", "0x4058", "AGM 70Ah 760CCA", { parameter: "Battery Type", role: "CONFIGURATION", unit: null }),
    ]),
    passports: passportRead([
      part("PCM", "0xF113", "AH22-12A650-AB", { catalogue: compared("AGREES", "AH22-12A650-AB", "Assembly") }),
      part("PCM", "0xF188", "AH22-14C204-AB", { catalogue: compared("DIFFERS", "AH22-14C204-AA", "Strategy") }),
      part("ABS", "0xF113", "AH22-2C405-AC", { catalogue: compared("AGREES", "AH22-2C405-AC", "Assembly") }),
    ], { PCM: ["AH22-12A650-AA", "AH22-12A650-AB", "AH22-12A650-AC", "BH22-12A650-AA"], ABS: ["AH22-2C405-AC"] }),
    millivolts: 12_600,
    link: 1,
    ignition: "ON",
    clear: () => ({}),
    behind: [behind("TEL", "ANSWERED")],
    refused: [],
    history: { kept: true, sessions: [], unreadable: 0 },
    every: [],
    file: null,
    procedures: () => ({ procedures: [], waitingForEngine: 0, byConfiguration: false }),
    complaints: () => ({ groups: [] }),
    causes: () => causes([]),
    faultCauses: ({ codes }) => ({ codes: codes.map(() => []) }),
    liveLists: () => ({ modules: [] }),
    beyond: beyond(),
    stopStartOffer: () => "READY",
    stopStart: trial(),
    misfireOffer: () => "READY",
    misfire: misfires(),
    gearboxOffer: () => "READY",
    gearbox: gearboxCheck(),
    gearsOffer: () => false,
    gears: gearsCheck(),
    fuelTrimOffer: () => "READY",
    fuelTrim: mixture(),
    chainOffer: () => "NO_CHECK",
    chain: chained(),
    adblueOffer: () => "READY",
    adblue: exhaust(),
    crashOffer: () => "READY",
    crashes: crashesTold(),
    alarmOffer: () => "READY",
    alarm: alarmTold(),
    terrainOffer: () => "NO_CHECK",
    terrain: terrainTold(),
    past: pastTold(),
    ...more,
  };
  // What the window asked the core to do to the car, with the link it named.
  const requests: Fake["requests"] = { clears: [], routines: [], trials: [], gearboxes: [], pasts: [] };
  // A routine runs for one look, then has run; its block is read again.
  let routine: RoutineRunSnapshot | null = null;
  const routineSnapshot = (request: RoutineRunRequest, state: RoutineRunSnapshot["state"]): RoutineRunSnapshot => ({
    state,
    ecuFamily: request.ecuFamily,
    routine: request.routine ?? "0x0202",
    testId: request.testId,
    testName: request.routine ?? "On-demand self test",
    kind: request.routine === null ? "SELF_TEST" : "COUNTER",
    screen: request.routine === null,
    operation: "ROUTINE_RUN",
    safetyClass: "SERVICE_ROUTINE",
    routeId: "hs-can",
    routeValidation: "SOURCE_BACKED",
    session: "03",
    timeMs: 5_000,
    timeoutMs: 10_000,
    startedUnixMs: 1,
    elapsedMs: 0,
    resultHex: null,
    verdict: null,
    unanswered: 0,
    refusal: null,
    codesBefore: car.answers[request.ecuFamily]?.dtcs ?? [],
    codesAfter: state === "RUNNING" ? null : (car.answers[request.ecuFamily]?.dtcs ?? []),
    codesFound: [],
    exchanges: [],
    error: null,
    reportAvailable: true,
  });
  let routineAsked: RoutineRunRequest | null = null;
  // The live reading: each look at it is one more round.
  let live: { state: LiveReadState; set: LiveReadEntryRequest[]; step: number } = { state: "IDLE", set: [], step: 0 };
  const liveSnapshot = (): LiveReadSnapshot => {
    const { state, set, step } = live;
    const refused = (entry: LiveReadEntryRequest) => car.refused.includes(entry.identifier);
    const values: LiveReadValue[] = set
      .filter((entry) => !refused(entry))
      .flatMap((entry) =>
        (READINGS[entry.identifier] ?? []).map((reading): LiveReadValue => {
          const series = Array.from({ length: step + 1 }, (_, at) => ({ atMs: at * 250, value: Number(reading.value(at)) }));
          const numbers = series.map((point) => point.value);
          return {
            ecuFamily: entry.ecuFamily,
            identifier: entry.identifier,
            name: reading.name,
            value: reading.value(step),
            unit: reading.unit,
            state: reading.state ?? null,
            note: null,
            raw: null,
            minimum: Math.min(...numbers),
            maximum: Math.max(...numbers),
            samples: step + 1,
            atMs: step * 250,
            series,
          };
        }),
      );
    return {
      state,
      entries: set.map((entry) => ({
        ecuFamily: entry.ecuFamily,
        identifier: entry.identifier,
        routeId: "hs-can",
        routeValidation: "SOURCE_BACKED",
        reads: refused(entry) ? 0 : step + 1,
        failures: refused(entry) ? 3 : 0,
        dropped: refused(entry),
        reason: refused(entry) ? "the module declined: RequestOutOfRange" : null,
        lastResponseHex: null,
        negativeResponse: refused(entry) ? "RequestOutOfRange" : null,
      })),
      values,
      rounds: step,
      samples: step + 1,
      elapsedMs: step * 250,
      roundMs: 250,
      cadenceFloorMs: 100,
      timeCapMs: 600_000,
      routeValidation: "SOURCE_BACKED",
      stoppedReason: state === "STOPPED" ? (set.every(refused) ? "every entry of the set was dropped" : "stopped") : null,
      error: null,
      reportAvailable: false,
    };
  };
  const records = (state: FaultRecordsSnapshot["state"]): FaultRecordsSnapshot => ({
    state,
    codes: state === "FINISHED" ? car.records : [],
    planned: 0,
    asked: 0,
    answered: 0,
    routeValidation: "SOURCE_BACKED",
    error: null,
    reportAvailable: false,
  });
  const asked: string[] = [];
  let ignitions = 0;
  const did = <T>(what: string, answer: () => T): Promise<T> => {
    asked.push(what);
    return Promise.resolve().then(answer);
  };
  // A copy from our server, its parts told by their names.
  const wanted = (name: string): LibraryPart => ({ name, sha256: name, length: name.length });
  const parts = (edition?: string) => ["contents", "overview", "common"].map((name) => (edition === undefined ? name : `${edition} ${name}`));
  const waited = (edition?: string) => parts(edition).filter((name) => !(car.copy ?? []).includes(name)).map(wanted);
  const core: Core = {
    data: () => did("data", () => library(car.data, car.data === "LOADED" ? "C:/data.zip" : null, car.edition)),
    loadData: (path) => did(`load ${path}`, () => library(car.data, path, car.edition)),
    pickData: () => did("pick", () => "C:/chosen.zip"),
    cars: () =>
      did("cars", () => ({
        programmes: [
          {
            program: "L319",
            markers: [
              { marker: "MY05", modelYearFrom: 2005, modelYearTo: 2009 },
              { marker: "MY10", modelYearFrom: 2010, modelYearTo: 2011 },
              { marker: "MY12", modelYearFrom: 2012, modelYearTo: 2013 },
              { marker: "MY14", modelYearFrom: 2014, modelYearTo: null },
            ],
            powertrains: ["V6DIESEL", "V8NA"],
            variants: ["2.7L", "3L"],
            variantsByPowertrain: [
              { powertrain: "V6DIESEL", variants: ["2.7L", "3L"] },
              { powertrain: "V8NA", variants: [] },
            ],
          },
        ],
      })),
    takeCard: () => did("take card", () => waited(car.newer)),
    takePart: (bytes) =>
      did(`take ${new TextDecoder().decode(bytes)}`, () => {
        car = { ...car, copy: [...(car.copy ?? []), new TextDecoder().decode(bytes)] };
        return waited(car.newer);
      }),
    openCopy: () => did("open copy", () => library(car.copy !== undefined && waited().length === 0 ? "LOADED" : "FAILED", "C:/copy", car.edition)),
    awaitedPart: (programme) =>
      Promise.resolve(car.copy === undefined || car.copy.includes(`programme/${programme}`) ? null : wanted(`programme/${programme}`)),
    decode: (vin) => did(`decode ${vin}`, () => car.identity().decoded as VinDecodeSnapshot),
    lookForCable: () => did("look", () => adapter(car.cable, car.trouble)),
    connect: () =>
      did("connect", () => {
        car = { ...car, cable: "CONNECTED" };
        return adapter("CONNECTED");
      }),
    connectModel: (scenario, low) => did(`model ${scenario}${low ? " low" : ""}`, () => adapter("CONNECTED")),
    disconnect: () => did("disconnect", () => adapter("NO_ADAPTER")),
    // Under 9 V the core hands on no number: the cable is in no car.
    voltage: () =>
      Promise.resolve().then(() => {
        // As the core: a reading under a battery's ends the link to the car (2026-12-22).
        if (car.voltageState === undefined && car.millivolts < 9_000) car = { ...car, link: car.link + 1 };
        return car;
      }).then((now) => ({
        state: now.voltageState ?? (now.millivolts < 9_000 ? ("NO_BATTERY" as const) : ("MEASURED" as const)),
        millivolts: now.voltageState !== undefined || now.millivolts < 9_000 ? null : now.millivolts,
        status: null,
        statusName: null,
        message: null,
        word: null,
        readUnixMs: 1,
        link: now.link,
        synthetic: false,
      })),
    ignition: () => {
      ignitions += 1;
      return Promise.resolve({
        state: car.ignition === null ? ("NOT_TOLD" as const) : ("TOLD" as const),
        position: car.ignition,
        ecuFamily: car.ignition === null ? null : "PCM",
        readUnixMs: 1,
        link: car.link,
        synthetic: false,
      });
    },
    identify: () => did("identify", () => car.identity()),
    survey: (context) =>
      did(`survey ${context.vehicleProgram} ${context.yearBreakpoint} ${context.powertrain ?? "?"} ${context.variant ?? "-"}`, () => ({
        context,
        modules: car.blocks,
        reachable: 0,
        hypothesis: 0,
        unreachable: 0,
        message: "",
      })),
    startConfiguration: () => did("configuration", () => car.configuration),
    configuration: () => did("configuration?", () => car.configuration),
    readCodes: (id) => did(`codes ${id}`, () => ({ ...(car.answers[id] ?? read(id)), link: car.link })),
    listen: (line, seconds) =>
      did(`listen ${line} ${seconds}`, () => ({
        state: "COMPLETED",
        routeId: line,
        pins: "",
        bitrateBps: null,
        requestedSeconds: seconds,
        listenedMs: seconds * 1000,
        frames: 0,
        framesPerSecond: 0,
        distinctIds: 0,
        standardFrames: 0,
        extendedFrames: 0,
        droppedFrames: 0,
        truncated: false,
        topIds: [],
        verdict: "",
        error: null,
        captureAvailable: true,
        synthetic: false,
      })),
    startMileage: () => did("mileage", () => car.mileage),
    mileage: () => did("mileage?", () => car.mileage),
    startRecords: (_, blocks) => did(`records ${blocks.join(" ")}`, () => records("RUNNING")),
    records: () => did("records?", () => records("FINISHED")),
    startBattery: (_, blocks) => did(`battery ${blocks.join(" ")}`, () => car.battery),
    battery: () => did("battery?", () => car.battery),
    // By the data alone: it is not among what was asked of the car.
    stopStartOffer: (request) => Promise.resolve().then(() => car.stopStartOffer(request)),
    startStopStart: (request) =>
      did("stop-start", () => {
        requests.trials.push(request);
        return car.stopStart;
      }),
    stopStart: () => Promise.resolve().then(() => car.stopStart),
    // As the core: one that is over keeps how it ended.
    stopStopStart: () =>
      did("stop-start stop", (): StopStartSnapshot =>
        car.stopStart.state === "RUNNING" ? { ...car.stopStart, state: "FINISHED", verdict: "ENDED" } : car.stopStart,
      ),
    misfireOffer: (context) => Promise.resolve().then(() => car.misfireOffer(context)),
    startMisfire: () => did("misfires", () => car.misfire),
    misfire: () => Promise.resolve().then(() => car.misfire),
    stopMisfire: () =>
      did("misfires stop", (): MisfireSnapshot => (car.misfire.state === "RUNNING" ? { ...car.misfire, state: "FINISHED", verdict: "ENDED" } : car.misfire)),
    gearboxOffer: (request) => Promise.resolve().then(() => car.gearboxOffer(request)),
    startGearbox: (request) =>
      did("gearbox", () => {
        requests.gearboxes.push(request);
        return car.gearbox;
      }),
    gearbox: () => Promise.resolve().then(() => car.gearbox),
    gearsOffer: (request) => Promise.resolve().then(() => car.gearsOffer(request)),
    startGears: () => did("gears", () => car.gears),
    gears: () => Promise.resolve().then(() => car.gears),
    stopGears: () =>
      did("gears stop", (): GearsSnapshot => (car.gears.state === "RUNNING" ? { ...car.gears, state: "FINISHED", verdict: "ENDED", finding: "UNFINISHED", now: null } : car.gears)),
    stopGearbox: () =>
      did("gearbox stop", (): GearboxSnapshot => (car.gearbox.state === "RUNNING" ? { ...car.gearbox, state: "FINISHED", verdict: "ENDED", lesson: null } : car.gearbox)),
    fuelTrimOffer: (context) => Promise.resolve().then(() => car.fuelTrimOffer(context)),
    startFuelTrim: () => did("mixture", () => car.fuelTrim),
    fuelTrim: () => Promise.resolve().then(() => car.fuelTrim),
    stopFuelTrim: () =>
      did("mixture stop", (): FuelTrimSnapshot => (car.fuelTrim.state === "RUNNING" ? { ...car.fuelTrim, state: "FINISHED", verdict: "ENDED", lead: null } : car.fuelTrim)),
    chainOffer: (request) => Promise.resolve().then(() => car.chainOffer(request)),
    startChain: () => did("chain", () => car.chain),
    chain: () => Promise.resolve().then(() => car.chain),
    stopChain: () =>
      did("chain stop", (): TimingChainSnapshot => (car.chain.state === "RUNNING" ? { ...car.chain, state: "FINISHED", verdict: "ENDED", hint: null } : car.chain)),
    crashOffer: (request) => Promise.resolve().then(() => car.crashOffer(request)),
    startCrashes: () => did("crashes", () => car.crashes),
    crashes: () => Promise.resolve().then(() => car.crashes),
    alarmOffer: (request) => Promise.resolve().then(() => car.alarmOffer(request)),
    startAlarm: () => did("alarm", () => car.alarm),
    alarm: () => Promise.resolve().then(() => car.alarm),
    terrainOffer: (request) => Promise.resolve().then(() => car.terrainOffer(request)),
    startTerrain: () => did("terrain", () => car.terrain),
    terrain: () => Promise.resolve().then(() => car.terrain),
    startPast: (request) =>
      did("past", () => {
        requests.pasts.push(request);
        return car.past;
      }),
    past: () => Promise.resolve().then(() => car.past),
    adblueOffer: (request) => Promise.resolve().then(() => car.adblueOffer(request)),
    startAdBlue: (_, drives) => did(drives ? "adblue drive" : "adblue", () => car.adblue),
    adblue: () => Promise.resolve().then(() => car.adblue),
    stopAdBlue: () =>
      did("adblue stop", (): AdBlueSnapshot => {
        const { adblue } = car;
        if (adblue.state !== "RUNNING") return adblue;
        return { ...adblue, state: "FINISHED", verdict: "ENDED", finding: adblue.road === null ? null : "NOT_FINISHED" };
      }),
    startPassports: (_, blocks) => did(`passports ${blocks.join(" ")}`, () => car.passports),
    passports: () => did("passports?", () => car.passports),
    startLive: (_, entries) =>
      did(`live ${entries.map((entry) => `${entry.ecuFamily} ${entry.identifier}`).join(", ")}`, () => {
        const all = entries.every((entry) => car.refused.includes(entry.identifier));
        live = { state: all ? "STOPPED" : "RUNNING", set: entries, step: 0 };
        return liveSnapshot();
      }),
    live: () =>
      Promise.resolve().then(() => {
        if (live.state === "RUNNING") live = { ...live, step: live.step + 1 };
        return liveSnapshot();
      }),
    stopLive: () =>
      did("live stop", () => {
        live = { ...live, state: "STOPPED" };
        return liveSnapshot();
      }),
    startBeyond: ({ ecuFamily }) =>
      did(`beyond ${ecuFamily}`, (): BeyondSnapshot => beyond({ state: "RUNNING", ecuFamily, asked: 0, planned: car.beyond.planned })),
    beyond: () => Promise.resolve().then(() => car.beyond),
    general: () => did("general", () => GENERAL),
    startRoutine: (request) =>
      did(`routine ${request.ecuFamily} ${request.routine ?? request.testId}`, () => {
        requests.routines.push(request);
        routineAsked = request;
        routine = routineSnapshot(request, "RUNNING");
        return routine;
      }),
    routine: () =>
      Promise.resolve().then(() => {
        if (routineAsked !== null && routine?.state === "RUNNING") routine = routineSnapshot(routineAsked, "COMPLETED");
        return routine ?? routineSnapshot({ ecuFamily: "", testId: "", routine: null, context: {} as VehicleContextInput, link: 0 }, "IDLE");
      }),
    stopRoutine: () =>
      did("routine stop", () => {
        if (routineAsked !== null) routine = routineSnapshot(routineAsked, "STOPPED");
        return routine ?? routineSnapshot({ ecuFamily: "", testId: "", routine: null, context: {} as VehicleContextInput, link: 0 }, "IDLE");
      }),
    history: (vin) =>
      did(`history ${vin ?? "-"}`, () => {
        if (car.historyFails) throw new Error("the folder could not be read");
        return car.history;
      }),
    everySession: () =>
      did("every session", () => {
        if (car.historyFails) throw new Error("the folder could not be read");
        return { kept: true, sessions: car.every, unreadable: 0 };
      }),
    keptSession: (started) =>
      did(`session ${started}`, () => {
        const one = car.every.find((kept) => kept.startedUnixMs === started);
        return one === undefined ? null : worded(one);
      }),
    pickSession: () => did("pick session", () => (car.file === null ? null : "C:/session.json")),
    sessionFile: (path) =>
      did(`session file ${path}`, () => {
        const { state, session } = car.file ?? { state: "UNREADABLE" as const, session: null };
        // The words of its codes are in its own model's part of the data.
        const has = car.copy === undefined || car.copy.includes(`programme/${session?.car?.vehicle.vehicleProgram}`);
        return { state, session: session !== null && has ? worded(session) : session };
      }),
    procedures: (context) =>
      did(`procedures ${context.vehicleProgram} ${context.yearBreakpoint} ${context.powertrain ?? "-"}`, () => {
        const list = car.procedures(context);
        if (list === null) throw new Error("the data could not be read");
        return list;
      }),
    complaints: (request) =>
      did(`complaints ${request.context.powertrain ?? "-"} ${request.codes.map((one) => one.code).join(",")}`, () => {
        const choice = car.complaints(request);
        if (choice === null) throw new Error("the data could not be read");
        return choice;
      }),
    causes: (request) =>
      did(`causes ${request.complaints.join(",")} of ${request.codes.map((one) => one.code).join(",")}`, () => {
        const list = car.causes(request);
        if (list === null) throw new Error("the data could not be read");
        return list;
      }),
    faultCauses: (request) => did(`possible causes of ${request.codes.map((one) => one.code).join(",")}`, () => car.faultCauses(request)),
    liveLists: (request) => did(`lists of ${request.ecuFamilies.join(",")}`, () => car.liveLists(request)),
    names: (language) =>
      did(`names ${language}`, (): Record<string, string> =>
        language === "ukr"
          ? { "Engine speed": "Частота обертання двигуна", "Vehicle speed": "Швидкість автомобіля", "Engine control module voltage": "Напруга модуля керування двигуном" }
          : { "Engine speed": "Частота вращения двигателя" },
      ),
    consent: (on) => did(`consent ${on ? "on" : "off"}`, () => ({}) as never),
    clearCodes: (id, _context, link) =>
      did(`clear ${id}`, (): DtcClearSnapshot => {
        requests.clears.push({ ecuFamily: id, link });
        // As the core: nothing is sent over another link than the read's (2026-12-22).
        const moved = link !== car.link;
        return {
          state: "CLEARED",
          ecuFamily: id,
          operation: "DTC_CLEAR",
          safetyClass: "SERVICE_ROUTINE",
          routeId: "hs-can",
          routeValidation: "SOURCE_BACKED",
          protocol: "ISO14229",
          session: null,
          requestHex: "14 FF FF FF",
          rawResponseHex: "54",
          refusal: null,
          codesBefore: [],
          codesAfter: [],
          error: null,
          reportAvailable: true,
          ...(moved
            ? {
                state: "FAILED" as const,
                codesAfter: null,
                error: { category: "UNSUPPORTED_VEHICLE_PROFILE" as const, message: "The clear is not offered", technicalDetails: "confirm again", stage: "PREPARATION" as const },
              }
            : car.clear(id)),
        };
      }),
    startBehindGateway: (subNetwork) => did(`behind ${subNetwork}`, () => through("RUNNING", [])),
    behindGateway: () => did("behind?", () => through("FINISHED", car.behind)),
    finishBehindGateway: () => did("behind, enough", () => through("RUNNING", [])),
    beginSession: () => did("new session", () => undefined),
    beginSessionForNamedCar: () => did("new session", () => undefined),
    keepSession: () =>
      did("keep", () => {
        if (car.keepFails) throw new Error("the disk is full");
        return null;
      }),
    saveSession: (label, withCrashes) =>
      did(`save ${label}${withCrashes ? " with the crash" : ""}`, () => {
        if (car.saveFails) throw new Error("the folder is the library's");
        return car.savedAt ?? null;
      }),
  };
  return {
    core,
    asked,
    ignitions: () => ignitions,
    requests,
    set: (next) => {
      car = { ...car, ...next };
    },
  };
}
