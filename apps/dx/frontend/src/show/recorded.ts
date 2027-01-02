import type {
  AlarmMemorySnapshot,
  BatteryReadSnapshot,
  BeyondSnapshot,
  CarPastSnapshot,
  CauseAdvice,
  CauseList,
  CcfReadSnapshot,
  ComplaintChoice,
  CrashRecordSnapshot,
  DtcClearSnapshot,
  FaultCausesList,
  FaultRecordsSnapshot,
  FuelTrimSnapshot,
  GearboxSnapshot,
  HeldFaultCode,
  LiveReadEntryRequest,
  LiveReadSnapshot,
  LiveReadValue,
  MileageSurveySnapshot,
  MisfireSnapshot,
  ModulePassportSnapshot,
  ModuleReadSnapshot,
  RoutineRunSnapshot,
  StopStartSnapshot,
  SubNetworkReadSnapshot,
} from "../contracts.generated";
import type { Core } from "../core";
import { HEALTHY } from "../model";
import { nameOfCode } from "../session";

/**
 * The core of the show (ADR-0066): it has no data and no car. What it is asked, the digital model was asked beforehand, and
 * here are the answers it gave, at the pace it gave them. What was not written down it does not make up.
 */

/** What came of one asking, and after how many ms: an answer, or a run as it stood each time it was looked at. */
export type Film<A = unknown> = ReadonlyArray<readonly [after: number, answer: A]>;

/** One parameter read again and again: its words, and its readings in their order. */
export interface LiveRow extends Pick<LiveReadValue, "name" | "nameTexts" | "unit" | "note"> {
  readings: ReadonlyArray<readonly [value: string | null, state?: string, stateTexts?: Record<string, string>]>;
}

export interface Recording {
  /** By what is wrong with the model, and by the question («codes PCM»): of a model that is not well, what it answered otherwise. */
  stories: Record<string, Record<string, Film>>;
  /** By the block and the identifier. */
  live: Record<string, LiveRow[]>;
}

const DAY = 86_400_000;

/**
 * A recording as it is written: a part that stands in several places stands in the pool, and is named by its place there. The
 * model's moments are brought up to today by whole days, so that last night stays last night.
 */
export function unfolded({ madeUnixMs, pool, recording }: { madeUnixMs: number; pool: unknown[]; recording: unknown }, now = Date.now()): Recording {
  const since = Math.floor((now - madeUnixMs) / DAY) * DAY;
  const done: unknown[] = [];
  const open = (part: unknown, name = ""): unknown => {
    if (typeof part === "number") return name.endsWith("UnixMs") ? part + since : part;
    if (typeof part !== "object" || part === null) return part;
    if (Array.isArray(part)) return part.map((one) => open(one));
    if ("$" in part) return (done[part.$ as number] ??= open(pool[part.$ as number]));
    return Object.fromEntries(Object.entries(part).map(([key, one]) => [key, open(one, key)]));
  };
  return open(recording) as Recording;
}

/** One kind of run: how it stands is told by the time since it was begun. */
function player<S extends { state: string }>() {
  let film: Film<S> = [];
  let began = 0;
  let ended: S | null = null;
  const look = async (): Promise<S> => {
    const passed = performance.now() - began;
    return ended ?? film.reduce((last, next) => (next[0] <= passed ? next : last))[1];
  };
  return {
    start: (next: Film<S>): Promise<S> => {
      film = next;
      began = performance.now();
      ended = null;
      return look();
    },
    look,
    /** One that is over already keeps how it ended. */
    stop: async (as: Partial<S>): Promise<S> => {
      const last = await look();
      if (last.state === "RUNNING") ended = { ...last, ...as };
      return ended ?? last;
    },
  };
}

const numberIn = (value: string | null): number => (value === null || value.trim() === "" ? Number.NaN : Number(value));

/** One request takes the core so long, ms; and so many of the last readings are drawn. */
const REQUEST = 120;
const DRAWN = 60;

/** The live values as the core would have them after so long: one request after another, each row to its end and back. */
function liveAt(live: Recording["live"], asked: readonly LiveReadEntryRequest[], elapsedMs: number): LiveReadSnapshot {
  const roundMs = REQUEST * asked.length;
  const entries = asked.map((one, at) => ({
    ...one,
    routeId: "",
    routeValidation: "",
    reads: Math.max(0, Math.floor((elapsedMs - (at + 1) * REQUEST) / roundMs) + 1),
    failures: 0,
    dropped: false,
    reason: null,
    lastResponseHex: null,
    negativeResponse: null,
  }));
  const values = entries.flatMap(({ ecuFamily, identifier, reads }, at) =>
    (reads === 0 ? [] : (live[`${ecuFamily} ${identifier}`] ?? [])).map(({ readings, ...row }): LiveReadValue => {
      const isNumber = readings.every(([value]) => Number.isFinite(numberIn(value)));
      const turn = Math.max(1, 2 * (readings.length - 1));
      const reading = (k: number) => readings[Math.min(k % turn, turn - (k % turn))];
      const atMs = (k: number) => (at + 1) * REQUEST + k * roundMs;
      const [value, state = null, stateTexts = {}] = reading(reads - 1);
      const numbers = isNumber ? readings.slice(0, reads).map(([value]) => numberIn(value)) : [];
      const first = Math.max(0, reads - DRAWN);
      return {
        ecuFamily,
        identifier,
        ...row,
        value,
        state,
        stateTexts,
        raw: null,
        minimum: isNumber ? Math.min(...numbers) : null,
        maximum: isNumber ? Math.max(...numbers) : null,
        samples: reads,
        atMs: atMs(reads - 1),
        series: isNumber ? Array.from({ length: reads - first }, (_, k) => ({ atMs: atMs(first + k), value: numberIn(reading(first + k)[0]) })) : [],
      };
    }),
  );
  return {
    state: "RUNNING",
    entries,
    values,
    rounds: entries.at(-1)?.reads ?? 0,
    samples: entries.reduce((sum, { reads }) => sum + reads, 0),
    elapsedMs,
    roundMs,
    cadenceFloorMs: 0,
    timeCapMs: 0,
    routeValidation: "",
    stoppedReason: null,
    error: null,
    reportAvailable: false,
  };
}

const TURNS: ReadonlyArray<CauseAdvice["turn"]> = ["FIRST", "NEXT", "GENERAL"];

/** What several complaints lead to, as one list: an advice that stands in two of them stands once, at its nearest turn. */
function together(lists: readonly CauseList[]): CauseList {
  const nearer = (one: CauseAdvice, two: CauseAdvice) => TURNS.indexOf(one.turn) - TURNS.indexOf(two.turn);
  // As the core puts them: the codes stand after what else is looked at first, in their own order.
  const codeIn = ({ kind, codes }: CauseAdvice) => (kind === "CODE" ? 1 + codes[0] : 0);
  const advice = new Map<string, CauseAdvice>();
  for (const one of lists.flatMap((list) => list.advice)) {
    // A code has no title: which one it is, is all there is to tell it by.
    const what = JSON.stringify([one.kind, one.title, one.number, one.procedure, one.selfTest, one.page, one.kind === "CODE" ? one.codes : null]);
    const known = advice.get(what);
    if (known === undefined || nearer(one, known) < 0) advice.set(what, one);
  }
  return {
    codes: [...new Set(lists.flatMap((list) => list.codes))],
    advice: [...advice.values()].sort((one, two) => nearer(one, two) || codeIn(one) - codeIn(two)),
    notDone: [...new Map(lists.flatMap((list) => list.notDone).map((one) => [JSON.stringify(one), one])).values()],
    waitingForEngine: Math.max(...lists.map((list) => list.waitingForEngine)),
    byConfiguration: lists.some((list) => list.byConfiguration),
  };
}

const ENDED = { state: "FINISHED", verdict: "ENDED" } as const;

export function recordedCore({ stories, live }: Recording): Core {
  const well = stories[HEALTHY];
  let story = well;
  /** The low battery has films of its own. */
  let battery = "";
  /** The blocks whose codes were erased, until the model is another. */
  const cleared = new Set<string>();

  const filmOf = <A>(asked: string, of = story): Film<A> => {
    const film = of[asked] ?? well[asked];
    if (film === undefined) throw new Error(`not in the show: ${asked}`);
    return film as Film<A>;
  };
  const once = async <A>(asked: string, of = story): Promise<A> => {
    const [after, answer] = filmOf<A>(asked, of)[0];
    await new Promise((go) => setTimeout(go, after));
    return answer;
  };
  const absent = (what: string) => () => Promise.reject(new Error(`not in the show: ${what}`));

  /** An answer tells of codes by their places in what was asked: the same codes have other places now, and those erased have none. */
  const placesIn = (codes: readonly HeldFaultCode[]) => {
    const before = (story.held?.[0][1] ?? []) as HeldFaultCode[];
    return (places: readonly number[]): number[] =>
      places.map((at) => codes.findIndex((one) => nameOfCode(one) === nameOfCode(before[at]))).filter((at) => at >= 0).sort((one, two) => one - two);
  };
  const dtcsOf = (block: string) => (cleared.has(block) ? [] : filmOf<ModuleReadSnapshot>(`codes ${block}`)[0][1].dtcs);

  const runs = {
    configuration: player<CcfReadSnapshot>(),
    mileage: player<MileageSurveySnapshot>(),
    records: player<FaultRecordsSnapshot>(),
    battery: player<BatteryReadSnapshot>(),
    stopStart: player<StopStartSnapshot>(),
    misfire: player<MisfireSnapshot>(),
    gearbox: player<GearboxSnapshot>(),
    fuelTrim: player<FuelTrimSnapshot>(),
    crashes: player<CrashRecordSnapshot>(),
    alarm: player<AlarmMemorySnapshot>(),
    past: player<CarPastSnapshot>(),
    passports: player<ModulePassportSnapshot>(),
    beyond: player<BeyondSnapshot>(),
    routine: player<RoutineRunSnapshot>(),
    behind: player<SubNetworkReadSnapshot>(),
  };
  const reading = { entries: [] as readonly LiveReadEntryRequest[], began: 0 };
  const lookLive = async () => liveAt(live, reading.entries, performance.now() - reading.began);

  return {
    data: () => once("data"),
    loadData: absent("a file of the data"),
    pickData: async () => null,
    cars: () => once("cars"),
    takeCard: absent("the data"),
    takePart: absent("the data"),
    openCopy: absent("the data"),
    awaitedPart: async () => null,
    decode: absent("a number"),

    lookForCable: () => once("cable"),
    connect: absent("a cable"),
    connectModel: (scenario, lowBattery) => {
      const next = stories[scenario] ?? well;
      if (next !== story) cleared.clear();
      story = next;
      battery = lowBattery ? " low" : "";
      return once("connect");
    },
    disconnect: () => once("cable"),
    voltage: () => once(`voltage${battery}`),
    ignition: () => once("ignition"),

    identify: () => once("identify"),
    survey: () => once("survey"),
    startConfiguration: async () => runs.configuration.start(filmOf("configuration")),
    configuration: runs.configuration.look,
    readCodes: async (block) => ({ ...(await once<ModuleReadSnapshot>(`codes ${block}`)), dtcs: dtcsOf(block) }),
    listen: absent("a silent line"),
    startMileage: async () => runs.mileage.start(filmOf("mileage")),
    mileage: runs.mileage.look,
    startRecords: async (_, blocks) =>
      runs.records.start(
        filmOf<FaultRecordsSnapshot>("records").map(([after, seen]) => [
          after,
          { ...seen, codes: seen.codes.filter(({ ecuFamily }) => blocks.includes(ecuFamily) && !cleared.has(ecuFamily)) },
        ]),
      ),
    records: runs.records.look,
    startBattery: async () => runs.battery.start(filmOf(`battery${battery}`)),
    battery: runs.battery.look,

    stopStartOffer: () => once("offer stopStart"),
    startStopStart: async () => runs.stopStart.start(filmOf("stopStart")),
    stopStart: runs.stopStart.look,
    stopStopStart: () => runs.stopStart.stop(ENDED),
    misfireOffer: () => once("offer misfire"),
    startMisfire: async () => runs.misfire.start(filmOf("misfire")),
    misfire: runs.misfire.look,
    stopMisfire: () => runs.misfire.stop(ENDED),
    gearboxOffer: () => once("offer gearbox"),
    startGearbox: async () => runs.gearbox.start(filmOf("gearbox")),
    gearbox: runs.gearbox.look,
    stopGearbox: () => runs.gearbox.stop(ENDED),
    gearsOffer: () => once("offer gears"),
    startGears: absent("the gears"),
    gears: absent("the gears"),
    stopGears: absent("the gears"),
    fuelTrimOffer: () => once("offer fuelTrim"),
    startFuelTrim: async () => runs.fuelTrim.start(filmOf("fuelTrim")),
    fuelTrim: runs.fuelTrim.look,
    stopFuelTrim: () => runs.fuelTrim.stop(ENDED),
    // The engine of the show runs on petrol, and the chain of a diesel alone is measured.
    chainOffer: async () => "NO_CHECK",
    startChain: absent("the timing chain"),
    chain: absent("the timing chain"),
    stopChain: absent("the timing chain"),
    adblueOffer: () => once("offer adblue"),
    startAdBlue: absent("the exhaust fluid"),
    adblue: absent("the exhaust fluid"),
    stopAdBlue: absent("the exhaust fluid"),

    crashOffer: () => once("offer crashes"),
    startCrashes: async () => runs.crashes.start(filmOf("crashes")),
    crashes: runs.crashes.look,
    alarmOffer: () => once("offer alarm"),
    startAlarm: async () => runs.alarm.start(filmOf("alarm")),
    alarm: runs.alarm.look,
    // The car of the show has no switch for the ground it goes on.
    terrainOffer: async () => "NO_CHECK",
    startTerrain: absent("the modes for rough ground"),
    terrain: absent("the modes for rough ground"),
    startPast: async () => runs.past.start(filmOf("past")),
    past: runs.past.look,
    startPassports: async () => runs.passports.start(filmOf("passports")),
    passports: runs.passports.look,

    startLive: (_, entries) => {
      Object.assign(reading, { entries, began: performance.now() });
      return lookLive();
    },
    live: lookLive,
    stopLive: async () => ({ ...(await lookLive()), state: "STOPPED" }),
    startBeyond: async ({ ecuFamily }) => {
      const startedUnixMs = Date.now();
      return runs.beyond.start(filmOf<BeyondSnapshot>(`beyond ${ecuFamily}`).map(([after, seen]) => [after, { ...seen, startedUnixMs }]));
    },
    beyond: runs.beyond.look,
    general: () => once("general"),
    names: (language) => once(`names ${language}`),

    history: () => once("history"),
    everySession: () => once("history"),
    keptSession: async () => null,
    pickSession: async () => null,
    sessionFile: absent("a session's file"),

    procedures: () => once("procedures"),
    complaints: async ({ codes }) => {
      const places = placesIn(codes);
      const { groups } = await once<ComplaintChoice>("complaints");
      return {
        groups: groups.map((group) => ({
          ...group,
          complaints: group.complaints.map((one) => ({ ...one, codes: places(one.codes), byCode: one.byCode && places(one.codes).length > 0 })),
        })),
      };
    },
    causes: async ({ codes, complaints }) => {
      const places = placesIn(codes);
      const lists = complaints.map(async (id) => {
        const told = await once<CauseList>(`causes ${id}`);
        // Every code it was told for is erased: what is left is what a well model's complaint leads to.
        const list = told.codes.length > 0 && places(told.codes).length === 0 ? await once<CauseList>(`causes ${id}`, well) : told;
        return { ...list, codes: places(list.codes), advice: list.advice.map((one) => ({ ...one, codes: places(one.codes) })) };
      });
      return together(await Promise.all(lists));
    },
    faultCauses: async ({ codes }) => {
      const places = placesIn(codes);
      const told = await once<FaultCausesList>("faultCauses");
      return { codes: codes.map((_, at) => told.codes.find((_list, was) => places([was])[0] === at) ?? []) };
    },
    liveLists: () => once("lists"),

    consent: () => once("report"),
    clearCodes: async (block) => {
      const done = await once<DtcClearSnapshot>(`clear ${block}`);
      cleared.add(block);
      return done;
    },
    startRoutine: async ({ ecuFamily, testId, routine }) => {
      // The block holds what it held: what a run was written down with is a well model's.
      const codes = dtcsOf(ecuFamily);
      const film = filmOf<RoutineRunSnapshot>(`routine ${ecuFamily} ${routine ?? testId}`);
      return runs.routine.start(film.map(([after, seen]) => [after, { ...seen, codesBefore: codes, codesAfter: seen.codesAfter && codes }]));
    },
    routine: runs.routine.look,
    stopRoutine: () => runs.routine.stop({ state: "STOPPED" }),
    startBehindGateway: async (subNetwork) => runs.behind.start(filmOf(`behind ${subNetwork}`)),
    behindGateway: runs.behind.look,
    finishBehindGateway: () => runs.behind.stop({ state: "FINISHED" }),

    beginSession: async () => undefined,
    beginSessionForNamedCar: async () => undefined,
    keepSession: async () => null,
    saveSession: async () => null,
  };
}
