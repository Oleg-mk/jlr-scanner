import type {
  KeptStopStart,
  ProcedureWording,
  StopStartHindrance,
  StopStartLine,
  StopStartMark,
  StopStartPage,
  StopStartReading,
  StopStartSnapshot,
  StopStartStage,
} from "./contracts.generated";
import { unitWord } from "./liveView";
import type { PageId } from "./pages";
import { wording } from "./proceduresView";
import type { SessionState } from "./session";
import { NONE, NOTHING, unbroken, type Order, type Todo } from "./trialView";
import { counts, fixed, language, small, T, W } from "./words";

/**
 * SDD's check of the engine's own stops and starts (ADR-0055), told as the drawing the owner approved tells it («Так,
 * будуємо», 2026-12-27): the four steps, what each condition asks for and has, who asks for the engine to run, and what a
 * person does now. The core makes the check and says where it stands; here is how that is said. The names, the reasons and
 * the advice come with the data.
 */
export interface Row {
  id: string;
  name: string;
  /** What is asked for, or what the switch or the system says. */
  note: string;
  /** The number and its unit; nothing for a switch or a system. */
  value: string | null;
  mark: StopStartMark;
}

/** A step of the four, as its tile shows it. */
export interface Tile {
  title: string;
  words: string;
  figure: string;
  tone: "green" | "red" | "";
  now: boolean;
}
type Told = Omit<Tile, "title" | "now">;

const STAGES: readonly StopStartStage[] = ["STANDING", "DRIVING", "STOPPING", "RESTARTING"];
const PAGE_OF: Record<StopStartPage, PageId> = { BATTERY: "battery", FAULTS: "faults", CONFIGURATION: "configuration" };

const said = (words: ProcedureWording): string => wording(words, language());
const capital = (text: string): string => text.charAt(0).toUpperCase() + text.slice(1);
const inLine = (names: string[]): string => names.map((name, at) => (at === 0 ? name : small(name))).join(", ");
/** The whole seconds of a wait that goes on, and of one that is over: that was not nought. */
const passed = (ms: number | null): number => Math.floor((ms ?? 0) / 1000);
const lasted = (ms: number | null): number => Math.max(1, Math.round((ms ?? 0) / 1000));
const seconds = (n: number): string => unbroken(T("{n} с", { n }));
const speedText = (kph: number): string => unbroken(`${fixed(kph, 0)} ${unitWord("kph")}`);
/** Volts are told to a tenth and the rest whole; a limit is written as short as it is, and a thousand in it unbroken: 550–1900. */
const measured = (value: number, unit: string): string => unbroken(`${fixed(value, unit === "V" ? 1 : 0)} ${unitWord(unit)}`);
const limit = (value: number): string => (Number.isInteger(value) ? String(value) : fixed(value, 1));

// ------------------------------------------------------------------ the rows

function neededOf({ need, min, max, unit, value, mark }: StopStartReading): string {
  // Once its time is over it is told of in the past: the engine was to stand still, and did not.
  if (need === "NOUGHT") return mark === "BAD" ? T("мало бути 0") : T("має бути 0");
  // The number beside it says of what: with the unit the row would grow by a line at one step and shrink at the next.
  if (need === "ABOVE") return T("понад {n} на ходу", { n: limit(min) });
  if (unit === "rpm") return T("треба {a}–{b}", { a: limit(min), b: limit(max) });
  // Of a charge and a voltage there only has to be enough.
  const isEnough = (unit === "pct" || unit === "V") && !(value !== null && value > max);
  return isEnough
    ? T("треба від {value}", { value: unbroken(`${limit(min)} ${unitWord(unit)}`) })
    : T("треба {a}–{b}", { a: limit(min), b: unbroken(`${limit(max)} ${unitWord(unit)}`) });
}

export const rowOfReading = (reading: StopStartReading): Row => ({
  id: reading.id,
  name: said(reading.name),
  note: reading.mark === "SILENT" ? T("не відповідає") : neededOf(reading),
  value: reading.value === null || reading.mark === "SILENT" ? NONE : measured(reading.value, reading.unit),
  mark: reading.mark,
});

/** The first of a system's reasons and how many more there are: what to do says every one of them in full. */
const saysOf = ([first, ...more]: ProcedureWording[]): string => said(first) + (more.length > 0 ? ` +${more.length}` : "");

export const rowOfLine = (line: StopStartLine): Row => ({
  id: line.id,
  name: said(line.name),
  note: line.mark === "SILENT" ? T("не відповідає") : line.says.length === 0 ? T("зчитується") : saysOf(line.says),
  value: null,
  mark: line.mark,
});

const speedOf = (seen: StopStartSnapshot): number | null => seen.readings.find((one) => one.unit === "kph")?.value ?? null;
/** The engine does not run, and the car has not been driven yet: nothing else is to be looked at before it does. */
const isAtRest = (seen: StopStartSnapshot): boolean => seen.stage === "STANDING" && seen.readings.some((one) => one.unit === "rpm" && one.value === 0);

// ------------------------------------------------------------------ the four steps

function standing(seen: StopStartSnapshot | null, isPast: boolean): Told {
  const words = T("двигун працює, авто стоїть");
  const crosses = seen?.inTheWay ?? null;
  if (isPast) {
    if (crosses === null) return { words: T("авто вже їхало"), figure: NONE, tone: "" };
    return crosses === 0
      ? { words: T("ніщо не заважало"), figure: T("готово"), tone: "green" }
      : { words: T("коли ви рушали"), figure: T("заважало {n}", { n: crosses }), tone: "red" };
  }
  if (crosses === null) return { words, figure: seen?.state === "RUNNING" ? T("зчитую") : NONE, tone: "" };
  return crosses === 0
    ? { words: T("ніщо не заважає"), figure: T("готово"), tone: "green" }
    : { words, figure: T("{word} {n}", { word: counts(crosses, "заважає", "заважають", "заважають"), n: crosses }), tone: "red" };
}

function moving(seen: StopStartSnapshot | null, isNow: boolean, isPast: boolean): Told {
  if (isPast && seen !== null && seen.topSpeed !== null) {
    return { words: T("розігналися до {speed}", { speed: speedText(seen.topSpeed) }), figure: T("готово"), tone: "green" };
  }
  const speed = isNow && seen !== null ? speedOf(seen) : null;
  // Until the core has said what this car asks for, the speed is the one SDD asks of every car.
  return { words: T("розженіться понад {speed}", { speed: speedText(seen?.speedNeeded || 16) }), figure: speed === null ? NONE : speedText(speed), tone: "" };
}

function stopping(seen: StopStartSnapshot | null, isNow: boolean): Told {
  const words = seen !== null && !seen.automatic ? T("нейтраль, зчеплення відпустіть") : T("міцно тримайте гальмо");
  if (seen === null) return { words, figure: NONE, tone: "" };
  if (seen.verdict === "IGNITION_OFF") return { words: T("запалювання вимкнули"), figure: NONE, tone: "" };
  if (seen.stoppedAfterMs !== null) return { words: T("двигун зупинився за {time}", { time: seconds(lasted(seen.stoppedAfterMs)) }), figure: T("готово"), tone: "green" };
  if (seen.verdict === "NOT_STOPPED") return { words: T("авто стояло {time}", { time: seconds(lasted(seen.stoodMs)) }), figure: T("двигун не став"), tone: "red" };
  if (!isNow) return { words, figure: NONE, tone: "" };
  if (seen.stoodMs !== null) {
    return { words: T("двигун має стати за {time}", { time: seconds(passed(seen.standLimitMs)) }), figure: T("стоїть {time}", { time: seconds(passed(seen.stoodMs)) }), tone: "" };
  }
  const speed = speedOf(seen);
  return { words: T("зупиніться повністю"), figure: speed === null ? NONE : speedText(speed), tone: "" };
}

function restarting(seen: StopStartSnapshot | null, isNow: boolean): Told {
  if (seen?.verdict === "WORKS") return { words: T("двигун завівся сам"), figure: T("готово"), tone: "green" };
  if (seen?.verdict === "NOT_STARTED") return { words: T("двигун стояв {time}", { time: seconds(lasted(seen.restedMs)) }), figure: T("не завівся"), tone: "red" };
  return { words: T("двигун має завестися сам"), figure: isNow && seen !== null ? T("стоїть {time}", { time: seconds(passed(seen.restedMs)) }) : NONE, tone: "" };
}

/** The step under way: the car moves off as soon as nothing is in the way. Once the check is over, the one it broke off at. */
function stepNow(seen: StopStartSnapshot | null): number | null {
  if (seen === null) return 0;
  if (seen.verdict !== null) return seen.verdict === "NOT_STOPPED" ? 2 : seen.verdict === "NOT_STARTED" ? 3 : null;
  if (seen.state !== "RUNNING") return null;
  return seen.stage === "STANDING" && seen.inTheWay === 0 ? 1 : STAGES.indexOf(seen.stage);
}

export function tilesOf(seen: StopStartSnapshot | null): Tile[] {
  const now = stepNow(seen);
  const reached = seen === null ? 0 : STAGES.indexOf(seen.stage);
  const last = seen !== null && !seen.automatic ? T("4 · Натиснути зчеплення") : T("4 · Відпустити гальмо");
  const titles = [T("1 · На місці"), T("2 · Рушити"), T("3 · Зупинитися"), last];
  return [standing(seen, reached > 0), moving(seen, now === 1, reached > 1), stopping(seen, now === 2), restarting(seen, now === 3)].map((told, at) => ({
    ...told,
    title: titles[at],
    now: at === now,
  }));
}

// ------------------------------------------------------------------ what to do

const todoOf = ({ names, reasons, says, steps, page }: StopStartHindrance): Todo => ({
  title: inLine(names.map(said)),
  text: [reasons.length ? `${capital(reasons.map(said).join(", "))}.` : "", says === null ? "" : said(says)].filter(Boolean).join(" ") || null,
  steps: steps.map(said),
  page: page === null ? null : PAGE_OF[page],
});

const now = (more: Partial<Order>): Order => ({ ...NOTHING, head: T("Що робити"), ...more });
const over = (more: Partial<Order>): Order => ({ ...NOTHING, head: T("Підсумок"), ...more });
const looking = (): Order => now({ text: T("Зчитую умови. Двигун має працювати, а авто стояти на місці.") });

/** What is to be done while the check goes on, step by step. */
function orderNow(seen: StopStartSnapshot): Order {
  const { automatic, hindrances, inTheWay, stage } = seen;
  const speed = speedText(seen.speedNeeded);
  if (stage === "STANDING") {
    if (isAtRest(seen)) return now({ big: T("Заведіть двигун"), text: T("Авто хай стоїть на місці. Щойно двигун запрацює, ProwlOne DX побачить це сам.") });
    if (inTheWay === null) return looking();
    if (inTheWay === 0) return now({ big: T("Рушайте"), text: T("Розженіться понад {speed}. Ноутбук тримає пасажир.", { speed }) });
    return now({
      todo: hindrances.map(todoOf),
      foot: T("Коли ніщо не заважатиме, рушайте вдвох: ноутбук тримає пасажир. DX сам перейде до кроку 2."),
    });
  }
  if (stage === "DRIVING") return now({ big: T("Розженіться"), text: T("Потрібно понад {speed}.", { speed }) });
  if (stage === "STOPPING" && seen.stoodMs === null) {
    return now({
      big: T("Зупиніться"),
      text: automatic ? T("Там, де це безпечно. Тримайте гальмо міцно, передачу лишіть D.") : T("Там, де це безпечно. Увімкніть нейтраль і відпустіть зчеплення."),
    });
  }
  if (stage === "STOPPING") {
    return now({
      big: automatic ? T("Тримайте гальмо") : T("Відпустіть зчеплення"),
      text: automatic ? T("Двигун має зупинитися сам.") : T("Коробка в нейтралі, двигун має зупинитися сам."),
      facts: [
        [T("Авто стоїть"), seconds(passed(seen.stoodMs))],
        [T("Чекаю не довше"), seconds(passed(seen.standLimitMs))],
      ],
    });
  }
  return now({
    big: automatic ? T("Відпустіть гальмо") : T("Натисніть зчеплення"),
    text: T("Двигун має завестися сам."),
    facts: [
      [T("Двигун стоїть"), seconds(passed(seen.restedMs))],
      [T("Найдовше може стояти"), T("270 с, далі заведеться сам")],
    ],
  });
}

/** What the page's quarter says beside the rows; `isKept` where the check stays in the car's history. */
export function orderOf(trial: SessionState["stopStart"], isKept: boolean): Order {
  if (trial === null) return looking();
  const again = T("Перевірте кабель і запалювання, тоді повторіть.");
  if (trial === "failed" || trial.error !== null || (trial.verdict === null && trial.state !== "RUNNING")) {
    return over({ big: T("Перевірка не почалася"), text: again });
  }
  const foot = isKept ? T("Підсумок збережено в історії сесій.") : null;
  switch (trial.verdict) {
    case null:
      return orderNow(trial);
    case "WORKS":
      return over({ big: T("Стоп-старт працює"), text: T("Двигун зупинився за {time} і завівся сам.", { time: seconds(lasted(trial.stoppedAfterMs)) }), foot });
    case "NOT_STOPPED": {
      if (trial.hindrances.length > 0) return over({ head: T("Причина"), todo: trial.hindrances.map(todoOf), foot });
      const first = trial.automatic ? T("Повторіть і тисніть на гальмо міцніше.") : T("Повторіть: нейтраль, зчеплення відпущене.");
      const steps = [first, T("Не допомагає? Перегляньте коди несправностей.")];
      return over({ big: T("Двигун не зупинився"), text: T("Причини авто не назвало."), todo: [{ title: null, text: null, steps, page: "faults" }], foot });
    }
    case "NOT_STARTED":
      return over({
        big: T("Двигун не завівся"),
        text: T("Він зупинився сам, але сам не завівся. Заведіть його, як завжди, і перегляньте коди несправностей."),
        todo: [{ title: null, text: null, steps: [], page: "faults" }],
        foot,
      });
    case "IGNITION_OFF":
      return over({ big: T("Запалювання вимкнули"), text: T("Тому не видно, чи зупиняється двигун сам. Заведіть його й повторіть.") });
    case "NO_ANSWER":
      return over({ big: T("Авто не відповідає"), text: again });
    case "ENDED":
      return over({ big: T("Перевірку зупинено"), text: T("Натисніть «Повторити», щоб почати її знову.") });
  }
}

// ------------------------------------------------------------------ what the history and the report say of it

const ENDS: Record<Exclude<KeptStopStart["verdict"], "ENDED">, string> = {
  WORKS: W("двигун зупинився й завівся сам"),
  NOT_STOPPED: W("двигун не зупинився сам"),
  NOT_STARTED: W("двигун зупинився, але сам не завівся"),
  IGNITION_OFF: W("не вдалося перевірити: запалювання вимкнули"),
  NO_ANSWER: W("не вдалося перевірити: авто перестало відповідати"),
};

/** How a check ended, in a line; nothing for one that was only stopped. */
export function endOfTrial(trial: KeptStopStart | null): string | null {
  if (trial === null || trial.verdict === "ENDED") return null;
  const names = trial.verdict === "NOT_STOPPED" ? [...new Set(trial.hindrances.flatMap((one) => one.names.map(said)))] : [];
  return T(ENDS[trial.verdict]) + (names.length > 0 ? `: ${small(inLine(names))}` : "");
}
