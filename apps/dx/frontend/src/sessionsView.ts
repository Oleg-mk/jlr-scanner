import codeWords from "./codes.json";
import { endOfAdBlue, figuresOfAdBlue } from "./adblueView";
import { endOfAlarm, figuresOfAlarm, keptAlarm } from "./alarmView";
import { carFits, carName, yearsOf, type Car } from "./cars";
import { endOfChain, figuresOfChain } from "./chainView";
import type { AlarmMemory, CrashRecords, KeptAdBlue, KeptFuelTrim, KeptGearbox, KeptGears, KeptMisfire, KeptSession, KeptStopStart, KeptTimingChain, MileageReading, TerrainModes } from "./contracts.generated";
import { keptAdBlue, keptChain, keptFuelTrim, keptGearbox, keptGears, keptMisfire, keptStopStart } from "./course";
import { endOfCrashes, figuresOfCrashes, keptCrashes } from "./crashView";
import { engineOf, modelWithEngine } from "./engines";
import { endOfFuelTrim, tableOf } from "./fuelTrimView";
import { endOfGearbox, figuresOf } from "./gearboxView";
import { endOfGears, figuresOfGears } from "./gearsView";
import { endOfMisfire } from "./misfireView";
import { STRETCHED_CHAIN, type Model } from "./model";
import { gatewaysOf, voltsText } from "./sayings";
import { keyOfKept, type Named, type SessionState } from "./session";
import { endOfTrial } from "./stopStartView";
import { endOfTerrain, figuresOfTerrain, keptTerrain } from "./terrainView";
import { PROGRAM } from "./version";
import { ANSWERED, faultsOf, routeName, SILENT, type Block, type Fault, type FaultState, type View } from "./view";
import { blocks as blocksWord, counts, said, T, W, type Wording } from "./words";

/**
 * «Історія сесій» (the prototype's, the owner's «так роби» of 2026-12-08 and «Так, робимо»
 * of 2026-12-15): this car's sessions, newest first - the one under way as it stands, the
 * earlier ones as their files kept them, or, for the digital model, which keeps nothing,
 * the model's own - and any of them beside the one before it. Facts, no verdict.
 */
export interface Sess {
  key: string;
  current: boolean;
  date: Date;
  /** What was done, in words. */
  did: string[];
  /** The codes as they stand at the session's end, and what its check found before any clear. */
  faults: Fault[] | null;
  found: Fault[] | null;
  km: number | null;
  kmUnit: string;
  /** How many blocks hold the kilometres shown. */
  same: number | null;
  answered: number | null;
  silent: number;
  notRead: number;
  gate: number;
  quiet: string[];
  /** The cable's voltage at the check, and with the engine running, millivolts. */
  volts: number | null;
  running: number | null;
  /** The blocks that answered: a code of a block silent in one of two sessions is compared with nothing. */
  heard: ReadonlySet<string> | null;
  /** The blocks whose codes were cleared; "*" every block that answered. */
  cleared: ReadonlySet<string> | null;
  /** The blocks that gave no answer to a clear: whether they cleared is not known (2027-01-01). */
  unanswered: string[];
  mute: string[];
  unread: string[];
  gateLeft: string[];
  unseen: string[];
  /** The blocks that answered and refused their codes: none of their codes is known (2026-12-22). */
  refused: string[];
  /** The blocks cleared and not read again after it: what they hold since is not known (2026-12-22). */
  unreadAfterClear: string[];
  /** The blocks read through a gateway that did not tell them from itself: their codes may be its own (2026-12-22). */
  mayBeGateway: string[];
  /** The check of the engine's own stops and starts, and how it ended (ADR-0055). */
  stopStart: KeptStopStart | null;
  /** The check for misfires, and what was counted in each cylinder (ADR-0056). */
  misfire: KeptMisfire | null;
  /** The check of what the gearbox has learned, and the numbers it goes by (ADR-0057). */
  gearbox: KeptGearbox | null;
  /** The check of whether its gears engage, and how each of them has done (ADR-0057). */
  gears: KeptGears | null;
  /** The check of the mixture, and every number it read (ADR-0058). */
  fuelTrim: KeptFuelTrim | null;
  /** The checks of the exhaust fluid: the tank, its codes, and the drive (ADR-0059). */
  adblue: KeptAdBlue | null;
  /** The check of the timing chain, and both its angles (ADR-0067). */
  timingChain: KeptTimingChain | null;
  /** What the airbags' block remembers of crashes (ADR-0060). */
  crashRecords: CrashRecords | null;
  /** What the body's block remembers of the alarm (ADR-0065). */
  alarmMemory: AlarmMemory | null;
  /** On what ground the car was driven, by the block that counts it (ADR-0068). */
  terrainModes: TerrainModes | null;
  /** The program and the version that read the car; none for the digital model's own past (2026-12-26). */
  writtenBy: string | null;
  /** It was opened from a file, and this computer does not keep it (2027-01-01). */
  isFromFile: boolean;
}

/** The numbers of a check, for the one who judges by the report. */
export interface Figures {
  head: readonly string[];
  lines: ReadonlyArray<readonly string[]>;
  /** Its cells are sentences, which may take more than one line. */
  isSaid?: boolean;
}
type Tried = Pick<Sess, "stopStart" | "misfire" | "gearbox" | "gears" | "fuelTrim" | "adblue" | "timingChain" | "crashRecords" | "alarmMemory" | "terrainModes">;
/** What was asked of the car on its own page, as the history and the report tell of it: a name, how it ended, and its numbers where there are any. */
export const TRIED: ReadonlyArray<{ name: string; did: string; end: (x: Tried) => string | null; figures?: (x: Tried) => Figures | undefined }> = [
  { name: W("Стоп-старт"), did: W("стоп-старт"), end: (x) => endOfTrial(x.stopStart) },
  { name: W("Пропуски запалювання"), did: W("пропуски запалювання"), end: (x) => endOfMisfire(x.misfire) },
  {
    name: W("Коробка передач"),
    did: W("коробка передач"),
    end: (x) => endOfGearbox(x.gearbox),
    figures: (x) => figuresOf(x.gearbox),
  },
  { name: W("Передачі коробки"), did: W("передачі коробки"), end: (x) => endOfGears(x.gears), figures: (x) => figuresOfGears(x.gears) },
  { name: W("Паливна суміш"), did: W("паливна суміш"), end: (x) => endOfFuelTrim(x.fuelTrim), figures: (x) => tableOf(x.fuelTrim) },
  { name: W("Ланцюг ГРМ"), did: W("ланцюг ГРМ"), end: (x) => endOfChain(x.timingChain), figures: (x) => figuresOfChain(x.timingChain) },
  { name: W("AdBlue"), did: W("AdBlue"), end: (x) => endOfAdBlue(x.adblue), figures: (x) => figuresOfAdBlue(x.adblue) },
  {
    name: W("Запис про аварію"),
    did: W("запис про аварію"),
    end: (x) => endOfCrashes(x.crashRecords),
    figures: (x) => figuresOfCrashes(x.crashRecords),
  },
  { name: W("Сигналізація"), did: W("пам’ять сигналізації"), end: (x) => endOfAlarm(x.alarmMemory), figures: (x) => figuresOfAlarm(x.alarmMemory) },
  { name: W("Бездоріжжя"), did: W("режими бездоріжжя"), end: (x) => endOfTerrain(x.terrainModes), figures: (x) => figuresOfTerrain(x.terrainModes) },
];
/** Which of them came to an end that is told. */
const triedIn = (x: Tried): string[] => TRIED.filter((one) => one.end(x) !== null).map((one) => T(one.did));

/** What the check had found in each block, before any clear was sent to it. */
function foundOf(state: SessionState, view: View): Fault[] {
  const before = [...state.cleared, ...state.unanswered];
  const sent = new Set(before.map(([block]) => block));
  return [...view.faults.filter((fault) => !sent.has(fault.block)), ...before.flatMap(([block, one]) => faultsOf(block, one.found, one.records))];
}

/** What was sent to the blocks to clear their codes, as the list of what was done says it: with an answer, and without one. */
const clearsIn = (cleared: number, unanswered: number): string[] => [
  ...(cleared ? [T("стерто коди ({blocks})", { blocks: blocksWord(cleared) })] : []),
  ...(unanswered ? [T("стирання без відповіді ({blocks})", { blocks: blocksWord(unanswered) })] : []),
];
/** Whether that is what is said there: the report tells of it in its own words. */
export const isOfClear = (did: string, x: Pick<Sess, "cleared" | "unanswered">): boolean =>
  (x.cleared !== null && did === T("стерто коди")) || clearsIn(x.cleared?.size ?? 0, x.unanswered.length).includes(did);

/** This session as it stands: its deeds as they happen. */
export function currentSession(state: SessionState, view: View): Sess {
  const { blocks } = view;
  const ids = (fits: (state: Block["state"]) => boolean) => blocks.filter((block) => fits(block.state)).map((block) => block.id);
  const answered = blocks.filter((block) => ANSWERED.has(block.state));
  const did = [T("перевірка блоків"), ...clearsIn(state.cleared.size, state.unanswered.size)];
  const behind = blocks.filter((block) => block.viaGateway);
  if (behind.length) did.push(T("блоки за {gateway}", { gateway: gatewaysOf(behind) }));
  for (const one of state.done) {
    const word = one.kind === "S" ? T("самотест {block}", { block: one.block }) : T("скидання {block}", { block: one.block });
    if (!did.includes(word)) did.push(word);
  }
  if ((state.live?.t ?? 0) > 0) did.push(T("поточні дані"));
  const tried: Tried = {
    stopStart: keptStopStart(state.stopStart, state.stopStartBefore),
    misfire: keptMisfire(state.misfire, state.misfireBefore),
    gearbox: keptGearbox(state.gearbox, state.gearboxBefore),
    gears: keptGears(state.gears, state.gearsBefore),
    fuelTrim: keptFuelTrim(state.fuelTrim, state.fuelTrimBefore),
    adblue: keptAdBlue(state.adblue, state.adblueBefore),
    timingChain: keptChain(state.chain, state.chainBefore),
    crashRecords: keptCrashes(state.crashes, state.crashesBefore),
    alarmMemory: keptAlarm(state.alarm, state.alarmBefore),
    terrainModes: keptTerrain(state.terrain, state.terrainBefore),
  };
  did.push(...triedIn(tried));
  return {
    key: "now",
    current: true,
    date: state.readAt ?? new Date(),
    did,
    faults: view.faults,
    found: foundOf(state, view),
    km: view.mileage?.value ?? null,
    kmUnit: view.mileage?.unit ?? "km",
    same: view.mileage?.same ?? null,
    answered: answered.length,
    silent: blocks.filter((block) => SILENT.has(block.state)).length,
    notRead: ids((one) => one === "notread").length,
    gate: ids((one) => one === "gate").length,
    quiet: view.quiet,
    volts: state.checkVolts,
    running: null,
    // A block that refused answered, and gave no codes: none of its codes is compared (2026-12-22).
    heard: new Set(answered.filter((block) => block.state !== "mute").map((block) => block.id)),
    cleared: state.cleared.size ? new Set(state.cleared.keys()) : null,
    unanswered: [...state.unanswered.keys()],
    mute: ids((one) => SILENT.has(one)),
    unread: ids((one) => one === "notread"),
    gateLeft: ids((one) => one === "gate"),
    unseen: ids((one) => one === "unseen"),
    refused: ids((one) => one === "mute"),
    unreadAfterClear: [...state.cleared].filter(([, one]) => one.result.codesAfter === null).map(([block]) => block),
    mayBeGateway: blocks.filter((block) => block.mayBeGateway).map((block) => block.id),
    ...tried,
    writtenBy: PROGRAM,
    isFromFile: false,
  };
}

/** The kilometres most blocks agree on, as the check's page counts them. */
function mileageOf(readings: MileageReading[]): { km: number | null; unit: string; same: number | null } {
  const held = new Map<string, { km: number; unit: string; same: number }>();
  for (const one of readings) {
    if (one.number === null || one.difference === null) continue;
    const unit = one.unit ?? "";
    const key = `${one.number} ${unit}`;
    const row = held.get(key) ?? { km: one.number, unit, same: 0 };
    row.same += 1;
    held.set(key, row);
  }
  const best = [...held.values()].sort((a, b) => b.same - a.same || b.km - a.km)[0];
  return best ? { km: best.km, unit: best.unit, same: best.same } : { km: null, unit: "", same: null };
}

/** A session this computer kept of the car, or one opened from a file, as the file holds it. */
export function keptSession(kept: KeptSession, isFromFile = false): Sess {
  const codes = kept.codes.flatMap((one) => faultsOf(one.ecuFamily, [one.dtc], one.kept ? [one.kept] : []));
  const asked = kept.answered.length + kept.silent.length + kept.untold.length;
  const did = [...(asked ? [T("перевірка блоків")] : []), ...clearsIn(kept.cleared.length, kept.unansweredClears.length)];
  for (const gateway of kept.gateways) did.push(T("блоки за {gateway}", { gateway }));
  if (kept.liveRead) did.push(T("поточні дані"));
  did.push(...triedIn(kept));
  const mileage = mileageOf(kept.mileage);
  return {
    key: keyOfKept(kept),
    current: false,
    date: new Date(kept.startedUnixMs),
    did,
    faults: asked ? codes : null,
    found: asked ? codes : null,
    km: mileage.km,
    kmUnit: mileage.unit,
    same: mileage.same,
    answered: asked ? kept.answered.length + kept.untold.length : null,
    silent: kept.silent.length,
    notRead: kept.notRead.length,
    gate: kept.behindGateway.length,
    quiet: [],
    volts: kept.checkMillivolts,
    running: kept.runningMillivolts,
    heard: new Set(kept.answered),
    cleared: kept.cleared.length ? new Set(kept.cleared) : null,
    unanswered: kept.unansweredClears,
    mute: kept.silent,
    unread: kept.notRead,
    gateLeft: kept.behindGateway,
    unseen: [],
    refused: kept.untold,
    unreadAfterClear: [],
    mayBeGateway: kept.mayBeGateway,
    stopStart: kept.stopStart,
    misfire: kept.misfire,
    gearbox: kept.gearbox,
    gears: kept.gears,
    fuelTrim: kept.fuelTrim,
    adblue: kept.adblue,
    timingChain: kept.timingChain,
    crashRecords: kept.crashRecords,
    alarmMemory: kept.alarmMemory,
    terrainModes: kept.terrainModes,
    writtenBy: kept.writtenBy,
    isFromFile,
  };
}

/** The prototype's hash: FNV-1a over the text, 32 bits. */
function hash(text: string): number {
  let h = 2166136261;
  for (let i = 0; i < text.length; i += 1) {
    h ^= text.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return h >>> 0;
}

const POOL = Object.entries(codeWords as unknown as Record<string, { block: string; text: Wording }>).map(([code, one]) => ({ code, ...one }));

/**
 * The digital model keeps no session; its history is its own, the same each time for the same car (the prototype's):
 * two earlier sessions, weeks apart, fewer kilometres, some of today's codes and one gone since, now and then a block
 * silent that day. The blocks read through a gateway today were not then.
 */
export function modelSessions(current: Sess, view: View, car: string, chainBefore: readonly KeptTimingChain[] = []): Sess[] {
  const through = new Set(view.blocks.filter((block) => block.viaGateway).map((block) => block.id));
  const throughAnswered = view.blocks.filter((block) => block.viaGateway && ANSWERED.has(block.state)).length;
  const usual = view.blocks.filter((block) => ANSWERED.has(block.state) && !block.viaGateway).map((block) => block.id);
  const gateAll = view.blocks.filter((block) => block.state === "gate" || block.viaGateway).length;
  const found = current.found ?? [];
  const hh = hash(`${car}|history`);
  const out: Sess[] = [];
  let back = 0;
  let km = current.km;
  for (let i = 0; i < 2; i += 1) {
    back += 35 + ((hh >>> (i * 7)) % 110);
    km = km === null ? null : km - (900 + ((hh >>> (i * 5)) % 5200));
    // What a block keeps with its codes is of now, and not of a day before.
    const kept = found
      .filter((fault) => !through.has(fault.block))
      .filter((fault, j) => (hash(fault.code + i) + j) % 3 !== 0)
      .map((fault): Fault => ({ ...fault, kept: null }));
    const start = (hh >>> i) % 5;
    const gone = POOL.filter((one) => usual.includes(one.block) && !found.some((fault) => fault.block === one.block && fault.code === one.code))
      .slice(start, start + (i === 0 ? 1 : 0))
      .map((one): Fault => ({ block: one.block, code: one.code, text: said(one.text), means: null, causes: [], todo: null, state: "stored", status: null, kept: null }));
    const wiped = (hh >>> i) % 3 === 0;
    const codes = [...kept, ...gone];
    const able = usual.filter((id) => !codes.some((fault) => fault.block === id));
    const mute = (hh >>> i) % 2 && able.length ? able[(hh >>> (i + 3)) % able.length] : null;
    const heard = new Set(usual.filter((id) => id !== mute));
    out.push({
      key: `m${i}`,
      current: false,
      date: new Date(current.date.getTime() - back * 86_400_000),
      did: [T("перевірка блоків"), ...(wiped ? [T("стерто коди")] : []), ...(chainBefore[i] === undefined ? [] : [T("ланцюг ГРМ")])],
      faults: codes,
      found: codes,
      km,
      kmUnit: current.kmUnit,
      same: null,
      answered: heard.size,
      silent: (current.answered ?? 0) - throughAnswered + current.silent - heard.size,
      notRead: current.notRead,
      gate: gateAll,
      quiet: [],
      volts: 12_400 + ((hh >>> i) % 4) * 100,
      running: null,
      heard,
      cleared: wiped ? new Set(["*"]) : null,
      unanswered: [],
      mute: mute === null ? [] : [mute],
      unread: current.unread,
      gateLeft: [],
      unseen: [],
      refused: [],
      unreadAfterClear: [],
      mayBeGateway: [],
      stopStart: null,
      misfire: null,
      gearbox: null,
      gears: null,
      fuelTrim: null,
      adblue: null,
      timingChain: chainBefore[i] ?? null,
      crashRecords: null,
      alarmMemory: null,
      terrainModes: null,
      writtenBy: null,
      isFromFile: false,
    });
  }
  return out;
}

/**
 * The stretch of a model's chain in its two earlier sessions, the nearer first: made up as the rest of its past is, and short
 * of what its engine tells now (ADR-0067).
 */
function chainBeforeOf({ scenario }: Model): KeptTimingChain[] {
  const stretches = scenario === STRETCHED_CHAIN ? [6.1, 4.9] : [3.0, 2.6];
  return stretches.map((stretch) => ({ verdict: "DONE", finding: "GOOD", stretch, shift: Number((stretch + 0.5).toFixed(1)) }));
}

/** This car's sessions, newest first: this one, then those this computer kept, or the model's own. */
export function sessionsOf(state: SessionState, view: View): Sess[] {
  const current = currentSession(state, view);
  if (state.model !== null) return [current, ...modelSessions(current, view, view.named.car.key, state.chainOffer === "READY" ? chainBeforeOf(state.model) : [])];
  return [current, ...(state.history?.sessions ?? []).map((kept) => keptSession(kept))];
}

/** Whose a session is, as its report says it: the car in a line, its number, and what its paper is called by. */
export interface Who {
  line: string;
  vin: string | null;
  called: string;
}
export const whoOf = (named: Named): Who => ({
  line: `${named.car.make} ${modelWithEngine(named)} · ${named.year} · ${named.car.programme}`,
  vin: named.vin,
  called: `${carName(named.car)} ${named.year}`,
});

/** A car of those whose sessions this computer keeps, with all of them, newest first. */
export interface KeptOf {
  who: Who;
  name: string;
  years: string;
  /** The key our names of its blocks are found by. */
  car: string;
  /** Whether a word typed is of this car. */
  says: (word: string) => boolean;
  list: Sess[];
}

const saysOf = (car: Car, vin: string | null) => (word: string) => carFits(car, word) || (vin ?? "").toLowerCase().includes(word);

/** The car a kept session was read from: by its number the very year, else the years of its model. */
function ownerOf({ car: kept }: KeptSession, cars: readonly Car[]): Omit<KeptOf, "list"> | null {
  if (kept === null) return null;
  const { vin, modelYear, vehicle } = kept;
  const key = `${vehicle.vehicleProgram} ${vehicle.yearBreakpoint ?? ""}`;
  const known = cars.find((one) => one.key === key);
  // The data in hand may not have that model any more: SDD's own letters for it are left.
  if (known === undefined) {
    const years = String(modelYear ?? "—");
    const called = `${vehicle.vehicleProgram} ${years}`;
    return { who: { line: called, vin, called }, name: vehicle.vehicleProgram, years, car: key, says: (word) => `${called} ${vin}`.toLowerCase().includes(word) };
  }
  const car = modelYear === null ? known : { ...known, from: modelYear, to: modelYear };
  const years = yearsOf(car);
  const model = [car.model, engineOf(known, vehicle)].filter(Boolean).join(" ");
  const who = { line: `${car.make} ${model} · ${years} · ${car.programme}`, vin, called: `${carName(car)} ${years}` };
  return { who, name: carName(car), years, car: key, says: saysOf(car, vin) };
}

/**
 * Every car's sessions (Professional, ADR-0049), by the car, the one read last first: those this computer kept, those opened
 * from a file, and the one under way among its own car's. Cars that gave no number are told apart by their model and years alone.
 */
export function everyCar(state: SessionState, view: View | null): KeptOf[] {
  const found = new Map<string, KeptOf>();
  const put = (owner: Omit<KeptOf, "list">, x: Sess) => {
    const key = owner.who.vin ?? owner.car;
    const its = found.get(key);
    if (its === undefined) found.set(key, { ...owner, list: [x] });
    else its.list.push(x);
  };
  if (view !== null && state.model === null) {
    const { named } = view;
    const years = String(named.year);
    put({ who: whoOf(named), name: carName(named.car), years, car: named.car.key, says: saysOf({ ...named.car, from: named.year, to: named.year }, named.vin) }, currentSession(state, view));
  }
  const here = state.every === null || state.every === "failed" ? [] : state.every.sessions;
  const keys = new Set(here.map(keyOfKept));
  // A file of a session this computer keeps is that session.
  const carried = state.opened.filter((one) => !keys.has(keyOfKept(one)));
  for (const kept of [...here, ...carried].sort((a, b) => b.startedUnixMs - a.startedUnixMs)) {
    const owner = ownerOf(kept, state.cars);
    if (owner !== null) put(owner, keptSession(state.whole.get(kept.startedUnixMs) ?? kept, !keys.has(keyOfKept(kept))));
  }
  const last = ({ list }: KeptOf) => list[0].date.getTime();
  return [...found.values()].sort((a, b) => last(b) - last(a));
}

/** Every word typed is the car's, or a code's: then the sessions that found that code are left. */
export function foundAmong(cars: KeptOf[], typed: string): KeptOf[] {
  const words = typed.toLowerCase().split(/\s+/).filter(Boolean);
  return cars.flatMap((one) => {
    const codes = words.filter((word) => !one.says(word));
    const list = one.list.filter((x) => codes.every((word) => (x.found ?? []).some((fault) => fault.code.toLowerCase().includes(word))));
    return list.length ? [{ ...one, list }] : [];
  });
}

/** Those of these sessions whose codes have no words yet: they are to be read whole. */
export const bareOf = ({ every, whole }: SessionState, of: ReadonlyArray<Sess | null | undefined>): KeptSession[] =>
  every === null || every === "failed"
    ? []
    : every.sessions.filter((kept) => !whole.has(kept.startedUnixMs) && of.some((x) => x?.key === keyOfKept(kept)));

/** A session's voltage: at the check, and with the engine running where it ran. */
export const sessVolts = (x: Sess): string =>
  `${voltsText(x.volts)}${x.running === null ? "" : ` · ${T("{volts} із запущеним двигуном", { volts: voltsText(x.running) })}`}`;

/** What a session's check came to, in a line. */
export function sessResult(x: Sess): string {
  if (x.faults === null) return "—";
  // No codes, in the blocks that gave theirs: one that refused is not among them (2026-12-22).
  const gave = x.heard?.size ?? x.answered ?? 0;
  // Where none gave its own there is nothing to say of the codes (2027-01-01).
  if (gave === 0 && x.faults.length === 0) return x.answered ? T("жоден блок не дав своїх кодів") : T("жоден блок не відповів");
  if (x.faults.length === 0) return T("кодів немає у {n} {where}", { n: gave, where: counts(gave, "блоці", "блоках", "блоках") });
  const n = new Set(x.faults.map((fault) => fault.block)).size;
  return T("{codes} у {n} {where}", {
    codes: `${x.faults.length} ${counts(x.faults.length, "код", "коди", "кодів")}`,
    n,
    where: counts(n, "блоці", "блоках", "блоках"),
  });
}

/** The blocks of a session: answered, silent, not read - one line. */
export function sessBlocks(x: Sess): string {
  if (x.answered === null) return "—";
  return [
    `${x.answered} ${counts(x.answered, "відповів", "відповіли", "відповіли")}`,
    `${x.silent} ${counts(x.silent, "не відповів", "не відповіли", "не відповіли")}`,
    ...x.quiet.map((route) => T("мовчить {line}", { line: routeName(route) })),
    ...(x.gate ? [T("{n} за шлюзом", { n: x.gate })] : []),
    ...(x.unseen.length ? [T("{n} не бачить шлюз", { n: x.unseen.length })] : []),
    ...(x.notRead ? [T("{n} поки не читаємо", { n: x.notRead })] : []),
  ].join(" · ");
}

/** What became of a code between two sessions, in this order. */
export const CMP = {
  fresh: [W("новий"), "amber"],
  back: [W("повернувся після стирання"), "amber"],
  state: [W("змінив стан"), ""],
  wiped: [W("стерто в цій сесії"), "muted"],
  // Cleared, and the block not read again since: whether the code came back is not known (2026-12-22).
  wipedUnread: [W("стерто, повторно не прочитано"), "muted"],
  // The gateway may have given it, in either session: nothing is said of the block's own (finding 10).
  gatewayMaybe: [W("невідомо: код міг дати шлюз"), "muted"],
  fixed: [W("не повернувся після стирання"), "green"],
  gone: [W("зник"), "green"],
  unheard: [W("невідомо: блок не дав кодів"), "muted"],
  unknown: [W("невідомо: тоді блок не дав кодів"), "muted"],
  same: [W("без змін"), "muted"],
} as const;
export type Change = keyof typeof CMP;

export interface CompareRow {
  fault: Fault;
  was: FaultState | null;
  now: FaultState | null;
  kind: Change;
}

/** Two sessions side by side: every code of either, what it was then, what it is now, and what became of it. */
export function compareSessions(now: Sess, was: Sess): CompareRow[] {
  const key = (fault: Fault) => `${fault.block}|${fault.code}`;
  const found = now.found ?? now.faults ?? [];
  const left = new Set((now.faults ?? []).map(key));
  const then = new Map((was.faults ?? []).map((fault) => [key(fault), fault]));
  const today = new Set(found.map(key));
  const clearedThen = (fault: Fault) => was.cleared !== null && (was.cleared.has("*") || was.cleared.has(fault.block));
  // A code is compared only where its block answered in both: a silent block has neither lost a code nor gained one.
  const heard = (session: Sess, fault: Fault) => session.heard === null || session.heard.has(fault.block);
  const rows: CompareRow[] = [
    ...found.map((fault): CompareRow => {
      const before = then.get(key(fault));
      const kind: Change = !left.has(key(fault))
        ? now.unreadAfterClear.includes(fault.block)
          ? "wipedUnread"
          : heard(now, fault)
            ? "wiped"
            : "unheard"
        : !before
          ? heard(was, fault)
            ? "fresh"
            : "unknown"
          : clearedThen(fault)
            ? "back"
            : before.state !== fault.state
              ? "state"
              : "same";
      return { fault, was: before ? before.state : null, now: fault.state, kind };
    }),
    ...(was.faults ?? [])
      .filter((fault) => !today.has(key(fault)))
      .map((fault): CompareRow => ({ fault, was: fault.state, now: null, kind: !heard(now, fault) ? "unheard" : clearedThen(fault) ? "fixed" : "gone" })),
  ];
  // A code the gateway may have given says nothing certain of its block's own codes (2026-12-22).
  const maybe = (fault: Fault) => now.mayBeGateway.includes(fault.block) || was.mayBeGateway.includes(fault.block);
  for (const row of rows) if (maybe(row.fault)) row.kind = "gatewayMaybe";
  const order = Object.keys(CMP);
  return rows
    .map((row, at) => [row, at] as const)
    .sort((a, b) => order.indexOf(a[0].kind) - order.indexOf(b[0].kind) || a[1] - b[1])
    .map(([row]) => row);
}

/** The session to compare with: the one before, where its codes were kept. */
export function sessionBefore(list: Sess[], x: Sess | undefined): Sess | null {
  if (x === undefined) return null;
  const next = list[list.indexOf(x) + 1];
  return x.faults !== null && next !== undefined && next.faults !== null ? next : null;
}
