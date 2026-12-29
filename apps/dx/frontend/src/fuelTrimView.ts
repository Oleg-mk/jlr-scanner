import type {
  CheckReading,
  FuelTrimFigure,
  FuelTrimFinding,
  FuelTrimHint,
  FuelTrimLead,
  FuelTrimLimits,
  FuelTrimMark,
  FuelTrimOff,
  FuelTrimRow,
  FuelTrimSnapshot,
  FuelTrimSpeeds,
  FuelTrimValue,
  KeptFuelTrim,
} from "./contracts.generated";
import { wording } from "./proceduresView";
import { engineBlockOf, listed } from "./sayings";
import type { SessionState } from "./session";
import { figureOf, NONE, NOTHING, unbroken, type Fact, type MarkId, type Moment, type Order, type Tile, type Todo } from "./trialView";
import type { View } from "./view";
import { counts, fixed, language, T, W, whole } from "./words";

/**
 * SDD's check of the mixture an engine burns (ADR-0058), told as the drawings the owner approved tell it («Так, будуємо»,
 * 2026-12-29): how much fuel the engine adds to what was reckoned for it, or takes away, against SDD's limits; where that is
 * too much, and what may be behind it. The core reads, measures and judges; here is how that is said.
 */

/** A correction: which way of nought it lies is always said. */
const signed = (value: number, digits = 1): string => (Number(value.toFixed(digits)) > 0 ? "+" : "") + fixed(value, digits);
/** «8,5», «9»: a limit as the data have it. */
const limitWord = (limit: number): string => fixed(limit, Number.isInteger(limit) ? 0 : 1);
const signedLimit = (limit: number): string => signed(limit, Number.isInteger(limit) ? 0 : 1);
const percent = (value: number): string => unbroken(`${signed(value)} %`);
const share = (value: number): string => unbroken(`${limitWord(value)} %`);

/** Sentences one after another; the number of a row of cylinders keeps to the line of its word. */
const joined = (parts: readonly string[]): string =>
  parts
    .filter((one) => one !== "")
    .join(" ")
    .replace(/(ряд\p{L}*|rows?) (?=\d)/giu, "$1\u00a0");

const isOff = (mark: FuelTrimMark): boolean => mark === "ATTENTION" || mark === "BAD";
const isJudged = (mark: FuelTrimMark): boolean => mark === "GOOD" || isOff(mark);

/** The parts of the check that its history keeps too. */
type Told = Pick<FuelTrimSnapshot, "loads" | "speeds" | "rows">;
/** Measured while the engine runs, at idle and then at speed; the others are out of its memory. */
const isMeasured = ({ loads }: Told): boolean => loads === 1;
/** By the load and by the speed at once: more numbers than bars could show. */
export const isTable = (told: Told): boolean => told.loads > 1 && told.speeds.length > 0;

const LOADS: Record<number, readonly string[]> = {
  3: [W("мале"), W("середнє"), W("велике")],
  4: [W("мале"), W("середнє"), W("велике"), W("найбільше")],
  5: [W("найменше"), W("мале"), W("середнє"), W("велике"), W("найбільше")],
};
const loadName = (loads: number, at: number): string => {
  const name = LOADS[loads]?.[at];
  return name === undefined ? String(at + 1) : T(name);
};
/** The speed the second measurement is made at: the middle of what is good for it. */
const speedOf = ({ from, to }: FuelTrimSpeeds): number => ((from ?? 0) + (to ?? 0)) / 2;
/** «615–900», «до 1 300», «понад 3 000»; a dash until the engine has told it. */
const speedName = ({ from, to }: FuelTrimSpeeds): string => {
  if (from === null) return to === null ? NONE : T("до {n}", { n: fixed(to, 0) });
  return to === null ? T("понад {n}", { n: fixed(from, 0) }) : `${fixed(from, 0)}–${fixed(to, 0)}`;
};

// ------------------------------------------------------------------ the numbers of this moment

/** Which of the four a word on what to do is about. */
const ABOUT: Record<FuelTrimHint, "revs" | "coolant" | "fuel" | "mixture" | null> = {
  START_THE_ENGINE: "revs",
  LET_IT_IDLE: "revs",
  MORE_REVS: "revs",
  FEWER_REVS: "revs",
  WARM_UP: "coolant",
  ADD_FUEL: "fuel",
  WAIT_FOR_THE_SENSORS: "mixture",
  MEND_THE_SENSORS: "mixture",
  HOLD: null,
};

export function tilesOf(seen: FuelTrimSnapshot | null): Tile[] {
  const isNow = seen === null || seen.state === "RUNNING";
  const unknown = isNow ? T("зчитую…") : T("не відповідає");
  const revs = seen?.moment.revs.value ?? null;
  const coolant = seen?.moment.coolant.value ?? null;
  const turns = revs === null ? unknown : revs > 0 ? T("двигун працює") : T("двигун стоїть");
  const warmth: Tile = { title: T("Двигун"), words: T("охолодна рідина"), figure: figureOf(coolant, "degC"), mark: null };
  if (seen === null || !seen.isKept) return whileItRuns(seen, turns, warmth, unknown);
  const after = seen.after;
  return [
    { title: T("Оберти"), words: turns, figure: figureOf(revs, "rpm"), mark: null },
    warmth,
    learnedOf(seen, unknown),
    {
      title: T("Після каталізатора"),
      words: after === null || after.value === null ? unknown : T("норма до {n}", { n: share(after.usual) }),
      figure: after === null || after.value === null ? NONE : percent(after.value),
      mark: after !== null && isOff(after.mark) ? "BAD" : null,
    },
  ];
}

/** What has to be so for a measurement; a cross stands on the one thing the box beside speaks of, and on no other. */
function whileItRuns(seen: FuelTrimSnapshot | null, turns: string, warmth: Tile, unknown: string): Tile[] {
  const lead = seen?.lead ?? null;
  const about = lead === null ? null : ABOUT[lead.hint];
  const moment = seen?.moment;
  const crossed = (which: typeof about): MarkId | null => (about === which && about !== null ? "BAD" : null);
  const above = (reading: CheckReading | undefined, unit: string): string | null =>
    reading?.min == null ? null : T("треба понад {n}", { n: figureOf(reading.min, unit) });
  const wanted = (): string => {
    if (seen === null || lead === null || lead.hint === "START_THE_ENGINE") return turns;
    if (lead.hint === "LET_IT_IDLE") return T("треба холостий хід");
    return lead.atSpeed ? T("треба {n}", { n: fixed(speedOf(seen.speeds[1]), 0) }) : T("холостий хід");
  };
  const inHand = moment?.inHand ?? null;
  return [
    {
      title: T("Оберти"),
      words: wanted(),
      figure: figureOf(moment?.revs.value ?? null, "rpm"),
      mark: crossed("revs") ?? (lead !== null && moment?.revs.fits === true ? "GOOD" : null),
    },
    { ...warmth, words: (about === "coolant" ? above(moment?.coolant, "degC") : null) ?? warmth.words, mark: crossed("coolant") },
    {
      title: T("Паливо в баку"),
      words: moment?.fuel.value == null ? unknown : (above(moment.fuel, "pct") ?? T("рівень")),
      figure: figureOf(moment?.fuel.value ?? null, "pct"),
      mark: crossed("fuel"),
    },
    {
      title: T("Суміш"),
      words: inHand === null ? unknown : T("за датчиками кисню"),
      figure: inHand === null ? NONE : inHand ? T("регулюється") : T("не регулюється"),
      isWord: true,
      mark: crossed("mixture"),
    },
  ];
}

/** How much of the memory can be gone by; an engine that does not count it tells how far its rows are apart instead. */
function learnedOf(seen: FuelTrimSnapshot, unknown: string): Tile {
  const { rows, apart } = seen;
  if (!seen.counts) {
    const isKnown = apart !== null && apart.value !== null;
    return {
      title: T("Різниця між рядами"),
      words: isKnown ? T("норма до {n}", { n: share(apart.usual) }) : unknown,
      figure: isKnown ? share(apart.value ?? 0) : NONE,
      mark: apart !== null && isOff(apart.mark) ? "BAD" : null,
    };
  }
  const isRead = rows.some((row) => row.values.some(({ mark }) => mark !== "WAITING" && mark !== "SILENT"));
  const learned = rows.map((row) => row.values.filter(({ mark }) => isJudged(mark)).length);
  const each = rows[0]?.values.length ?? 0;
  // The same in every row is said of one of them.
  const isAlike = learned.every((one) => one === learned[0]) && !isTable(seen);
  const [n, m] = isAlike ? [learned[0], each] : [learned.reduce((sum, one) => sum + one, 0), each * rows.length];
  return {
    title: T("Навчено"),
    words: !isRead ? unknown : isAlike ? T("ділянок у кожному ряду") : T("ділянок в обох рядах"),
    figure: isRead ? unbroken(T("{n} з {m}", { n, m })) : NONE,
    mark: null,
  };
}

// ------------------------------------------------------------------ the numbers of the engine

/** How far the bars go either way of nought, in per cent: what is farther stands at the end. */
const REACH = 25;
/** Where a number stands on the bars' scale, in hundredths of its height from the top. */
const placeOf = (value: number): number => 50 - (50 * Math.min(REACH, Math.max(-REACH, value))) / REACH;

export interface Cell {
  tone: "bad" | "warn" | "young" | "none" | "";
  figure: string;
  /** What the engine does beside it at this moment. */
  now: { figure: string; isOff: boolean };
  /** In a word: which way it is off, or why there is no number. */
  note: string | null;
  mark: MarkId;
  /** The bar, from nought to the number. */
  bar: { top: number; height: number; isUp: boolean } | null;
}

const TONE: Record<FuelTrimMark, Cell["tone"]> = { GOOD: "", ATTENTION: "warn", BAD: "bad", LEARNING: "young", NOT_LEARNED: "none", WAITING: "none", SILENT: "none" };
const MARK: Record<FuelTrimMark, MarkId> = {
  GOOD: "GOOD",
  ATTENTION: "WARN",
  BAD: "BAD",
  LEARNING: "LEARNING",
  NOT_LEARNED: "SILENT",
  WAITING: "LEARNING",
  SILENT: "SILENT",
};

export function cellOf({ mark, learned, now }: FuelTrimValue, limits: FuelTrimLimits | null, isRunning: boolean): Cell {
  // What is off may be what is done at this moment, while what was learned is as it should be.
  const isWithin = learned === null || limits === null || (learned >= limits.min && learned <= limits.max);
  const isOfNow = isOff(mark) && now !== null && isWithin;
  const told = isOfNow ? now : learned;
  const notes: Partial<Record<FuelTrimMark, string>> = {
    NOT_LEARNED: T("не навчено"),
    LEARNING: T("ще вчиться"),
    WAITING: isRunning ? T("зчитую…") : T("не зчитано"),
    SILENT: T("блок не каже"),
  };
  const top = learned === null ? 50 : placeOf(learned);
  return {
    tone: isOfNow ? "" : TONE[mark],
    figure: learned === null ? NONE : signed(learned),
    now: { figure: now === null ? NONE : signed(now), isOff: isOfNow },
    note: isOff(mark) && told !== null ? (told > 0 ? T("бідна") : T("багата")) : (notes[mark] ?? null),
    mark: mark === "WAITING" && !isRunning ? "SILENT" : MARK[mark],
    bar: learned === null ? null : { top: Math.min(top, 50), height: Math.abs(50 - top), isUp: learned >= 0 },
  };
}

/** What stands side by side: idle and speed, or the loads from the least to the greatest; in each a bar for every row of cylinders. */
export interface Column {
  name: string;
  note: string | null;
  cells: Cell[];
}
export interface Bars {
  head: string;
  columns: Column[];
  hasNow: boolean;
  /** Where the limits stand on the scale, and what is written beside it. */
  zone: readonly [from: number, to: number];
  ticks: ReadonlyArray<readonly [at: number, words: string]>;
}

export function barsOf(check: FuelTrimSnapshot): Bars {
  const { rows, speeds, loads, limits, state, lead } = check;
  const isRunning = state === "RUNNING";
  const measured = isMeasured(check);
  /** How far the measuring at this speed has got. */
  const noteOf = (at: number): string => {
    const marks = rows.map((row) => row.values[at].mark);
    if (marks.every((mark) => mark === "SILENT")) return T("блок не каже");
    if (marks.some((mark) => mark !== "WAITING" && mark !== "SILENT")) return T("виміряно");
    if (!isRunning) return T("не виміряно");
    return at === (lead?.atSpeed ? 1 : 0) ? T("вимірюю") : T("далі");
  };
  const count = measured ? speeds.length : loads;
  const [low, high] = [limits?.min ?? 0, limits?.max ?? 0];
  return {
    head: measured ? T("Режим") : T("Навантаження"),
    columns: Array.from({ length: count }, (_, at) => ({
      name: !measured ? loadName(loads, at) : at === 0 ? T("Холостий хід") : figureOf(speedOf(speeds[at]), "rpm"),
      note: measured ? noteOf(at) : null,
      cells: rows.map((row) => cellOf(row.values[at], limits, isRunning)),
    })),
    hasNow: measured,
    zone: [placeOf(high), placeOf(low)],
    ticks: [
      [0, unbroken(`+${REACH} %`)],
      [placeOf(high), signedLimit(high)],
      [50, "0"],
      [placeOf(low), signedLimit(low)],
      [100, unbroken(`−${REACH} %`)],
    ],
  };
}

/** A table for each row of cylinders, side by side: the loads from the greatest down, the speeds from the lowest. */
export interface Fields {
  rows: Array<{ name: string; note: string | null }>;
  /** For each load the cells of every row of cylinders, by the speed. */
  lines: Array<{ load: string; cells: Cell[][] }>;
  speeds: string[];
}
const SO_MANY: Record<number, string> = { 2: W("два циліндри"), 3: W("три циліндри"), 4: W("чотири циліндри") };

export function fieldsOf({ rows, loads, speeds, limits, state, inLine }: FuelTrimSnapshot): Fields {
  const each = speeds.length;
  return {
    rows: rows.map((_, at) => ({
      name: T("Ряд {n}", { n: at + 1 }),
      note: inLine === null || SO_MANY[inLine] === undefined ? null : T(SO_MANY[inLine]),
    })),
    lines: Array.from({ length: loads }, (_, line) => loads - 1 - line).map((load) => ({
      load: loadName(loads, load),
      cells: rows.map(({ values }) => values.slice(load * each, (load + 1) * each).map((value) => cellOf(value, limits, state === "RUNNING"))),
    })),
    speeds: speeds.map(speedName),
  };
}

/** What the strip on the scale and the marks stand for, in the panel's head. */
export function legendOf({ limits }: Pick<FuelTrimSnapshot, "limits">): Array<{ mark: MarkId | "ZONE" | null; words: string }> {
  if (limits?.repair == null) return [{ mark: "ZONE", words: T("норма") }, { mark: null, words: T("0 — двигун нічого не виправляє.") }];
  return [
    { mark: "ZONE", words: T("норма до {n}", { n: limitWord(limits.max) }) },
    { mark: "WARN", words: T("увага до {n}", { n: limitWord(limits.repair) }) },
    { mark: "BAD", words: T("понад {n}", { n: limitWord(limits.repair) }) },
  ];
}

// ------------------------------------------------------------------ the codes of it

type Side = "LEAN" | "RICH";
/** The codes that speak of the mixture, as SDD names them: of which row of cylinders each is, and which way it says the mixture is off. */
const CODES: Record<string, readonly [row: 1 | 2, side: Side | null]> = {
  P0170: [1, null],
  P0171: [1, "LEAN"],
  P0172: [1, "RICH"],
  P0173: [2, null],
  P0174: [2, "LEAN"],
  P0175: [2, "RICH"],
  P2096: [1, "LEAN"],
  P2097: [1, "RICH"],
  P2098: [2, "LEAN"],
  P2099: [2, "RICH"],
  P2177: [1, "LEAN"],
  P2178: [1, "RICH"],
  P2179: [2, "LEAN"],
  P2180: [2, "RICH"],
  P2187: [1, "LEAN"],
  P2188: [1, "RICH"],
  P2189: [2, "LEAN"],
  P2190: [2, "RICH"],
  P2191: [1, "LEAN"],
  P2192: [1, "RICH"],
};
/** Those SDD names the causes of a mixture that is off under. */
const HAS_CAUSES = /^P017[1245]$/;

/** Those the engine's block keeps; null where it has not told its codes. */
export function heldOf(state: SessionState, view: View): string[] | null {
  const id = engineBlockOf(state)?.ecuFamily;
  const block = view.blocks.find((one) => one.id === id);
  if (block === undefined || !["ok", "codes", "okout"].includes(block.state)) return null;
  const its = view.faults.filter((one) => one.block === id).map((one) => one.code.slice(0, 5));
  return [...new Set(its)].filter((code) => CODES[code] !== undefined).sort();
}

const factMark = (mark: FuelTrimMark): MarkId => (mark === "WAITING" ? "WAITING" : MARK[mark]);

/** What stands under the numbers: the codes of the mixture, and how far the rows are from each other. */
export function factsOf(seen: FuelTrimSnapshot, held: readonly string[] | null): readonly [codes: Fact, other: Fact] {
  const isOne = seen.rows.length < 2;
  const codes = (): Fact => {
    if (held === null) return { mark: "WAITING", words: T("Коди в блоці двигуна"), note: T("не прочитано") };
    if (held.length === 0) return { mark: "GOOD", words: T("Кодів про суміш немає"), note: T("у блоці двигуна") };
    const words = held.length === 1 ? T("Код {code} у блоці двигуна", { code: held[0] }) : T("Коди {list} у блоці двигуна", { list: listed(held) });
    const sides = new Set(held.map((code) => CODES[code][1]));
    const rows = new Set(held.map((code) => CODES[code][0]));
    const [side] = sides;
    if (sides.size !== 1 || side === null) return { mark: "BAD", words, note: null };
    const isLean = side === "LEAN";
    const said = isLean ? T("суміш надто бідна") : T("суміш надто багата");
    if (isOne) return { mark: "BAD", words, note: said };
    return { mark: "BAD", words, note: rows.size === 2 ? T("обидва ряди: {said}", { said }) : T("ряд {n}: {said}", { n: [...rows][0], said }) };
  };
  return [codes(), isOne ? howFar(seen) : seen.isKept && !seen.counts ? notCounted() : rowsApart(seen.apart, seen.state === "RUNNING")];
}

function rowsApart(apart: FuelTrimFigure | null, isRunning: boolean): Fact {
  if (apart === null || apart.value === null) {
    return { mark: "WAITING", words: T("Різниця між рядами"), note: isRunning ? T("зчитую…") : T("порівняти не вдалося") };
  }
  const usual = limitWord(apart.usual);
  return {
    mark: factMark(apart.mark),
    words: T("Різниця між рядами {n}", { n: unbroken(`${fixed(apart.value, 1)} %`) }),
    note: isOff(apart.mark) && apart.row !== null ? T("норма до {n}: шукайте в ряду {row}", { n: usual, row: apart.row }) : T("норма до {n}", { n: usual }),
  };
}

const notCounted = (): Fact => ({
  mark: "LEARNING",
  words: T("Скільки вже навчено, цей двигун не каже"),
  note: T("після скидання пам’яті спершу поїздіть"),
});

/** One row has nothing to be compared with: how much of it was measured. */
function howFar({ rows, state, isKept }: FuelTrimSnapshot): Fact {
  const values = rows[0]?.values ?? [];
  const done = values.filter(({ mark }) => mark !== "WAITING").length;
  if (done === values.length && done > 0) {
    return isKept
      ? { mark: "GOOD", words: T("Пам’ять двигуна зчитано"), note: null }
      : { mark: "GOOD", words: T("Обидва виміри зроблено"), note: T("на холостому ходу і на обертах") };
  }
  const words = isKept ? T("Пам’ять двигуна") : T("Виміряно {n} з {m}", { n: done, m: values.length });
  return state === "RUNNING" ? { mark: "LEARNING", words, note: isKept ? T("зчитую…") : T("на холостому ходу і на обертах") } : { mark: "WAITING", words, note: T("не до кінця") };
}

// ------------------------------------------------------------------ what to do at this very moment

const secondsWord = (seconds: number): string => unbroken(`${whole(seconds)} ${counts(seconds, "секунду", "секунди", "секунд")}`);

function momentOf({ hint, atSpeed, secondsLeft }: FuelTrimLead, seen: FuelTrimSnapshot): Moment {
  const next = (title: string, text: string): Moment => ({ mark: "NEXT", title, text });
  const wrong = (title: string, text: string): Moment => ({ mark: "BAD", title, text });
  const at = fixed(speedOf(seen.speeds[1]), 0);
  switch (hint) {
    case "START_THE_ENGINE":
      return next(T("Заведіть двигун"), T("надворі або з відчиненими воротами"));
    case "ADD_FUEL":
      return wrong(T("Заправте авто"), T("для перевірки в баку замало палива"));
    case "WARM_UP":
      return wrong(T("Прогрійте двигун"), T("треба понад {n}", { n: figureOf(seen.moment.coolant.min, "degC") }));
    case "LET_IT_IDLE":
      return wrong(T("Відпустіть педаль"), T("треба холостий хід"));
    case "MORE_REVS":
      return next(T("Додайте обертів"), T("до {n}, важіль у P або N", { n: at }));
    case "FEWER_REVS":
      return wrong(T("Зменшіть оберти"), T("до {n}, важіль у P або N", { n: at }));
    case "WAIT_FOR_THE_SENSORS":
      return next(T("Зачекайте трохи"), T("датчики кисню ще не регулюють суміш"));
    case "MEND_THE_SENSORS":
      return wrong(T("Двигун не регулює суміш"), T("він сам знайшов несправність: спершу коди"));
    case "HOLD": {
      const left = T("ще {n}", { n: secondsWord(secondsLeft) });
      return atSpeed
        ? { mark: "GOOD", title: T("Тримайте {n} обертів", { n: at }), text: T("{left}, важіль у P або N", { left }) }
        : { mark: "GOOD", title: T("Не чіпайте педаль"), text: left };
    }
  }
}

/** What the quarter says while the engine is measured. */
function leadingOf(seen: FuelTrimSnapshot, lead: FuelTrimLead): Partial<Order> {
  const { rows, limits } = seen;
  const todo: Todo[] = [
    lead.hint === "MEND_THE_SENSORS"
      ? { title: T("Чому не міряємо"), text: T("Без датчиків кисню двигун не знає, скільки палива бракує, і поправок не робить."), steps: [], page: "faults" }
      : { title: T("Навіщо два виміри"), text: T("Зайве повітря видно на холостому ходу, а брак палива — на обертах."), steps: [], page: null },
  ];
  const now = momentOf(lead, seen);
  if (!lead.atSpeed) return { big: T("Спершу холостий хід"), text: T("Потім буде вимір на обертах. Обидва разом займуть близько хвилини."), now, todo };
  const idle = rows.flatMap((row) => row.values.slice(0, 1));
  const worst = farthestOf(idle.filter(({ mark }) => isOff(mark)));
  const said =
    worst !== null && limits !== null
      ? T("Поправка тут {value}, норма до {limit}.", { value: percent(worst), limit: signedLimit(worst < 0 ? limits.min : limits.max) })
      : idle.every(({ mark }) => mark === "GOOD")
        ? rows.length > 1
          ? T("Обидва ряди в межах норми.")
          : T("Поправка в межах норми.")
        : "";
  return { big: T("Холостий хід виміряно"), text: `${said} ${T("Лишився вимір на обертах.")}`.trim(), now, todo };
}

const farthestOf = (values: readonly FuelTrimValue[]): number | null =>
  values.reduce<number | null>((far, { learned }) => (learned !== null && Math.abs(learned) > Math.abs(far ?? 0) ? learned : far), null);

// ------------------------------------------------------------------ what came of it

const sideOf = (value: number): Side => (value < 0 ? "RICH" : "LEAN");

/** «Ряд 2: бідна суміш»; where it is lean at idle alone, what that looks like. */
function headOf(finding: FuelTrimFinding, { rows, place, isGoodElsewhere }: FuelTrimOff, all: number): string {
  if (finding === "LEAN_AND_RICH") return T("Суміш то бідна, то багата");
  const isLean = finding === "LEAN";
  if (isLean && place === "IDLE" && isGoodElsewhere) return T("Схоже на підсмокт повітря");
  if (all < 2 || rows.length === all) return isLean ? T("Бідна суміш") : T("Багата суміш");
  return isLean ? T("Ряд {n}: бідна суміш", { n: rows[0] }) : T("Ряд {n}: багата суміш", { n: rows[0] });
}

/** Whether the numbers of a row grow with the load, one after another, on the side it is off. */
function isGrowing({ values }: FuelTrimRow, value: number): boolean {
  const side = Math.sign(value);
  const told = values.map(({ learned }) => (learned ?? Number.NaN) * side);
  return told.slice(1).every((one, at) => one >= told[at]);
}

/** Where the engine is off, by how much, and where it is not. */
function whereOf(seen: FuelTrimSnapshot, { rows, place, isGoodElsewhere, value, limit, isOfNow }: FuelTrimOff): string {
  const isLean = sideOf(value) === "LEAN";
  const fill = { value: percent(value), limit: signedLimit(limit) };
  if (isOfNow) {
    return isLean
      ? T("Саме зараз двигун додає {value} палива, норма до {limit}. Навчене ще в нормі.", fill)
      : T("Саме зараз двигун забирає {value} палива, норма до {limit}. Навчене ще в нормі.", fill);
  }
  const all = seen.rows.flatMap((row) => row.values);
  // Of one number it is said as it is, of several how far they go.
  const isAlone = all.filter(({ mark }) => isOff(mark)).length === 1;
  const adds = isAlone ? T("двигун додає {value} палива, норма до {limit}", fill) : T("двигун додає до {value} палива, норма до {limit}", fill);
  const takes = isAlone ? T("двигун забирає {value} палива, норма до {limit}", fill) : T("двигун забирає до {value} палива, норма до {limit}", fill);
  const by = isLean ? adds : takes;
  if (place === "PART") return isTable(seen) ? T("Місцями {by}. Де саме, видно в таблиці.", { by }) : T("Місцями {by}.", { by });
  if (isMeasured(seen)) {
    if (place === "EVERYWHERE") return T("І на холостому ходу, і на обертах {by}.", { by });
    if (place === "LOAD") return isGoodElsewhere ? T("На обертах {by}, а на холостому ходу усе гаразд.", { by }) : T("На обертах {by}.", { by });
    if (isGoodElsewhere) return T("На холостому ходу {by}, а на обертах усе гаразд.", { by });
    const isWhole = all.every(({ mark }) => mark !== "WAITING");
    return isWhole ? T("На холостому ходу {by}.", { by }) : T("На холостому ходу {by}. На обертах не виміряно.", { by });
  }
  const restIsGood = isGoodElsewhere ? T("Під навантаженням усе гаразд.") : "";
  const idleIsGood = isGoodElsewhere ? T("На холостому ходу усе гаразд.") : "";
  if (isTable(seen)) {
    if (place === "EVERYWHERE") return T("За всіх обертів і навантажень {by}.", { by });
    if (place === "LOAD") return joined([T("Під навантаженням і на високих обертах {by}.", { by }), idleIsGood]);
    if (!isGoodElsewhere) return T("За малого навантаження і низьких обертів {by}.", { by });
    const only =
      rows.length === seen.rows.length
        ? isLean
          ? T("Обидва ряди бідні лише за малого навантаження і низьких обертів: {by}.", { by })
          : T("Обидва ряди багаті лише за малого навантаження і низьких обертів: {by}.", { by })
        : isLean
          ? T("Ряд {n} бідний лише за малого навантаження і низьких обертів: {by}.", { n: rows[0], by })
          : T("Ряд {n} багатий лише за малого навантаження і низьких обертів: {by}.", { n: rows[0], by });
    return joined([only, restIsGood]);
  }
  if (place === "EVERYWHERE") return T("За будь-якого навантаження {by}.", { by });
  if (place === "IDLE") return joined([T("За малого навантаження {by}.", { by }), restIsGood]);
  if (rows.length === 1 && isGrowing(seen.rows[rows[0] - 1], value)) {
    return isLean
      ? T("Що більше навантаження, то більше палива додає двигун: до {value}, норма до {limit}.", fill)
      : T("Що більше навантаження, то більше палива забирає двигун: до {value}, норма до {limit}.", fill);
  }
  return joined([T("Під навантаженням {by}.", { by }), idleIsGood]);
}

/** Which row and which cylinders they are, where that is not said yet, and that the other row is as it should be. */
function rowsOf(seen: FuelTrimSnapshot, rows: readonly number[], isNamed: boolean): readonly [before: string, after: string] {
  if (seen.rows.length < 2 || rows.length !== 1) return ["", ""];
  const [row] = rows;
  const list = listed(seen.rows[row - 1].cylinders.map(String));
  const other = seen.rows.findIndex((_, at) => at !== row - 1);
  const isGood = seen.rows[other].values.every(({ mark }) => mark === "GOOD");
  const which = isNamed ? (list === "" ? "" : T("Це циліндри {list}.", { list })) : list === "" ? T("Це ряд {n}.", { n: row }) : T("Це ряд {n}, циліндри {list}.", { n: row, list });
  return [which, isGood ? T("Ряд {n} у нормі.", { n: other + 1 }) : ""];
}

/** How many of the causes stand beside a code that has all of them. */
const FEW = 2;
/** What to do with a mixture that is off; `held` are the codes of it, in whose details every cause stands. */
function mendOf(causes: readonly string[], held: readonly string[], again: string): Todo[] {
  const isMore = held.length > 0 && causes.length > FEW + 1;
  const shown = isMore ? causes.slice(0, FEW) : causes;
  const rest = isMore ? { words: T("ще {n} — у «Несправностях»", { n: causes.length - FEW }), page: "faults" as const } : undefined;
  return [
    ...(causes.length === 0 ? [] : [{ title: T("Можливі причини"), text: null, steps: [], causes: shown, rest, page: null }]),
    { title: T("Що робити"), text: null, steps: [T("Збережіть звіт."), T("Усуньте причину."), again], hasReport: true, page: null },
  ];
}

/** How it is to be driven, once mended, for the engine to learn anew where it was off. */
function againOf(seen: FuelTrimSnapshot, place: FuelTrimOff["place"]): string {
  if (isMeasured(seen) || place === "EVERYWHERE" || place === "PART") return T("Поїздіть і перевірте ще раз.");
  return place === "IDLE" ? T("Поїздіть на низьких обертах і перевірте ще раз.") : T("Поїздіть під навантаженням і перевірте ще раз.");
}

/** That nothing is off, and which number is the farthest from nought. */
function goodText(seen: FuelTrimSnapshot): string {
  const { rows, limits, inLine } = seen;
  const all = rows.flatMap((row, at) => row.values.filter(({ mark }) => isJudged(mark)).map(({ learned }) => ({ row: at + 1, value: learned ?? 0 })));
  const far = all.reduce((most, one) => (Math.abs(one.value) > Math.abs(most.value) ? one : most), { row: 1, value: 0 });
  const isWhole = rows.every((row) => row.values.every(({ mark }) => isJudged(mark)));
  const isOne = rows.length < 2;
  const where = isMeasured(seen)
    ? !isWhole
      ? T("Виміряне в межах, та блок сказав не все.")
      : isOne
        ? T("Поправка в межах і на холостому ходу, і на обертах.")
        : T("Обидва ряди в межах і на холостому ходу, і на обертах.")
    : !isWhole
      ? T("Усе в межах там, де двигун уже навчився.")
      : isTable(seen)
        ? T("Обидва ряди в межах за всіх обертів і навантажень.")
        : T("Обидва ряди в межах за всіх навантажень.");
  if (far.value === 0) return joined([where, T("Поправок немає зовсім. Якщо пам’ять двигуна недавно скидали, поїздіть і перевірте ще раз.")]);
  const fill = { n: far.row, value: percent(far.value), limit: limits === null ? "" : signedLimit(far.value < 0 ? limits.min : limits.max) };
  const farthest = isOne ? T("Найдалі від нуля {value}, норма до {limit}.", fill) : T("Найдалі від нуля ряд {n}: {value}, норма до {limit}.", fill);
  const line = inLine === 3 ? T("Циліндри тут стоять в одну лінію, а рядами звуться дві групи по три.") : "";
  return joined([where, farthest, line]);
}

/** What the engine has too little of yet to be judged by. */
function learningOf(seen: FuelTrimSnapshot): Partial<Order> {
  const all = seen.rows.flatMap((row) => row.values);
  const n = all.filter(({ mark }) => isJudged(mark)).length;
  return {
    big: T("Двигун ще вчиться"),
    text:
      n === all.length
        ? T("У пам’яті ще немає жодної поправки. Так буває, коли її недавно скидали.")
        : T("Навчено {n} з {m} ділянок: цього замало, щоб судити про суміш.", { n, m: all.length }),
    todo: [{ title: T("Що робити"), text: null, steps: [T("Поїздіть як звичайно, на різних обертах і з різним навантаженням."), T("Тоді повторіть перевірку.")], page: null }],
  };
}

export interface About {
  /** The codes of the mixture the engine's block keeps; null where it has not told them. */
  held: readonly string[] | null;
  /** The check stays in the car's history. */
  isKept: boolean;
  /** The misfires of this engine can be looked at too. */
  hasMisfire: boolean;
}

/** What the page's quarter says beside the numbers. */
export function orderOf(check: SessionState["fuelTrim"], { held, isKept, hasMisfire }: About): Order {
  const result = (more: Partial<Order>): Order => ({ ...NOTHING, head: T("Підсумок"), ...more });
  const again = T("Перевірте кабель і запалювання, тоді повторіть.");
  const reading = result({ text: T("Зчитую, скільки палива двигун додає чи забирає.") });
  if (check === null) return reading;
  if (check === "failed" || check.error !== null || (check.verdict === null && check.state !== "RUNNING")) {
    return result({ big: T("Перевірка не почалася"), text: again });
  }
  const { finding, verdict, off, apart, after, lead, rows } = check;
  if (check.state === "RUNNING") return lead === null ? reading : result(leadingOf(check, lead));
  if (finding === null || (finding === "NOT_TOLD" && verdict !== "DONE")) {
    if (verdict === "NO_ANSWER") return result({ big: T("Блок двигуна не відповідає"), text: again });
    return result({ big: T("Перевірку зупинено"), text: T("Натисніть «Повторити», щоб почати її знову.") });
  }
  if (finding === "NOT_TOLD") {
    return result({
      big: T("Блок двигуна не каже"),
      text: T("Скільки палива він додає чи забирає, блок не відповів. Перегляньте коди несправностей."),
      todo: [{ title: null, text: null, steps: [], page: "faults" }],
    });
  }
  const codes = held ?? [];
  const causes = check.causes.map((one) => wording(one, language()));
  const foot = joined([
    verdict === "NO_ANSWER" ? T("Блок двигуна перестав відповідати: це останні числа.") : "",
    isKept && (off !== null || verdict === "DONE") ? T("Підсумок збережено в історії сесій.") : "",
  ]);
  const said = (more: Partial<Order>): Order => result({ ...more, foot: foot || null });
  if (off !== null) {
    const big = headOf(finding, off, rows.length);
    const looksLikeAir = finding === "LEAN" && off.place === "IDLE" && off.isGoodElsewhere;
    const isNamed = finding !== "LEAN_AND_RICH" && (isTable(check) || !looksLikeAir);
    const [before, others] = rowsOf(check, off.rows, isNamed);
    const where = finding === "LEAN_AND_RICH" ? T("Найдалі від норми {value}, норма до {limit}.", { value: percent(off.value), limit: signedLimit(off.limit) }) : whereOf(check, off);
    // The details of a code have every cause of what that code says, and of nothing else.
    const isOfIt = (code: string): boolean => {
      const [row, side] = CODES[code];
      return HAS_CAUSES.test(code) && off.rows.includes(row) && (finding === "LEAN_AND_RICH" || side === finding);
    };
    const mild = off.mark === "ATTENTION" && check.limits?.repair != null ? T("До {n} ремонт може ще не знадобитися.", { n: share(check.limits.repair) }) : "";
    return said({ big, text: joined([before, where, others, mild]), todo: mendOf(causes, codes.filter(isOfIt), againOf(check, off.place)) });
  }
  if (finding === "LEARNING") return said(learningOf(check));
  if (finding === "ROWS_APART" && apart !== null && apart.value !== null) {
    const text = T("Кожен ряд у межах норми, але різниця між ними {value}, норма до {limit}. Шукайте причину в ряду {n}.", {
      value: unbroken(`${fixed(apart.value, 1)} %`),
      limit: limitWord(apart.usual),
      n: apart.row ?? 1,
    });
    return said({ big: T("Ряди різняться"), text, todo: mendOf(causes, codes.filter((code) => HAS_CAUSES.test(code) && CODES[code][0] === apart.row), T("Поїздіть і перевірте ще раз.")) });
  }
  if (finding === "AFTER_CATALYST" && after !== null && after.value !== null) {
    const text = T("Сама суміш у нормі, а от тонка поправка після каталізатора {value}, норма до {limit}.", { value: percent(after.value), limit: limitWord(after.usual) });
    const own = [T("Старий датчик кисню"), T("Каталізатор зношується"), T("Вихлоп пропускає між датчиками кисню")];
    return said({ big: T("Поправка після каталізатора завелика"), text, todo: mendOf(own, [], T("Поїздіть і перевірте ще раз.")) });
  }
  if (verdict !== "DONE") {
    return said({ big: T("Виміряно лише холостий хід"), text: T("Тут суміш у нормі. Брак палива видно на обертах, тож повторіть перевірку до кінця.") });
  }
  const todo: Todo =
    codes.length > 0
      ? { title: T("У блоці двигуна є коди про суміш"), text: T("Зараз вона в нормі, тож вони могли лишитися з минулого. Перегляньте, коли вони з’явилися."), steps: [], page: "faults" }
      : {
          title: T("Двигун усе одно тягне погано?"),
          text: hasMisfire ? T("Ці числа причини не показують. Подивіться пропуски запалювання і коди.") : T("Ці числа причини не показують. Подивіться коди."),
          steps: [],
          ...(hasMisfire ? { page: "misfire", also: "faults" } : { page: "faults" }),
        };
  return said({ big: T("Суміш у нормі"), text: goodText(check), todo: [todo] });
}

// ------------------------------------------------------------------ what the history and the report say of it

/** What the check found, in a line. */
export function endOfFuelTrim(kept: KeptFuelTrim | null): string | null {
  if (kept === null) return null;
  const { finding, verdict, off, apart, after, rows } = kept;
  if (off !== null) {
    const fill = { value: percent(off.value), limit: signedLimit(off.limit) };
    const said =
      finding === "LEAN_AND_RICH"
        ? T("то бідна, то багата, {value}, норма до {limit}", fill)
        : sideOf(off.value) === "LEAN"
          ? T("бідна, {value}, норма до {limit}", fill)
          : T("багата, {value}, норма до {limit}", fill);
    return rows.length > 1 && off.rows.length === 1 ? T("ряд {n}: {said}", { n: off.rows[0], said }) : said;
  }
  if (verdict !== "DONE") return null;
  if (finding === "GOOD") return T("у нормі");
  if (finding === "LEARNING") return T("двигун ще вчиться");
  if (finding === "ROWS_APART" && apart !== null && apart.value !== null) {
    return T("ряди різняться на {value}, норма до {limit}", { value: unbroken(`${fixed(apart.value, 1)} %`), limit: limitWord(apart.usual) });
  }
  if (finding === "AFTER_CATALYST" && after !== null && after.value !== null) {
    return T("після каталізатора {value}, норма до {limit}", { value: percent(after.value), limit: limitWord(after.usual) });
  }
  return null;
}

/** Every number, a line for each row of cylinders and, where it goes by the speed too, for each load: for the one who mends by the report. */
export function tableOf(kept: KeptFuelTrim | null): { head: string[]; lines: string[][] } {
  if (kept === null || endOfFuelTrim(kept) === null) return { head: [], lines: [] };
  const { rows, loads, speeds } = kept;
  const said = ({ mark, learned }: FuelTrimValue): string => {
    if (learned === null) return mark === "NOT_LEARNED" ? T("не навчено") : NONE;
    return mark === "LEARNING" ? `${percent(learned)} · ${T("ще вчиться")}` : percent(learned);
  };
  const row = (at: number): string => T("Ряд {n}", { n: at + 1 });
  if (isTable(kept)) {
    const each = speeds.length;
    return {
      head: [T("Навантаження"), ...speeds.map((one) => unbroken(`${speedName(one)} ${T("об/хв")}`))],
      lines: rows.flatMap(({ values }, at) =>
        Array.from({ length: loads }, (_, load) => [`${row(at)}, ${loadName(loads, load)}`, ...values.slice(load * each, (load + 1) * each).map(said)]),
      ),
    };
  }
  const names = isMeasured(kept) ? speeds.map((one, at) => (at === 0 ? T("Холостий хід") : figureOf(speedOf(one), "rpm"))) : Array.from({ length: loads }, (_, at) => loadName(loads, at));
  return { head: [isMeasured(kept) ? T("Режим") : T("Навантаження"), ...names], lines: rows.map(({ values }, at) => [row(at), ...values.map(said)]) };
}
