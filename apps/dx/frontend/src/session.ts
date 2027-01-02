import { alarmUnanswered, keptAlarm } from "./alarmView";
import { carsOf, type Car } from "./cars";
import { cloud as ourCloud, CODE_LENGTH, Refused, tidy, type Cloud, type Refusal } from "./cloud";
import type {
  AdBlueOffer,
  AdBlueRequest,
  AdBlueSnapshot,
  AdapterSnapshot,
  AdapterVoltageState,
  AlarmMemory,
  AlarmMemoryOffer,
  AlarmMemorySnapshot,
  BatteryReadSnapshot,
  BeyondSnapshot,
  CaptureSnapshot,
  CarIdentificationSnapshot,
  CauseList,
  CcfReadSnapshot,
  ComplaintChoice,
  CarPastSnapshot,
  CrashRecordOffer,
  CrashRecords,
  CrashRecordSnapshot,
  DtcClearSnapshot,
  FaultRecords,
  FuelTrimOffer,
  FuelTrimSnapshot,
  GearboxOffer,
  GearboxRequest,
  GearboxSnapshot,
  GearsSnapshot,
  IgnitionPosition,
  HeldFaultCode,
  KeptAdBlue,
  KeptFuelTrim,
  KeptGearbox,
  KeptGears,
  KeptMisfire,
  KeptSession,
  KeptStopStart,
  KeptTimingChain,
  LibraryPart,
  LibrarySnapshot,
  LiveReadEntryRequest,
  LiveReadSnapshot,
  MileageSurveySnapshot,
  MisfireOffer,
  MisfireSnapshot,
  ModulePassportSnapshot,
  ModuleReadSnapshot,
  ModuleSurveyEntry,
  ProcedureWording,
  ProgrammeEntry,
  ReadableIdentifierSummary,
  RoutineRunSnapshot,
  ServiceProcedureList,
  SessionFileState,
  SessionHistorySnapshot,
  StopStartOffer,
  StopStartRequest,
  StopStartSnapshot,
  SubNetworkModuleRead,
  SubNetworkReadSnapshot,
  TerrainModes,
  TerrainModesOffer,
  TerrainModesSnapshot,
  TimingChainOffer,
  TimingChainSnapshot,
  VehicleContextInput,
  VehicleSurveySnapshot,
  VinDecodeSnapshot,
} from "./contracts.generated";
import type { Core } from "./core";
import { keptCrashes, mayTellOfCrash, tellsOfCrash, unanswered } from "./crashView";
import { Course, isGoing, keptAdBlue, keptChain, keptFuelTrim, keptGearbox, keptGears, keptMisfire, keptStopStart, withoutItsCar, type Offers } from "./course";
import { engineByNumber, enginesOf, variantOf, type Engine } from "./engines";
import { LINES } from "./lines";
import { canShow, firstEngineOf, HEALTHY, isFaults, LINE_BLOCKS, showsOf, SILENT_LINE, type Model } from "./model";
import {
  askedNoFurther,
  entriesOf,
  keyOf,
  lookingAt,
  MARKS,
  numberOf,
  opening,
  roomFor,
  valuesOf,
  widened,
  WINDOW,
  type Beyond,
  type Kept,
  type Lists,
  type LiveState,
  type NameTables,
  type Subject,
} from "./liveView";
import type { Proc, ProcKind } from "./routinesView";
import { FIRST_KEEPER, keepsBattery } from "./monitor";
import type { Memory } from "./pages";
import { isEngineAwaited } from "./steps";
import { keptTerrain, terrainUnanswered } from "./terrainView";

/**
 * The session of one car, from the cable to the results (ADR-0049). The order
 * is the owner's: the cable, the car's own number, its configuration, its
 * blocks one by one, the lines that stayed silent, the kilometres - and all of
 * it by itself. What changes a car is asked of a person first, every time.
 */

/** 0 nothing, 1 connected and not named yet, 2 being checked, 3 read. */
export type Stage = 0 | 1 | 2 | 3;

/** What of the check is going on; "engine": it waits for the person to choose the engine, and nothing is read before. */
export type Doing = "engine" | "configuration" | "blocks" | "listening" | "mileage" | "battery" | "records";

/** The car of the session. */
export interface Named {
  car: Car;
  year: number;
  vin: string | null;
  decoded: VinDecodeSnapshot | null;
  /** The engine the number leaves alone, or the one the person chose. */
  engine: Engine | null;
  /** Whether the person settled the engine. */
  chosen: boolean;
}

/** The complaints to choose from (ADR-0053), with the codes they were asked for: the list speaks of them by their places. */
export interface Complaints {
  codes: HeldFaultCode[];
  choice: ComplaintChoice;
}

/** What there is to look at because of the complaints chosen, for the same codes. */
export interface Causes {
  codes: HeldFaultCode[];
  chosen: readonly string[];
  list: CauseList;
}

/** What may be wrong where the car keeps each of its codes (ADR-0054), by the block and the code: `PCM P0235-94`. */
export type FaultCauses = ReadonlyMap<string, readonly ProcedureWording[]>;
export const nameOfCode = ({ ecuFamily, code }: HeldFaultCode): string => `${ecuFamily} ${code}`;

/** The codes the check had found in a block before a clear was sent to it, and what the block kept with them. */
export interface FoundBefore {
  found: ModuleReadSnapshot["dtcs"];
  records: readonly FaultRecords[];
}
export interface Cleared extends FoundBefore {
  result: DtcClearSnapshot;
}

/** What a session's file is being read for, or why it was not opened. */
export type FileState = "reading" | Exclude<SessionFileState, "OPENED">;
/** What a session this computer kept, or opened from a file, is called by in a list. */
export const keyOfKept = ({ startedUnixMs }: KeptSession): string => `k${startedUnixMs}`;

/** What the cable says of a car's battery: seen, none - the cable is in no car - or not known yet. */
export type Supply = "battery" | "none" | null;

/**
 * What is in the way: another program holds the cable, it is there and does not answer, nobody could look whether it is
 * there, or the model did not come in its place. A cable that is out is no trouble: it is asked for by itself.
 */
export type Trouble = "busy" | "silent" | "unseen" | "model";

/** Once a battery was seen, this many readings under a battery's running before the cable is taken to be out of the car: starting the engine dips one. */
export const BATTERY_GONE_AFTER = 3;

/**
 * The cable's word on a car's battery after one more answer (ADR-0030, ADR-0049,
 * amended 2026-12-22). Under 9 V the core hands on no number: the cable is in the
 * computer and in no car. Before a battery was seen that is said at once; after
 * it, only when it holds. A cable that does not measure says nothing either way.
 */
export function supplyAfter(was: Supply, lows: number, state: AdapterVoltageState): { supply: Supply; lows: number } {
  if (state === "MEASURED") return { supply: "battery", lows: 0 };
  if (state !== "NO_BATTERY") return { supply: was, lows };
  const more = lows + 1;
  if (was === "battery" && more < BATTERY_GONE_AFTER) return { supply: "battery", lows: more };
  return { supply: "none", lows: more };
}

export interface SessionState {
  data: DataState;
  /** The last day the data on this computer open, as their card says it. */
  dataUntil: string | null;
  /** What that card opens beside them (ADR-0050, amended 2026-12-31): the whole of Professional, or what is free. */
  isPro: boolean;
  /** Every car's sessions this computer kept, their codes bare: asked for each time their list is opened. */
  every: SessionHistorySnapshot | "failed" | null;
  /** Those of them that were opened, whole, by the moment they began; null where one could not be read. */
  whole: ReadonlyMap<number, KeptSession | null>;
  /** Those a person opened from a file (2027-01-01), whole, the last one first: here while the program is open. */
  opened: readonly KeptSession[];
  /** What becomes of the file chosen last; nothing once its session is shown or another is looked at. */
  file: FileState | null;
  /** The car's model's own part of the data, where it has to come before the check (ADR-0050): on its way, or why not. */
  part: { named: Named; why: Refusal | null; models: string[] | null } | null;
  /** Bytes that have come from our server since they were last asked for. */
  came: number;
  cars: Car[];
  programmes: ProgrammeEntry[];
  /** A cable is there, or the model in place of one. */
  connected: boolean;
  /** What the cable says of a car's battery. */
  supply: Supply;
  /** What is in the way of the cable, or of the model in its place. */
  trouble: Trouble | null;
  model: Model | null;
  stage: Stage;
  named: Named | null;
  /**
   * The car that was read is the one at the other end of the cable now (ADR-0036, amended 2026-12-22).
   * What is done with a car - a clear, a procedure, a read of its blocks - waits for it; what was read
   * stays to be looked at.
   */
  here: boolean;
  /** How the search for the car's number stands: it named no car of the data, or nobody answered. */
  naming: "asking" | "silent" | "stranger" | null;
  stranger: string | null;
  /** The voltage at the connector, millivolts, newest last. */
  volts: number[];
  /** The voltage the check began with. */
  checkVolts: number | null;
  /** How the car's ignition stands, by its own word (ADR-0063); nothing where it does not tell, or is asked no more. */
  ignition: IgnitionPosition | null;
  survey: VehicleSurveySnapshot | null;
  /** The blocks in the order they are asked. */
  order: ModuleSurveyEntry[];
  asked: number;
  doing: Doing | null;
  now: { block: string; since: number } | null;
  answers: ReadonlyMap<string, ModuleReadSnapshot>;
  /** What the blocks keep with their codes (ADR-0052); a block that keeps nothing, or was not asked, has none here. */
  records: readonly FaultRecords[];
  configuration: CcfReadSnapshot | null;
  /** The lines on which nobody answered, and what listening to them heard. */
  quiet: ReadonlyArray<{ route: string; asked: number; heard: CaptureSnapshot | null }>;
  mileage: MileageSurveySnapshot | null;
  /** What the car's own battery monitor keeps, and the voltage the cable read at that hour. */
  battery: BatteryReadSnapshot | null;
  batteryVolts: number | null;
  /** What each block that answered says it is: read when the configuration's page asks, once a car. */
  software: "idle" | "reading" | "done";
  passports: ModulePassportSnapshot | null;
  behind: ReadonlyMap<string, SubNetworkModuleRead>;
  gateway: { subNetwork: string; snapshot: SubNetworkReadSnapshot | null; stopping: boolean } | null;
  cleared: ReadonlyMap<string, Cleared>;
  /** The blocks that gave no answer to a clear: whether they cleared is not known (2026-12-22), and both papers say so (2027-01-01). */
  unanswered: ReadonlyMap<string, FoundBefore>;
  /**
   * The blocks not read again since a clear or a procedure that may have changed their codes: what they hold now is not
   * known, and they are cleared only once they are read (the third review, finding 03, 2026-12-25).
   */
  unsure: ReadonlySet<string>;
  clearing: string | null;
  /** The block whose codes are being read again, over the link in hand (2026-12-22). */
  refreshing: string | null;
  /** The core's link to the car, as its last reading says (2026-12-22): a read made over another is no ground. */
  link: number | null;
  readAt: Date | null;
  /**
   * SDD's check of the engine's own stops and starts (ADR-0055): whether this car has one. Known soon after the car is,
   * and once more when its configuration has been read, which may say what the data alone do not.
   */
  stopStartOffer: StopStartOffer | null;
  /** That check as the core last told of it: made while its page is open, and kept to be looked at. */
  stopStart: StopStartSnapshot | "failed" | null;
  /** How the ones before it ended: one only broken off takes nothing from them (2026-12-28). The next check's the same. */
  stopStartBefore: KeptStopStart | null;
  /** SDD's check for misfires by cylinder (ADR-0056): whether it has one for this engine, and the check as last told of. */
  misfireOffer: MisfireOffer | null;
  misfire: MisfireSnapshot | "failed" | null;
  misfireBefore: KeptMisfire | null;
  /** SDD's check of what the automatic gearbox has learned (ADR-0057): the same three. */
  gearboxOffer: GearboxOffer | null;
  gearbox: GearboxSnapshot | "failed" | null;
  gearboxBefore: KeptGearbox | null;
  /** Its other check, of whether every gear engages and holds (ADR-0057, 2026-12-30): the same three, on the same page. */
  gearsOffer: boolean | null;
  gears: GearsSnapshot | "failed" | null;
  gearsBefore: KeptGears | null;
  /** SDD's check of the mixture the engine burns (ADR-0058): the same three. */
  fuelTrimOffer: FuelTrimOffer | null;
  fuelTrim: FuelTrimSnapshot | "failed" | null;
  fuelTrimBefore: KeptFuelTrim | null;
  /** SDD's checks of the exhaust fluid (ADR-0059): the same three. Its engine may say itself that it has no such tank. */
  adblueOffer: AdBlueOffer | null;
  adblue: AdBlueSnapshot | "failed" | null;
  adblueBefore: KeptAdBlue | null;
  /** SDD's check of the engine's timing chain (ADR-0067): the same three. */
  chainOffer: TimingChainOffer | null;
  chain: TimingChainSnapshot | "failed" | null;
  chainBefore: KeptTimingChain | null;
  /**
   * What the airbags' block remembers of crashes (ADR-0060): the same three. No check of a car that is driven: it is read
   * when it is first asked for, and then stands.
   */
  crashOffer: CrashRecordOffer | null;
  crashes: CrashRecordSnapshot | "failed" | null;
  crashesBefore: CrashRecords | null;
  /** What the body's block remembers of the alarm (ADR-0065): the same three, read and kept the same way. */
  alarmOffer: AlarmMemoryOffer | null;
  alarm: AlarmMemorySnapshot | "failed" | null;
  alarmBefore: AlarmMemory | null;
  /** On what ground the car was driven, by the block that has the modes for it (ADR-0068): the same three. */
  terrainOffer: TerrainModesOffer | null;
  terrain: TerrainModesSnapshot | "failed" | null;
  terrainBefore: TerrainModes | null;
  /**
   * What the car's blocks remember of its past, and whose car each says it is of (ADR-0062): asked when the report before buying
   * is first opened, once a check. One that was broken off is no answer: it is asked anew.
   */
  past: CarPastSnapshot | "failed" | null;
  /** This session's copy holds a record that tells of a crash, or may: a file for us takes it along only on the person's word. */
  isCrashKept: boolean;
  /** What may be read of the blocks that answered, and what of it goes with their codes (ADR-0061): asked once a car and an engine. */
  lists: Lists | null;
  /** «Поточні дані»: the set, its marks and what the reading has made of it, for this car. */
  live: LiveState | null;
  /** What its blocks know beyond their lists (ADR-0064), by the block: each asked at the person's press, one at a time. */
  beyond: ReadonlyMap<string, Beyond>;
  /** The car's sessions this computer kept: read when the history's page opens, once a check. */
  history: SessionHistorySnapshot | null;
  /** They could not be read: the page says so, and asks again when it is opened again (2026-12-22). */
  historyFailed: boolean;
  /** SDD's service procedures of the car (ADR-0051): asked when their page opens, once a check and once an engine. */
  procedures: ServiceProcedureList | "failed" | null;
  /** From a complaint to its cause (ADR-0053): asked when the page opens, and again where the car's codes or its engine are others. */
  complaints: Complaints | "failed" | null;
  causes: Causes | "failed" | null;
  /** What may be wrong where it keeps its codes: asked once for each code the check found. */
  faultCauses: FaultCauses;
  /** The session's own copy could not be written: said on every page until one is (2026-12-22). */
  saveFailed: boolean;
  /** The procedure running or last run, and those run in this session, for the history and the report. */
  routineRun: RoutineRunSnapshot | null;
  done: ReadonlyArray<{ kind: ProcKind; block: string; name: string; run: RoutineRunSnapshot }>;
  /** SDD's general list, once a data file; the names of the parameters in our words, once a window. */
  general: ReadableIdentifierSummary[] | null;
  names: NameTables;
}

/** No check has been made with the car in hand, nor is it known which of them it has. */
const UNMADE = {
  stopStart: null,
  stopStartBefore: null,
  misfire: null,
  misfireBefore: null,
  gearbox: null,
  gearboxBefore: null,
  gears: null,
  gearsBefore: null,
  fuelTrim: null,
  fuelTrimBefore: null,
  adblue: null,
  adblueBefore: null,
  chain: null,
  chainBefore: null,
  crashes: null,
  crashesBefore: null,
  alarm: null,
  alarmBefore: null,
  terrain: null,
  terrainBefore: null,
  past: null,
} as const;
const UNTRIED = {
  ...UNMADE,
  stopStartOffer: null,
  misfireOffer: null,
  gearboxOffer: null,
  gearsOffer: null,
  fuelTrimOffer: null,
  adblueOffer: null,
  chainOffer: null,
  crashOffer: null,
  alarmOffer: null,
  terrainOffer: null,
} as const;

/** A block whose asking has just begun. */
const UNASKED: BeyondSnapshot = {
  state: "RUNNING",
  ecuFamily: "",
  startedUnixMs: 0,
  planned: 0,
  asked: 0,
  answers: [],
  refused: 0,
  notNow: 0,
  otherwise: 0,
  unanswered: 0,
  ended: null,
  routeValidation: "",
  error: null,
};

const EMPTY: Omit<SessionState, "data" | "dataUntil" | "isPro" | "every" | "whole" | "opened" | "file" | "cars" | "programmes" | "connected" | "supply" | "trouble" | "model" | "volts" | "general" | "names" | "link"> = {
  stage: 0,
  part: null,
  came: 0,
  named: null,
  here: false,
  naming: null,
  stranger: null,
  checkVolts: null,
  ignition: null,
  survey: null,
  order: [],
  asked: 0,
  doing: null,
  now: null,
  answers: new Map(),
  records: [],
  configuration: null,
  quiet: [],
  mileage: null,
  battery: null,
  batteryVolts: null,
  software: "idle",
  passports: null,
  behind: new Map(),
  gateway: null,
  cleared: new Map(),
  unanswered: new Map(),
  unsure: new Set(),
  clearing: null,
  refreshing: null,
  readAt: null,
  ...UNTRIED,
  isCrashKept: false,
  lists: null,
  live: null,
  beyond: new Map(),
  history: null,
  historyFailed: false,
  procedures: null,
  complaints: null,
  causes: null,
  faultCauses: new Map(),
  saveFailed: false,
  routineRun: null,
  done: [],
};

export const FIRST_STATE: SessionState = {
  ...EMPTY,
  data: { state: "reading", message: null },
  dataUntil: null,
  isPro: false,
  every: null,
  whole: new Map(),
  opened: [],
  file: null,
  cars: [],
  programmes: [],
  connected: false,
  supply: null,
  link: null,
  trouble: null,
  model: null,
  volts: [],
  general: null,
  names: {},
};

/**
 * The data: read at the start, on their way from our server, not chosen yet, a file that does not fit, not given by the
 * server - with why, and the code it was asked with - or ready.
 */
export type DataState =
  | { state: "reading" | "coming" | "absent" | "ready"; message: null }
  | { state: "refused"; message: string | null }
  | { state: "withheld"; message: null; why: Refusal; code: string };

export interface Pace {
  /** Between two looks for the cable, ms. */
  watch: number;
  /** Between two looks at a run the core is making. */
  follow: number;
  /** Between two searches for the number, and how long they are repeated by themselves. */
  askAgain: number;
  askFor: number;
  /** Between two readings of the voltage. */
  volts: number;
  /** How long a changed set waits before the reading starts again with it: one start for several ticks. */
  restart: number;
}

/**
 * A car that says nothing is asked again for two minutes, the time it takes to
 * plug the cable in and switch the ignition on, and then only when the person
 * asks: requests wake a sleeping car, and one kept awake all evening empties
 * its battery.
 */
export const PACE: Pace = { watch: 1_500, follow: 250, askAgain: 3_000, askFor: 120_000, volts: 5_000, restart: 400 };

/** How long a silent line is listened to, seconds. */
export const LISTEN_SECONDS = 3;
const ROUTES = ["hs-can", "ms-can"];

/** Where the data are from: the file a person chose, or the code our server gives them for. One of the two is kept. */
const FILE = "prowlone-dx.data";
const CODE = "prowlone-dx.code";
const remembered = (what: string): string | null => {
  try {
    return window.localStorage.getItem(what);
  } catch {
    return null;
  }
};
const remember = (what: typeof FILE | typeof CODE, value: string): void => {
  try {
    window.localStorage.setItem(what, value);
    window.localStorage.removeItem(what === FILE ? CODE : FILE);
  } catch {
    // Asked for again at the next start.
  }
};

/** What the last card opened: until this start's is read the window is the edition it was, and not another for a moment. */
const PRO = "prowlone-dx.pro";
const rememberPro = (isPro: boolean): void => {
  try {
    if (isPro) window.localStorage.setItem(PRO, "yes");
    else window.localStorage.removeItem(PRO);
  } catch {
    // Known again once the card is read.
  }
};

/** The engines a person has told, by the car's number: the check waits for one, and it is asked once for a car. */
const ENGINES = "prowlone-dx.engines";
const enginesTold = (): Record<string, string> => {
  try {
    const kept: unknown = JSON.parse(remembered(ENGINES) ?? "{}");
    return typeof kept === "object" && kept !== null ? (kept as Record<string, string>) : {};
  } catch {
    return {};
  }
};
const rememberEngine = (vin: string, id: string): void => {
  try {
    window.localStorage.setItem(ENGINES, JSON.stringify({ ...enginesTold(), [vin]: id }));
  } catch {
    // Asked again at the next start.
  }
};

/** What the core says of a card or a part it did not take. */
const NOT_TAKEN: Record<string, Refusal> = { CARD_OUT_OF_DATE: "clock", NOT_WRITTEN: "disk" };
const reasonOf = (error: unknown): { why: Refusal; models: string[] | null } =>
  error instanceof Refused ? { why: error.why, models: error.models } : { why: NOT_TAKEN[String(error)] ?? "server", models: null };

const wait = (ms: number) => new Promise<void>((go) => setTimeout(go, ms));

/** A block the check asks: its route is there, and nothing has to be done in another block first. */
export const isAsked = (block: ModuleSurveyEntry): boolean =>
  (block.dtcRead.status === "REACHABLE" || block.dtcRead.status === "HYPOTHESIS") && (block.wake ?? null) === null;

/** A block behind a gateway that passes requests on only when told to: no check reaches it, its own button reads it. */
export const isBehindGateway = (block: ModuleSurveyEntry): boolean =>
  !isAsked(block) &&
  block.gateway?.accessMethod === "ROUTINE_CONTROL" &&
  (block.gateway.gatewayFamily ?? null) !== null &&
  (block.gateway.nodeAddress ?? null) !== null;

export const lineOf = (block: ModuleSurveyEntry): string => block.logicalNetwork ?? "";

/** The blocks by the lines they stand on, as the drawing has them. */
function inOrder(modules: ModuleSurveyEntry[]): ModuleSurveyEntry[] {
  const lines = Object.keys(LINES);
  const place = (block: ModuleSurveyEntry) => {
    const at = lines.indexOf(lineOf(block));
    return at < 0 ? lines.length : at;
  };
  return modules
    .map((block, at) => ({ block, at }))
    .sort((a, b) => place(a.block) - place(b.block) || a.at - b.at)
    .map(({ block }) => block);
}

/** Two askings that are one. */
const alike = (a: unknown, b: unknown): boolean => JSON.stringify(a) === JSON.stringify(b);

/** The cable went while something was being read. */
class CableGone extends Error {}

/**
 * What is wrong with the cable, by what the core has found (2026-12-31): one that is there is said to be there, one that
 * is out is waited for as it was at the start, and where the look itself failed neither is known.
 */
function wrongWith({ state, error, adapters }: AdapterSnapshot): Trouble | null {
  if (state !== "ERROR") return null;
  if (error?.code === "DISCOVERY_FAILED") return "unseen";
  if (error?.code === "ADAPTER_ALREADY_IN_USE") return "busy";
  return adapters.length > 0 ? "silent" : null;
}

/**
 * What a confirmation was given on (the re-audit of 2026-12-22, finding 02): the session's run when the window opened.
 * Every cable out, car gone, car met and car chosen moves the run; a confirmation of another run does nothing.
 */
export interface Basis {
  run: number;
}

/** Why a confirmed operation did nothing: the car of the confirmation left, or its block was read over another link. */
export type NotDone = "another car" | "read again";

/** Whether a block's codes were read over the link the core holds now: the only ground for a clear or a procedure. */
export function readOver(state: Pick<SessionState, "answers" | "link">, block: string): boolean {
  const read = state.answers.get(block);
  return read !== undefined && (state.link === null || read.link === state.link);
}

/** The blocks whose codes are not known, once one more of them was read again after what may have changed them, or was not. */
function unsureAfter(unsure: ReadonlySet<string>, block: string, readAgain: boolean): ReadonlySet<string> {
  const next = new Set(unsure);
  if (readAgain) next.delete(block);
  else next.add(block);
  return next;
}

/** What the car's blocks are asked for as they remember it: each of its views, and the car's past for the report before buying. */
type Recalled = Memory | "past";
interface Recall<S> {
  /** What comes before the asking; nothing is asked once the car is another. */
  before: (isOver: () => boolean) => Promise<void> | void;
  start: (car: Named) => Promise<S>;
  look: () => Promise<S>;
  tell: (seen: S | "failed") => void;
}

/** Whether the core is making a check with the car in hand, by what was last heard of it. */
const isTried = ({ stopStart, misfire, gearbox, gears, fuelTrim, adblue, chain, crashes, alarm, terrain, past }: SessionState): boolean =>
  [stopStart, misfire, gearbox, gears, fuelTrim, adblue, chain, crashes, alarm, terrain, past].some((seen) => isGoing(seen));

/**
 * The blocks were not asked of the past, or not one of them said a word: an ignition that is off, most likely. A car the data
 * have no way to ask is none of these: its report is made without it.
 */
const isUnheard = ({ state, error, readings, numbers, ownTests }: CarPastSnapshot): boolean =>
  state === "FINISHED"
    ? ownTests === null && readings.every(({ read }) => read === "NO_ANSWER") && numbers.every(({ carNumber }) => carNumber === "UNTOLD")
    : state === "IDLE" && error?.category !== "UNSUPPORTED_VEHICLE_PROFILE";

/** A check in which no block answered says nothing of a car at the other end of the cable (2026-12-22). */
function anyAnswered(answers: ReadonlyMap<string, ModuleReadSnapshot>): boolean {
  return [...answers.values()].some((answer) => answer.state === "SUCCEEDED");
}

export class CarSession {
  private state: SessionState = { ...FIRST_STATE, isPro: remembered(PRO) !== null };
  private readonly listeners = new Set<() => void>();
  /** What is running is the newest of these; an older one stops at its next step. */
  private run = 0;
  /** The engines a person has settled, by the car's number or, where it gave none, by the car. */
  private readonly settled = new Map<string, Engine>();
  /** The loops that watch the cable and the voltage belong to the newest of these; none runs while it is even. */
  private life = 0;
  /** «Поточні дані» is open; the reading that follows it is the newest of these. */
  private liveOn = false;
  /** Which asking for the complaints, and for their causes, was the last. */
  private complaintTurn = 0;
  private causeTurn = 0;
  /** Which asking for the offers of the checks was the last; the gearboxes a person has told, by the car, for this window. */
  private offerTurn = 0;
  private readonly gearboxes = new Map<string, boolean>();
  /** The next check of the exhaust fluid is the drive. */
  private drivesAdBlue = false;
  /** In which run each of the things its blocks remember is being asked for. */
  private readonly recalling = new Map<Recalled, number>();
  /** Which asking for every car's sessions was the last, and those of them being read whole. */
  private everyTurn = 0;
  private readonly opening = new Set<number>();
  /** A file is being chosen in the computer's own window: one at a time. */
  private choosing = false;
  private liveRun = 0;
  /** The blocks and identifiers the core is reading, as one text; empty while it reads nothing. */
  private liveReading = "";
  private liveTimer: ReturnType<typeof setTimeout> | null = null;
  /** The run's own time is counted from its start: its moments are placed after the reading's seconds so far. */
  private liveBase = 0;
  private readonly liveSeen = new Map<string, number>();
  /** Which asking of a block for what else it knows was the last. */
  private beyondTurn = 0;
  /** The one question for the lists of a car and its engine: the codes and the live page wait for the same answer. */
  private listing: { of: Named; done: Promise<void> } | null = null;
  /** A start and a stop reach the core in the order they were made. */
  private liveCalls: Promise<unknown> = Promise.resolve();
  /** Readings under a battery's, one after another. */
  private lows = 0;
  /** Since when an ignition that is not on is asked about: its going off, or the last time the person had the car read. */
  private unlitAt = 0;
  /** Looks one after another at which something was wrong with the cable. */
  private hindered = 0;
  /** The car is met as soon as the cable sees a battery. */
  private waitingForBattery = false;
  /** What the core does to its digital model, one thing after another; and what its model was last put on with. */
  private bench: Promise<unknown> = Promise.resolve();
  private standing: Pick<Model, "scenario" | "lowBattery"> | null = null;

  constructor(
    private readonly core: Core,
    private readonly pace: Pace = PACE,
    private readonly cloud: Cloud = ourCloud,
  ) {}

  readonly subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  };
  readonly getState = (): SessionState => this.state;

  private set(next: Partial<SessionState>): void {
    this.state = { ...this.state, ...next };
    for (const listener of this.listeners) listener();
  }

  // ---------------------------------------------------------------- start

  /** Begin: the data, then the cable, watched for as long as the window is open. */
  start(): void {
    if (this.life % 2 === 1) return;
    const mine = (this.life += 1);
    void this.readData().then(() => this.watch(mine));
    void this.watchVoltage(mine);
  }

  stop(): void {
    if (this.life % 2 === 1) this.life += 1;
    this.run += 1;
    this.liveOn = false;
    this.liveSync();
    for (const check of Object.values(this.checks)) check.close();
  }

  private async readData(): Promise<void> {
    try {
      const there = await this.core.data();
      if (isReady(there)) return await this.dataIs(there);
      const code = remembered(CODE);
      if (code !== null) return await this.openKept(code);
      const path = remembered(FILE);
      if (path === null) return this.set({ data: { state: "absent", message: null } });
      await this.dataIs(await this.core.loadData(path));
    } catch (error) {
      this.set({ data: { state: "refused", message: String(error) } });
    }
  }

  private async dataIs(data: LibrarySnapshot): Promise<void> {
    if (!isReady(data)) {
      this.set({ data: { state: "refused", message: data.message }, dataUntil: null, cars: [], programmes: [] });
      return;
    }
    const catalogue = await this.core.cars();
    const isPro = data.issue?.edition === "PROFESSIONAL";
    rememberPro(isPro);
    this.set({
      data: { state: "ready", message: null },
      // Empty on a stamp of long ago.
      dataUntil: data.issue?.validUntil || null,
      isPro,
      cars: carsOf(catalogue),
      programmes: catalogue.programmes,
    });
  }

  /** The person shows where the data file is. */
  async chooseData(label: string): Promise<void> {
    const path = await this.core.pickData(label);
    if (path === null) return;
    this.run += 1;
    this.set({ ...EMPTY, data: { state: "reading", message: null }, stage: this.state.connected ? 1 : 0, general: null });
    try {
      const there = await this.core.loadData(path);
      if (isReady(there)) remember(FILE, there.directory ?? path);
      await this.dataIs(there);
    } catch (error) {
      this.set({ data: { state: "refused", message: String(error) } });
    }
    if (this.state.connected && this.state.model === null) void this.meet();
  }

  // ---------------------------------------------------------------- the data from our server

  /** The code a person typed: what every car needs, and the models the code opens, come from our server. */
  async enterCode(typed: string): Promise<void> {
    this.run += 1;
    this.set({ ...EMPTY, data: { state: "coming", message: null }, stage: this.state.connected ? 1 : 0, general: null });
    await this.bringAndOpen(typed);
    if (this.state.data.state === "ready" && this.state.connected && this.state.model === null) void this.meet();
  }

  private async bringAndOpen(typed: string): Promise<void> {
    this.set({ data: { state: "coming", message: null }, came: 0 });
    try {
      const code = tidy(typed);
      if (code.length !== CODE_LENGTH) throw new Refused("unknown");
      const { models } = await this.bringCopy(code, true);
      const opened = await this.core.openCopy();
      if (!isReady(opened)) throw new Refused("server");
      remember(CODE, code);
      // With the models at once, the car can be read where there is no internet. One that does not come now is asked
      // for before its check.
      for (const model of models ?? []) await this.bring(model).catch(() => undefined);
      await this.dataIs(opened);
    } catch (error) {
      this.set({ data: { state: "withheld", message: null, why: reasonOf(error).why, code: typed } });
    }
  }

  /**
   * At the start: the copy this computer has. Where its month is over or something of it is gone, the server is asked
   * first; else in silence, at every start, for another month and for a newer edition.
   */
  private async openKept(code: string): Promise<void> {
    const opened = await this.core.openCopy();
    if (!isReady(opened)) return this.bringAndOpen(code);
    await this.dataIs(opened);
    void this.renew(code).catch(() => undefined);
  }

  /**
   * A newer edition opens as soon as it is here, while no car is in hand: a page of a new version has nothing to show on
   * the data of the old one, and it stood empty until the next day's second start (2026-12-27). With a car in hand it
   * opens at the next start.
   */
  private async renew(code: string): Promise<void> {
    const { newer } = await this.bringCopy(code, false);
    const { stage, model, connected } = this.state;
    if (!newer || stage !== 0 || model !== null || connected) return;
    const opened = await this.core.openCopy();
    if (!isReady(opened)) return this.bringAndOpen(code);
    this.set({ general: null, names: {} });
    await this.dataIs(opened);
  }

  /** The card for a code, and whatever this computer has not got of the edition it names; the models the code opens. */
  private async bringCopy(code: string, shown: boolean): Promise<{ models: string[] | null; newer: boolean }> {
    const { card, models } = await this.cloud.card(code);
    let waited = await this.core.takeCard(card);
    const asked = new Set<string>();
    while (waited.length > 0) {
      // Taken and waited for still: the computer did not keep it.
      if (asked.has(waited[0].sha256)) throw new Refused("disk");
      asked.add(waited[0].sha256);
      waited = await this.fetchPart(code, waited[0], shown);
    }
    return { models, newer: asked.size > 0 };
  }

  private async fetchPart(code: string, part: LibraryPart, shown: boolean): Promise<LibraryPart[]> {
    const bytes = await this.cloud.part(code, part.sha256);
    const came = bytes.byteLength;
    const waited = await this.core.takePart(bytes);
    if (shown) this.set({ came: this.state.came + came });
    return waited;
  }

  /** One model's part of the data. */
  private async bring(programme: string): Promise<void> {
    const code = remembered(CODE);
    if (code === null) throw new Refused("unknown");
    for (let turn = 0; turn < 3; turn += 1) {
      const part = await this.core.awaitedPart(programme);
      if (part === null) return;
      try {
        await this.fetchPart(code, part, true);
      } catch (error) {
        // The server has a newer edition: it is brought and opened, and this part is asked of it.
        if (!(error instanceof Refused) || error.why !== "edition") throw error;
        await this.bringCopy(code, true);
        await this.dataIs(await this.core.openCopy());
      }
    }
    throw new Refused("server");
  }

  /**
   * The car is known, and only what this car needs is asked for: its model's part comes before its first check. What its
   * number says is then read again, for the engine's words are in that part. Nothing is returned where it did not come.
   */
  private async withItsData(mine: number, named: Named): Promise<Named | null> {
    const over = () => mine !== this.run;
    const awaited = await this.core.awaitedPart(named.car.programme);
    if (over()) return null;
    if (awaited === null) return named;
    this.set({ ...EMPTY, stage: 1, part: { named, why: null, models: null } });
    try {
      await this.bring(named.car.programme);
    } catch (error) {
      if (!over()) this.set({ part: { named, ...reasonOf(error) } });
      return null;
    }
    if (over()) return null;
    this.set({ part: null });
    if (named.vin === null || named.decoded === null) return named;
    const decoded = await this.core.decode(named.vin);
    return over() ? null : { ...named, decoded, engine: named.chosen ? named.engine : engineByNumber(named.car, decoded) };
  }

  /** The model's part did not come, or a digital model was not put on: once more, on the person's word. */
  async bringAgain(): Promise<void> {
    const { part, model, connected } = this.state;
    if (model !== null && !connected) return this.connectModel(model.car, model.engine, model.ignition);
    if (part === null || part.why === null) return;
    await this.check(++this.run, part.named);
  }

  // ---------------------------------------------------------------- the cable

  private async watch(mine: number): Promise<void> {
    while (this.life === mine) {
      // A model that was taken off leaves the core first: a look before that would find it in place of a cable.
      await this.bench;
      if (this.state.model === null) {
        try {
          await this.look(mine);
        } catch {
          this.hinder("unseen");
        }
      }
      await wait(this.pace.watch);
    }
  }

  /** Told from the second look on: a cable that is just starting up may refuse the first one, and nobody has anything to do about that. */
  private hinder(wrong: Trouble | null): void {
    this.hindered = wrong === null ? 0 : this.hindered + 1;
    const trouble = this.hindered > 1 ? wrong : null;
    if (trouble !== this.state.trouble) this.set({ trouble });
  }

  private async look(mine: number): Promise<void> {
    const nobodysNow = () => this.state.model !== null || this.life !== mine;
    let seen: AdapterSnapshot = await this.core.lookForCable();
    if (nobodysNow()) return;
    if (seen.state === "ADAPTER_DETECTED") {
      seen = await this.core.connect(seen.selectedAdapterPort ?? seen.adapters[0]?.port ?? null);
      if (nobodysNow()) return;
    }
    const connected = seen.state === "CONNECTED";
    this.hinder(wrongWith(seen));
    if (connected && !this.state.connected) {
      this.lows = 0;
      this.set({ connected: true, supply: null, volts: [] });
      // What the cable sees first decides: a car's battery, or nothing of a car's.
      void this.readVoltage().then(() => this.meet());
    } else if (!connected && this.state.connected) this.cableGone();
  }

  /** The cable is out. What was read stays on the screen; what was being read is not a result. */
  private cableGone(): void {
    this.run += 1;
    this.lows = 0;
    this.waitingForBattery = false;
    const read = this.state.stage === 3;
    this.set({ connected: false, supply: null, link: null, here: false, volts: [], ...this.brokenOff(), ...(read ? {} : EMPTY) });
    this.liveSync();
    void this.endChecks();
  }

  /** The cable is in the computer and sees no car's battery. What was read stays; nothing is asked until a battery is seen. */
  private carGone(): void {
    this.set({ supply: "none", volts: [] });
    this.outOfHand();
  }

  /**
   * The car is in hand no longer. What was confirmed on it ends, and what was being read of it is not a result; what was
   * read stays to be looked at. Its number is asked once the cable sees a battery again.
   */
  private outOfHand(): void {
    this.run += 1;
    this.waitingForBattery = true;
    const read = this.state.stage === 3;
    this.set({ here: false, ...this.brokenOff(), ...(read ? {} : { ...EMPTY, stage: 1 }) });
    // The live values are of the car that was in hand: they stop with it (2026-12-22).
    this.liveSync();
    void this.endChecks();
  }

  /** What was being read of a car that was read already: it is waited for no longer, and can be asked for again (2026-12-25). */
  private brokenOff(): Partial<SessionState> {
    const { software, stopStart, misfire, gearbox, gears, fuelTrim, adblue, chain, past } = this.state;
    const crashes = unanswered(this.state.crashes);
    return {
      ignition: null,
      gateway: null,
      clearing: null,
      refreshing: null,
      software: software === "reading" ? "idle" : software,
      stopStart: withoutItsCar(stopStart),
      misfire: withoutItsCar(misfire),
      gearbox: withoutItsCar(gearbox),
      gears: withoutItsCar(gears),
      fuelTrim: withoutItsCar(fuelTrim),
      adblue: withoutItsCar(adblue),
      chain: withoutItsCar(chain),
      crashes,
      alarm: alarmUnanswered(this.state.alarm),
      terrain: terrainUnanswered(this.state.terrain),
      // One that failed, or was broken off, is no answer: it is asked anew when the car is back.
      past: past === "failed" || isGoing(past) ? null : past,
      isCrashKept: this.state.isCrashKept || mayTellOfCrash(crashes),
      beyond: this.beyondEnded("LOST"),
    };
  }

  /**
   * The link the core holds, from a reading or a read: newer is later (2026-12-22). One that moved may be to another
   * car, so the car goes out of hand with it, at the first reading that says so: the readings running that keep the
   * battery shown through a dip keep no car (the third review, finding 01, 2026-12-25). The model is the car it was
   * put on as, and with no battery behind the cable no car is in hand to lose.
   */
  private noteLink(link: number): void {
    const was = this.state.link;
    if (link <= 0 || link === was) return;
    this.set({ link });
    if (was !== null && this.state.model === null && this.state.supply !== "none") this.outOfHand();
  }

  /** What a confirmation opened now is given on. */
  basis(): Basis {
    return { run: this.run };
  }

  /** Whether a confirmation was given on the car in hand now: nothing has moved the run, and the car is there. */
  holds(basis: Basis): boolean {
    return basis.run === this.run && this.state.here && this.state.connected;
  }

  private async watchVoltage(mine: number): Promise<void> {
    while (this.life === mine) {
      if (this.state.stage === 2 || isTried(this.state) || this.liveReading !== "") this.unlitAt = Date.now();
      // While a check waits for the engine to be started, or to start by itself, the voltage is not read: the starter's dip
      // looks like a cable out of the car, and the core ends its link to the car at one such reading (ADR-0055).
      if (this.state.connected && !isTried(this.state)) {
        await this.readVoltage();
        await this.readIgnition();
      }
      // While the cable waits for a car, the car is seen as soon as it is there.
      await wait(this.waitingForBattery ? this.pace.watch : this.pace.volts);
    }
  }

  private async readVoltage(): Promise<void> {
    try {
      const answer = await this.core.voltage();
      if (!this.state.connected) return;
      this.noteLink(answer.link);
      const was = this.state.supply;
      const next = supplyAfter(was, this.lows, answer.state);
      this.lows = next.lows;
      if (next.supply === "none" && was !== "none") return this.carGone();
      if (answer.state === "MEASURED" && answer.millivolts !== null) {
        this.set({ supply: "battery", volts: [...this.state.volts.slice(-59), answer.millivolts] });
      }
      // A cable that does not measure cannot say that a battery is there: the car is asked all the same.
      if (this.waitingForBattery && answer.state !== "NO_BATTERY" && answer.state !== "BUSY") void this.meet();
    } catch {
      // The next reading comes by itself.
    }
  }

  /**
   * How the car's ignition stands, by its own word (ADR-0063): asked as its check begins, and then with the voltage for as
   * long as it is on. One that is off, or does not tell, is asked for as long as a silent car is, and then left alone until
   * the person has the car read again: requests would keep it awake.
   */
  private async readIgnition(): Promise<void> {
    const { named, survey, stage, here, connected, ignition } = this.state;
    if (!connected || named === null || survey === null || (stage === 3 && !here)) return;
    const isOn = ignition !== null && ignition !== "OFF";
    if (!isOn && Date.now() - this.unlitAt > this.pace.askFor) {
      if (ignition !== null) this.set({ ignition: null });
      return;
    }
    const mine = this.run;
    try {
      const { state, position } = await this.core.ignition(this.contextOf(named));
      // Where something else is being read of the car, the next asking tells.
      if (mine !== this.run || (state !== "TOLD" && state !== "NOT_TOLD")) return;
      if (position === this.state.ignition) return;
      this.unlitAt = Date.now();
      this.set({ ignition: position });
    } catch {
      // The next asking comes by itself.
    }
  }

  // ---------------------------------------------------------------- the car's own number

  /** A car at the other end of the cable: who is it? */
  private async meet(): Promise<void> {
    if (this.state.data.state !== "ready") {
      if (this.state.stage === 0) this.set({ stage: 1 });
      return;
    }
    // The cable is in the computer and in no car: nothing is asked until a battery is seen.
    if (this.state.supply === "none") {
      this.waitingForBattery = true;
      if (this.state.stage === 0) this.set({ stage: 1 });
      return;
    }
    this.waitingForBattery = false;
    const mine = ++this.run;
    const read = this.state.stage === 3 ? this.state.named : null;
    if (read === null) this.set({ ...EMPTY, stage: 1, naming: "asking" });
    void this.readVoltage();
    const seen = await this.search(mine);
    if (mine !== this.run || seen === null) return;
    const named = this.nameOf(seen);
    // The same car back on the cable: what was read of it stands, and the car is in hand again.
    if (read !== null && seen.vin !== null && seen.vin === read.vin) {
      this.unlitAt = Date.now();
      this.set({ here: true });
      return this.liveSync();
    }
    // A car that gives no number cannot be told from another: what was read stays to be looked at,
    // and nothing is done with the car until it is checked again.
    if (read !== null && seen.vin === null) return;
    if (seen.vin === null) return this.set({ naming: "silent" });
    if (named === null) return this.set({ ...EMPTY, stage: 1, naming: "stranger", stranger: seen.vin });
    // The asking that found the number opens the car's session: its copy says whose it is.
    try {
      await this.core.beginSessionForNamedCar();
    } catch {
      if (mine === this.run) this.set({ naming: "silent" });
      return;
    }
    if (mine === this.run) await this.check(mine, named);
  }

  private async search(mine: number): Promise<CarIdentificationSnapshot | null> {
    const began = Date.now();
    for (;;) {
      let seen: CarIdentificationSnapshot;
      try {
        seen = await this.core.identify();
      } catch {
        // Asked and not answered: the page says so and offers to ask again, rather than asking for ever.
        if (mine === this.run) this.set({ naming: "silent" });
        return null;
      }
      if (mine !== this.run) return null;
      // The watch sees that the cable is gone and says so.
      if (seen.error?.category === "ADAPTER_NOT_FOUND") return null;
      if (seen.vin !== null || this.state.model !== null || Date.now() - began >= this.pace.askFor) return seen;
      await wait(this.pace.askAgain);
      if (mine !== this.run) return null;
    }
  }

  private nameOf(seen: CarIdentificationSnapshot): Named | null {
    const { vehicle, vin, decoded } = seen;
    if (vehicle === null) return null;
    const car = this.state.cars.find(
      (one) => one.programme === vehicle.vehicleProgram && one.marker === vehicle.yearBreakpoint,
    );
    if (car === undefined) return null;
    return {
      car,
      year: decoded?.modelYear ?? car.from,
      vin,
      decoded,
      engine: engineByNumber(car, decoded),
      chosen: false,
    };
  }

  /** Ask once more, on the person's word. */
  askAgain(): void {
    if (this.state.connected && this.state.model === null && this.state.stage === 1) void this.meet();
  }

  /** The car chosen from the list, where it could not name itself. */
  async choose(car: Car): Promise<void> {
    // With no battery behind the cable there is no car to check: nothing is asked until one is seen (2026-12-22).
    if (!this.state.connected || this.state.model !== null || this.state.supply === "none") return;
    const was = this.state.here ? this.state.named : null;
    const mine = ++this.run;
    // The number it gave stays the car's, whatever the data know of it: the car in hand keeps the number it named
    // itself by, and the same model keeps what that number said of it - the year with it (2026-12-22).
    const vin = was?.vin ?? this.state.stranger;
    const decoded = was !== null && was.car.key === car.key ? was.decoded : null;
    this.set({ ...EMPTY, stage: 1 });
    await this.core.beginSessionForNamedCar();
    if (mine !== this.run) return;
    await this.check(mine, {
      car,
      year: decoded?.modelYear ?? car.from,
      vin,
      decoded,
      engine: was !== null && decoded !== null ? was.engine : engineByNumber(car, decoded),
      chosen: was !== null && decoded !== null ? was.chosen : false,
    });
  }

  // ---------------------------------------------------------------- the check

  /** The car as the core's survey takes it. */
  contextOf({ car, decoded, engine, chosen }: Named): VehicleContextInput {
    const programme = this.state.programmes.find((one) => one.program === car.programme);
    const only = programme?.powertrains.length === 1 ? programme.powertrains[0] : null;
    const byNumber = chosen ? null : (decoded?.suggestedPowertrain ?? null);
    const powertrain = engine?.kind ?? byNumber ?? only;
    const variants =
      programme?.variantsByPowertrain?.find((one) => one.powertrain === powertrain)?.variants ?? [];
    return {
      vehicleProgram: car.programme,
      modelYear: car.from,
      powertrain,
      variant: variantOf(engine?.litres ?? null, variants) ?? (chosen ? null : (decoded?.suggestedVariant ?? null)),
      market: null,
      yearBreakpoint: car.marker,
    };
  }

  private async check(mine: number, seen: Named): Promise<void> {
    const over = () => mine !== this.run;
    try {
      const met = await this.withItsData(mine, seen);
      if (met === null) return;
      const engine = this.engineTold(met);
      const named = engine === null ? met : { ...met, engine, chosen: true };
      const context = this.contextOf(named);
      // Nothing is read of a car whose engine is not known: its own block would be left out, and what is shown would look
      // whole and not be (the owner, 2026-12-27: «без вибору двигуна ми не повинні давати йти далі»). It is asked for at
      // once, and the choice begins the check anew. Nor are its blocks looked up: that list would be thrown away, and the
      // choice stood in line behind it for five seconds, as if the press had not worked.
      const awaited = isEngineAwaited(named);
      this.set({ ...EMPTY, named, stage: 2, doing: awaited ? "engine" : null, checkVolts: this.state.volts.at(-1) ?? null });
      if (awaited) return;
      const survey = await this.core.survey(context);
      if (over()) return;
      const order = inOrder(survey.modules);
      this.set({ survey, order, doing: "configuration" });
      this.unlitAt = Date.now();
      await this.readIgnition();
      if (over()) return;
      void this.askOffers(named);
      await this.readConfiguration(context, over);
      if (over()) return;
      this.set({ doing: "blocks" });
      await this.ask(order, context, over);
      if (over()) return;
      await this.listen(context, over);
      if (over()) return;
      const records = this.readRecords(this.withCodes(), context, over);
      this.set({ doing: "mileage" });
      await this.readMileage(context, over);
      if (over()) return;
      this.set({ doing: "battery" });
      await this.readBattery(context, over);
      if (over()) return;
      this.set({ doing: "records" });
      await records;
      if (over()) return;
      await this.askOffers(named);
      if (over()) return;
      // The car is in hand where a block answered: a check nobody answered says nothing of a car (2026-12-22).
      this.set({ stage: 3, here: anyAnswered(this.state.answers), doing: null, now: null, readAt: new Date() });
      await this.keep();
    } catch (error) {
      if (over()) return;
      if (error instanceof CableGone) return this.cableGone();
      this.set({ ...EMPTY, stage: 1, naming: "silent" });
    }
  }

  /**
   * The engine the person has told for this car: in this window, or at an earlier start where the car has a number. It is
   * one of this model's: the same car named by hand as another model is asked about anew.
   */
  private engineTold(named: Named): Engine | null {
    const { model } = this.state;
    if (model !== null) return model.engine;
    const { vin, car } = named;
    const before = vin !== null && named.engine === null ? enginesTold()[vin] : undefined;
    const told = this.settled.get(nameOfEngines(named))?.id ?? before;
    return enginesOf(car).find((engine) => engine.id === told) ?? null;
  }

  private async readConfiguration(context: VehicleContextInput, over: () => boolean): Promise<void> {
    let seen = await this.core.startConfiguration(context);
    while (seen.state === "RUNNING") {
      await wait(this.pace.follow);
      if (over()) return;
      seen = await this.core.configuration();
    }
    if (over()) return;
    if (seen.error?.category === "ADAPTER_NOT_FOUND") throw new CableGone();
    this.set({ configuration: seen });
  }

  private async ask(blocks: ModuleSurveyEntry[], context: VehicleContextInput, over: () => boolean): Promise<void> {
    for (const block of blocks) {
      if (isAsked(block)) {
        this.set({ now: { block: block.ecuFamily, since: performance.now() } });
        const answer = await this.core.readCodes(block.ecuFamily, context);
        if (over()) return;
        if (answer.error?.category === "ADAPTER_NOT_FOUND") throw new CableGone();
        this.noteLink(answer.link);
        // The link moved under the check: it begins anew, and is not made of two (2026-12-25).
        if (over()) return;
        this.set({ answers: new Map(this.state.answers).set(block.ecuFamily, answer) });
      }
      this.set({ asked: Math.min(this.state.asked + 1, this.state.order.length), now: null });
    }
  }

  /** A line on which a whole check got no answer is listened to; nothing is sent. */
  private async listen(context: VehicleContextInput, over: () => boolean): Promise<void> {
    const quiet = ROUTES.flatMap((route) => {
      const on = this.state.order.filter((block) => isAsked(block) && block.backendRoute === route);
      const silent = on.every(
        (block) => this.state.answers.get(block.ecuFamily)?.error?.category === "NO_RESPONSE_FROM_ECU",
      );
      return on.length >= LINE_BLOCKS && silent ? [{ route, asked: on.length, heard: null as CaptureSnapshot | null }] : [];
    });
    if (quiet.length === 0) return;
    this.set({ quiet, doing: "listening" });
    for (const line of quiet) {
      const heard = await this.core.listen(line.route, LISTEN_SECONDS, context);
      if (over()) return;
      this.set({ quiet: this.state.quiet.map((one) => (one.route === line.route ? { ...one, heard } : one)) });
    }
  }

  private withCodes(): string[] {
    const { order, answers } = this.state;
    return order.map((entry) => entry.ecuFamily).filter((id) => (answers.get(id)?.dtcs.length ?? 0) > 0);
  }

  /**
   * What these blocks keep with their codes. It goes on beside what is read after it, for the core takes the runs in
   * turns, a request at a time; and a car that tells nothing of it is read all the same.
   */
  private async readRecords(blocks: string[], context: VehicleContextInput, over: () => boolean): Promise<void> {
    if (blocks.length === 0) return;
    try {
      let seen = await this.core.startRecords(context, blocks);
      while (!over()) {
        this.set({ records: seen.codes });
        if (seen.state !== "RUNNING") break;
        await wait(this.pace.follow);
        if (over()) return;
        seen = await this.core.records();
      }
    } catch {
      // The codes stand without it.
    }
    if (!over() && this.state.records.some((one) => (one.last ?? one.first)?.readings.length)) await this.loadNames();
  }

  /** The same, of blocks whose codes were read again later in the session. */
  private async readRecordsAgain(blocks: string[]): Promise<void> {
    const { named } = this.state;
    if (named === null || blocks.length === 0) return;
    const mine = this.run;
    await this.readRecords(blocks, this.contextOf(named), () => mine !== this.run);
    if (mine === this.run) await this.keep();
  }

  private async readMileage(context: VehicleContextInput, over: () => boolean): Promise<void> {
    let seen = await this.core.startMileage(context);
    while (seen.state === "RUNNING") {
      await wait(this.pace.follow);
      if (over()) return;
      seen = await this.core.mileage();
    }
    if (over()) return;
    if (seen.error?.category === "ADAPTER_NOT_FOUND") throw new CableGone();
    this.set({ mileage: seen });
  }

  /**
   * What the battery monitor keeps, asked of the blocks that keep it and
   * answered the check, the gateway first: on the first car read it gave
   * every value and the body block refused them. A block that stayed silent
   * is not asked again, and nothing is asked where no block keeps it.
   */
  private async readBattery(context: VehicleContextInput, over: () => boolean): Promise<void> {
    const keepers = this.state.order
      .filter((entry) => keepsBattery(entry) && this.state.answers.get(entry.ecuFamily)?.state === "SUCCEEDED")
      .map((entry) => entry.ecuFamily)
      .sort((a, b) => Number(b === FIRST_KEEPER) - Number(a === FIRST_KEEPER));
    if (keepers.length === 0) return this.set({ battery: null, batteryVolts: null });
    let seen = await this.core.startBattery(context, keepers);
    while (seen.state === "RUNNING") {
      await wait(this.pace.follow);
      if (over()) return;
      seen = await this.core.battery();
    }
    if (over()) return;
    if (seen.error?.category === "ADAPTER_NOT_FOUND") throw new CableGone();
    this.set({ battery: seen, batteryVolts: this.state.volts.at(-1) ?? null });
  }

  /**
   * What each block that answered says it is - its assembly, its software -
   * set against JLR's catalogue: asked once a car, when the configuration's
   * page is opened, and not as part of every check.
   */
  async readPassports(): Promise<void> {
    const { named, stage, connected, software, here } = this.state;
    if (named === null || stage !== 3 || !connected || !here || software !== "idle") return;
    const mine = this.run;
    const over = () => mine !== this.run;
    const blocks = this.state.order
      .filter((entry) => this.state.answers.get(entry.ecuFamily)?.state === "SUCCEEDED")
      .map((entry) => entry.ecuFamily);
    if (blocks.length === 0) return this.set({ software: "done" });
    this.set({ software: "reading" });
    try {
      let seen = await this.core.startPassports(this.contextOf(named), blocks);
      while (seen.state === "RUNNING") {
        if (over()) return;
        this.set({ passports: seen });
        await wait(this.pace.follow);
        if (over()) return;
        seen = await this.core.passports();
      }
      if (over()) return;
      this.set({ passports: seen, software: "done" });
      await this.keep();
    } catch {
      if (!over()) this.set({ software: "done" });
    }
  }

  // ---------------------------------------------------------------- the history

  /** The car's sessions this computer kept, read once a check: the model keeps none. */
  async readHistory(): Promise<void> {
    const { named, stage, history } = this.state;
    if (named === null || stage !== 3 || history !== null) return;
    const mine = this.run;
    let seen: SessionHistorySnapshot;
    try {
      seen = await this.core.history(named.vin);
    } catch {
      // Not read is not "no sessions": the page says so, and the next opening asks again.
      if (mine === this.run) this.set({ historyFailed: true });
      return;
    }
    if (mine === this.run) this.set({ history: seen, historyFailed: false });
  }

  /** Every car's sessions this computer kept (Professional, ADR-0049): the list that was read stands until the new one is. */
  async readEverySession(): Promise<void> {
    const turn = ++this.everyTurn;
    const every = await this.core.everySession().catch(() => "failed" as const);
    if (turn !== this.everyTurn) return;
    // One that could not be read is asked for again when it is next opened.
    this.set({ every, whole: new Map([...this.state.whole].filter(([, one]) => one !== null)) });
  }

  /**
   * One of them whole. The words of its codes are in its own car's data: where this computer has not got them, for a newer
   * edition of them came since, they are asked of our server first, and without them its codes stay bare.
   */
  async readWhole(kept: KeptSession): Promise<void> {
    const { startedUnixMs: started } = kept;
    if (this.state.whole.has(started) || this.opening.has(started)) return;
    this.opening.add(started);
    await this.bringWordsOf(kept);
    const one = await this.core.keptSession(started).catch(() => null);
    this.opening.delete(started);
    this.set({ whole: new Map(this.state.whole).set(started, one) });
  }

  /** Its car's data, where this computer has not got them: whether they came. */
  private async bringWordsOf({ car }: KeptSession): Promise<boolean> {
    try {
      const [part, code] = [car === null ? null : await this.core.awaitedPart(car.vehicle.vehicleProgram), remembered(CODE)];
      if (part === null || code === null) return false;
      await this.fetchPart(code, part, false);
      return true;
    } catch {
      return false;
    }
  }

  /**
   * A session's file from another computer (Professional, 2027-01-01): it stands among its car's sessions while the program
   * is open, and is not written to this computer's own. What it is called by there; nothing where the choice was cancelled,
   * or where the file shows no car - and then `file` says why.
   */
  async openFile(label: string): Promise<string | null> {
    if (this.choosing) return null;
    this.choosing = true;
    try {
      const path = await this.core.pickSession(label);
      if (path === null) return null;
      this.set({ file: "reading" });
      let { state, session } = await this.core.sessionFile(path);
      if (session !== null && (await this.bringWordsOf(session))) ({ state, session } = await this.core.sessionFile(path));
      if (state !== "OPENED" || session === null) {
        this.set({ file: state === "OPENED" ? "UNREADABLE" : state });
        return null;
      }
      const key = keyOfKept(session);
      this.set({ file: null, opened: [session, ...this.state.opened.filter((one) => keyOfKept(one) !== key)] });
      return key;
    } catch {
      this.set({ file: "UNREADABLE" });
      return null;
    } finally {
      this.choosing = false;
    }
  }

  /** Another session is looked at: what became of the last file is said no longer. */
  forgetFile(): void {
    if (this.state.file !== null && this.state.file !== "reading") this.set({ file: null });
  }

  // ---------------------------------------------------------------- the service procedures

  /**
   * SDD's service procedures of the car, by its data and what was read of its configuration (ADR-0051).
   * The car is asked nothing, so they are there for one that has been unplugged too.
   */
  async readProcedures(): Promise<void> {
    const { named, stage, procedures } = this.state;
    if (named === null || stage !== 3 || (procedures !== null && procedures !== "failed")) return;
    const mine = this.run;
    const seen = await this.core.procedures(this.contextOf(named)).catch(() => "failed" as const);
    if (mine === this.run && this.state.named === named) this.set({ procedures: seen });
  }

  // ---------------------------------------------------------------- from a complaint to its cause

  /**
   * What the driver may complain of on this car, by its data, its configuration and the codes it has now (ADR-0053).
   * The car is asked nothing. A list that was made for the same codes stands.
   */
  async readComplaints(codes: HeldFaultCode[]): Promise<void> {
    const { named, stage, complaints } = this.state;
    if (named === null || stage !== 3) return;
    if (complaints !== null && complaints !== "failed" && alike(complaints.codes, codes)) return;
    const mine = this.run;
    const turn = ++this.complaintTurn;
    const choice = await this.core
      .complaints({ context: this.contextOf(named), vin: named.vin, codes, complaints: [] })
      .catch(() => "failed" as const);
    if (mine !== this.run || turn !== this.complaintTurn || this.state.named !== named) return;
    this.set({ complaints: choice === "failed" ? choice : { codes, choice } });
  }

  /** What there is to look at because of the complaints chosen; of several askings the last one is answered. */
  async readCauses(codes: HeldFaultCode[], chosen: readonly string[]): Promise<void> {
    const { named, stage, causes } = this.state;
    if (named === null || stage !== 3) return;
    const turn = ++this.causeTurn;
    if (chosen.length === 0) return causes === null ? undefined : this.set({ causes: null });
    if (causes !== null && causes !== "failed" && alike([causes.codes, causes.chosen], [codes, chosen])) return;
    const mine = this.run;
    const list = await this.core
      .causes({ context: this.contextOf(named), vin: named.vin, codes, complaints: [...chosen] })
      .catch(() => "failed" as const);
    if (mine !== this.run || turn !== this.causeTurn || this.state.named !== named) return;
    this.set({ causes: list === "failed" ? list : { codes, chosen, list } });
  }

  /** What may be wrong where the car keeps these codes (ADR-0054), by its data alone; one already told of is not asked for again. */
  async readFaultCauses(codes: HeldFaultCode[]): Promise<void> {
    const { named, stage, faultCauses } = this.state;
    const asked = codes.filter((one) => !faultCauses.has(nameOfCode(one)));
    if (named === null || stage !== 3 || asked.length === 0) return;
    const mine = this.run;
    const told = await this.core.faultCauses({ context: this.contextOf(named), codes: asked }).catch(() => null);
    if (told === null || mine !== this.run) return;
    this.set({ faultCauses: new Map([...this.state.faultCauses, ...asked.map((one, at) => [nameOfCode(one), told.codes[at] ?? []] as const)]) });
  }

  // ---------------------------------------------------------------- the live values

  /**
   * What may be read of the car that has been checked, and what of it goes with its codes, by the data alone: asked when
   * the check is over, so that a code and the live page have it when they are opened.
   */
  readLists(): Promise<void> {
    const { named, stage, lists } = this.state;
    if (named === null || stage !== 3 || lists !== null) return Promise.resolve();
    if (this.listing?.of !== named) this.listing = { of: named, done: this.askLists(named) };
    return this.listing.done;
  }

  private async askLists(named: Named): Promise<void> {
    if (this.state.general === null) {
      // Without it the page offers what the data name for the blocks alone.
      const general = await this.core.general().catch((): ReadableIdentifierSummary[] => []);
      this.set({ general });
    }
    await this.loadNames();
    const ecuFamilies = this.answered().map((entry) => entry.ecuFamily);
    // Without them the blocks offer what the check brought, and no code has values of its own.
    const told = await this.core.liveLists({ context: this.contextOf(named), ecuFamilies }).catch(() => ({ modules: [] }));
    if (this.state.named !== named || this.state.stage !== 3) return;
    this.set({ lists: new Map(told.modules.map((one) => [one.ecuFamily, one])) });
  }

  private answered(): ModuleSurveyEntry[] {
    return this.state.order.filter((entry) => this.state.answers.get(entry.ecuFamily)?.state === "SUCCEEDED");
  }

  /** The page is open: its set is made for the car the first time, and the reading runs while the page stays open. */
  async openLive(): Promise<void> {
    this.liveOn = true;
    await this.readLists();
    const { named, stage, live } = this.state;
    if (this.liveOn && named !== null && stage === 3 && live?.car !== named.car.key) this.set({ live: this.usualOf(named) });
    this.liveSync();
  }

  private usualOf({ car }: Named): LiveState {
    const { lists, general } = this.state;
    return opening(car.key, widened(this.answered(), lists), general ?? []);
  }

  /** The values that go with a code, or a sensor to be tried, in place of the usual ones until it is put away (`null`). */
  lookAt(of: Subject | null): void {
    const { named, lists, live } = this.state;
    if (named === null || lists === null) return;
    const now = live?.car === named.car.key ? live : this.usualOf(named);
    this.set({ live: lookingAt(now, of, of === null ? [] : valuesOf(lists, of)) });
    this.liveSync();
  }

  /** The parameters' names in our words, once a window. */
  private async loadNames(): Promise<void> {
    if (this.state.names.ukr !== undefined) return;
    const names: NameTables = {};
    for (const code of ["ukr", "rus"] as const) {
      try {
        names[code] = await this.core.names(code);
      } catch {
        names[code] = {};
      }
    }
    this.set({ names });
  }

  /** The page is closed, or the car is no longer read: the reading stops, and what it showed stays. */
  closeLive(): void {
    this.liveOn = false;
    this.liveSync();
  }

  /** A parameter put in the set or taken out, while there is room. */
  liveChoose(key: string, on: boolean): void {
    const live = this.state.live;
    if (live === null || on === live.set.includes(key)) return;
    if (on) {
      if (!roomFor(live)(key)) return;
      // What is added is asked anew, even where every block refused the last set.
      this.set({ live: { ...live, set: [...live.set, key], halt: live.halt === "refused" ? null : live.halt } });
    } else {
      const kept = { ...live.kept };
      delete kept[key];
      this.liveSeen.delete(key);
      const out = (list: string[]) => list.filter((one) => one !== key);
      this.set({ live: { ...live, set: out(live.set), tiles: out(live.tiles), chart: out(live.chart), kept } });
    }
    this.liveSync();
  }

  /**
   * The block is asked for what others like it know and its own list has not (ADR-0064), each number once; the live
   * reading goes on meanwhile. The core asks one block at a time: the one before is asked no further.
   */
  async askBeyond(block: string): Promise<void> {
    const { named, stage, here, connected, lists } = this.state;
    const planned = lists?.get(block)?.beyond ?? 0;
    if (named === null || stage !== 3 || !here || !connected || planned === 0) return;
    const [mine, turn] = [this.run, ++this.beyondTurn];
    const over = () => mine !== this.run || turn !== this.beyondTurn;
    const tell = (told: Beyond) => this.set({ beyond: new Map(this.beyondEnded("GAVE_WAY")).set(block, told) });
    tell({ ...UNASKED, ecuFamily: block, planned });
    try {
      let seen = await this.inTurn(() => this.core.startBeyond({ ecuFamily: block, context: this.contextOf(named) }));
      while (!over()) {
        tell(seen.error === null ? seen : "failed");
        if (seen.state !== "RUNNING") break;
        await wait(this.pace.follow);
        if (over()) return;
        seen = await this.core.beyond();
      }
      if (!over()) await this.keep();
    } catch {
      if (!over()) tell("failed");
    }
  }

  private beyondEnded(why: "GAVE_WAY" | "LOST"): ReadonlyMap<string, Beyond> {
    return new Map([...this.state.beyond].map(([id, told]) => [id, askedNoFurther(told, why)]));
  }

  /** A row marked for a tile or for the chart; four of each at most. */
  liveMark(kind: "tiles" | "chart", key: string, on: boolean): void {
    const live = this.state.live;
    if (live === null || !live.set.includes(key)) return;
    const list = live[kind];
    if (on === list.includes(key)) return;
    if (on && list.filter((one) => live.set.includes(one)).length >= MARKS) return;
    this.set({ live: { ...live, [kind]: on ? [...list, key] : list.filter((one) => one !== key) } });
  }

  /** «Зупинити» and «Продовжити». */
  liveToggle(): void {
    const live = this.state.live;
    if (live === null) return;
    const reading = live.run && live.halt === null;
    this.set({ live: { ...live, run: !reading, halt: null } });
    this.liveSync();
  }

  private inTurn<T>(call: () => Promise<T>): Promise<T> {
    const next = this.liveCalls.then(call, call);
    this.liveCalls = next.catch(() => undefined);
    return next;
  }

  /** Whether the core should be reading, and what: started, started again with another set, or stopped. */
  private liveSync(): void {
    const { live, named, stage, connected } = this.state;
    const want =
      this.liveOn &&
      live !== null &&
      stage === 3 &&
      connected &&
      this.state.here &&
      live.car === named?.car.key &&
      live.run &&
      live.halt === null &&
      live.set.length > 0;
    const entries = want && live !== null ? entriesOf(live.set) : [];
    const what = entries.map((entry) => `${entry.ecuFamily} ${entry.identifier}`).join(",");
    if (this.liveTimer !== null) {
      clearTimeout(this.liveTimer);
      this.liveTimer = null;
    }
    if (what === this.liveReading) return;
    if (!want) return void this.liveStop();
    // A set that changes while it is read starts again a moment later.
    const delay = this.liveReading === "" ? 0 : this.pace.restart;
    this.liveTimer = setTimeout(() => {
      this.liveTimer = null;
      void this.liveStart(entries, what);
    }, delay);
  }

  private async liveStart(entries: LiveReadEntryRequest[], what: string): Promise<void> {
    const named = this.state.named;
    if (named === null) return;
    const mine = ++this.liveRun;
    this.liveReading = what;
    let seen: LiveReadSnapshot;
    try {
      seen = await this.inTurn(() => this.core.startLive(this.contextOf(named), entries));
    } catch {
      if (mine === this.liveRun) this.liveEnded("lost");
      return;
    }
    if (mine !== this.liveRun) return;
    this.liveBase = this.state.live?.t ?? 0;
    this.liveSeen.clear();
    this.take(seen);
    while (seen.state === "RUNNING") {
      await wait(this.pace.follow);
      if (mine !== this.liveRun) return;
      try {
        seen = await this.core.live();
      } catch {
        break;
      }
      if (mine !== this.liveRun) return;
      this.take(seen);
    }
    if (mine !== this.liveRun) return;
    // It stopped by itself: at ten minutes, with every block refusing, or with the cable gone.
    const why = seen.stoppedReason ?? "";
    this.liveEnded(/ten-minute cap/.test(why) ? "cap" : /every entry/.test(why) ? "refused" : "lost");
  }

  private liveEnded(halt: "cap" | "refused" | "lost"): void {
    this.liveReading = "";
    const live = this.state.live;
    if (live !== null) this.set({ live: { ...live, halt } });
    // What was read is in the session's own copy too (2026-12-22).
    void this.keep();
  }

  private async liveStop(): Promise<void> {
    this.liveRun += 1;
    if (this.liveReading === "") return;
    this.liveReading = "";
    try {
      this.take(await this.inTurn(() => this.core.stopLive()));
    } catch {
      // Stopped or gone: nothing is read either way.
    }
    // What was read is in the session's own copy too (2026-12-22).
    await this.keep();
  }

  /** What a look at the run brought: the newest reading of each parameter of the set, and its new moments. */
  private take(seen: LiveReadSnapshot): void {
    const live = this.state.live;
    if (live === null) return;
    const t = Math.max(live.t, this.liveBase + seen.elapsedMs / 1000);
    const chosen = new Set(live.set);
    const kept: Record<string, Kept> = { ...live.kept };
    for (const value of seen.values) {
      const key = keyOf(value.ecuFamily, value.identifier, value.name);
      if (!chosen.has(key)) continue;
      const had = kept[key] ?? { value: null, hist: [], min: null, max: null };
      const number = numberOf(value);
      const series = value.series ?? [];
      const from = this.liveSeen.get(key) ?? -1;
      const fresh = series.filter((point) => point.atMs > from).map((point): [number, number] => [this.liveBase + point.atMs / 1000, point.value]);
      if (series.length > 0) this.liveSeen.set(key, series[series.length - 1].atMs);
      kept[key] = {
        value,
        hist: number === null ? [] : [...had.hist, ...fresh].filter(([at]) => at >= t - WINDOW - 1),
        min: number === null || value.minimum === null ? had.min : Math.min(had.min ?? value.minimum, value.minimum),
        max: number === null || value.maximum === null ? had.max : Math.max(had.max ?? value.maximum, value.maximum),
      };
    }
    this.set({ live: { ...live, t, kept, entries: seen.entries, roundMs: seen.roundMs } });
  }

  // ---------------------------------------------------------------- the checks made with the car in hand

  /** Each is made while its page is open. */
  readonly checks = {
    stopstart: new Course<StopStartSnapshot>({
      ...this.handsOfChecks(),
      start: (car) => {
        this.set({ stopStartBefore: keptStopStart(this.state.stopStart, this.state.stopStartBefore) });
        return this.inTurn(() => this.core.startStopStart(this.stopStartOf(car)));
      },
      look: () => this.core.stopStart(),
      stop: () => this.inTurn(() => this.core.stopStopStart()),
      seen: () => this.state.stopStart,
      tell: (stopStart) => this.set({ stopStart }),
    }),
    misfire: new Course<MisfireSnapshot>({
      ...this.handsOfChecks(),
      start: (car) => {
        this.set({ misfireBefore: keptMisfire(this.state.misfire, this.state.misfireBefore) });
        return this.inTurn(() => this.core.startMisfire(this.contextOf(car)));
      },
      look: () => this.core.misfire(),
      stop: () => this.inTurn(() => this.core.stopMisfire()),
      seen: () => this.state.misfire,
      tell: (misfire) => this.set({ misfire }),
    }),
    gearbox: new Course<GearboxSnapshot>({
      ...this.handsOfChecks(),
      start: (car) => {
        this.set({ gearboxBefore: keptGearbox(this.state.gearbox, this.state.gearboxBefore) });
        return this.inTurn(() => this.core.startGearbox(this.gearboxOf(car)));
      },
      look: () => this.core.gearbox(),
      stop: () => this.inTurn(() => this.core.stopGearbox()),
      seen: () => this.state.gearbox,
      tell: (gearbox) => this.set({ gearbox }),
    }),
    gears: new Course<GearsSnapshot>({
      ...this.handsOfChecks(),
      start: (car) => {
        this.set({ gearsBefore: keptGears(this.state.gears, this.state.gearsBefore) });
        return this.inTurn(() => this.core.startGears(this.gearboxOf(car)));
      },
      look: () => this.core.gears(),
      stop: () => this.inTurn(() => this.core.stopGears()),
      seen: () => this.state.gears,
      tell: (gears) => this.set({ gears }),
    }),
    fueltrim: new Course<FuelTrimSnapshot>({
      ...this.handsOfChecks(),
      start: (car) => {
        this.set({ fuelTrimBefore: keptFuelTrim(this.state.fuelTrim, this.state.fuelTrimBefore) });
        return this.inTurn(() => this.core.startFuelTrim(this.contextOf(car)));
      },
      look: () => this.core.fuelTrim(),
      stop: () => this.inTurn(() => this.core.stopFuelTrim()),
      seen: () => this.state.fuelTrim,
      tell: (fuelTrim) => this.set({ fuelTrim }),
    }),
    adblue: new Course<AdBlueSnapshot>({
      ...this.handsOfChecks(),
      start: (car) => {
        const drives = this.drivesAdBlue;
        this.drivesAdBlue = false;
        this.set({ adblueBefore: keptAdBlue(this.state.adblue, this.state.adblueBefore) });
        return this.inTurn(() => this.core.startAdBlue(this.adblueOf(car), drives));
      },
      look: () => this.core.adblue(),
      stop: () => this.inTurn(() => this.core.stopAdBlue()),
      seen: () => this.state.adblue,
      // Its engine has said that there is no such tank: the page closes, and says so.
      tell: (adblue) => this.set(adblue !== "failed" && adblue.finding === "NOT_FITTED" ? { adblue, adblueOffer: "NOT_FITTED" } : { adblue }),
    }),
    chain: new Course<TimingChainSnapshot>({
      ...this.handsOfChecks(),
      start: (car) => {
        this.set({ chainBefore: keptChain(this.state.chain, this.state.chainBefore) });
        return this.inTurn(() => this.core.startChain(this.memoryOf(car)));
      },
      look: () => this.core.chain(),
      stop: () => this.inTurn(() => this.core.stopChain()),
      seen: () => this.state.chain,
      tell: (chain) => this.set({ chain }),
    }),
  };

  private handsOfChecks() {
    return {
      car: () => {
        const { named, stage, here, connected } = this.state;
        return stage === 3 && here && connected ? named : null;
      },
      rest: () => wait(this.pace.follow),
      keep: () => this.keep(),
    };
  }

  /** The drive on which the engine tries its catalyst (ADR-0059): begun by the person, where the check of the level has led to it. */
  async driveAdBlue(): Promise<void> {
    this.drivesAdBlue = true;
    try {
      await this.checks.adblue.begin();
    } finally {
      this.drivesAdBlue = false;
    }
  }

  private async endChecks(): Promise<void> {
    await Promise.all(Object.values(this.checks).map((check) => check.end()));
  }

  /** What the core needs to know of the car for the check of its stops and starts (ADR-0055). */
  private stopStartOf(named: Named): StopStartRequest {
    return { context: this.contextOf(named), vin: named.vin, automatic: this.gearboxes.get(nameOfEngines(named)) ?? null };
  }

  /** The gearbox's block is to have the car's own number (ADR-0057). */
  private gearboxOf(named: Named): GearboxRequest {
    return { context: this.contextOf(named), vin: named.vin };
  }

  /** SDD's menu asks for the year of some of these cars, and the number says it (ADR-0059). */
  private adblueOf(named: Named): AdBlueRequest {
    return { context: this.contextOf(named), vin: named.vin };
  }

  /** The number says whose a block is, on which side the driver sits, and the year where SDD's menu asks for it (ADR-0060, ADR-0065). */
  private memoryOf(named: Named): { context: VehicleContextInput; vin: string | null } {
    return { context: this.contextOf(named), vin: named.vin };
  }

  /**
   * Asks for one of the things the car's blocks remember: a few answers, and nobody is driving, so that the core reads them to
   * their end, whatever page is open meanwhile. It is told as it comes, and then kept with the session.
   */
  private async recall<S extends { state: string }>(what: Recalled, { before, start, look, tell }: Recall<S>): Promise<void> {
    const { named, stage, here, connected } = this.state;
    if (named === null || stage !== 3 || !here || !connected || this.recalling.get(what) === this.run) return;
    const mine = this.run;
    const isOver = () => mine !== this.run;
    this.recalling.set(what, mine);
    try {
      await before(isOver);
      if (isOver()) return;
      let seen = await this.inTurn(() => start(named));
      while (!isOver()) {
        tell(seen);
        if (seen.state !== "RUNNING") break;
        await wait(this.pace.follow);
        if (isOver()) return;
        seen = await look();
      }
      if (!isOver()) await this.keep();
    } catch {
      if (!isOver()) tell("failed");
    } finally {
      if (this.recalling.get(what) === mine) this.recalling.delete(what);
    }
  }

  /** What the airbags' block remembers of crashes (ADR-0060): asked when its view is opened, and anew on the person's word. */
  readCrashes(): Promise<void> {
    return this.recall("crashes", {
      before: () => this.set({ crashesBefore: keptCrashes(this.state.crashes, this.state.crashesBefore) }),
      start: (named) => this.core.startCrashes(this.memoryOf(named)),
      look: () => this.core.crashes(),
      tell: (crashes) => this.set({ crashes, isCrashKept: this.state.isCrashKept || mayTellOfCrash(crashes) }),
    });
  }

  /** What set the alarm off, by the body's block (ADR-0065): asked the same way. */
  readAlarm(): Promise<void> {
    return this.recall("alarm", {
      before: () => this.set({ alarmBefore: keptAlarm(this.state.alarm, this.state.alarmBefore) }),
      start: (named) => this.core.startAlarm(this.memoryOf(named)),
      look: () => this.core.alarm(),
      tell: (alarm) => this.set({ alarm }),
    });
  }

  /** How far and how long the car was driven in each of its modes for rough ground (ADR-0068): asked the same way. */
  readTerrain(): Promise<void> {
    return this.recall("terrain", {
      before: () => this.set({ terrainBefore: keptTerrain(this.state.terrain, this.state.terrainBefore) }),
      start: (named) => this.core.startTerrain(this.memoryOf(named)),
      look: () => this.core.terrain(),
      tell: (terrain) => this.set({ terrain }),
    });
  }

  /**
   * What the car remembers of its past (ADR-0062), for the report before buying: asked when that is first opened, and again on
   * the person's word where it failed. The report is made of the crashes too, and of the ground the car was driven on: the blocks
   * that keep those are asked first, where they were not asked yet.
   */
  readPast(): Promise<void> {
    return this.recall("past", {
      before: async (isOver) => {
        this.set({ past: null });
        const { crashOffer, crashes, crashesBefore } = this.state;
        if (crashOffer === "READY" && !isGoing(crashes) && keptCrashes(crashes, crashesBefore) === null) await this.readCrashes();
        // Its own page may have begun it.
        while (!isOver() && isGoing(this.state.crashes)) await wait(this.pace.follow);
        if (isOver()) return;
        const { terrainOffer, terrain, terrainBefore } = this.state;
        if (terrainOffer === "READY" && !isGoing(terrain) && keptTerrain(terrain, terrainBefore) === null) await this.readTerrain();
        while (!isOver() && isGoing(this.state.terrain)) await wait(this.pace.follow);
      },
      start: (named) => this.core.startPast(this.memoryOf(named)),
      look: () => this.core.past(),
      tell: (past) =>
        this.set(past === "failed" ? { past } : { past: isUnheard(past) ? "failed" : past, isCrashKept: this.state.isCrashKept || tellsOfCrash(past) }),
    });
  }

  /** Which of the checks this car has: by its data and what was read of its configuration; the car is asked nothing. */
  private async askOffers(named: Named): Promise<void> {
    const mine = this.run;
    const turn = ++this.offerTurn;
    // Where it cannot be said, the check itself says why it does not begin.
    const offers = await this.offersOf(named, "READY");
    if (mine === this.run && turn === this.offerTurn) this.set(offers);
  }

  /**
   * What the data say of each check; `unsaid` where they cannot be asked. An engine SDD has no word for has none of the checks
   * that go by the engine: by its capacity alone it would be given another engine's, and where the data wait for the engine
   * there is nothing left for a person to choose (2026-12-29).
   */
  private async offersOf(named: Named, unsaid: "READY" | "NO_CHECK"): Promise<Offers> {
    const context = this.contextOf(named);
    if (named.engine !== null && context.powertrain === null) {
      // In most cars the gearbox is one and the same with any engine: there it is not asked about.
      const request = { ...this.gearboxOf(named), context: { ...context, variant: null } };
      const [gearbox, gearsOffer, crashOffer, alarmOffer, terrainOffer] = await Promise.all([
        this.core.gearboxOffer(request).catch(() => unsaid),
        this.core.gearsOffer(request).catch(() => false),
        // The airbags, the alarm and the ground go by no engine.
        this.core.crashOffer(request).catch(() => unsaid),
        this.core.alarmOffer(request).catch(() => unsaid),
        this.core.terrainOffer(request).catch(() => unsaid),
      ]);
      return {
        stopStartOffer: "NO_CHECK",
        misfireOffer: "NO_CHECK",
        gearboxOffer: gearbox === "ENGINE_NOT_STATED" ? "NO_CHECK" : gearbox,
        gearsOffer,
        fuelTrimOffer: "NO_CHECK",
        adblueOffer: "NO_CHECK",
        chainOffer: "NO_CHECK",
        crashOffer,
        alarmOffer,
        terrainOffer,
      };
    }
    const [stopStartOffer, misfireOffer, gearboxOffer, gearsOffer, fuelTrimOffer, adblueOffer, chainOffer, crashOffer, alarmOffer, terrainOffer] = await Promise.all([
      this.core.stopStartOffer(this.stopStartOf(named)).catch(() => unsaid),
      this.core.misfireOffer(context).catch(() => unsaid),
      this.core.gearboxOffer(this.gearboxOf(named)).catch(() => unsaid),
      // It is a view of the gearbox's page, and a page does not wait for it.
      this.core.gearsOffer(this.gearboxOf(named)).catch(() => false),
      this.core.fuelTrimOffer(context).catch(() => unsaid),
      this.core.adblueOffer(this.adblueOf(named)).catch(() => unsaid),
      this.core.chainOffer(this.memoryOf(named)).catch(() => unsaid),
      this.core.crashOffer(this.memoryOf(named)).catch(() => unsaid),
      this.core.alarmOffer(this.memoryOf(named)).catch(() => unsaid),
      this.core.terrainOffer(this.memoryOf(named)).catch(() => unsaid),
    ]);
    return { stopStartOffer, misfireOffer, gearboxOffer, gearsOffer, fuelTrimOffer, adblueOffer, chainOffer, crashOffer, alarmOffer, terrainOffer };
  }

  /** The gearbox, where nothing the car says of itself tells it: asked once a car, for this window. */
  async chooseGearbox(automatic: boolean): Promise<void> {
    const { named } = this.state;
    if (named === null) return;
    this.gearboxes.set(nameOfEngines(named), automatic);
    await this.askOffers(named);
  }

  /** Read the car again; on a cable, whichever car it is now. */
  async recheck(): Promise<void> {
    const { model, named, connected, supply } = this.state;
    if (!connected || supply === "none") return;
    if (model === null && named?.vin != null && named.decoded !== null) {
      this.set({ stage: 1 });
      return this.meet();
    }
    if (named !== null) await this.check(++this.run, named);
  }

  /**
   * The engine, where the number does not settle it: the check waits for it (2026-12-27). Another one chosen after the
   * check opens what it opens - the engine's own block, for one - and nothing that has answered is asked again; a check
   * that is running begins anew.
   */
  async chooseEngine(engine: Engine): Promise<void> {
    const { named, stage, doing, model } = this.state;
    // Another engine is another digital model: it is put together with it, and read anew if it was being read.
    if (model !== null) return this.connectModel(model.car, engine, model.ignition);
    if (named === null) return;
    const next = { ...named, engine, chosen: true };
    this.settled.set(nameOfEngines(named), engine);
    // Asked once of a car.
    if (named.vin !== null) rememberEngine(named.vin, engine.id);
    if (doing === "engine") return this.check(++this.run, next);
    // The engine of a car that is not in hand is taken for when it is: nothing is read without the car (2026-12-22).
    const away = !this.state.connected || this.state.supply === "none" || (stage === 3 && !this.state.here);
    const isSame = JSON.stringify(this.contextOf(next)) === JSON.stringify(this.contextOf(named));
    // What was asked of the data for the engine before.
    const others = isSame ? {} : { lists: null, faultCauses: new Map(), beyond: new Map() };
    if (isSame || away) {
      this.set({ named: next, procedures: null, complaints: null, causes: null, ...others, ...UNTRIED });
      return this.askOffers(next);
    }
    const mine = ++this.run;
    if (stage !== 3) return this.check(mine, next);
    const over = () => mine !== this.run;
    const context = this.contextOf(next);
    // The engine gives the engine block its list: the live page's set is made anew, as at a new check.
    this.set({
      named: next,
      stage: 2,
      doing: "blocks",
      gateway: null,
      live: null,
      procedures: null,
      complaints: null,
      causes: null,
      ...others,
      ...UNTRIED,
    });
    try {
      const survey = await this.core.survey(context);
      if (over()) return;
      const order = inOrder(survey.modules);
      const routes = new Map(this.state.order.map((block) => [block.ecuFamily, block.requestId]));
      const kept = new Map(
        [...this.state.answers].filter(([id]) =>
          order.some((block) => block.ecuFamily === id && isAsked(block) && block.requestId === routes.get(id)),
        ),
      );
      const left = order.filter((block) => isAsked(block) && !kept.has(block.ecuFamily));
      this.set({ survey, order, answers: kept, asked: order.length - left.length });
      // The block that keeps the configuration may be one of those that waited; its copies in others decide nothing.
      if (!isConfigurationTold(this.state.configuration)) {
        this.set({ doing: "configuration" });
        await this.readConfiguration(context, over);
        if (over()) return;
        this.set({ doing: "blocks" });
      }
      await this.ask(left, context, over);
      if (over()) return;
      const records = this.readRecords(this.withCodes(), context, over);
      this.set({ doing: "mileage" });
      await this.readMileage(context, over);
      if (over()) return;
      this.set({ doing: "battery" });
      await this.readBattery(context, over);
      if (over()) return;
      this.set({ doing: "records" });
      await records;
      if (over()) return;
      await this.askOffers(next);
      if (over()) return;
      this.set({ stage: 3, here: anyAnswered(this.state.answers), doing: null, now: null });
      await this.keep();
    } catch (error) {
      if (over()) return;
      if (error instanceof CableGone) return this.cableGone();
      this.set({ stage: 3, doing: null, now: null });
    }
  }

  /** The session's own copy. What was read stands on the screen whether or not it could be kept. */
  private async keep(): Promise<void> {
    try {
      await this.core.keepSession();
      if (this.state.saveFailed) this.set({ saveFailed: false });
    } catch {
      // Said on the page; the next one tries again.
      this.set({ saveFailed: true });
    }
  }

  // ---------------------------------------------------------------- what a person asks for

  /**
   * The session's file where the person chooses, to be sent to us (2026-12-26): its path, or nothing where the choice was
   * cancelled. A crash the car remembers goes along only on the person's word (ADR-0060).
   */
  saveFile(label: string, withCrashes = false): Promise<string | null> {
    return this.core.saveSession(label, withCrashes);
  }

  /** Clear the codes of these blocks, each read again at once. The confirmation was the person's consent, and it ends here. */
  async clear(blocks: string[], basis: Basis): Promise<DtcClearSnapshot[] | NotDone> {
    const { named, stage } = this.state;
    // Confirmed on another car, or on reads over another link: nothing is asked (the re-audit of 2026-12-22).
    if (named === null || stage !== 3 || !this.holds(basis)) return "another car";
    if (blocks.some((block) => !readOver(this.state, block) || this.state.unsure.has(block))) return "read again";
    const mine = this.run;
    const context = this.contextOf(named);
    const results: DtcClearSnapshot[] = [];
    // The same car still on the cable, asked again after every wait and before every block.
    const still = () => mine === this.run && this.state.here && this.state.connected;
    await this.core.consent(true);
    try {
      for (const block of blocks) {
        if (!still()) break;
        this.set({ clearing: block });
        // The link of the read the person saw: the core sends nothing once the cable is on another (2026-12-22).
        const result = await this.core.clearCodes(block, context, this.state.answers.get(block)?.link ?? 0);
        // What came of it is told also where the cable was taken out meanwhile (2026-12-25); another car takes none of it.
        results.push(result);
        if (this.state.named !== named) break;
        // A clear that went out and was not answered may have cleared: the block is what it was read with again,
        // or not known, and it is not among the blocks cleared (2026-12-22).
        if (result.state !== "CLEARED" && result.state !== "UNKNOWN") continue;
        const was = this.state.answers.get(block);
        // A block the core could not read again after the clear: what it holds now is not known, so it
        // is no longer a block that answered with these codes, nor one with none.
        const after = was ? (result.codesAfter === null ? { ...was, state: "FAILED" as const, dtcs: [] } : { ...was, dtcs: result.codesAfter }) : undefined;
        const before: FoundBefore = this.state.cleared.get(block) ??
          this.state.unanswered.get(block) ?? { found: was?.dtcs ?? [], records: this.state.records.filter((one) => one.ecuFamily === block) };
        const isCleared = result.state === "CLEARED";
        // One that answered once is among those cleared, whatever a clear after that came to.
        const unanswered = new Map(this.state.unanswered);
        if (isCleared) unanswered.delete(block);
        else if (!this.state.cleared.has(block)) unanswered.set(block, before);
        this.set({
          // Gone with the codes: one that is there again is a new one.
          records: this.state.records.filter((one) => one.ecuFamily !== block),
          answers: after ? new Map(this.state.answers).set(block, after) : this.state.answers,
          unsure: unsureAfter(this.state.unsure, block, result.codesAfter !== null),
          cleared: isCleared ? new Map(this.state.cleared).set(block, { found: before.found, records: before.records, result }) : this.state.cleared,
          unanswered,
        });
      }
    } finally {
      await this.core.consent(false);
      this.set({ clearing: null });
    }
    void this.readRecordsAgain(blocks.filter((block) => (this.state.answers.get(block)?.dtcs.length ?? 0) > 0));
    await this.keep();
    return results.length === 0 ? "another car" : results;
  }

  /**
   * Run a self test or a reset as SDD's own data runs it on this car (ADR-0036, step 2). The confirmation was the
   * person's consent; it holds while the run does, and ends with it. The block's codes are what the run read again.
   */
  async runRoutine(proc: Proc, basis: Basis): Promise<RoutineRunSnapshot | NotDone | null> {
    const { named, stage } = this.state;
    if (named === null || stage !== 3 || !this.holds(basis)) return "another car";
    if (!readOver(this.state, proc.block)) return "read again";
    if (proc.held || proc.plan === null) return null;
    const mine = this.run;
    let seen: RoutineRunSnapshot | null = null;
    await this.core.consent(true);
    try {
      // The same car still on the cable after the wait for the consent.
      if (mine !== this.run || !this.state.here || !this.state.connected) return null;
      // The link of the read the person saw: the core starts nothing once the cable is on another (2026-12-22).
      seen = await this.core.startRoutine({
        ecuFamily: proc.block,
        testId: proc.testId,
        routine: proc.routine,
        context: this.contextOf(named),
        link: this.state.answers.get(proc.block)?.link ?? 0,
      });
      this.set({ routineRun: seen });
      while (seen.state === "RUNNING") {
        await wait(this.pace.follow);
        if (mine !== this.run) break;
        seen = await this.core.routine();
        this.set({ routineRun: seen });
      }
    } finally {
      await this.core.consent(false);
    }
    if (mine !== this.run || seen === null) return seen;
    const was = this.state.answers.get(proc.block);
    const after = seen.codesAfter;
    // A run that reached the block may have changed its codes: they are what it was read with again. Not read again, the
    // list keeps what the block held before, and it is said that this is not known to be there now (2026-12-25).
    const reached = seen.state !== "REFUSED" && seen.state !== "FAILED";
    this.set({
      answers: was && after ? new Map(this.state.answers).set(proc.block, { ...was, dtcs: after }) : this.state.answers,
      unsure: reached ? unsureAfter(this.state.unsure, proc.block, after !== null) : this.state.unsure,
      done: [...this.state.done, { kind: proc.kind, block: proc.block, name: proc.name, run: seen }],
    });
    if (reached && after !== null) void this.readRecordsAgain([proc.block]);
    await this.keep();
    return seen;
  }

  /** Stop the procedure that runs; the core stops it between two of its steps. */
  async stopRoutine(): Promise<void> {
    try {
      this.set({ routineRun: await this.core.stopRoutine() });
    } catch {
      // The run ends by itself at its time.
    }
  }

  /** Read the blocks behind a gateway, one at a time. The confirmation was the person's consent, and it ends with the run. */
  async readBehindGateway(subNetwork: string, basis: Basis): Promise<void> {
    const { named, stage, gateway } = this.state;
    // Confirmed on another car, or with the car gone: nothing is asked (2026-12-22).
    if (named === null || stage !== 3 || gateway !== null || !this.holds(basis)) return;
    const mine = this.run;
    const context = this.contextOf(named);
    this.set({ gateway: { subNetwork, snapshot: null, stopping: false } });
    await this.core.consent(true);
    try {
      // The car of the confirmation still in hand after the wait for the consent.
      if (!this.holds(basis)) return;
      let seen = await this.core.startBehindGateway(subNetwork, context);
      for (;;) {
        if (mine !== this.run) return;
        const behind = new Map(this.state.behind);
        for (const block of seen.modules) behind.set(block.ecuFamily, block);
        this.set({ behind, gateway: { subNetwork, snapshot: seen, stopping: this.state.gateway?.stopping ?? false } });
        if (seen.state !== "RUNNING") break;
        await wait(this.pace.follow);
        seen = await this.core.behindGateway();
      }
    } finally {
      await this.core.consent(false);
      if (mine === this.run) this.set({ gateway: null });
    }
    await this.keep();
  }

  /** Read these blocks' codes again over the link in hand: a clear or a procedure is confirmed on them (2026-12-22). */
  async refreshCodes(blocks: string[]): Promise<void> {
    const { named, stage, connected, here } = this.state;
    if (named === null || stage !== 3 || !connected || !here || this.state.refreshing !== null) return;
    const mine = this.run;
    const context = this.contextOf(named);
    try {
      for (const block of blocks) {
        this.set({ refreshing: block });
        const answer = await this.core.readCodes(block, context);
        if (mine !== this.run) return;
        this.noteLink(answer.link);
        // Read over another link than the car in hand: whose codes these are is asked first (2026-12-25).
        if (mine !== this.run) return;
        const brought = answer.state === "SUCCEEDED" && answer.negativeResponse === null;
        this.set({
          answers: new Map(this.state.answers).set(block, answer),
          unsure: brought ? unsureAfter(this.state.unsure, block, true) : this.state.unsure,
        });
      }
    } finally {
      if (mine === this.run) this.set({ refreshing: null });
    }
    void this.readRecordsAgain(blocks);
    await this.keep();
  }

  /** Let the block being read be the last. */
  async stopBehindGateway(): Promise<void> {
    const { gateway } = this.state;
    if (gateway === null || gateway.stopping) return;
    this.set({ gateway: { ...gateway, stopping: true } });
    await this.core.finishBehindGateway();
  }

  // ---------------------------------------------------------------- the digital model

  /**
   * The model in place of a cable. It is the car that was pressed from the press on, and what was wrong with the one
   * before it is wrong with this one; the core puts it together meanwhile.
   */
  async connectModel(car: Car, engine: Engine | null = firstEngineOf(car), ignition = false): Promise<void> {
    const mine = ++this.run;
    this.lows = 0;
    this.waitingForBattery = false;
    const model: Model = { scenario: 1, faults: 1, lowBattery: false, ...this.state.model, car, engine, ignition, shows: null };
    this.set({ ...EMPTY, model, supply: null, link: null, volts: [], connected: false, trouble: null });
    const named = await this.withItsData(mine, asChosen(model));
    if (named === null) return;
    await this.inItsTurn(() => this.putTogether(mine, named));
    // Its ignition was switched on while it was being put together.
    if (mine === this.run && this.state.connected && this.state.model?.ignition) await this.meetModel();
  }

  /** One thing after another is done to the core's model: a press overtaken by another finds at its turn that there is nothing to do. */
  private inItsTurn(work: () => Promise<void>): Promise<void> {
    const next = this.bench.then(work);
    this.bench = next.catch(() => undefined);
    return next;
  }

  private want(more: Partial<Model>): void {
    const { model } = this.state;
    if (model !== null) this.set({ model: { ...model, ...more } });
  }

  private async putTogether(mine: number, named: Named): Promise<void> {
    const over = () => mine !== this.run;
    if (over()) return;
    this.standing = null;
    await this.core.disconnect();
    await this.core.beginSession();
    if (over()) return;
    // What stands on the bench is the car the session describes last.
    const { modules } = await this.core.survey(this.contextOf(named));
    // Which checks it has, it is asked as it stands: how it is equipped the core knows only then (2027-01-02).
    await this.stand(over);
    if (over()) return;
    const shows = showsOf(modules.filter(isAsked), await this.offersOf(named, "NO_CHECK"));
    const now = this.state.model;
    if (over() || now === null) return;
    // The trouble of the car before may be one that this car cannot show.
    this.want({ shows, scenario: canShow(now.scenario, shows) ? now.scenario : now.faults });
    await this.putModelOn();
    if (!over()) this.set({ stage: 1 });
  }

  /** Whether what stands in the core is the model as it is wanted now. */
  private standsAsWanted({ scenario, lowBattery }: Model): boolean {
    return this.standing !== null && alike(this.standing, { scenario, lowBattery });
  }

  /** The core's model, as it is wanted at this moment, in the place of what stands there; `standing` says whether it is. */
  private async stand(isOver: () => boolean): Promise<void> {
    const { model } = this.state;
    if (isOver() || model === null || this.standsAsWanted(model)) return;
    const { scenario, lowBattery, engine } = model;
    const seen = await this.core.connectModel(scenario, lowBattery, engine?.id ?? null);
    // The core was looking up the blocks for the check that this press has ended: nothing was changed yet (2026-12-28).
    if (seen.error?.code === "SESSION_BUSY") {
      await wait(this.pace.follow);
      return this.stand(isOver);
    }
    this.standing = seen.state === "CONNECTED" ? { scenario, lowBattery } : null;
  }

  /** The core's model is brought to what is wanted of it now, and once more where another press has changed that meanwhile. */
  private async putModelOn(): Promise<void> {
    // None is wanted any more, or another car: that one is put together in its own turn.
    const isOver = () => (this.state.model?.shows ?? null) === null;
    const { model } = this.state;
    if (isOver() || model === null || (this.state.connected && this.standsAsWanted(model))) return;
    await this.stand(isOver);
    const now = this.state.model;
    if (isOver() || now === null) return;
    const connected = this.standing !== null;
    if (connected && !this.standsAsWanted(now)) return this.putModelOn();
    this.set({ connected, volts: [], trouble: connected ? null : "model" });
    if (!connected) return;
    // A low battery is said after two readings.
    await this.readVoltage();
    await this.readVoltage();
  }

  /** The model's ignition: on, it is met as a car is; off, what was read of it goes. One still being put together takes the wish along. */
  async switchIgnition(on: boolean): Promise<void> {
    this.want({ ignition: on });
    if (this.state.model !== null && this.state.connected) await this.meetModel();
  }

  /** The model as it is wanted now, from the start: what was read of it before goes, and with its ignition on it is read anew. */
  private async meetModel(): Promise<void> {
    const { model } = this.state;
    if (model === null) return;
    const mine = ++this.run;
    this.set({ ...EMPTY, stage: 1 });
    await this.inItsTurn(() => this.putModelOn());
    if (mine !== this.run) return;
    await this.core.beginSession();
    if (mine !== this.run) return;
    // A new session knows of no car yet, and what stands on the bench is the one it knows.
    await this.core.survey(this.contextOf(asChosen(model)));
    if (mine !== this.run || !model.ignition) return;
    const seen = await this.search(mine);
    if (mine !== this.run) return;
    const named = seen === null ? null : this.nameOf(seen);
    // One of the oldest cars does not name itself; the model is the car that was chosen all the same.
    await this.check(mine, named?.car.key === model.car.key ? named : asChosen(model));
  }

  /** What is wrong with the model: a car whose ignition is on is read anew with it. */
  async setScenario(scenario: number): Promise<void> {
    const { model, connected } = this.state;
    const next = Math.max(HEALTHY, Math.min(SILENT_LINE, scenario));
    if (model === null || !Number.isInteger(scenario) || next === model.scenario) return;
    this.want({ scenario: next, faults: isFaults(next) ? next : model.faults });
    if (!connected) return;
    if (model.ignition) await this.meetModel();
    else await this.inItsTurn(() => this.putModelOn());
  }

  /** The model's battery low or not; a car already read shows the battery it has now on the battery's page. */
  async setLowBattery(lowBattery: boolean): Promise<void> {
    if (this.state.model === null) return;
    const mine = this.run;
    this.want({ lowBattery });
    if (!this.state.connected) return;
    // Another battery is another drive: what was seen with the last one goes.
    await this.endChecks();
    await this.inItsTurn(() => this.putModelOn());
    const { named, stage, connected } = this.state;
    if (mine !== this.run || named === null || stage !== 3 || !connected) return;
    this.set(UNMADE);
    for (const check of Object.values(this.checks)) check.again();
    try {
      await this.readBattery(this.contextOf(named), () => mine !== this.run);
    } catch {
      // The next check reads it.
    }
  }

  async disconnectModel(): Promise<void> {
    this.run += 1;
    this.lows = 0;
    this.waitingForBattery = false;
    this.set({ ...EMPTY, model: null, connected: false, supply: null, link: null, volts: [], trouble: null });
    await this.inItsTurn(async () => {
      // Another was chosen meanwhile: it takes this one's place by itself.
      if (this.state.model !== null) return;
      this.standing = null;
      await this.core.disconnect();
      await this.core.beginSession();
    });
  }
}

/** The model's car as it was chosen, before it has said anything of itself. */
const asChosen = ({ car, engine }: Model): Named => ({ car, year: car.from, vin: null, decoded: null, engine, chosen: engine !== null });

/** Whether the block that keeps the configuration has given it, and so what is fitted can be said. */
export const isConfigurationTold = (configuration: CcfReadSnapshot | null): boolean =>
  configuration?.reads.some((one) => one.role === "sync" && one.state === "SUCCEEDED") ?? false;

const nameOfEngines = ({ vin, car }: Named): string => vin ?? car.key;
const isReady = (data: LibrarySnapshot): boolean => data.state === "LOADED" || data.state === "PARTIALLY_LOADED";
